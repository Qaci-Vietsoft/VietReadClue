# Tasks

## 1. Dữ liệu

- [x] 1.1 Viết `server/migrations/0003_teacher_accounts.sql` theo design D10 (bảng `teachers`, `teacher_sessions`, cột `classes.teacher_id`, nới `teacher_key_hash`, ràng buộc `classes_owner`); kiểm: `cargo test -p readclue-server` với `READCLUE_TEST_DATABASE_URL` chạy migration sạch trên CSDL mới và trên CSDL đã có dữ liệu `0001`

## 2. Đăng nhập giáo viên (platform/teacher-accounts)

- [x] 2.1 Thêm `reqwest` (rustls, json) và `jsonwebtoken` vào `server/crates/readclue-server/Cargo.toml`; chép `google_keys.rs` và phần `FirebaseAuthProvider`/`SigningKeys` từ VietNotion sang `src/google_keys.rs`, `src/auth.rs`, thêm kiểm `firebase.sign_in_provider = "google.com"`; kiểm: `cargo build -p readclue-server`
- [x] 2.2 Thêm `AppState.auth` và cấu hình trong `lib.rs`: `READCLUE_FIREBASE_PROJECT_ID` ưu tiên, `READCLUE_DEV_AUTH=1` chỉ khi không có Firebase, không có gì thì `None`; kiểm: test đơn vị ba trường hợp cấu hình, có trường hợp đặt cả hai thì đăng nhập phát triển bị từ chối
- [x] 2.3 Thêm `POST /api/auth/login`, `GET /api/auth/me`, `POST /api/auth/logout`, phiên băm SHA-256 hạn 30 ngày, dọn phiên hết hạn khi đăng nhập; kiểm: test với `SigningKeys` giả (khoá RSA trong `tests/fixtures/`) cho token hợp lệ, hết hạn, sai `aud`, email chưa xác minh; đăng xuất xong mã phiên trả 401
- [x] 2.4 Viết `current_teacher` và `owned_class` (design D4) trong `auth.rs`, xoá `teacher_class_id` (T27-1 giữ lại để khoá cũ còn chạy; xoá cùng 4.1 ở T27-2); kiểm: chưa cấu hình đăng nhập thì `POST /api/teacher/classes` trả 503 trong khi `POST /api/passages/:id/grade` vẫn 200

## 3. Bất biến đường ra mạng

- [x] 3.1 Sửa `server/crates/llm-gateway/tests/no_bypass.rs`: miễn `readclue-server` + `reqwest` trong `no_crate_can_open_its_own_way_out`, thêm `key_fetch_stays_a_single_fixed_get` (design D9); kiểm: `cargo test -p llm-gateway` xanh, và thử thêm một `reqwest::get` vào tệp khác của máy chủ hoặc `.post(` vào `google_keys.rs` thì test đỏ (ghi lại trong PR rồi hoàn tác)

## 4. Lớp theo tài khoản (classroom/classes, platform/access-control)

- [x] 4.1 Chuyển các đường giáo viên sang `/api/teacher/classes[/:id/...]` theo design D5, mọi đường qua `current_teacher` + `owned_class`; bỏ đường theo `x-teacher-key`; cập nhật CORS ở `main.rs` (thêm `Authorization`, `DELETE`); kiểm: test API hai giáo viên, giáo viên A mở bảng điểm, bài làm, giao bài của lớp giáo viên B đều 404, không phiên thì 401
- [x] 4.2 Tạo lớp và danh sách lớp: kiểm bằng test API giáo viên A có 9A, 9B, giáo viên B có 8C, 8D, danh sách của A đúng 2 lớp kèm sĩ số và số bài giao; tạo lớp không phiên trả 401; 50 mã lớp không chứa 0, O, 1, I, L
- [x] 4.3 Nhận lớp cũ `POST /api/teacher/claim` bằng câu lệnh nguyên tử (design D6) và giới hạn 10 lần/phút; kiểm: test API lớp tạo bằng khoá (chèn trực tiếp) được nhận đủ học sinh và bài làm, khoá dùng lại trả 400 cùng lời báo như khoá sai, header `x-teacher-key` không còn mở được bảng điểm
- [x] 4.4 Đổi mã lớp và tra mã: `POST /api/teacher/classes/:id/rotate-code`, `GET /api/classes/lookup?code=` chỉ trả `{name}`, giới hạn 30 lần/phút mỗi IP cho `lookup` và `join`; kiểm: test API sau khi đổi mã thì `lookup` và `join` bằng mã cũ trả 404, học sinh cũ vẫn gọi `/api/me` được
- [x] 4.5 Xoá học sinh `DELETE /api/teacher/classes/:id/members/:mid` trả số bài đã xoá; kiểm: test API học sinh có 3 bài, sau khi xoá `submissions` và `submission_answers` của em bằng 0, `/api/me` bằng thẻ cũ trả 401, xoá học sinh lớp khác trả 404 và không xoá gì
- [x] 4.6 Thêm test API học sinh vào lớp và làm bài giao không cần phiên giáo viên hay đăng nhập nào; kiểm: `cargo test -p readclue-server` xanh

