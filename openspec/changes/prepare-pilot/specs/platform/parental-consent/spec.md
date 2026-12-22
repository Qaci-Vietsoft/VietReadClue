# Spec Delta

## Purpose

Bảo đảm máy chủ chỉ giữ dữ liệu của học sinh 11–15 tuổi trong lớp thật khi phụ huynh đã đồng ý và giáo viên đã xác nhận, phụ huynh đọc được phạm vi dữ liệu và rút lại đồng ý, xoá dữ liệu bất cứ lúc nào (Luật BVDLCN 91/2025, NĐ 356/2025).

**Mức:** P0 (T29, T14)

## ADDED Requirements

### Requirement: Lớp thật cần chính sách đã duyệt
Trên bản thật (không ở chế độ dữ liệu giả lập), mọi lớp SHALL là lớp thật. Việc xác nhận phiếu đồng ý MUST chỉ bật khi người vận hành đã đặt một phiên bản chính sách đã được mentor/pháp chế duyệt; chưa có thì giáo viên không xác nhận được và lớp thật không lưu bài làm nào, kèm lời báo chức năng chưa bật.

#### Scenario: Chưa có chính sách đã duyệt
- **WHEN** bản thật chạy chưa đặt phiên bản chính sách và giáo viên bấm xác nhận phiếu cho một học sinh
- **THEN** yêu cầu bị từ chối với lời báo "chính sách quyền riêng tư chưa được duyệt"

### Requirement: Trang chính sách quyền riêng tư công khai
Hệ thống SHALL có trang chính sách mở được không cần đăng nhập, ghi phiên bản và ngày duyệt, nêu: dữ liệu thu (biệt danh, bài làm, thời điểm), mục đích, ai xem được, nơi xử lý gồm việc gửi câu trả lời đã che định danh tới nhà cung cấp mô hình, thời hạn lưu, cách rút lại đồng ý và yêu cầu xoá. Trang MUST có mẫu phiếu đồng ý tải về được.

#### Scenario: Phụ huynh đọc chính sách
- **WHEN** phụ huynh mở trang chính sách từ liên kết trên phiếu đồng ý
- **THEN** trang hiện phiên bản, ngày duyệt, danh sách dữ liệu thu, nơi xử lý, thời hạn lưu, cách rút lại và nút tải mẫu phiếu

### Requirement: Giáo viên xác nhận phiếu đồng ý khi thêm học sinh vào lớp thật
Học sinh vào lớp thật SHALL ở trạng thái chờ xác nhận cho tới khi giáo viên sở hữu lớp xác nhận đã có phiếu đồng ý của phụ huynh, kèm hình thức phiếu (giấy hoặc biểu mẫu trực tuyến) và kênh nhận báo cáo (Zalo, email, giấy hoặc không nhận). Hồ sơ đồng ý MUST ghi giáo viên, thời điểm và phiên bản chính sách, và MUST NOT ghi họ tên hay liên lạc của phụ huynh.

#### Scenario: Xác nhận phiếu giấy
- **WHEN** giáo viên chọn học sinh "Mây" đang chờ, chọn phiếu giấy và kênh Zalo rồi xác nhận
- **THEN** "Mây" chuyển sang đã xác nhận; hồ sơ ghi giáo viên, thời điểm, phiên bản chính sách, phiếu giấy, kênh Zalo

#### Scenario: Không có trường họ tên phụ huynh
- **WHEN** công cụ bất kỳ đọc hồ sơ đồng ý của một học sinh
- **THEN** hồ sơ không có họ tên, số điện thoại hay thư điện tử của phụ huynh

### Requirement: Chưa xác nhận thì không lưu bài làm
Khi học sinh trong lớp thật chưa được xác nhận, máy chủ SHALL vẫn chấm và trả kết quả nhưng MUST NOT lưu bài làm, sự kiện hay báo cáo nào của em; giao diện báo đang chờ thầy cô xác nhận phiếu của bố mẹ. Thành viên chờ quá 7 ngày không được xác nhận bị xoá tự động.

