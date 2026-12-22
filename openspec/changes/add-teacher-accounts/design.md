# Design

## Context

- Hiện trạng: `classes.teacher_key_hash NOT NULL UNIQUE` là cách duy nhất mở lớp; `routes/mod.rs::teacher_class_id` đọc header `x-teacher-key` và trả đúng một lớp. Mọi đường `/api/teacher/*` ngầm hiểu "một khoá = một lớp". Học sinh vào lớp bằng `POST /api/join {code, nickname, parent_consent}`.
- `class_members → submissions → submission_answers` đã `ON DELETE CASCADE`, nên xoá một học sinh xoá được trọn bài làm bằng một câu lệnh.
- Bất biến mạng: `server/crates/llm-gateway/tests/no_bypass.rs::no_crate_can_open_its_own_way_out` chỉ cho `llm-gateway` dùng `reqwest`. VietNotion đã giải đúng bài toán này: `vietnotion/crates/server/src/{auth.rs,google_keys.rs}`, `web/src/firebase.ts`, và bài kiểm `key_fetch_stays_a_single_fixed_get` trong `no_bypass.rs` của họ.
- Ràng buộc: học sinh 11–15 tuổi không có tài khoản; giáo viên là người lớn nên được định danh bằng Google. Spec `platform/model-gateway` (chủ T23) đang ghi "không thành phần nào khác của máy chủ được mở kết nối mạng ra ngoài", cần T23 bổ sung ngoại lệ ghi trong `platform/teacher-accounts`.

## Goals / Non-Goals

**Goals:**
- Chốt cho T32, T33 (và T30, T28) một giao diện xác thực chung: hàm lấy giáo viên hiện tại và hàm kiểm lớp thuộc giáo viên.
- Chuyển trọn đường giáo viên sang phiên tài khoản trong một PR, không để hai cơ chế song song.
- Giữ bất biến "một đường ra mạng" kiểm được bằng test, chỉ nới đúng một ngoại lệ có canh.

**Non-Goals:**
- Đăng nhập bằng email/mật khẩu, vai trò đồng giáo viên, chuyển lớp giữa hai giáo viên, xoá tài khoản giáo viên (xem Open Questions).
- Tài khoản học sinh, đồng bộ tiến độ tự luyện.
- Giới hạn tần suất toàn cục theo IP (A6 thuộc T23); ở đây chỉ chặn thử khoá và tra mã lớp.

## Decisions

### D1. Firebase Auth (Google) + phiên riêng của máy chủ
Trình duyệt đăng nhập Google qua Firebase Auth, gửi ID token tới `POST /api/auth/login {id_token}`. Máy chủ kiểm RS256 bằng khoá JWK của `securetoken@system.gserviceaccount.com`, `aud` = `READCLUE_FIREBASE_PROJECT_ID`, `iss` = `https://securetoken.google.com/<project>`, `exp/iat/sub`, `email_verified = true`, `firebase.sign_in_provider = "google.com"`; rồi tạo bản ghi `teacher_sessions` (băm SHA-256 của mã 24 byte ngẫu nhiên, hạn 30 ngày) và trả mã phiên. Các yêu cầu sau gửi `Authorization: Bearer <mã phiên>`. `GET /api/auth/me` trả `{id, email, display_name}`; `POST /api/auth/logout` xoá phiên.
- *Phương án khác:* (a) Google Identity Services trực tiếp, kiểm token với `oauth2/v3/certs`: ít phụ thuộc phía web hơn nhưng không chép lại được mã đã chạy ổn ở VietNotion và cần tự xử lý cửa sổ đăng nhập trên Safari/iOS. (b) Gửi ID token ở mọi yêu cầu: token hết hạn sau 1 giờ, mỗi yêu cầu phải kiểm chữ ký và phụ thuộc mạng khi xoay khoá. (c) Liên kết đăng nhập qua email: cần dịch vụ gửi thư, thêm một đường ra mạng nữa.
- Chép `FirebaseAuthProvider`, trait `SigningKeys`, `GoogleSigningKeys` (bộ nhớ đệm 1 giờ, gặp `kid` lạ thì tải lại tối đa 1 lần/phút) sang `server/crates/readclue-server/src/auth.rs` và `google_keys.rs`; web chép `web/src/firebase.ts` (nạp SDK động, `VITE_FIREBASE_*`).

### D2. Định danh giáo viên là `sub` của Google, lưu tối thiểu
Bảng `teachers(id uuid, google_sub text UNIQUE, email text, display_name text, created_at)`. Khoá chính dùng `google_sub` (ổn định khi đổi email); `email` viết thường chỉ để hiển thị và hỗ trợ. Không lưu ảnh đại diện. Đăng nhập lần sau cập nhật `email`, `display_name`.
- *Phương án khác:* dùng email làm định danh như VietNotion (vì họ mời thành viên bằng email). ReadClue không mời giáo viên bằng email nên không cần.

