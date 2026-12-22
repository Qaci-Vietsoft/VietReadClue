# Spec Delta

## Purpose

Đo bốn ngưỡng quyết định của đợt thử nghiệm 20 học sinh trong 14 ngày (thời gian giáo viên, độ khớp AI, quay lại ngày 7, chấp nhận giá) cùng tỉ lệ duyệt và điểm trước/sau, với tử số và mẫu số rõ ràng, không ghi nội dung bài làm.

**Mức:** P0 (T29)

## ADDED Requirements

### Requirement: Ghi danh lớp thử nghiệm
Người vận hành SHALL ghi danh một lớp thật vào thử nghiệm kèm ngày 1 (ngày lịch Việt Nam) và hai đề thi thử tương đương. Ghi danh MUST bị từ chối khi lớp còn học sinh chưa có hồ sơ đồng ý. Mỗi học sinh nhận một mã giả ngẫu nhiên không suy ra được từ biệt danh; học sinh xác nhận sau ngày 1 được ghi là bắt đầu muộn.

#### Scenario: Lớp còn học sinh chờ xác nhận
- **WHEN** người vận hành ghi danh lớp có 20 học sinh đã xác nhận và 1 học sinh đang chờ
- **THEN** ghi danh bị từ chối và lời báo nêu còn 1 học sinh chưa có hồ sơ đồng ý

#### Scenario: Học sinh vào muộn
- **WHEN** một học sinh được xác nhận vào ngày 3 của lớp thử nghiệm
- **THEN** em nhận mã giả và được đánh dấu bắt đầu muộn

### Requirement: Đề trước và đề sau tương đương
Mỗi học sinh lớp thử nghiệm SHALL được gán ngẫu nhiên thứ tự hai đề, một nửa làm đề A ở ngày 1 và đề B ở ngày 14, nửa kia ngược lại; trang lớp của em mở đúng đề theo thứ tự đó. Thống kê MUST so điểm lần đầu trước gợi ý chỉ trên học sinh làm đủ hai đề, kèm số em làm đủ và số em bỏ dở.

#### Scenario: Đảo thứ tự đề
- **WHEN** lớp thử nghiệm có 20 học sinh được ghi danh
- **THEN** 10 em có thứ tự A rồi B và 10 em có thứ tự B rồi A

#### Scenario: Học sinh bỏ đề sau
- **WHEN** 18 em làm đủ hai đề và 2 em chỉ làm đề trước
- **THEN** chênh điểm tính trên 18 em và thống kê ghi 2 em bỏ dở

### Requirement: Chia hai nhóm ngẫu nhiên theo mức ban đầu
Sau khi đề trước đóng, người vận hành SHALL chia ngẫu nhiên học sinh bắt đầu ngày 1 vào nhóm "GV giao" và "tự chọn", phân tầng theo điểm lần đầu của đề trước để hai nhóm có mức tương đương. Học sinh nhóm tự chọn MUST thấy nhiệm vụ hôm nay thay cho bài giáo viên giao, trừ đề sau; hai nhóm dùng cùng kho bài.

#### Scenario: Chia 20 học sinh
- **WHEN** 20 học sinh đã làm đề trước và người vận hành chạy chia nhóm
- **THEN** mỗi nhóm có 10 em, và trong mỗi nửa điểm đề trước (cao, thấp) hai nhóm chênh nhau không quá 1 em

#### Scenario: Nhóm tự chọn mở trang lớp
- **WHEN** học sinh nhóm tự chọn mở trang lớp có bài giáo viên vừa giao
- **THEN** em thấy nhiệm vụ hôm nay và đề sau khi đến ngày 14, không thấy bài giáo viên vừa giao

### Requirement: Sự kiện ẩn danh chỉ cho lớp thử nghiệm
Hệ thống SHALL ghi sự kiện cho học sinh lớp thử nghiệm khi nộp bài luyện (kể cả tự chọn và ôn câu sai trên máy), nộp đề, xem gợi ý, sửa bài. Mỗi sự kiện MUST chỉ gồm mã giả, nhóm, loại, thời điểm và mã bài giao hoặc văn bản nếu cần; MUST NOT có biệt danh, thẻ, nội dung trả lời, văn bản hay địa chỉ IP. Ngoài lớp thử nghiệm không ghi sự kiện.

