# Tasks

Phase 1 của kho đề. MVP: Đọc hiểu lớp 9, đề vào 10 năm 2025–2026. Lệnh máy chủ chạy trong `server/` (test API cần `READCLUE_TEST_DATABASE_URL`), lệnh web trong `web/`. Toàn văn đề chỉ ở `corpus/private/` (gitignore) và cơ sở dữ liệu.

## 1. Danh mục và chuẩn hoá (T38-1)

- [ ] 1.1 Lập danh mục đề vào 10 năm 2025 (63 tỉnh) và 2026 (34 tỉnh): `content/exams/catalog/{2025,2026}.csv` (chỉ thông tin và link), toàn văn tìm được ở `corpus/private/exams/<năm>/`. Kiểm: mỗi tỉnh có một dòng; dòng `chua_tim_thay` ghi lý do.
- [ ] 1.2 Viết `content/taxonomy/question-types.json` theo design mục 5. Kiểm: `seed --check` đọc được bảng.
- [ ] 1.3 Chuyển toàn văn đã thu thập sang tệp đề chuẩn hoá `corpus/private/exams/<năm>/<mã>.json` theo design mục 4 (agent gắn mức và dạng gợi ý, chép hướng dẫn chấm nếu có kèm nhãn). Kiểm: `seed ../corpus/private/exams --check` không lỗi định dạng; báo cáo số đề đủ hướng dẫn chấm chính thức, tham khảo, thiếu.

## 2. Lược đồ và nạp (T38-2)

- [x] 2.1 `server/migrations/0006_exam_bank.sql` theo design mục "Migration Plan". Kiểm: migrate trên DB trống và trên DB đã có 0001–0005; test cũ xanh.
- [x] 2.2 `content.rs`/`bin/seed.rs`: đọc tệp đề chuẩn hoá, tạo mẫu theo cấu trúc đề (dùng chung mẫu cùng tỉnh/năm), nạp đề, văn bản (quyền mặc định `unverified`), câu (`origin = exam`, `question_type`, `answer_source`, rubric từ `huong_dan_cham`). Câu thiếu hướng dẫn chấm nạp ở `draft`. Kiểm: test cho từng scenario của `content/exam-bank` (thiếu link gốc, dạng lạ, trích dẫn giảng dạy thiếu người xác nhận, câu AI trong đề chính thức).
- [x] 2.3 Cổng quyền sử dụng: mọi đường trả toàn văn bỏ văn bản `unverified` trừ khi `READCLUE_EXAM_BANK_PREVIEW=1`. Kiểm: test API scenario "Đề chưa rõ quyền trên bản mạng"; test quét `git ls-files` không có toàn văn đề thật.

## 3. API kho đề (T38-2)

- [x] 3.1 `GET /api/exam-bank`: danh sách thẻ đề có lọc (năm, địa phương, kỳ thi, loại, thể loại, dạng) và tìm (tác phẩm, tác giả, không dấu), có `co_the_lam`, nhãn đáp án, link gốc. Kiểm: test API lọc thơ 2026, tìm "thanh thao".
- [x] 3.2 `GET /api/exam-bank/questions` và `POST /api/exam-bank/questions/:id/grade` theo design mục 6 (không ghi bài tự luyện, trả `het_cau_that`). Kiểm: test API mười câu biện pháp tu từ, hết câu thật, không rò rubric/đáp án trước khi chấm.

## 4. Web (T38-3, T38-4)

- [x] 4.1 Trang "Kho đề" (thay danh sách đề thi thử): bộ lọc, ô tìm, thẻ đề có nhãn, thẻ thông tin cho đề chưa làm được. Kiểm: vitest các nhãn; thử tay 1280px và 390px.
- [x] 4.2 Làm đề thật có giờ hoặc không giờ (dùng `Exam.tsx`), phần chữa hiện nhãn hướng dẫn chấm và link "Xem đề gốc". Kiểm: vitest scenario đáp án tham khảo, làm không giờ.
- [x] 4.3 Trang luyện theo dạng: chọn dạng, thể loại, số câu; mỗi câu kèm văn bản và nguồn; báo hết câu thật. Kiểm: vitest; thử tay.
- [x] 4.4 Lịch sử trên máy và bảng "Dạng hay mất điểm" ở Tiến độ (≥ 3 câu, nút luyện tiếp). Kiểm: vitest scenario dạng hay mất điểm.

## 5. Nội dung và kiểm duyệt (T38-5, Người)

- [ ] 5.1 Người được giao xác nhận quyền sử dụng từng văn bản (hoặc nhóm văn bản) và ghi vào tệp đề. Kiểm: ghi chú có tên và ngày.
- [ ] 5.2 Giáo viên duyệt dạng câu hỏi và barem (đặc biệt câu chỉ có đáp án tham khảo hoặc AI soạn). Kiểm: đề mở khi đủ câu đã duyệt.

## 6. Kiểm tích hợp

- [ ] 6.1 Chạy trên máy với `READCLUE_EXAM_BANK_PREVIEW=1`: lọc, làm một đề Hà Nội 2026, luyện 10 câu theo dạng, thấy dạng hay mất điểm. Bản mạng không đặt biến này: chỉ thấy thẻ thông tin cho đề chưa xác nhận quyền.
