# Spec Delta

## Purpose

Đưa ReadClue lên mạng để mentor, giáo viên và học sinh mở được bằng trình duyệt, với bí mật được giữ kín, một bản demo chạy trên dữ liệu giả lập tách khỏi dữ liệu thật, và một kịch bản trình diễn 7 phút lặp lại được.

**Mức:** P0 (T28)

## ADDED Requirements

### Requirement: Một địa chỉ web cho giao diện và API
Mỗi bản triển khai SHALL có một địa chỉ HTTPS duy nhất phục vụ cả giao diện lẫn mọi đường `/api/*`; trình duyệt không gọi trực tiếp địa chỉ máy chủ. Truy cập bằng HTTP MUST được chuyển sang HTTPS. Mở thẳng hoặc tải lại một trang con của ứng dụng MUST hiện đúng trang đó, không lỗi không tìm thấy.

#### Scenario: Tải lại trang con
- **WHEN** giáo viên đang ở trang báo cáo phụ huynh và bấm tải lại
- **THEN** trang báo cáo hiện lại đúng, không có lỗi 404

#### Scenario: Gọi API qua địa chỉ web
- **WHEN** giao diện gửi yêu cầu tới `/api/passages` trên chính địa chỉ web
- **THEN** yêu cầu được chuyển tới máy chủ và trả danh sách văn bản, không cần cấu hình gọi chéo nguồn

### Requirement: Máy chủ chỉ nhận API qua cổng web
Ở bản triển khai, máy chủ SHALL từ chối mọi yêu cầu `/api/*` không đi qua cổng web của chính bản đó, trừ kiểm tra sức khoẻ. Nhờ vậy giới hạn theo người gửi và theo địa chỉ IP dựa trên địa chỉ thật của trình duyệt do cổng web chuyển tiếp, không bị vượt bằng cách gọi thẳng máy chủ.

#### Scenario: Gọi thẳng địa chỉ máy chủ
- **WHEN** ai đó gửi yêu cầu chấm bài thẳng tới địa chỉ máy chủ, không qua địa chỉ web
- **THEN** yêu cầu bị từ chối với lỗi bị cấm

#### Scenario: Kiểm tra sức khoẻ gọi thẳng
- **WHEN** nền tảng chạy máy chủ gọi thẳng `/api/health`
- **THEN** máy chủ trả trạng thái sức khoẻ

### Requirement: Kiểm tra sức khoẻ không lộ bí mật
`GET /api/health` SHALL trả trạng thái máy chủ, cơ sở dữ liệu có kết nối được hay không, có cấu hình mô hình hay không, có đang ở chế độ dữ liệu giả lập hay không và mã phiên bản đang chạy. Khi cơ sở dữ liệu không kết nối được, mã trả về MUST là lỗi dịch vụ không sẵn sàng. Phản hồi MUST NOT chứa khoá, chuỗi kết nối, địa chỉ mô hình hay tên máy nội bộ.

#### Scenario: Cơ sở dữ liệu mất kết nối
- **WHEN** cơ sở dữ liệu không trả lời và có yêu cầu kiểm tra sức khoẻ
- **THEN** phản hồi có mã 503 và báo cơ sở dữ liệu không kết nối được

#### Scenario: Phản hồi bình thường
- **WHEN** mọi thứ chạy bình thường và có cấu hình mô hình
- **THEN** phản hồi có mã 200, báo có mô hình và mã phiên bản, không có chuỗi nào trùng khoá mô hình hay chuỗi kết nối

### Requirement: Bí mật chỉ nằm trong kho bí mật của nền tảng
Khoá mô hình, chuỗi kết nối cơ sở dữ liệu, khoá duyệt và khoá cổng web SHALL chỉ được cấp cho máy chủ qua kho bí mật của nền tảng chạy. Các giá trị này MUST NOT xuất hiện trong repo, gói giao diện gửi cho trình duyệt, nhật ký máy chủ hay bất kỳ phản hồi API hoặc lời báo lỗi nào.

#### Scenario: Soát gói giao diện
- **WHEN** người kiểm tìm khoá mô hình trong mọi tệp giao diện trình duyệt tải về
- **THEN** không tìm thấy

#### Scenario: Mô hình từ chối khoá
- **WHEN** nhà cung cấp mô hình trả lỗi khoá không hợp lệ
- **THEN** học sinh và nhật ký chỉ thấy lời báo lỗi mô hình chung, không có giá trị khoá

