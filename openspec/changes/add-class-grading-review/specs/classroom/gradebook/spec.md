# Spec Delta

## MODIFIED Requirements

### Requirement: Bảng điểm kỹ năng × thể loại
Giáo viên SHALL xem bảng điểm lớp: mỗi học sinh một hàng, mỗi ô là điểm trung bình theo kỹ năng (nhận biết, thông hiểu, vận dụng) trong từng thể loại, kèm số câu. Điểm dùng là điểm lần đầu của mỗi câu, đã thay bằng điểm giáo viên sửa nếu có; điểm lần sửa không tính vào ô. Ô được tô màu theo ngưỡng: dưới 60%, 60–79%, từ 80%. Ô chưa có dữ liệu hiện trống.

#### Scenario: Học sinh chưa làm thể loại thơ
- **WHEN** một học sinh chỉ làm bài nghị luận
- **THEN** các ô thơ của học sinh đó trống, các ô nghị luận có điểm

#### Scenario: Điểm lần sửa không làm đẹp bảng điểm
- **WHEN** học sinh đạt 40% ở lần đầu một câu thông hiểu nghị luận rồi sửa lên 100%
- **THEN** ô thông hiểu × nghị luận của học sinh đó tính 40% cho câu này

#### Scenario: Ô dùng điểm giáo viên đã sửa
- **WHEN** AI chấm một câu 50% và giáo viên sửa phán định thành 100%
- **THEN** ô tương ứng tính 100% cho câu đó

### Requirement: Danh sách và chi tiết bài làm
Giáo viên SHALL xem danh sách bài làm mới nhất (tối đa 200) kèm trạng thái đã kiểm, và mở từng bài: văn bản, từng câu trả lời, điểm lần đầu và lần sửa, góp ý, cách chấm, căn cứ học sinh tô so với căn cứ đúng. Với câu trả lời ngắn, chi tiết MUST liệt kê từng ý rubric với phán định đạt/không của AI, cụm trích được tô ngay trong câu trả lời, và phán định của giáo viên nếu đã sửa.

#### Scenario: Xem bài làm
- **WHEN** giáo viên mở một bài làm
- **THEN** giáo viên thấy câu trả lời ngắn nguyên văn và căn cứ học sinh tô cạnh căn cứ đúng

#### Scenario: Xem từng ý AI chấm
- **WHEN** giáo viên mở câu trả lời ngắn có rubric 3 ý, AI chấm đạt ý 1 với cụm trích "biện pháp so sánh"
- **THEN** giáo viên thấy 3 ý, ý 1 ghi đạt và cụm "biện pháp so sánh" được tô trong câu trả lời, ý 2 và 3 ghi chưa đạt

### Requirement: Giáo viên chỉ thấy dữ liệu lớp mình
Mọi yêu cầu xem lớp, bảng điểm, bài làm, sửa phán định, xác nhận đã kiểm, duyệt xong hay xuất CSV SHALL cần phiên của giáo viên sở hữu lớp. Thiếu hoặc sai phiên trả lỗi chưa xác thực; bài làm của lớp khác trả không tìm thấy.

#### Scenario: Giáo viên lớp khác mở bài làm
- **WHEN** giáo viên lớp 9B mở mã bài làm của lớp 9A
- **THEN** yêu cầu trả không tìm thấy

#### Scenario: Giáo viên lớp khác sửa phán định
- **WHEN** giáo viên lớp 9B gửi yêu cầu sửa một ý trong bài làm của lớp 9A
- **THEN** yêu cầu trả không tìm thấy và phán định không đổi

## ADDED Requirements

### Requirement: Lọc bảng điểm theo bài giao
Giáo viên SHALL chọn một bài giao để bảng điểm, danh sách bài làm và thẻ tổng quan chỉ tính các bài nộp cho bài giao đó; bỏ chọn thì tính mọi bài nộp của lớp.

#### Scenario: Lọc một bài giao
- **WHEN** lớp có hai bài giao "Chiếc lá" và "Mùa thu" và giáo viên chọn "Mùa thu"
- **THEN** bảng điểm và danh sách bài làm chỉ gồm bài nộp cho "Mùa thu"

### Requirement: Thẻ kỹ năng yếu nhất của lớp
Bảng điểm SHALL có thẻ nêu ô kỹ năng × thể loại có điểm lần đầu trung bình thấp nhất của lớp, chỉ xét ô có ít nhất 5 câu từ ít nhất 3 học sinh, kèm số câu và số học sinh. Không ô nào đủ dữ liệu thì thẻ ghi "chưa đủ bài để nhận xét".

#### Scenario: Ô yếu nhất đủ dữ liệu
- **WHEN** ô vận dụng × thơ trung bình 45% trên 8 câu của 4 học sinh, các ô đủ dữ liệu khác đều cao hơn
- **THEN** thẻ ghi kỹ năng yếu nhất là vận dụng trong thơ, 45%, 8 câu, 4 học sinh

#### Scenario: Ô thấp nhưng ít dữ liệu
- **WHEN** ô thông hiểu × thông tin chỉ có 2 câu của 1 học sinh, đạt 0%
- **THEN** ô đó không được chọn làm kỹ năng yếu nhất

### Requirement: Thẻ học sinh chưa nộp
Bảng điểm SHALL có thẻ liệt kê học sinh chưa nộp bài giao đang lọc, hoặc bài giao mới nhất khi không lọc, kèm hạn nộp; học sinh quá hạn được đánh dấu. Mỗi tên mở được danh sách bài giao em đó chưa nộp.