#### Scenario: Học sinh lớp thử nghiệm tự luyện
- **WHEN** học sinh lớp thử nghiệm nộp một bài tự chọn từ nhiệm vụ hôm nay
- **THEN** có một sự kiện nộp bài luyện với mã giả và nhóm của em, không có câu trả lời hay biệt danh, và bài làm tự luyện không được lưu

#### Scenario: Học sinh ngoài lớp thử nghiệm
- **WHEN** học sinh tự luyện không thuộc lớp thử nghiệm nộp bài
- **THEN** không có sự kiện nào được ghi

### Requirement: Trang thống kê chỉ cho nhóm vận hành
Trang thống kê SHALL chỉ mở bằng khoá vận hành do người vận hành đặt; giáo viên, học sinh và phụ huynh không mở được, chưa đặt khoá thì trang tắt. Mỗi chỉ số MUST hiện tử số, mẫu số, ngưỡng, số trường hợp thiếu dữ liệu và chỉ dùng dữ liệu lớp thử nghiệm, không biệt danh.

#### Scenario: Giáo viên mở trang thống kê
- **WHEN** giáo viên đăng nhập mở trang thống kê không có khoá vận hành
- **THEN** yêu cầu bị từ chối

#### Scenario: Chỉ số hiện tử và mẫu
- **WHEN** nhóm vận hành mở trang thống kê giữa thử nghiệm
- **THEN** mỗi chỉ số hiện dạng "8/20 (40%) · ngưỡng 40% · thiếu dữ liệu 0", không có biệt danh nào

### Requirement: Quay lại ngày 7
Chỉ số quay lại ngày 7 SHALL bằng số học sinh riêng biệt có ít nhất một sự kiện nộp bài luyện trong ngày 7 (ngày 1 cộng 6 ngày lịch Việt Nam) chia cho số học sinh nộp đề trước trong ngày 1, tính mỗi em một lần. Mở ứng dụng, nộp đề thi thử hay nộp lặp MUST NOT làm tăng tử số. Hiện chung và theo từng nhóm; học sinh bắt đầu muộn báo riêng, không vào mẫu số.

#### Scenario: Tính ngày 7
- **WHEN** 20 em nộp đề trước ngày 1, và ngày 7 có 9 em nộp bài luyện, trong đó một em nộp 3 bài, cùng 2 em khác chỉ mở ứng dụng
- **THEN** chỉ số là 9/20 (45%)

#### Scenario: Theo nhóm
- **WHEN** 9 em quay lại ngày 7 gồm 6 em nhóm GV giao và 3 em nhóm tự chọn, mỗi nhóm 10 em
- **THEN** trang hiện nhóm GV giao 6/10 (60%) và nhóm tự chọn 3/10 (30%)

### Requirement: Thời gian giáo viên so với tuần 0
Mỗi giáo viên lớp thử nghiệm SHALL nhập mốc tuần 0 (phút soạn và giao, phút chấm và trả bài, sĩ số, số câu tự luận). Hệ thống đo phút soạn từ lúc dán hoặc tải văn bản đến lúc giao bài đó, phút chấm từ bài nộp đầu đến lúc giáo viên duyệt xong; giáo viên trừ thời gian chờ, cộng việc ngoài ứng dụng; khoảng trùng tính một lần. Tiết kiệm = 100 × (phút cũ − phút ReadClue) / phút cũ; thống kê hiện trung vị.

#### Scenario: Tính phần trăm tiết kiệm
- **WHEN** mốc tuần 0 của một giáo viên là 120 phút và tổng phút ReadClue sau điều chỉnh là 78 phút
- **THEN** mức tiết kiệm của giáo viên đó là 35%

#### Scenario: Thiếu mốc cũ
- **WHEN** một giáo viên chưa nhập mốc tuần 0 hoặc mốc bằng 0
- **THEN** giáo viên đó không vào trung vị và trang ghi "cần đo lại"

