## Purpose

Đề và câu hỏi ReadClue tự soạn theo đúng phong cách đề thật (tự luận là chính, đúng dạng câu, độ dài và độ khó), để học sinh luyện sát với bài kiểm tra ở trường và kỳ thi vào 10.

## ADDED Requirements

### Requirement: Khung đề ghi phong cách của kỳ thi
Khung đề SHALL ghi được kỳ thi, khối, khoảng số chữ của từng văn bản và các dạng câu được phép ở từng vị trí. Chỗ nào là giả định MUST được ghi trong `gia_dinh` của khung.

#### Scenario: Khung cuối kì I lớp 7
- **WHEN** nạp khung cuối kì I lớp 7
- **THEN** khung có 7 câu tự luận, tổng 5 điểm, và danh sách giả định chờ giáo viên chốt

### Requirement: Chặn đề lệch khung
Với khung có khai dạng câu, lệnh kiểm nội dung SHALL từ chối đề sai kỳ thi, lớp, thể loại, khoảng số chữ hoặc dạng câu, và câu vận dụng không ghi độ dài đoạn viết. Lỗi MUST nêu số câu và lý do.

#### Scenario: Văn bản quá ngắn
- **WHEN** khung cần 95–175 chữ mà văn bản có 56 chữ
- **THEN** lệnh kiểm báo lỗi nêu số chữ thật và khoảng cần có

### Requirement: Chặn câu quá dễ
Câu thông hiểu và vận dụng SHALL bị từ chối khi chép lại nguyên văn bản đọc đã được hơn 50% số điểm. Câu yêu cầu một số lượng đáp án MUST có số đáp án cần (`so_can`) và được chấm theo tỉ lệ đáp án đúng. Gợi ý MUST NOT chứa từ khoá của chính ý đó.

#### Scenario: Hỏi điều có sẵn trong bài
- **WHEN** mọi từ khoá của một câu thông hiểu có nguyên văn trong văn bản
- **THEN** lệnh kiểm báo câu đó quá dễ và đề không được nạp

#### Scenario: Nêu một trong ba hình ảnh
- **WHEN** câu "Ghi lại ba hình ảnh" được trả lời đúng một hình ảnh
- **THEN** học sinh nhận một phần ba số điểm của ý đó

### Requirement: Soạn đề nháp theo khung
Lệnh soạn đề SHALL nhận mã khung và văn bản, soạn đủ câu theo đúng thứ tự, mức, loại và điểm của khung. Đề soạn ra MUST ở trạng thái nháp. Thiếu câu hoặc không qua bộ kiểm sau hai lần gọi thì lệnh báo lỗi và không ghi tệp.

#### Scenario: Thiếu câu vận dụng
- **WHEN** mô hình hai lần đều không trả câu 5
- **THEN** lệnh báo "thiếu câu 5 (vận dụng)" và không có tệp nào được ghi

#### Scenario: Văn bản không hợp khung
- **WHEN** văn bản ngắn hơn khung cho phép
- **THEN** lệnh báo lỗi trước khi gọi mô hình
