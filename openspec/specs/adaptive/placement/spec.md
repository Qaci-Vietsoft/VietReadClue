# adaptive/placement Specification

## Purpose

Bài xếp mức ngắn để tìm mức đọc ban đầu của học sinh, làm điểm xuất phát cho gợi ý bài vừa sức.

**Mức:** P0 (T12)

## Requirements

### Requirement: Đề xếp mức kiểu bậc thang
Đề xếp mức SHALL lấy mỗi văn bản một câu trắc nghiệm đã duyệt ở mức nhận biết hoặc thông hiểu, xếp theo độ khó tăng dần. Học sinh làm tối đa 8 câu (ít hơn nếu kho ít văn bản hơn), bắt đầu ở câu giữa; đúng thì sang câu khó hơn hai bậc, sai thì về câu dễ hơn một bậc; không lặp câu đã làm.

#### Scenario: Bắt đầu ở giữa
- **WHEN** kho có 7 câu xếp mức
- **THEN** câu đầu tiên là câu thứ 4 theo độ khó

#### Scenario: Đúng thì lên, sai thì xuống
- **WHEN** học sinh trả lời đúng câu ở vị trí 4
- **THEN** câu tiếp theo ở vị trí 6; nếu sai thì ở vị trí 3

### Requirement: Không gây áp lực trong lúc xếp mức
Trong lúc làm đề xếp mức, giao diện SHALL NOT hiện đúng/sai từng câu. Máy chủ chỉ trả về đúng hay sai cho câu vừa chọn, MUST NOT trả đáp án.

#### Scenario: Kiểm một lựa chọn
- **WHEN** học sinh chọn một phương án
- **THEN** máy chủ chỉ trả `correct: true|false`, giao diện chuyển sang câu tiếp mà không báo kết quả

### Requirement: Tính mức sau đề xếp mức
Mức xếp được SHALL là mức cao nhất L sao cho trong các câu có mức không quá L, học sinh đúng ít nhất 70%; nếu không có mức nào thoả thì lấy mức thấp nhất đã gặp trừ một (tối thiểu 1). Kết quả được lưu làm mức đọc hiện tại trên máy học sinh.

#### Scenario: Đúng ở mức thấp, sai ở mức cao
- **WHEN** học sinh đúng câu mức 3 và mức 5, sai câu mức 7
- **THEN** mức xếp được là 5