### Requirement: Tỉ lệ ý giáo viên sửa và tỉ lệ duyệt câu AI soạn
Thống kê SHALL hiện tỉ lệ ý sửa bằng số ý giáo viên đổi đạt/không đạt chia số ý chấm bằng mô hình đã được giáo viên kiểm, kèm độ phủ kiểm và số ý chấm từ khoá báo riêng. Thống kê MUST hiện tỉ lệ câu AI soạn được duyệt nguyên, sửa rồi duyệt, bị loại trên số câu AI soạn đã có quyết định trong thời gian thử nghiệm.

#### Scenario: Tỉ lệ ý sửa
- **WHEN** mô hình chấm 200 ý, giáo viên kiểm 150 ý và đổi 12 ý
- **THEN** tỉ lệ ý sửa là 12/150 (8%) và độ phủ kiểm là 150/200 (75%)

#### Scenario: Tỉ lệ duyệt
- **WHEN** giáo viên quyết định 50 câu AI soạn: 30 duyệt nguyên, 15 sửa rồi duyệt, 5 loại
- **THEN** trang hiện 30/50 duyệt nguyên, 15/50 sửa rồi duyệt, 5/50 bị loại

### Requirement: Trang đặt trước chưa thu tiền
Mỗi hộ lớp thử nghiệm SHALL nhận một liên kết riêng tới trang "Đặt trước gói 79.000đ/tháng" gửi kèm báo cáo phụ huynh cuối đợt. Trang nêu quyền lợi, ghi rõ chưa thu tiền, cho chọn chấp nhận hoặc từ chối giá trước rồi mới mời đặt trước. Trang MUST NOT hiện dữ liệu học sinh, MUST NOT có ô thanh toán, và không mở trang vẫn đọc đủ báo cáo.

#### Scenario: Phụ huynh mở liên kết
- **WHEN** phụ huynh mở liên kết đặt trước của hộ mình
- **THEN** trang ghi "chưa thu tiền", có hai lựa chọn chấp nhận và từ chối giá, không có biệt danh, điểm hay ô nhập thẻ

#### Scenario: Chấp nhận rồi đặt trước
- **WHEN** phụ huynh chọn chấp nhận giá
- **THEN** trang mời đặt trước, và việc đặt trước được ghi riêng với việc chấp nhận giá

### Requirement: Tỉ lệ chấp nhận giá chốt sau 72 giờ
Tỉ lệ chấp nhận SHALL bằng số hộ chọn chấp nhận giá chia số hộ nhận thành công báo cáo kèm giá; mỗi hộ tính một lần theo lựa chọn cuối trong 72 giờ kể từ lúc gửi, hộ không phản hồi vẫn trong mẫu số. Lần gửi giáo viên đánh dấu lỗi MUST ra khỏi mẫu số và báo riêng; phản hồi sau 72 giờ được ghi là muộn và không tính. Hiện thêm lượt xem và số hộ đặt trước.

#### Scenario: Chốt sau 72 giờ
- **WHEN** 20 hộ được gửi, 1 lần gửi lỗi, 6 hộ chấp nhận trong 72 giờ, 1 hộ chấp nhận ở giờ thứ 80
- **THEN** tỉ lệ chấp nhận là 6/19 (32%), ghi 1 gửi lỗi và 1 phản hồi muộn

#### Scenario: Đổi lựa chọn
- **WHEN** một hộ chọn từ chối rồi trong 72 giờ đổi sang chấp nhận
- **THEN** hộ đó được tính một lần là chấp nhận

### Requirement: Ẩn danh hoá khi kết thúc thử nghiệm
Khi người vận hành kết thúc thử nghiệm của một lớp, hệ thống SHALL xoá bảng nối mã giả với học sinh và giáo viên cùng các liên kết đặt trước, chỉ giữ sự kiện và số liệu tổng hợp không truy ngược được về học sinh. Thống kê đã chốt MUST giữ nguyên sau bước này.

#### Scenario: Kết thúc thử nghiệm
- **WHEN** người vận hành kết thúc thử nghiệm của lớp 9A
- **THEN** không còn cách nối mã giả nào với thành viên lớp 9A, trang thống kê vẫn hiện cùng các con số như trước khi kết thúc
