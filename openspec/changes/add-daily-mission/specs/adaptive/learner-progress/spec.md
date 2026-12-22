## MODIFIED Requirements

### Requirement: Thống kê kỹ năng × thể loại và gợi ý bài
Hệ thống SHALL tính điểm trung bình theo từng ô kỹ năng × thể loại từ các bài đã làm và chỉ ra ô yếu nhất: thể loại chưa làm bài nào được coi là yếu nhất; nếu không, lấy ô có điểm trung bình thấp nhất trong các ô có ít nhất 3 câu quan sát (hoà thì ô nhiều câu hơn, rồi vận dụng, thông hiểu, nhận biết). Gợi ý bài gần mức hiện tại, ưu tiên bài chưa có trong 5 bài gần nhất và thuộc thể loại của ô yếu nhất. Chưa có mức thì dùng mức mặc định theo lớp đã chọn.

#### Scenario: Gợi ý tránh bài vừa làm
- **WHEN** học sinh ở mức 4 vừa làm bài mức 4, kho còn bài mức 5 và 9
- **THEN** bài gợi ý là bài mức 5

#### Scenario: Ô yếu nhất cần đủ 3 câu
- **WHEN** đã làm cả 4 thể loại; ô thông hiểu × thơ có 2 câu trung bình 20%, ô vận dụng × nghị luận có 4 câu trung bình 40%, các ô khác trên 60%
- **THEN** ô yếu nhất là vận dụng × nghị luận và bài gợi ý ưu tiên văn bản nghị luận

#### Scenario: Chưa xếp mức nhưng đã chọn lớp
- **WHEN** học sinh chọn lớp 7 khi làm quen và bỏ qua bài xếp mức
- **THEN** gợi ý dùng mức mặc định của lớp 7 thay cho mức chung

## ADDED Requirements

### Requirement: Tiến độ dùng điểm lần đầu
Khi một câu có cả điểm lần đầu và điểm sau sửa, thống kê kỹ năng × thể loại, xét lên/xuống mức và việc đưa câu vào hàng ôn SHALL dùng điểm lần đầu. Điểm sau sửa MUST được lưu riêng trên máy và chỉ dùng để báo số câu sửa được, không làm đổi mức hay thống kê.

#### Scenario: Sai lần đầu, sửa đạt
- **WHEN** học sinh được 30% ở lần đầu một câu trả lời ngắn rồi sửa lên 80%
- **THEN** câu đó vào hàng ôn sau 1 ngày, điểm tính vào ô kỹ năng × thể loại là 30%, và câu được đếm là một câu sửa được

#### Scenario: Bài có sửa không làm lên mức
- **WHEN** hai bài gần nhất ở mức 4 có điểm lần đầu 70% và 75%, điểm sau sửa đều 95%
- **THEN** mức vẫn là 4