### D3. Đăng nhập phát triển chỉ bật rõ ràng
`READCLUE_DEV_AUTH=1` mở `POST /api/auth/login {subject}` tạo giáo viên `google_sub = "dev:<subject>"`. Có `READCLUE_FIREBASE_PROJECT_ID` thì bỏ qua đăng nhập phát triển và ghi cảnh báo khi khởi động. Không có cấu hình nào thì `AppState.auth = None`, mọi đường cần phiên trả 503 "Máy chủ chưa bật đăng nhập giáo viên". Test API (`tests/api.rs`) dùng đăng nhập phát triển; test kiểm token dùng `SigningKeys` giả với cặp khoá RSA trong `tests/fixtures/`.

### D4. Giao diện chung cho các change phía giáo viên
Trong `auth.rs`:
- `async fn current_teacher(state, headers) -> Result<Teacher, ApiError>` với `Teacher { id: Uuid, email: String }`: thiếu cấu hình → 503; thiếu/sai/hết hạn phiên → 401.
- `async fn owned_class(state, teacher_id, class_id) -> Result<ClassRow, ApiError>`: `SELECT … FROM classes WHERE id = $1 AND teacher_id = $2`, không có → 404 "Không tìm thấy lớp."
T32 dùng `Teacher.id` làm `owner_teacher_id`; T33 dùng `owned_class` cho mọi đường bảng điểm. Hàm `teacher_class_id` (theo khoá) bị xoá.

### D5. Đường API theo lớp
| Đường | Việc |
|---|---|
| `GET /api/teacher/classes`, `POST /api/teacher/classes {name}` | danh sách lớp (tên, mã, sĩ số, số bài giao); tạo lớp |
| `GET /api/teacher/classes/:id` | chi tiết lớp (thay `GET /api/teacher/class`) |
| `POST /api/teacher/classes/:id/assignments` | giao bài |
| `GET /api/teacher/classes/:id/gradebook`, `GET /api/teacher/classes/:id/submissions/:sid` | bảng điểm, bài làm (T33 mở rộng) |
| `DELETE /api/teacher/classes/:id/members/:mid` | xoá học sinh, trả số bài làm đã xoá |
| `POST /api/teacher/classes/:id/rotate-code` | đổi mã lớp, trả mã mới |
| `POST /api/teacher/claim {teacher_key}` | nhận lớp cũ |
| `GET /api/classes/lookup?code=` | công khai: chỉ trả `{name}` cho trang vào lớp |

Bỏ `POST /api/classes`, `GET /api/teacher/class`, `/api/teacher/{assignments,gradebook,submissions/:id}` theo khoá. CORS ở `main.rs` thêm `Authorization` và `DELETE`, bỏ `x-teacher-key`.

### D6. Nhận lớp cũ bằng một câu lệnh nguyên tử
`UPDATE classes SET teacher_id = $1, teacher_key_hash = NULL WHERE teacher_key_hash = $2 AND teacher_id IS NULL RETURNING id`. Không dòng nào → 400 "Khoá không đúng hoặc lớp đã được nhận" (một lời báo cho cả hai trường hợp). Hai giáo viên nhận cùng lúc thì chỉ một câu lệnh thắng. Giới hạn 10 lần thử/phút mỗi giáo viên trong bộ nhớ.
- *Phương án khác:* giữ khoá song song với tài khoản (cả hai cùng mở lớp): hai cơ chế quyền, khoá rò rỉ vẫn mở được lớp; bỏ.

### D7. Link vào lớp mang mã lớp, đổi mã để thu hồi
Link là `<origin>/vao-lop/<MÃ>`; web thêm route `/vao-lop/:code` gọi `lookup` để hiện tên lớp, điền sẵn mã vào form `POST /api/join` hiện có. QR sinh trên trình duyệt bằng gói npm `qrcode` (không gọi dịch vụ ngoài, để link không lộ cho bên thứ ba). Đổi mã: sinh mã mới như lúc tạo (thử lại khi trùng), cập nhật `classes.code`; thẻ học sinh không đổi nên học sinh đã vào không ảnh hưởng.
- *Phương án khác:* mã mời riêng tách khỏi mã lớp (bảng `class_invites` có hạn): linh hoạt hơn nhưng thêm bảng và hai khái niệm "mã" cho giáo viên; chưa cần cho lớp 20–40 em.

### D8. Xoá học sinh dựa vào cascade
`DELETE FROM class_members WHERE id = $1 AND class_id = $2` sau `owned_class`. Cascade xoá `submissions`, `submission_answers`. **Ràng buộc cho change sau:** mọi bảng mới tham chiếu học sinh hoặc bài làm (T26 lần sửa, T31 đề thi thử, T33 phán định từng ý của GV) MUST khai `ON DELETE CASCADE`. Web học sinh: `GET /api/me` trả 401 thì xoá thẻ lớp trong `store.tsx` và hiện "Em không còn trong lớp này"; tiến độ `progress.ts` giữ nguyên.

