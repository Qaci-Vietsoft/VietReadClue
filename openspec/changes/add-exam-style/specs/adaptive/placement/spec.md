## MODIFIED Requirements

### Requirement: Đề xếp mức kiểu bậc thang
Đề xếp mức SHALL lấy mỗi văn bản một câu tự luận nhận biết đã duyệt, xếp theo độ khó tăng dần; văn bản chưa có câu nhận biết đã duyệt thì lấy câu thông hiểu, không lấy câu vận dụng. Học sinh làm tối đa 8 câu (ít hơn nếu kho ít văn bản hơn), bắt đầu ở câu giữa; đúng thì sang câu khó hơn hai bậc, sai thì về câu dễ hơn một bậc; không lặp câu đã làm.

#### Scenario: Bắt đầu ở giữa
- **WHEN** kho có 7 câu xếp mức
- **THEN** câu đầu tiên là câu thứ 4 theo độ khó

#### Scenario: Đúng thì lên, sai thì xuống
- **WHEN** học sinh trả lời đúng câu ở vị trí 4
- **THEN** câu tiếp theo ở vị trí 6; nếu sai thì ở vị trí 3

### Requirement: Không gây áp lực trong lúc xếp mức
Trong lúc làm đề xếp mức, giao diện SHALL NOT hiện đúng/sai từng câu. Máy chủ chấm câu trả lời bằng từ khoá của rubric và chỉ trả về đúng hay sai, MUST NOT trả đáp án, từ khoá hay gợi ý. Câu trả lời trống MUST bị từ chối kèm lời nhắc.

#### Scenario: Kiểm một lựa chọn
- **WHEN** học sinh gửi câu trả lời của mình (viết chữ, hoặc chọn phương án ở trang cũ còn mở)
- **THEN** máy chủ chỉ trả `correct: true|false`, giao diện chuyển sang câu tiếp mà không báo kết quả

#### Scenario: Gửi khi chưa viết gì
- **WHEN** học sinh gửi câu trả lời trống
- **THEN** máy chủ trả lỗi "Em chưa viết câu trả lời." và không tính là sai
