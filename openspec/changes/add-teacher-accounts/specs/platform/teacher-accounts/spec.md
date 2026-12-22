# Spec Delta

## Purpose

Định danh giáo viên (người lớn) bằng tài khoản Google để một giáo viên quản lý nhiều lớp, nhận lại lớp tạo bằng khoá cũ, trong khi học sinh vẫn không cần tài khoản.

**Mức:** P0 (T27)

## ADDED Requirements

### Requirement: Giáo viên đăng nhập bằng tài khoản Google
Giáo viên SHALL đăng nhập bằng tài khoản Google. Máy chủ MUST kiểm chữ ký định danh bằng khoá công khai của Google, kiểm đúng dự án, nhà phát hành, hạn dùng và email đã xác minh, rồi cấp phiên riêng của ReadClue có hạn (30 ngày). Máy chủ chỉ lưu băm của mã phiên. Định danh hỏng, hết hạn, sai dự án hoặc email chưa xác minh bị từ chối là chưa xác thực.

#### Scenario: Đăng nhập lần đầu
- **WHEN** giáo viên đăng nhập Google lần đầu với định danh hợp lệ
- **THEN** máy chủ tạo tài khoản giáo viên, trả mã phiên, và giáo viên thấy danh sách lớp trống

#### Scenario: Định danh hết hạn
- **WHEN** trình duyệt gửi một định danh Google đã hết hạn
- **THEN** yêu cầu trả lỗi chưa xác thực và không phiên nào được tạo

#### Scenario: Email chưa xác minh
- **WHEN** định danh hợp lệ nhưng email của tài khoản chưa được xác minh
- **THEN** yêu cầu bị từ chối là chưa xác thực

#### Scenario: Đăng xuất
- **WHEN** giáo viên đăng xuất rồi dùng lại mã phiên cũ
- **THEN** mọi yêu cầu bằng mã phiên đó trả lỗi chưa xác thực

### Requirement: Chức năng giáo viên tắt khi chưa cấu hình đăng nhập
Khi máy chủ chưa cấu hình đăng nhập Google, mọi yêu cầu đăng nhập và mọi chức năng cần phiên giáo viên SHALL trả lỗi dịch vụ chưa sẵn sàng kèm lời báo rõ. Đăng nhập phát triển (không kiểm Google) MUST chỉ bật khi người vận hành bật rõ ràng và MUST NOT chạy cùng lúc với đăng nhập Google. Phần luyện tập của học sinh vẫn chạy bình thường.

#### Scenario: Chưa cấu hình đăng nhập
- **WHEN** máy chủ chạy không có cấu hình đăng nhập Google và không bật đăng nhập phát triển
- **THEN** yêu cầu tạo lớp trả lỗi dịch vụ chưa sẵn sàng, còn bài luyện tự do vẫn chấm được

#### Scenario: Cấu hình cả hai kiểu đăng nhập
- **WHEN** người vận hành đặt cấu hình đăng nhập Google và đồng thời bật đăng nhập phát triển
- **THEN** chỉ đăng nhập Google được chấp nhận, đăng nhập phát triển bị từ chối

### Requirement: Một giáo viên có nhiều lớp
Giáo viên đã đăng nhập SHALL xem danh sách mọi lớp của mình, mỗi lớp kèm tên, mã lớp, sĩ số và số bài giao, rồi chọn một lớp để mở. Danh sách MUST NOT chứa lớp của giáo viên khác.

#### Scenario: Hai giáo viên, mỗi người hai lớp
- **WHEN** giáo viên A có lớp 9A, 9B và giáo viên B có lớp 8C, 8D; giáo viên A mở danh sách lớp
- **THEN** giáo viên A thấy đúng 9A và 9B

### Requirement: Nhận lớp cũ về tài khoản bằng khoá giáo viên
Giáo viên đã đăng nhập SHALL nhập khoá giáo viên của một lớp tạo trước đây để gắn lớp đó vào tài khoản mình, giữ nguyên học sinh, bài giao và bài làm. Sau khi nhận, khoá MUST hết hiệu lực. Khoá sai hoặc của lớp đã có chủ bị từ chối với cùng một lời báo, không tiết lộ lớp nào tồn tại.

#### Scenario: Nhận lớp thành công
- **WHEN** giáo viên nhập đúng khoá của lớp 9A chưa có chủ
- **THEN** lớp 9A xuất hiện trong danh sách lớp của giáo viên với đủ học sinh và bài làm cũ

#### Scenario: Dùng lại khoá đã nhận
- **WHEN** một giáo viên khác nhập lại khoá của lớp 9A sau khi lớp đã được nhận
- **THEN** yêu cầu bị từ chối và lớp vẫn thuộc giáo viên đã nhận

### Requirement: Học sinh không cần tài khoản
Học sinh SHALL luyện tập, vào lớp và làm bài giao mà không đăng nhập Google hay tạo tài khoản. Máy chủ chỉ lưu của giáo viên mã định danh Google, email và tên hiển thị; MUST NOT lưu ảnh đại diện, danh bạ hay dữ liệu Google khác.

#### Scenario: Học sinh mở link vào lớp
- **WHEN** học sinh mở link vào lớp do giáo viên gửi
- **THEN** học sinh chỉ được hỏi biệt danh và xác nhận phụ huynh đồng ý, không có bước đăng nhập

### Requirement: Đường ra mạng duy nhất ngoài gateway là tải khoá công khai Google
Ngoài gateway mô hình, máy chủ SHALL có đúng một đường ra mạng: tải bộ khoá công khai của Google từ một địa chỉ cố định, chỉ bằng yêu cầu đọc không kèm thân, tham số hay dữ liệu người dùng, ở đúng một tệp. Bộ kiểm thử bất biến MUST thất bại khi mã khác của máy chủ dùng khách mạng hoặc khi tệp đó gửi tới địa chỉ khác.

#### Scenario: Thêm lời gọi mạng thứ hai trong máy chủ
- **WHEN** mã mới trong máy chủ dùng khách mạng ngoài tệp tải khoá Google
- **THEN** bộ kiểm thử bất biến thất bại

#### Scenario: Tệp tải khoá gửi dữ liệu
- **WHEN** tệp tải khoá Google được sửa để gửi yêu cầu có thân hoặc tới địa chỉ khác
- **THEN** bộ kiểm thử bất biến thất bại
