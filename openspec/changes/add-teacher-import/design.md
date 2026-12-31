# Design

## Context

- `passages` chỉ có văn bản kho chung (`license IN ('public-domain','original','permission')`, `slug UNIQUE`). Mọi đường học sinh (`routes/practice.rs::list_passages`, `get_passage`, `grade`, `placement_items`, `check_choice`) đọc thẳng theo mã, không kiểm ai được xem.
- `routes/review.rs` đã có: kiểm hợp lệ khi sửa câu (`update_question`), gọi `Task::DraftQuestions` qua gateway và lọc câu nháp (`draft_questions`, `parse_drafts`). Tất cả gắn với `require_reviewer` (khoá duyệt).
- Lời nhắc `Task::DraftQuestions` ở `llm-gateway/src/local_model.rs` soạn đúng 5 câu tự luận: 2 NB, 2 TH, 1 VD (đổi cuối tháng 12/2026, xem `add-exam-style` D4). T25 có thể chỉnh lời nhắc này trong `content/question-drafting`.
- T27 cung cấp `current_teacher(state, headers) -> Teacher { id, email }` và `owned_class(state, teacher_id, class_id)` trong `auth.rs`; mọi đường giáo viên đã theo lớp `/api/teacher/classes/:id/...`.
- Ràng buộc: câu AI soạn chỉ đến học sinh sau khi giáo viên duyệt; mọi văn bản tới mô hình qua PII Shield; repo công khai nên văn bản riêng không được vào `content/seed/`.

## Goals / Non-Goals

**Goals:**
- Một luồng liền mạch trên web: dán/chọn PDF → AI soạn → duyệt → giao, đo được phút soạn đến giao.
- Dùng lại tối đa mã duyệt và soạn nháp hiện có; không nhân đôi luật kiểm hợp lệ.
- Văn bản riêng kín với mọi người ngoài chủ và lớp được giao ở mọi đường đọc, kể cả kiểm đáp án.

**Non-Goals:**
- Nhập từ ảnh/OCR (T16, P1), nhập đề có sẵn câu hỏi kiểu Azota (T18, P1).
- Chia sẻ văn bản riêng giữa giáo viên hoặc đề xuất đưa vào kho chung.
- Sửa nội dung văn bản sau khi nhập (xoá và nhập lại khi chưa có bài nộp).
- Đề thi thử từ văn bản riêng (T31 dùng kho chung).

## Decisions

### D1. Văn bản riêng nằm chung bảng `passages`, phân biệt bằng `owner_teacher_id`
Thêm `owner_teacher_id uuid NULL REFERENCES teachers(id) ON DELETE RESTRICT`; `NULL` = kho chung. Giấy phép thêm giá trị `teacher-use` (giáo viên xác nhận được dùng trong lớp mình), ràng buộc `license = 'teacher-use'` ⇔ `owner_teacher_id IS NOT NULL`. `slug` sinh `gv-<8 ký tự hex ngẫu nhiên>` để không đụng `slug` của seed.
- *Phương án khác:* bảng riêng `teacher_passages` + `teacher_questions`: tách bạch nhưng phải nhân đôi chấm bài, bài giao, bảng điểm (T33), báo cáo (T30) vì chúng đều khoá ngoại tới `passages`/`questions`. Bỏ.
- Hệ quả: mọi truy vấn đọc kho chung phải lọc `owner_teacher_id IS NULL`. Gom vào hằng/hàm `PUBLIC_PASSAGE` trong `routes/mod.rs` và thêm test API cho từng đường (xem tasks 2.x) để không sót.

### D2. Quyền đọc văn bản riêng: hàm `passage_access`
`async fn passage_access(state, headers, passage) -> Result<(), ApiError>`: văn bản kho chung → luôn được; văn bản riêng → được khi (a) phiên giáo viên là chủ, hoặc (b) `x-member-token` thuộc lớp có `assignments.passage_id = passage`. Ngược lại 404 "Không tìm thấy văn bản." Áp dụng ở `get_passage`, `grade`, `check_choice` (tra `passage_id` của câu trước). `list_passages`, `placement_items`, `review_questions` lọc thẳng trong SQL.
- Hệ quả cho T26 (viết lại `Practice.tsx`) và T34 (ôn câu sai): khi mở bài giao hay ôn câu của văn bản riêng, web MUST gửi `x-member-token`; 404 thì bỏ câu khỏi hàng ôn trên máy (học sinh đã rời lớp hoặc bị xoá).

### D3. Tách chữ PDF trên trình duyệt
Dùng `pdfjs-dist` nạp động chỉ ở `Import.tsx`, worker đóng gói cùng bản dựng (không dùng CDN). Ghép chữ từng trang, nối dòng theo toạ độ y, giữ dòng trống giữa đoạn. Nếu trung bình < 20 ký tự chữ/trang hoặc tổng < 50 ký tự → coi là không có lớp chữ. Giới hạn 30 trang; người dùng xem và sửa chữ đã tách trong ô văn bản trước khi gửi.
- *Phương án khác:* tách ở máy chủ bằng crate Rust (`pdf-extract`/`lopdf`): phải nhận tệp tải lên (dung lượng, mã độc PDF), thêm phụ thuộc lớn cho máy chủ; chữ tiếng Việt dựng bằng font nhúng hay hỏng mà người dùng không kịp sửa. Bỏ.