### Requirement: Khởi động có di trú an toàn
Khi một phiên bản máy chủ mới khởi động, các di trú cơ sở dữ liệu SHALL tự chạy trước khi nhận yêu cầu. Nếu di trú lỗi, phiên bản mới MUST không nhận yêu cầu nào và phiên bản đang chạy trước đó tiếp tục phục vụ.

#### Scenario: Di trú lỗi
- **WHEN** một phiên bản mới có di trú lỗi được triển khai
- **THEN** người dùng vẫn được phục vụ bởi phiên bản cũ và kiểm tra sức khoẻ vẫn báo mã phiên bản cũ

### Requirement: Chế độ dữ liệu giả lập tách khỏi dữ liệu thật
Bản demo SHALL chạy ở chế độ dữ liệu giả lập trên cơ sở dữ liệu riêng, không dùng chung với bản có học sinh thật. Ở chế độ này mọi trang MUST hiện biểu ngữ "Dữ liệu giả lập"; học sinh không vào lớp được bằng mã hay liên kết; gửi báo cáo phụ huynh luôn bị khoá; học sinh vẫn tự luyện được.

#### Scenario: Học sinh thật vào lớp trên bản demo
- **WHEN** một học sinh nhập mã lớp trên bản demo
- **THEN** yêu cầu bị từ chối với lời báo đây là bản trình diễn, không có bản ghi thành viên nào được tạo

#### Scenario: Biểu ngữ trên trang giáo viên
- **WHEN** người trình bày mở bảng lớp trên bản demo
- **THEN** trang hiện biểu ngữ "Dữ liệu giả lập"

### Requirement: Lớp mẫu giả lập dựng lại được
Lệnh `seed --demo` SHALL tạo một giáo viên mẫu sở hữu một lớp mẫu 25 học sinh có biệt danh bịa và lịch sử 14 ngày kết thúc lúc chạy lệnh: bài luyện, đề thi thử có lần đầu và lần sửa, ý AI chấm đã và chưa được kiểm, học sinh cần chú ý, ít nhất một học sinh chưa có bài. Chạy lại MUST dựng lại đúng dữ liệu như cũ, không nhân đôi. Lệnh MUST từ chối chạy khi không ở chế độ dữ liệu giả lập hoặc khi cơ sở dữ liệu có lớp không phải lớp mẫu.

#### Scenario: Chạy lại lệnh
- **WHEN** người vận hành chạy `seed --demo` hai lần
- **THEN** vẫn chỉ có một lớp mẫu 25 học sinh, cùng biệt danh và cùng điểm như lần đầu, thay đổi làm trong lúc demo bị xoá

#### Scenario: Nhầm vào cơ sở dữ liệu thật
- **WHEN** `seed --demo` chạy trên cơ sở dữ liệu có một lớp do giáo viên thật tạo
- **THEN** lệnh dừng với lời báo và không ghi gì

#### Scenario: Bảng lớp có đủ tình huống
- **WHEN** người trình bày mở bảng lớp mẫu sau khi seed
- **THEN** bảng có ô ở cả ba ngưỡng màu, có học sinh trong nhóm cần chú ý và có học sinh chưa nộp bài

### Requirement: Kịch bản demo 7 phút lặp lại được
Bản demo SHALL đi hết kịch bản trong `docs/demo-script.md`: đề thi thử (UC-01), chấm từng ý, gợi mở, tô căn cứ, tự sửa (UC-02), nhiệm vụ hôm nay (UC-03), giáo viên dán văn bản, duyệt, giao (UC-05), kiểm điểm và nhóm cần chú ý (UC-06), báo cáo phụ huynh (UC-08), trong không quá 7 phút. Khi mô hình lỗi hoặc hết trần, kịch bản MUST vẫn đi tiếp bằng chấm từ khoá có báo rõ.

#### Scenario: Hai lần liên tiếp
- **WHEN** người trình bày chạy kịch bản hai lần liên tiếp trên bản demo, chạy `seed --demo` trước mỗi lần
- **THEN** cả hai lần đi hết các bước trong 7 phút, không có lỗi hiện trên màn hình

#### Scenario: Mô hình không phản hồi giữa demo
- **WHEN** nhà cung cấp mô hình không trả lời lúc học sinh nộp câu trả lời ngắn
- **THEN** bài được chấm theo từ khoá, giao diện báo đang chấm dự phòng và kịch bản đi tiếp