#### Scenario: Hai học sinh chưa nộp
- **WHEN** lớp 25 em, bài giao mới nhất có 23 bài nộp và hạn đã qua
- **THEN** thẻ liệt kê đúng 2 biệt danh chưa nộp, đánh dấu quá hạn

### Requirement: Thẻ học sinh tụt điểm
Bảng điểm SHALL có thẻ liệt kê học sinh có điểm lần đầu trung bình của 2 bài giao gần nhất thấp hơn trung bình các bài giao trước đó từ 20 điểm phần trăm trở lên, khi em có ít nhất 2 bài giao trước đó. Mỗi dòng ghi mức tụt. Thẻ này cùng thẻ chưa nộp tạo danh sách "ai cần chú ý".

#### Scenario: Học sinh tụt 25 điểm
- **WHEN** một học sinh đạt trung bình 80% ở 3 bài giao đầu và 55% ở 2 bài giao gần nhất
- **THEN** em đó có trong thẻ tụt điểm với mức tụt 25 điểm phần trăm

#### Scenario: Chưa đủ bài để so
- **WHEN** một học sinh mới làm 3 bài giao
- **THEN** em đó không được xét tụt điểm

### Requirement: Giáo viên sửa phán định từng ý AI chấm
Giáo viên SHALL đổi phán định đạt/không đạt của từng ý rubric trong câu trả lời ngắn, ở lần đầu và lần sửa. Điểm câu MUST tính lại bằng tổng trọng số ý đạt chia tổng trọng số, rồi điểm bài tính lại; điểm đã sửa thay điểm AI ở bảng điểm, thẻ tổng quan, xuất CSV và mọi nơi đọc điểm bài làm. Học sinh không nhận đáp án mẫu vì việc sửa này.

#### Scenario: Sửa một ý từ không đạt sang đạt
- **WHEN** câu có 2 ý trọng số bằng nhau, AI chấm ý 1 đạt, ý 2 không đạt (50%), giáo viên đổi ý 2 thành đạt
- **THEN** điểm câu thành 100%, điểm bài và bảng điểm cập nhật theo

### Requirement: Lưu phán định trước và sau khi giáo viên kiểm
Với mỗi ý giáo viên đã kiểm, hệ thống SHALL lưu phán định của AI, phán định của giáo viên, cách chấm (`rule` hoặc `model`), giáo viên và thời điểm; điểm câu do AI chấm cũng được giữ. Hệ thống SHALL tính cho lớp tỉ lệ ý sửa (số ý giáo viên đổi / số ý đã kiểm) và độ phủ kiểm, tách riêng ý chấm từ khoá, và hiện cho giáo viên theo lớp và theo câu hỏi.

#### Scenario: Tỉ lệ ý sửa
- **WHEN** giáo viên đã kiểm 40 ý do mô hình chấm và đổi 6 ý, kiểm thêm 10 ý chấm từ khoá và đổi 4 ý
- **THEN** tỉ lệ ý sửa của mô hình là 15% trên 40 ý, của chấm từ khoá là 40% trên 10 ý, hiện riêng

### Requirement: Xác nhận đã kiểm bài và duyệt xong bài giao
Giáo viên SHALL xác nhận "đã kiểm" cho từng bài làm; mọi ý chưa đổi của bài khi đó được ghi là giáo viên đồng ý với AI. Giáo viên SHALL bấm "duyệt xong" cho một bài giao; hệ thống MUST ghi phút từ bài nộp đầu tiên của bài giao đến lúc duyệt xong (chỉ số E1) và hiện cạnh bài giao.

#### Scenario: Duyệt xong bài giao
- **WHEN** bài nộp đầu tiên của bài giao lúc 19:00 và giáo viên bấm duyệt xong lúc 21:30
- **THEN** bài giao ghi thời gian từ bài nộp đầu đến duyệt xong là 150 phút

#### Scenario: Xác nhận đã kiểm không đổi ý nào
- **WHEN** giáo viên mở bài có 6 ý AI chấm và bấm "đã kiểm" mà không đổi ý nào
- **THEN** 6 ý được tính là đã kiểm và không sửa, bài hiện trạng thái đã kiểm

### Requirement: Xuất bảng điểm ra CSV
Giáo viên SHALL tải tệp CSV của lớp hoặc của bài giao đang lọc: mỗi bài nộp một dòng với biệt danh, bài, ngày nộp, điểm lần đầu đã kiểm, điểm lần sửa, trạng thái đã kiểm và điểm theo từng kỹ năng. Tệp MUST mở đúng tiếng Việt trong bảng tính, chỉ chứa biệt danh, và ô bắt đầu bằng `=`, `+`, `-`, `@` được vô hiệu để không chạy thành công thức.

#### Scenario: Biệt danh giống công thức
- **WHEN** một học sinh có biệt danh "=Mèo" và giáo viên xuất CSV
- **THEN** ô biệt danh hiện nguyên chữ "=Mèo" trong bảng tính, không chạy công thức

#### Scenario: Xuất theo bài giao
- **WHEN** giáo viên lọc bài giao "Mùa thu" rồi xuất CSV
- **THEN** tệp chỉ có các dòng của bài nộp cho "Mùa thu", không có cột họ tên hay liên lạc
