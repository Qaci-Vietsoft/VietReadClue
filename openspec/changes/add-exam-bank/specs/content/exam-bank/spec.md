## Purpose

Ngân hàng đề Ngữ văn đã công bố có nguồn gốc rõ ràng: mỗi đề ghi kỳ thi, năm, địa phương, đơn vị ra đề và link gốc; ngữ liệu, câu hỏi, đáp án được chuẩn hoá và gắn nhãn, để học sinh luyện trên ngữ liệu mới ngoài SGK và để AI tạo đề tương đương ở Phase 2.

**Mức:** P0 (T38)

## ADDED Requirements

### Requirement: Mỗi đề có nguồn và trạng thái xác minh
Mỗi đề trong kho SHALL ghi kỳ thi, loại đề (chính thức, minh họa, tham khảo, thi thử, AI tạo), năm, địa phương lúc thi, đơn vị ra đề, khối lớp, đường dẫn gốc và trạng thái xác minh (đã đối chiếu ít nhất 2 nguồn, hoặc một nguồn). Đề thiếu đường dẫn gốc MUST bị lệnh nạp từ chối.

#### Scenario: Đề Hà Nội 2026
- **WHEN** nạp đề `vao-10-ha-noi-2026-chinh-thuc` có nguồn Sở GD&ĐT Hà Nội và link đối chiếu từ một báo
- **THEN** đề được nạp với loại "chính thức", năm 2026, địa phương Hà Nội, trạng thái "đã đối chiếu"

#### Scenario: Thiếu đường dẫn gốc
- **WHEN** tệp đề không có `nguon_url`
- **THEN** lệnh nạp từ chối tệp và nêu mã đề

### Requirement: Ngữ liệu ghi tác giả, xuất xứ và quyền sử dụng
Mỗi văn bản của đề SHALL ghi tên, tác giả (có thể trống nếu đề không ghi), dòng xuất xứ như in trong đề, thể loại, chủ đề và quyền sử dụng. Văn bản đề thật mới nạp MUST mang quyền "chưa rõ" trừ khi tệp ghi quyền khác kèm ghi chú người xác nhận. Quyền "trích dẫn để giảng dạy" MUST NOT đặt được khi thiếu tên người xác nhận và ngày.

#### Scenario: Nạp đề thật mặc định chưa rõ quyền
- **WHEN** nạp một đề có văn bản không ghi quyền
- **THEN** văn bản được lưu với quyền "chưa rõ"

#### Scenario: Trích dẫn giảng dạy thiếu người xác nhận
- **WHEN** tệp đề ghi quyền "trích dẫn để giảng dạy" mà không có người xác nhận
- **THEN** lệnh nạp từ chối và nêu văn bản bị thiếu

### Requirement: Toàn văn chưa rõ quyền không đến học sinh
Hệ thống MUST NOT trả toàn văn của văn bản có quyền "chưa rõ" ở bất kỳ đường nào dành cho học sinh, trừ khi máy chủ bật chế độ xem trước nội bộ. Đề có văn bản như vậy chỉ hiện dưới dạng thẻ thông tin (năm, địa phương, tác phẩm, tác giả, link gốc) và không làm được trong ứng dụng.

#### Scenario: Đề chưa rõ quyền trên bản mạng
- **WHEN** học sinh mở kho đề trên máy chủ không bật xem trước và đề Hà Nội 2026 có văn bản "chưa rõ" quyền
- **THEN** đề hiện thẻ thông tin có link "Xem đề gốc", không có nút làm bài, và `GET /api/exams/:id` của đề trả 404

#### Scenario: Toàn văn không nằm trong repo
- **WHEN** quét các tệp được git theo dõi
- **THEN** không tệp nào chứa toàn văn ngữ liệu của đề thật; danh mục công khai chỉ có thông tin và link

### Requirement: Câu hỏi có mức, điểm và dạng câu hỏi
Mỗi câu của đề thật SHALL có số câu, văn bản gắn với, điểm, mức (nhận biết, thông hiểu, vận dụng) và đúng một dạng câu hỏi có trong bảng dạng dùng chung. Mã dạng lạ MUST bị chế độ kiểm báo lỗi.

#### Scenario: Gắn dạng hợp lệ
- **WHEN** câu 3 đề Hà Nội 2026 hỏi tác dụng của phép điệp và được gắn `bien_phap_tu_tu`
- **THEN** câu được nạp với dạng đó và xuất hiện khi lọc theo dạng "Biện pháp tu từ và tác dụng"

#### Scenario: Dạng không có trong bảng
- **WHEN** một câu ghi dạng `tu_tu`
- **THEN** `seed --check` báo mã đề, số câu và mã dạng lạ

### Requirement: Đáp án có nhãn nguồn
Hướng dẫn chấm của mỗi đề SHALL mang một trong ba nhãn: chính thức (của Sở hoặc Bộ), tham khảo (kèm nguồn), hoặc barem AI soạn đã được giáo viên duyệt. Câu có barem AI soạn MUST ở trạng thái nháp tới khi giáo viên duyệt; đề chỉ mở khi mọi câu đã duyệt.

#### Scenario: Đáp án tham khảo
- **WHEN** đề chỉ có đáp án gợi ý của một trang tổng hợp
- **THEN** đề mang nhãn "Đáp án tham khảo" kèm tên nguồn

#### Scenario: Câu thiếu hướng dẫn chấm
- **WHEN** câu 5 không có hướng dẫn chấm và AI soạn barem nháp
- **THEN** đề không mở cho học sinh tới khi giáo viên duyệt barem câu 5

### Requirement: Nguồn gốc nội dung không trộn
Mỗi đề và câu SHALL mang nhãn nguồn gốc: đề thật, đề tham khảo, hoặc AI tạo. Câu do AI tạo MUST NOT nằm trong một đề có loại "chính thức" hay "minh họa".

#### Scenario: Ghép câu AI vào đề chính thức
- **WHEN** lệnh nạp gặp một câu `origin = ai` thuộc đề loại "chính thức"
- **THEN** lệnh nạp từ chối đề và nêu số câu