### D4. Một đường tạo văn bản, soạn nháp đồng bộ
`POST /api/teacher/passages {title, genre, grade, author?, source?, body, pasted_at?, confirm_rights}` → kiểm (50–6.000 ký tự, tiêu đề 1–200, `confirm_rights = true`), tính `level`/`features` bằng `text.rs` như `content.rs`, lưu, rồi gọi soạn nháp trong cùng yêu cầu (gateway đã có thời hạn 60 giây). Trả `{passage_id, drafted, draft_error?}`; `draft_error` ∈ `no_model | cap_reached | model_failed`. Lỗi soạn không huỷ văn bản. `POST /api/teacher/passages/:id/draft-questions` để soạn lại.
- *Phương án khác:* soạn nền + hỏi trạng thái: tốt khi mô hình chậm, nhưng cần hàng đợi/bảng tác vụ; 60 giây chờ có thanh tiến trình là chấp nhận được cho demo. Xem lại nếu đo thấy p95 > 30 giây.
- `cap_reached` đến từ trần lượt gọi của T23 (A6, `READCLUE_LLM_DAILY_CAP`). Nếu T23 chưa merge, nhánh này không xảy ra.

### D5. Dùng chung luật kiểm và lưu câu nháp
Tách từ `routes/review.rs`: `validate_patch(q, patch, sentences) -> Result<Validated, ApiError>`, `save_drafts(state, passage, drafts) -> usize`, `draft_for(state, passage) -> Result<usize, DraftError>`. Đường khoá duyệt và đường giáo viên chỉ khác ở bước kiểm quyền và ở chuỗi `reviewed_by` (`reviewer:<băm8>` hay `teacher:<uuid>`). Đường giáo viên:

| Đường | Việc |
|---|---|
| `GET /api/teacher/passages` | danh sách của tôi: số câu theo trạng thái, lớp đã giao, phút soạn đến giao |
| `GET /api/teacher/passages/:id/questions` | dữ liệu như `review_questions` cho một văn bản |
| `POST /api/teacher/passages/:id/questions` | thêm câu tự soạn (`origin = 'teacher'`, `draft`) |
| `PATCH /api/teacher/questions/:id` | sửa/duyệt; kiểm câu thuộc văn bản của giáo viên |
| `DELETE /api/teacher/passages/:id` | xoá khi chưa có `submissions` |

`review_questions` thêm `AND p.owner_teacher_id IS NULL`; `update_question`/`draft_questions` bằng khoá duyệt trả 404 cho văn bản riêng.

### D6. Giao bài dùng đường của T27
`POST /api/teacher/classes/:id/assignments {passage_id, due_at}` thêm kiểm: văn bản riêng thì `owner_teacher_id = teacher.id` (khác → 404) và có ≥ 1 câu `approved` (không → 400). Giao nhiều lớp = gọi nhiều lần từ web. Lần giao đầu tiên ghi `passages.first_assigned_at` (`UPDATE … SET first_assigned_at = now() WHERE id = $1 AND first_assigned_at IS NULL`).

### D7. Mốc E1 và cờ sửa câu
- `pasted_at` do `Import.tsx` ghi ở sự kiện `paste` đầu tiên hoặc lúc chọn tệp; máy chủ nhận khi `now() - 24h ≤ pasted_at ≤ now() + 1 phút` (dung sai lệch đồng hồ), sai thì `NULL`. Phút soạn đến giao = `first_assigned_at - pasted_at`, hiện trong danh sách văn bản. T29 (`platform/pilot-metrics`) đọc hai cột này, không cần bảng sự kiện riêng.
- `questions.edited_before_review boolean NOT NULL DEFAULT false`: đặt `true` khi một `PATCH` đổi trường nội dung của câu đang `draft` có `origin = 'ai'`, ở cả đường giáo viên lẫn đường khoá duyệt. Duyệt nguyên = `approved AND NOT edited_before_review`; sửa rồi duyệt = `approved AND edited_before_review`; loại = `rejected`.
- *Phương án khác:* lưu bản AI gốc (`ai_draft jsonb`) để so từng trường: giàu thông tin hơn cho T25 nhưng phình dữ liệu; cờ đủ cho chỉ số UC-05. Có thể thêm sau mà không đổi spec.

