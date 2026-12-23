# Proposal

## Why

Từ năm 2025, đề Ngữ văn kiểm tra định kỳ, thi vào 10 và thi tốt nghiệp THPT lấy ngữ liệu ngoài sách giáo khoa (Công văn 3175/BGDĐT-GDTrH). Học sinh cần được làm quen với nhiều ngữ liệu mới; giáo viên cần nguồn để ra đề. Đề thật đã công bố là nguồn luyện sát nhất, nhưng đang rải rác ở web Sở, báo và trang tổng hợp, không ghi rõ năm, nguồn, đáp án chính thức hay tham khảo, và không làm bài trực tiếp được.

ReadClue đã có đề thi thử theo mẫu tỉnh (T31), chấm từng ý (T23), vòng sửa (T26). Change này thêm **ngân hàng đề thật có nguồn gốc rõ ràng** (Phase 1), làm nền cho AI tạo đề tương đương ở Phase 2: khi học sinh làm hết câu thật của một dạng, AI soạn tiếp câu tương đương trên ngữ liệu mới.

Phạm vi MVP (1 tháng): Đọc hiểu Ngữ văn lớp 9, đề thi vào 10 toàn quốc năm 2025–2026.

## What Changes

- **Danh mục đề có nguồn.** Mỗi đề ghi kỳ thi, năm, địa phương, đơn vị ra đề, loại (chính thức, minh họa, tham khảo, thi thử), đường dẫn gốc và đường dẫn đối chiếu, trạng thái xác minh. Danh mục (chỉ thông tin và link) nằm công khai trong `content/exams/catalog/`.
- **Ngữ liệu chuẩn hoá.** Tên tác phẩm, tác giả, năm sáng tác, dòng xuất xứ in trong đề, thể loại, chủ đề, khối lớp, độ khó (công thức T04), và **quyền sử dụng** (hết bảo hộ, nhóm viết, được phép, trích dẫn để giảng dạy đã được người xác nhận, chưa rõ).
- **Câu hỏi chuẩn hoá.** Nội dung, số câu, điểm, mức (nhận biết, thông hiểu, vận dụng) và **dạng câu hỏi** theo một bảng phân loại chung (ví dụ: biện pháp tu từ và tác dụng, thể thơ, ngôi kể, thông điệp, liên hệ bản thân).
- **Đáp án có nhãn.** Hướng dẫn chấm chính thức của Sở/Bộ, đáp án tham khảo (báo, trung tâm, giáo viên) hoặc barem AI soạn đã qua giáo viên duyệt. Nhãn luôn hiện cho học sinh.
- **Ba nguồn gốc nội dung tách bạch.** Đề thật, đề tham khảo, câu/đề AI tạo: mỗi đề và câu mang nhãn nguồn gốc; không bao giờ trộn câu AI vào một đề thật.
- **Cổng quyền sử dụng.** Toàn văn ngữ liệu chỉ hiện trong ứng dụng khi quyền sử dụng khác "chưa rõ". Đề có ngữ liệu chưa rõ quyền chỉ hiện thẻ thông tin và link tới nguồn gốc. Toàn văn đề không vào repo công khai: nằm ở `corpus/private/` (gitignore) và cơ sở dữ liệu.
- **Tính năng cho học sinh (Phase 1):** kho đề lọc theo năm, địa phương, kỳ thi, loại, thể loại, dạng câu hỏi, tìm theo tên tác phẩm/tác giả; làm đề có giờ hoặc không giờ (dùng đường làm đề T31); xem hướng dẫn chấm sau khi nộp; luyện theo dạng câu hỏi gom từ nhiều đề; lịch sử và thống kê dạng hay sai lưu trên máy.
- Migration `0006_exam_bank.sql`.

## Capabilities

### New Capabilities

- `content/exam-bank`: danh mục đề có nguồn, chuẩn hoá ngữ liệu/câu hỏi/đáp án, bảng dạng câu hỏi, nhãn nguồn gốc, cổng quyền sử dụng, nạp và kiểm.
- `practice/exam-bank-practice`: kho đề cho học sinh: lọc, tìm, làm đề thật, xem hướng dẫn chấm có nhãn, luyện theo dạng câu hỏi qua nhiều đề, lịch sử và thống kê dạng hay sai trên máy.

### Modified Capabilities

- (không đổi requirement của `practice/mock-exam`: đề thật là một đề T31 có thêm thông tin nguồn; câu đề vẫn tách khỏi bài luyện thường và xếp mức.)

## Impact

- Migration `0006_exam_bank.sql`: cột nguồn đề trên `exams`; `passages.license` thêm `educational-quote` và `unverified`, thêm `work_year`, `topics`; `questions.origin` thêm `exam`, thêm `question_type`, `answer_source`.
- Máy chủ: `content.rs`/`bin/seed.rs` nạp tệp đề thật từ `corpus/private/exams/`; `routes/exam.rs` thêm lọc và luồng luyện theo dạng; cổng quyền sử dụng ở mọi đường trả toàn văn.
- Web: trang "Kho đề" (thay danh sách đề thi thử), thẻ đề có nhãn, trang luyện theo dạng, thống kê dạng hay sai trên `Tiến độ`.
- Nội dung: `content/exams/catalog/{2025,2026}.csv`, `content/taxonomy/question-types.json`, đề chuẩn hoá trong `corpus/private/exams/`.
- Người: xác nhận quyền sử dụng ngữ liệu (gộp T25-1/T02), giáo viên duyệt đáp án tham khảo và dạng câu hỏi.
- Phase 2 (không thuộc change này): AI sinh câu/đề tương đương theo cấu trúc đề thật, bài đọc theo chủ đề, nhận xét tự luận, không gian giáo viên xuất Word/PDF.
