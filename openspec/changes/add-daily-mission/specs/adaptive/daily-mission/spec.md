## Purpose

Cho học sinh một lý do cụ thể để quay lại mỗi ngày: "Nhiệm vụ hôm nay" gồm một bài mới đúng chỗ còn yếu và các câu sai đến hạn ôn, vừa số phút em chọn, cùng mục tiêu tuần và tổng kết tuần tính ngay trên máy, không xếp hạng công khai.

**Mức:** P0 (T34)

## ADDED Requirements

### Requirement: Nhiệm vụ hôm nay trên trang chủ
Trang chủ SHALL hiện "Nhiệm vụ hôm nay" gồm một bài mới, các câu sai đến hạn ôn được chọn, tổng số phút ước lượng và lý do chọn bài mới. Mỗi phần có nút bắt đầu riêng. Kho chưa có bài nào thì hiện trạng thái rỗng thay cho nhiệm vụ.

#### Scenario: Có bài mới và câu đến hạn
- **WHEN** học sinh mở trang chủ khi có 2 câu sai đến hạn và kho còn bài chưa làm
- **THEN** nhiệm vụ hiện 1 bài mới kèm lý do chọn, 2 câu ôn và tổng số phút ước lượng

#### Scenario: Không có câu đến hạn
- **WHEN** hàng ôn không có câu nào đến hạn hôm nay
- **THEN** nhiệm vụ chỉ gồm bài mới và ghi "Hôm nay chưa có câu cần ôn"

### Requirement: Chọn bài mới theo ô yếu nhất
Bài mới SHALL là bài được gợi ý theo ô kỹ năng × thể loại yếu nhất của tiến độ trên máy (gần mức hiện tại, không thuộc 5 bài gần nhất). Khi hai bài ngang nhau, mục tiêu ôn thi vào 10 ưu tiên văn bản lớp 9, mục tiêu luyện mỗi ngày ưu tiên văn bản đúng lớp đã chọn. Lý do chọn MUST nêu kỹ năng và thể loại, hoặc nói là thể loại em chưa thử khi chưa đủ dữ liệu.

#### Scenario: Lý do theo ô yếu nhất
- **WHEN** ô yếu nhất là vận dụng × nghị luận
- **THEN** bài mới là văn bản nghị luận và lý do ghi "Em còn yếu ở câu vận dụng trong văn nghị luận"

#### Scenario: Học sinh mới chưa làm bài nào
- **WHEN** học sinh vừa làm quen, chưa làm bài nào, kho có cả 4 thể loại
- **THEN** lý do ghi bài mới thuộc một thể loại em chưa thử

### Requirement: Câu ôn đến hạn vừa số phút mỗi ngày
Nhiệm vụ SHALL lấy các câu trong hàng ôn có hạn ôn không muộn hơn cuối hôm nay, câu quá hạn lâu nhất trước, và chỉ thêm câu khi tổng phút ước lượng của nhiệm vụ không vượt số phút mỗi ngày; bài mới luôn có dù riêng nó đã vượt. Câu đến hạn không vào nhiệm vụ vẫn ở trang ôn tập như hiện nay.

#### Scenario: Nhiều câu đến hạn hơn thời gian
- **WHEN** học sinh chọn 15 phút, bài mới ước lượng 13 phút và có 4 câu đến hạn
- **THEN** nhiệm vụ gồm bài mới và 1 câu ôn quá hạn lâu nhất, 3 câu còn lại vẫn hiện ở trang ôn tập

### Requirement: Ước lượng số phút
Số phút ước lượng SHALL bằng thời gian đọc (150 âm tiết mỗi phút) cộng thời gian từng câu của bài mới (trắc nghiệm 1 phút, trả lời ngắn nhận biết hoặc thông hiểu 3 phút, trả lời ngắn vận dụng 5 phút) cộng 2 phút cho mỗi câu ôn, làm tròn lên phút nguyên ở từng phần.