#### Scenario: Học sinh chờ nộp bài giao
- **WHEN** học sinh chưa được xác nhận nộp một bài giao trong lớp thật
- **THEN** học sinh thấy kết quả chấm, không có bản ghi bài làm nào được tạo, và trang lớp báo đang chờ xác nhận

#### Scenario: Chờ quá hạn
- **WHEN** một thành viên ở trạng thái chờ đã 8 ngày
- **THEN** thành viên đó không còn trong lớp

### Requirement: Mọi học sinh có dữ liệu trong lớp thật đều có xác nhận
Hệ thống SHALL cho giáo viên và nhóm vận hành thấy số học sinh đã xác nhận trên tổng số học sinh của từng lớp thật. Mọi học sinh có bài làm được lưu trong lớp thật MUST có hồ sơ đồng ý; tỉ lệ này phải là 100% (UC-07).

#### Scenario: Kiểm tỉ lệ xác nhận
- **WHEN** lớp có 20 học sinh đã xác nhận và 1 học sinh đang chờ
- **THEN** trang lớp ghi "20/21 đã xác nhận" và cả 20 học sinh có bài làm đều có hồ sơ đồng ý

### Requirement: Rút lại đồng ý và xoá dữ liệu
Khi phụ huynh rút lại đồng ý, giáo viên SHALL thực hiện "Rút đồng ý và xoá" cho học sinh đó; hệ thống xoá ngay thành viên, bài làm, báo cáo phụ huynh, hồ sơ đồng ý, mã thử nghiệm và sự kiện gắn với mã đó. Nhật ký chỉ ghi lớp, thời điểm và loại thao tác, không ghi biệt danh. Rút lại MUST không cần tài khoản phụ huynh hay mua gói nào.

#### Scenario: Rút đồng ý giữa thử nghiệm
- **WHEN** giáo viên thực hiện "Rút đồng ý và xoá" cho một học sinh lớp thử nghiệm đã có bài làm, báo cáo và sự kiện
- **THEN** không còn bản ghi bài làm, báo cáo, hồ sơ đồng ý hay sự kiện nào của học sinh đó, nhật ký xoá không chứa biệt danh

### Requirement: Phụ huynh gửi yêu cầu xoá từ trang chính sách
Trang chính sách SHALL có biểu mẫu để phụ huynh gửi yêu cầu rút đồng ý và xoá bằng mã lớp và biệt danh của con, không cần tài khoản. Yêu cầu MUST NOT tự xoá dữ liệu; nó hiện cho giáo viên sở hữu lớp để xác minh với phụ huynh rồi thực hiện xoá, và được xoá khi đã xử lý.

#### Scenario: Yêu cầu từ người không phải phụ huynh
- **WHEN** ai đó gửi yêu cầu xoá với mã lớp và biệt danh của một học sinh
- **THEN** dữ liệu học sinh chưa bị xoá; giáo viên lớp đó thấy yêu cầu chờ xác minh

#### Scenario: Giáo viên xử lý yêu cầu
- **WHEN** giáo viên đã xác minh với phụ huynh và bấm thực hiện trên yêu cầu
- **THEN** dữ liệu học sinh bị xoá như khi rút đồng ý và yêu cầu không còn trong danh sách

### Requirement: Xoá tài khoản giáo viên xoá dữ liệu học sinh của các lớp đó
Khi giáo viên xoá tài khoản, mọi lớp giáo viên sở hữu SHALL bị xoá cùng thành viên, bài làm, báo cáo phụ huynh, hồ sơ đồng ý, yêu cầu xoá, mã thử nghiệm và sự kiện gắn với các học sinh đó, vì không còn người chịu trách nhiệm xác nhận đồng ý. Trước khi xoá, giáo viên MUST thấy số lớp và số học sinh bị ảnh hưởng và xác nhận lại.

#### Scenario: Giáo viên có hai lớp xoá tài khoản
- **WHEN** giáo viên sở hữu lớp 9A (20 học sinh) và 9B (18 học sinh) xác nhận xoá tài khoản
- **THEN** giao diện đã báo "2 lớp, 38 học sinh sẽ bị xoá" trước đó, và sau khi xoá không còn bản ghi lớp, thành viên, bài làm, báo cáo hay sự kiện nào của hai lớp
