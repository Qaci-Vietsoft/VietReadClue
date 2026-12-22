# adaptive/learner-progress Specification

## Purpose

Theo dõi tiến độ của học sinh tự luyện ngay trên máy: mức đọc tự điều chỉnh, ôn câu sai theo khoảng giãn dần, thống kê kỹ năng × thể loại và gợi ý bài tiếp theo.

**Mức:** P0 (T12, T13, T14)

## Requirements

### Requirement: Tiến độ lưu trên máy học sinh
Tiến độ (mức đọc, các bài đã làm, hàng ôn tập) SHALL lưu trong trình duyệt của học sinh, không cần tài khoản và MUST NOT gửi lên máy chủ. Khi trình duyệt chặn lưu, học sinh vẫn luyện được, chỉ không nhớ tiến độ. Học sinh xoá được toàn bộ tiến độ trên máy.

#### Scenario: Trình duyệt chặn lưu trữ
- **WHEN** trình duyệt từ chối ghi bộ nhớ cục bộ
- **THEN** bài luyện vẫn chấm và hiện kết quả bình thường

### Requirement: Lên và xuống mức không mang tính phạt
Sau mỗi bài ở đúng mức hiện tại, mức SHALL tăng 1 khi đã có ít nhất hai bài ở mức đó và điểm trung bình của tối đa ba bài gần nhất ở mức đó từ 90%; mức SHALL giảm 1 chỉ khi hai bài liên tiếp gần nhất ở mức đó đều dưới 70%. Mức giữ trong khoảng 1–10. Lời báo xuống mức MUST nói là củng cố, không dùng từ "bị phạt" hay "xuống cấp". Học sinh chưa xếp mức thì không tự gán mức.

#### Scenario: Một bài kém không làm xuống mức
- **WHEN** học sinh ở mức 4 làm một bài 50% rồi một bài 80%
- **THEN** mức vẫn là 4

#### Scenario: Hai bài liên tiếp dưới ngưỡng
- **WHEN** hai bài gần nhất ở mức 4 đạt 50% và 60%
- **THEN** mức thành 3 và học sinh thấy lời báo củng cố

### Requirement: Ôn câu sai sau 1, 3, 7 ngày
Câu đạt dưới 60% SHALL vào hàng ôn, đến hạn sau 1 ngày. Ôn đúng thì khoảng giãn thành 3 rồi 7 ngày; đúng đủ ba lần thì rời hàng ôn; ôn sai thì quay về 1 ngày. Số câu đến hạn hiện trên thanh điều hướng. Câu đã bị gỡ khỏi kho thì học sinh bỏ được khỏi hàng ôn.

#### Scenario: Ôn đúng hai lần rồi sai
- **WHEN** một câu được ôn đúng hai lần rồi sai ở lần thứ ba
- **THEN** câu đó đến hạn lại sau 1 ngày, bắt đầu từ đầu

### Requirement: Thống kê kỹ năng × thể loại và gợi ý bài
Hệ thống SHALL tính điểm trung bình theo từng ô kỹ năng × thể loại từ các bài đã làm, chỉ ra thể loại yếu nhất (thể loại chưa làm được coi là yếu nhất), và gợi ý bài gần mức hiện tại, ưu tiên bài chưa có trong 5 bài gần nhất và bài thuộc thể loại yếu nhất.

#### Scenario: Gợi ý tránh bài vừa làm
- **WHEN** học sinh ở mức 4 vừa làm bài mức 4, kho còn bài mức 5 và 9
- **THEN** bài gợi ý là bài mức 5

### Requirement: Chuỗi ngày học
Hệ thống SHALL đếm số ngày liên tiếp có làm bài, tính tới hôm nay hoặc hôm qua.

#### Scenario: Nghỉ một ngày
- **WHEN** học sinh làm bài hôm nay, hôm qua, hôm kia và 4 ngày trước
- **THEN** chuỗi ngày là 3