#### Scenario: Tính phút cho nhiệm vụ
- **WHEN** bài mới dài 300 âm tiết có 3 câu trắc nghiệm, 1 câu trả lời ngắn thông hiểu, 1 câu trả lời ngắn vận dụng, kèm 2 câu ôn
- **THEN** nhiệm vụ ghi khoảng 17 phút (bài mới 13 phút, ôn 4 phút)

### Requirement: Nhiệm vụ giữ nguyên trong ngày
Nhiệm vụ SHALL được chọn một lần cho mỗi ngày theo giờ trên máy và giữ nguyên khi tải lại trang. Phần nào đã làm được đánh dấu xong; xong bài mới và mọi câu ôn thì hiện "Đã xong nhiệm vụ hôm nay" kèm lựa chọn luyện thêm không bắt buộc. Sang ngày mới thì chọn nhiệm vụ mới. Bài mới bị gỡ khỏi kho thì được thay bằng bài gợi ý kế tiếp.

#### Scenario: Tải lại trang
- **WHEN** học sinh tải lại trang chủ hai lần trong cùng một ngày mà chưa làm bài nào
- **THEN** cả hai lần nhiệm vụ có cùng bài mới và cùng các câu ôn

#### Scenario: Làm xong bài mới
- **WHEN** học sinh nộp bài mới của nhiệm vụ rồi quay lại trang chủ
- **THEN** bài mới được đánh dấu xong và nhiệm vụ không đổi sang bài khác trong ngày đó

### Requirement: Mục tiêu tuần
Hệ thống SHALL đếm số ngày trong tuần (thứ Hai đến Chủ nhật theo giờ trên máy) học sinh đã nộp bài mới của nhiệm vụ ngày đó, và hiện tiến trình so với mục tiêu số ngày (mặc định 5, học sinh chỉnh được từ 3 đến 7). Hụt mục tiêu MUST NOT làm mất gì hay hiện lời chê; lời nhắc chỉ khích lệ.

#### Scenario: Tiến trình giữa tuần
- **WHEN** đến thứ Năm học sinh đã xong bài mới của nhiệm vụ vào thứ Hai và thứ Tư, mục tiêu là 5 ngày
- **THEN** trang chủ hiện 2/5 ngày tuần này

#### Scenario: Tuần trước hụt mục tiêu
- **WHEN** tuần trước học sinh chỉ đạt 2/5 ngày
- **THEN** tuần mới bắt đầu từ 0/5 mà không có lời trách hay bị trừ gì

### Requirement: Tổng kết tuần tính trên máy
Từ thứ Hai, trang chủ SHALL hiện thẻ tổng kết tuần trước (đóng được, xem lại ở trang tiến độ): số ngày đạt trên mục tiêu, số bài, số câu, ô kỹ năng × thể loại tiến bộ nhất và ô cần luyện nhất theo điểm lần đầu, số câu sửa được, số câu ôn đã thuộc. Câu nhận xét MUST được ghép từ số liệu bằng mẫu câu trên máy, không gửi dữ liệu lên máy chủ. Ô có dưới 3 câu thì ghi "chưa đủ bài để nhận xét".

#### Scenario: Tuần có đủ dữ liệu
- **WHEN** tuần trước học sinh làm 4 bài, ô vận dụng × nghị luận tăng từ 40% lên 65%
- **THEN** thẻ tổng kết nêu ô đó là ô tiến bộ nhất kèm hai con số

#### Scenario: Tuần chưa đủ dữ liệu
- **WHEN** tuần trước học sinh chỉ làm 2 câu
- **THEN** thẻ tổng kết ghi số câu đã làm và "chưa đủ bài để nhận xét" ở phần kỹ năng

### Requirement: Không xếp hạng công khai
Nhiệm vụ, mục tiêu tuần và tổng kết SHALL NOT có bảng xếp hạng, so sánh với học sinh khác hay nút chia sẻ công khai, và MUST NOT gửi số liệu tiến độ của học sinh tự luyện lên máy chủ.

#### Scenario: Xem trang chủ
- **WHEN** học sinh xem nhiệm vụ, mục tiêu tuần và tổng kết
- **THEN** không có thứ hạng, điểm của bạn khác hay nút chia sẻ nào
