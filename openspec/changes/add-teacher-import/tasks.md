# Tasks

## 1. Dữ liệu

- [x] 1.1 Viết `server/migrations/0006_teacher_passages.sql` theo design D8 (cột `owner_teacher_id`, `pasted_at`, `first_assigned_at`, giấy phép `teacher-use`, ràng buộc chủ ⇔ giấy phép, `questions.edited_before_review`, `assignments.passage_id` cascade); kiểm: migration chạy sạch sau `0003` trên CSDL có seed, `seed --check` vẫn xanh, chèn văn bản `teacher-use` không có chủ bị CSDL từ chối

## 2. Phạm vi nhìn thấy (content/teacher-passages)

- [x] 2.1 Thêm lọc kho chung (`owner_teacher_id IS NULL`) vào `list_passages`, `placement_items` (`routes/practice.rs`) và `review_questions` (`routes/review.rs`); kiểm: test API văn bản riêng đã có câu duyệt không có trong `/api/passages`, `/api/placement/items`, `/api/review/questions?status=approved`
- [x] 2.2 Viết `passage_access` (design D2) và áp vào `get_passage`, `grade`, `check_choice`; kiểm: test API người không thẻ, học sinh lớp khác, giáo viên khác đều nhận 404 ở cả ba đường; học sinh lớp được giao mở, nộp và kiểm đáp án được; dữ liệu trả cho học sinh không có `answer_index`, `rubric`, `evidence`
- [x] 2.3 Rà mọi truy vấn `FROM passages` còn lại (`grep -rn "FROM passages" server/crates`) và ghi kết quả rà vào mô tả PR; kiểm: không còn đường đọc nào trả văn bản riêng mà không qua lọc hoặc `passage_access` Kết quả rà ngày 31/12/2026 ở [design.md](design.md#rà-truy-vấn-văn-bản-riêng).

## 3. Nhập văn bản và soạn nháp

- [x] 3.1 Tách `validate_patch`, `save_drafts`, `draft_for` khỏi `routes/review.rs` (design D5), giữ nguyên hành vi đường khoá duyệt; kiểm: các test API duyệt hiện có (trắc nghiệm < 2 lựa chọn, rubric thiếu từ khoá, căn cứ ngoài văn bản, chưa có mô hình trả 503) vẫn xanh
- [x] 3.2 Thêm mô-đun `routes/teacher_content.rs` với `POST /api/teacher/passages` (kiểm độ dài 50–6.000, xác nhận quyền dùng, tính mức, `pasted_at` trong 24 giờ) và soạn nháp đồng bộ trả `draft_error`; kiểm: test API với `DeterministicFakeProvider` hoặc nhà cung cấp giả trả 5 câu hợp lệ → 5 câu `draft`/`ai`; không mô hình → văn bản vẫn lưu, `draft_error = "no_model"`; thiếu xác nhận → 400; `pasted_at` sớm 2 ngày → lưu `NULL`
- [x] 3.3 Thêm test văn bản có số điện thoại: nhà cung cấp giả ghi lại lời nhắc nhận được; kiểm: lời nhắc chỉ có chỗ giữ, không có số điện thoại gốc
- [x] 3.4 Thêm `GET /api/teacher/passages`, `GET /api/teacher/passages/:id/questions`, `POST /api/teacher/passages/:id/questions`, `PATCH /api/teacher/questions/:id`, `POST /api/teacher/passages/:id/draft-questions`, `DELETE /api/teacher/passages/:id`; kiểm: test API giáo viên B gọi mọi đường trên văn bản của A đều 404 và không lời gọi mô hình nào được gửi; khoá duyệt sửa câu văn bản riêng trả 404; câu tự soạn lưu `origin = 'teacher'`; xoá văn bản đã có bài nộp trả 400 và dữ liệu còn nguyên
- [x] 3.5 Đặt `edited_before_review` khi `PATCH` đổi nội dung câu `ai` đang `draft` (cả hai đường); kiểm: test đơn vị/API chỉ đổi trạng thái giữ `false`, đổi một lựa chọn rồi duyệt thành `true`

## 4. Giao bài và mốc E1

- [x] 4.1 Mở rộng `POST /api/teacher/classes/:id/assignments` (design D6): văn bản riêng của người khác → 404, chưa có câu duyệt → 400, lần giao đầu ghi `first_assigned_at`; kiểm: test API giao cho 2 lớp thì `first_assigned_at` là mốc lần đầu, học sinh cả hai lớp thấy bài
- [x] 4.2 Trả phút soạn đến giao trong `GET /api/teacher/passages` (`NULL` khi thiếu mốc); kiểm: test API đặt `pasted_at = now() - 12 phút`, giao xong trả 12 phút (sai số ±1)

## 5. Giao diện web

- [x] 5.1 Thêm `pdfjs-dist` (nạp động, worker đóng gói cục bộ) và hàm tách chữ có phát hiện "không có lớp chữ"; kiểm: test vitest với một PDF mẫu có chữ tiếng Việt và một PDF chỉ ảnh trong `web/src/__fixtures__/`; `npm run build` cho thấy pdf.js nằm trong chunk riêng
- [x] 5.2 Viết `web/src/pages/Import.tsx` (route `/giao-vien/nhap`): ô dán, chọn PDF, xem/sửa chữ đã tách, tiêu đề, thể loại, lớp, xác nhận quyền dùng, ghi `pasted_at` ở lần dán/chọn tệp đầu; báo rõ từng `draft_error`; kiểm: thủ công 1280px và 390px, ảnh chụp trong PR
- [ ] 5.3 Thêm chế độ giáo viên cho `ReviewQuestions.tsx` (theo một văn bản, phiên tài khoản, nút "Thêm câu", thanh "Giao cho lớp" chọn lớp + hạn nộp) và mục "Văn bản của tôi" trong `Teacher.tsx` (số câu theo trạng thái, lớp đã giao, phút soạn đến giao, nút xoá); kiểm: thủ công luồng dán → duyệt 5 câu → giao 9A trong dưới 5 phút trên dữ liệu mẫu; `npm test` xanh

## 6. Kiểm tổng

- [ ] 6.1 Chạy `cargo test` (có `READCLUE_TEST_DATABASE_URL`), `cargo test -p llm-gateway`, `npm test`, `npm run build`, `openspec validate add-teacher-import --strict`; kiểm thủ công với Gemini thật: dán một bài nghị luận lớp 9 → 5 câu nháp → sửa 1 câu → duyệt → giao → học sinh làm và được chấm, học sinh lớp khác mở link văn bản nhận 404

## Workflow follow-up

- Báo T26 (`add-revise-loop`) và T34 (`add-daily-mission`): trang luyện và hàng ôn câu sai gửi `x-member-token` khi mở văn bản riêng; 404 thì bỏ câu khỏi hàng ôn trên máy.
- Sau khi merge: `openspec archive add-teacher-import`, rồi chuyển thư mục `openspec/specs/teacher-passages/` mới sinh vào `openspec/specs/content/teacher-passages/`; kiểm `openspec list --specs` hiện `content/teacher-passages` và delta `content/question-review` đã gộp đúng chỗ.