## 5. Giao diện web

- [ ] 5.1 Chép `web/src/firebase.ts` từ VietNotion (nạp SDK động, `VITE_FIREBASE_*`), thêm đăng nhập phát triển khi thiếu cấu hình; lưu mã phiên trong `store.tsx` thay khoá giáo viên; kiểm: `npm test` và `npm run build` xanh, bản dựng không có Firebase thì không tải SDK
- [ ] 5.2 Viết lại `web/src/pages/Teacher.tsx`: màn đăng nhập Google (nhận diện trình duyệt nhúng Zalo/Facebook và hướng dẫn mở bằng Chrome/Safari), danh sách lớp, tạo lớp, "Nhận lớp bằng khoá cũ", mở lớp; `api.ts` gửi `Authorization: Bearer`, 401 thì về màn đăng nhập; kiểm: thủ công ở 1280px và 390px, ảnh chụp trong PR
- [ ] 5.3 Thêm khối link + QR (gói npm `qrcode`, sinh tại chỗ) và nút "Đổi mã lớp" trong trang lớp; kiểm: quét QR bằng điện thoại mở đúng `/vao-lop/<MÃ>`, tab Mạng của trình duyệt không có yêu cầu nào tới dịch vụ QR ngoài
- [ ] 5.4 Thêm route `/vao-lop/:code` (hiện tên lớp, mã điền sẵn, chỉ hỏi biệt danh + phụ huynh đồng ý) và xử lý 401 ở `ClassPage.tsx` (xoá thẻ lớp, báo "Em không còn trong lớp này", giữ tiến độ tự luyện); kiểm: test vitest cho xử lý 401 không đụng `progress.ts`, thủ công mở link cũ sau khi đổi mã thấy báo hết hiệu lực
- [x] 5.5 Thêm nút xoá học sinh ở tab "Học sinh" với hộp xác nhận nêu biệt danh và số bài làm sẽ mất; kiểm: thủ công xoá một học sinh mẫu, bảng điểm cập nhật ngay

## 6. Kiểm tổng

- [ ] 6.1 Chạy toàn bộ `cargo test` (có `READCLUE_TEST_DATABASE_URL`), `npm test`, `npm run build`, `openspec validate add-teacher-accounts --strict` trong CI; kiểm luồng thật trên dự án Firebase thử: đăng nhập Google → tạo 2 lớp → học sinh quét QR vào lớp → làm bài giao → giáo viên xoá học sinh

## Workflow follow-up

- Báo T23 (`add-rubric-item-grading`) sửa requirement "Mọi văn bản gửi mô hình qua lớp che định danh" của `platform/model-gateway` để ghi nhận ngoại lệ tải khoá công khai Google.
- Sau khi merge: `openspec archive add-teacher-accounts`, rồi chuyển thư mục `openspec/specs/teacher-accounts/` mới sinh vào `openspec/specs/platform/teacher-accounts/`; kiểm `openspec list --specs` hiện `platform/teacher-accounts` và các delta `classroom/classes`, `platform/access-control` đã gộp đúng chỗ.
