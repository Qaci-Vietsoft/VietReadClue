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

### Requirement: Chặn đáp án sai kiến thức kiểm được bằng máy
Lệnh kiểm nội dung SHALL từ chối câu hỏi thể thơ có đáp án trái với số chữ đếm được trong các dòng; từ láy không có trong văn bản hoặc không láy âm; đáp án không nằm ở khổ thơ mà đề hỏi; câu trích không đúng nguyên văn. Đạt bộ kiểm này MUST NOT thay cho việc giáo viên duyệt.

#### Scenario: Thơ bốn chữ mà đáp án là năm chữ
- **WHEN** mọi dòng thơ có bốn chữ và đáp án ghi "năm chữ"
- **THEN** lệnh kiểm báo sai thể thơ và đề không được nạp

#### Scenario: Chỉ nhầm khổ
- **WHEN** đề hỏi từ láy ở khổ thơ thứ hai mà đáp án chỉ có ở khổ thơ thứ ba
- **THEN** lệnh kiểm báo đáp án không nằm ở khổ được hỏi

### Requirement: Hướng dẫn chấm đủ chi tiết để chấm
Câu thông hiểu, vận dụng từ 1 điểm trở lên SHALL có ít nhất hai ý chấm. Đề bài và hướng dẫn chấm MUST NOT nhắc số thứ tự câu dạng "[2]" mà học sinh không thấy.

#### Scenario: Câu một điểm chỉ có một ý
- **WHEN** một câu thông hiểu 1 điểm có hướng dẫn chấm một ý
- **THEN** lệnh kiểm báo cần tách thành ít nhất hai ý

### Requirement: Soạn đề nháp theo khung
Lệnh soạn đề SHALL nhận mã khung và văn bản, soạn đủ câu theo đúng thứ tự, mức, loại và điểm của khung. Đề soạn ra MUST ở trạng thái nháp. Lượt soạn lại giữ các câu đã đạt và chỉ thay câu còn lỗi. Thiếu câu hoặc không qua bộ kiểm sau ba lượt thì lệnh báo lỗi và không ghi tệp.

#### Scenario: Thiếu câu vận dụng
- **WHEN** mô hình ba lượt đều không trả câu 5
- **THEN** lệnh báo "thiếu câu 5 (vận dụng)" và không có tệp nào được ghi

#### Scenario: Văn bản không hợp khung
- **WHEN** văn bản ngắn hơn khung cho phép
- **THEN** lệnh báo lỗi trước khi gọi mô hình
