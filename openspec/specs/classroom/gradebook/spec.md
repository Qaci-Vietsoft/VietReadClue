# classroom/gradebook Specification

## Purpose

Cho giáo viên thấy lớp đang mạnh, yếu ở kỹ năng nào trong thể loại nào, và xem từng bài làm cùng câu căn cứ học sinh đã tô.

**Mức:** P0 (T11)

## Requirements

### Requirement: Bảng điểm kỹ năng × thể loại
Giáo viên SHALL xem bảng điểm lớp: mỗi học sinh một hàng, mỗi ô là điểm trung bình theo kỹ năng (nhận biết, thông hiểu, vận dụng) trong từng thể loại, kèm số câu. Ô được tô màu theo ngưỡng: dưới 60%, 60–79%, từ 80%. Ô chưa có dữ liệu hiện trống.

#### Scenario: Học sinh chưa làm thể loại thơ
- **WHEN** một học sinh chỉ làm bài nghị luận
- **THEN** các ô thơ của học sinh đó trống, các ô nghị luận có điểm

### Requirement: Danh sách và chi tiết bài làm
Giáo viên SHALL xem danh sách bài làm mới nhất (tối đa 200) và mở từng bài: văn bản, từng câu trả lời, điểm, góp ý, cách chấm, căn cứ học sinh tô so với căn cứ đúng, và căn cứ đúng hay sai.

#### Scenario: Xem bài làm
- **WHEN** giáo viên mở một bài làm
- **THEN** giáo viên thấy câu trả lời ngắn nguyên văn và căn cứ học sinh tô cạnh căn cứ đúng

### Requirement: Giáo viên chỉ thấy dữ liệu lớp mình
Mọi yêu cầu xem lớp, bảng điểm, bài làm SHALL cần khoá giáo viên của chính lớp đó. Thiếu hoặc sai khoá trả lỗi chưa xác thực; bài làm của lớp khác trả không tìm thấy.

#### Scenario: Giáo viên lớp khác mở bài làm
- **WHEN** giáo viên lớp 9B mở mã bài làm của lớp 9A
- **THEN** yêu cầu trả không tìm thấy