### D9. Ngoại lệ đường ra mạng được canh bằng test
`readclue-server/Cargo.toml` thêm `reqwest` (`default-features = false, features = ["json", "rustls-tls"]`) và `jsonwebtoken`. Trong `no_bypass.rs`:
- `no_crate_can_open_its_own_way_out` miễn `readclue-server` + `reqwest`.
- Test mới `key_fetch_stays_a_single_fixed_get` (theo VietNotion): trong `crates/readclue-server/` chỉ `src/google_keys.rs` nhắc `reqwest`; tệp đó có đúng một lời gọi `.get(GOOGLE_JWKS)`, dòng hằng địa chỉ khớp nguyên văn, không có `.post(`, `.put(`, `.body(`, `.query(`, `.form(`, `.json(&`.
- `GATEWAY_MODULES` và các test còn lại giữ nguyên.

### D10. Migration `0003_teacher_accounts.sql`
```sql
CREATE TABLE teachers (id uuid PK DEFAULT gen_random_uuid(), google_sub text NOT NULL UNIQUE,
  email text NOT NULL, display_name text, created_at timestamptz NOT NULL DEFAULT now());
CREATE TABLE teacher_sessions (token_hash text PRIMARY KEY, teacher_id uuid NOT NULL REFERENCES teachers(id) ON DELETE CASCADE,
  created_at timestamptz NOT NULL DEFAULT now(), expires_at timestamptz NOT NULL);
ALTER TABLE classes ADD COLUMN teacher_id uuid REFERENCES teachers(id) ON DELETE RESTRICT;
ALTER TABLE classes ALTER COLUMN teacher_key_hash DROP NOT NULL;
ALTER TABLE classes ADD CONSTRAINT classes_owner CHECK (teacher_id IS NOT NULL OR teacher_key_hash IS NOT NULL);
CREATE INDEX classes_teacher ON classes (teacher_id);
```
Phiên hết hạn được xoá khi đăng nhập (`DELETE … WHERE expires_at < now()`), không cần tác vụ nền.

## Risks / Trade-offs

- [Trình duyệt trong Zalo/Facebook chặn đăng nhập Google (`disallowed_useragent`)] → nhận diện trình duyệt nhúng ở `Teacher.tsx`, hiện hướng dẫn "Mở bằng Chrome/Safari" kèm nút chép link; kiểm trên điện thoại ở task 5.
- [Không tải được khoá Google → giáo viên không đăng nhập được] → phiên đã cấp vẫn dùng 30 ngày; lỗi tải khoá trả 503 có lời báo, không 401.
- [Link lớp lan ra ngoài lớp] → đổi mã lớp; vẫn cần phụ huynh đồng ý; giáo viên xoá được người lạ.
- [Xoá học sinh không hoàn tác được] → hộp xác nhận nêu biệt danh và số bài làm sẽ mất; API trả số bài đã xoá để giao diện báo lại.
- [Dò tên lớp qua `lookup`] → 31⁶ ≈ 887 triệu mã; giới hạn 30 lần/phút mỗi IP cho `lookup` và `join`; chỉ trả tên lớp.
- [BREAKING với người đang giữ khoá] → chưa có bản triển khai thật, chỉ dữ liệu thử; luồng nhận lớp giữ được lớp cũ; T28 `seed --demo` tạo giáo viên mẫu qua đăng nhập phát triển hoặc chèn thẳng `teachers`.
- [Spec `platform/model-gateway` mâu thuẫn tạm thời với ngoại lệ] → ghi trong proposal; T23 sửa câu chữ requirement khi archive.

## Migration Plan

1. Merge migration `0003` cùng mã; máy chủ chạy `sqlx::migrate!` lúc khởi động như hiện nay. Mọi lớp cũ giữ `teacher_key_hash`, `teacher_id = NULL`.
2. Đặt `READCLUE_FIREBASE_PROJECT_ID` (máy chủ) và `VITE_FIREBASE_API_KEY`, `VITE_FIREBASE_AUTH_DOMAIN`, `VITE_FIREBASE_PROJECT_ID`, `VITE_FIREBASE_APP_ID` (web) — T28 đưa vào secret/biến dựng.
3. Giáo viên có lớp cũ: đăng nhập, mục "Nhận lớp bằng khoá cũ".
4. Quay lui: triển khai lại bản trước; migration chỉ thêm bảng/cột và nới `NOT NULL`, bản cũ vẫn đọc được lớp còn khoá. Lớp đã nhận (khoá đã xoá) không mở được bằng bản cũ — chấp nhận vì chỉ có dữ liệu thử.

## Open Questions

- Giáo viên yêu cầu xoá tài khoản thì xử lý lớp và bài làm học sinh thế nào (xoá cả lớp hay chuyển lớp)? Có thể quyết ở T29 khi viết chính sách quyền riêng tư; không đổi cấu trúc ở đây (`ON DELETE RESTRICT` giữ an toàn mặc định).
- Có cần đồng giáo viên (hai người cùng một lớp) cho trung tâm (UC-09, P1) không? Để sau thử nghiệm.