### D8. Migration `0006_teacher_passages.sql`
```sql
ALTER TABLE passages ADD COLUMN owner_teacher_id uuid REFERENCES teachers(id) ON DELETE RESTRICT;
ALTER TABLE passages ADD COLUMN pasted_at timestamptz;
ALTER TABLE passages ADD COLUMN first_assigned_at timestamptz;
ALTER TABLE passages DROP CONSTRAINT passages_license_check;
ALTER TABLE passages ADD CONSTRAINT passages_license_check
  CHECK (license IN ('public-domain','original','permission','teacher-use'));
ALTER TABLE passages ADD CONSTRAINT passages_owner_license
  CHECK ((license = 'teacher-use') = (owner_teacher_id IS NOT NULL));
CREATE INDEX passages_owner ON passages (owner_teacher_id);
ALTER TABLE questions ADD COLUMN edited_before_review boolean NOT NULL DEFAULT false;
```
Xoá văn bản: `DELETE FROM passages WHERE id = $1 AND owner_teacher_id = $2 AND NOT EXISTS (SELECT 1 FROM submissions WHERE passage_id = $1)`; `questions` cascade sẵn, `assignments.passage_id` cần đổi sang `ON DELETE CASCADE` trong cùng migration.

### D9. Web
- `pages/Import.tsx` (route `/giao-vien/nhap`): ô dán + nút chọn PDF, tiêu đề, thể loại, lớp, ô xác nhận quyền dùng; sau khi gửi chuyển thẳng sang màn duyệt của văn bản.
- `ReviewQuestions.tsx` nhận chế độ `{ mode: "teacher", passageId }` dùng `api.teacher*` thay khoá duyệt; thêm nút "Thêm câu" và thanh "Giao cho lớp" (chọn lớp, hạn nộp) khi đã có câu duyệt.
- `Teacher.tsx` thêm mục "Văn bản của tôi".

## Risks / Trade-offs

- [Sót một đường đọc không lọc văn bản riêng → lộ văn bản hoặc đáp án] → hàm `passage_access` + test API cho đủ năm đường học sinh và hàng duyệt (task 2.3); rà `grep "FROM passages"` trong PR.
- [Giáo viên dán văn bản còn bản quyền] → văn bản không công khai, chỉ lớp được giao thấy; ô xác nhận quyền dùng; không bao giờ ghi vào `content/seed/` hay xuất ra kho chung.
- [Văn bản chứa tên thật học sinh/giáo viên] → lớp che định danh của gateway trước khi gửi mô hình; văn bản lưu nguyên trên máy chủ như bài làm, chỉ chủ và lớp xem.
- [PDF tiếng Việt tách sai dấu (font nhúng thiếu bảng Unicode)] → hiện chữ đã tách để giáo viên sửa trước khi gửi; phát hiện tỉ lệ ký tự lạ cao thì cảnh báo "nên dán chữ".
- [Mô hình chậm làm yêu cầu tạo văn bản kéo dài] → thanh tiến trình; lỗi soạn không mất văn bản; nút soạn lại.
- [Gói `pdfjs-dist` nặng] → nạp động, chỉ tải khi giáo viên chọn PDF.

## Migration Plan

1. Merge sau T27 (cần bảng `teachers`). Migration `0006` chỉ thêm cột/ràng buộc; dữ liệu kho chung có `owner_teacher_id = NULL`, `license` cũ hợp lệ với ràng buộc mới.
2. Quay lui: bản trước bỏ qua cột mới nhưng sẽ liệt kê văn bản riêng vào thư viện. Nếu phải quay lui, chạy `DELETE`/ẩn văn bản `license = 'teacher-use'` trước, hoặc giữ bản mới và tắt nút nhập ở web.

## Open Questions

- Có giới hạn số văn bản riêng/giáo viên hoặc số lần soạn AI/giáo viên/ngày để giữ chi phí bản miễn phí không? Có thể đặt sau khi T23 có trần lượt gọi và số liệu thử nghiệm.

## Rà truy vấn văn bản riêng

Rà ngày 31/12/2026 mọi `FROM passages`, `JOIN passages` và nơi gọi `load_passage`:

| Đường | Chặn bằng |
|---|---|
| Thư viện, xếp mức, hàng duyệt chung | lọc `PUBLIC_PASSAGE` |
| Mở bài, chấm, kiểm một câu, sửa, xem đáp án | `passage_access` |
| Gợi ý (`/api/questions/:id/hint`) | **thiếu, đã thêm** `passage_access`: trước đó em còn mã lần làm vẫn xin được gợi ý sau khi lớp thôi được giao. Kiểm: test `nhap_soan_duyet_giao_va_chi_lop_duoc_giao_xem` |
| Sửa câu, soạn nháp bằng khoá duyệt | 404 khi văn bản có chủ |
| Màn văn bản của giáo viên | so `owner_teacher_id` với phiên |
| Bảng điểm, thẻ cần chú ý, bài giao, báo cáo phụ huynh | theo lớp của giáo viên; gợi ý bài tuần tới chỉ lấy văn bản riêng của chính giáo viên và đã giao cho lớp |
| Đề và ngân hàng đề | văn bản nạp từ tệp, không có chủ |
| Xuất, nạp, demo, xoá tài khoản | lệnh máy chủ, không có đường HTTP |
