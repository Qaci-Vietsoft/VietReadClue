# Spec Delta

## MODIFIED Requirements

### Requirement: Ba loại quyền tách biệt
Hệ thống SHALL có ba loại thẻ truy cập: thẻ học sinh (cấp khi vào lớp), phiên giáo viên (cấp khi đăng nhập Google, mở các lớp của giáo viên đó), và khoá duyệt (người vận hành đặt, ít nhất 12 ký tự). Kho câu hỏi dùng chung MUST chỉ sửa được bằng khoá duyệt; phiên giáo viên không có quyền này vì ai có tài khoản Google cũng tạo được lớp. Chưa đặt khoá duyệt thì chức năng duyệt tắt. Máy chủ chỉ lưu băm của thẻ học sinh, mã phiên và khoá giáo viên cũ.

#### Scenario: Dùng khoá giáo viên để sửa kho
- **WHEN** một khoá giáo viên được gửi làm khoá duyệt
- **THEN** yêu cầu bị từ chối

#### Scenario: Chưa đặt khoá duyệt
- **WHEN** máy chủ chạy không có khoá duyệt
- **THEN** mọi yêu cầu duyệt trả lỗi bị cấm kèm lời báo chức năng chưa bật

#### Scenario: Phiên giáo viên không sửa được kho dùng chung
- **WHEN** giáo viên đã đăng nhập gửi yêu cầu sửa một câu hỏi của kho dùng chung bằng phiên của mình
- **THEN** yêu cầu bị từ chối

#### Scenario: Khoá giáo viên cũ không mở được lớp
- **WHEN** một yêu cầu xem bảng điểm chỉ kèm khoá giáo viên cũ, không có phiên giáo viên
- **THEN** yêu cầu trả lỗi chưa xác thực; khoá cũ chỉ còn dùng để nhận lớp về tài khoản

## ADDED Requirements

### Requirement: Giáo viên chỉ truy cập lớp của mình
Mọi yêu cầu của giáo viên trên một lớp (xem lớp, giao bài, bảng điểm, bài làm, xoá học sinh, đổi mã) SHALL cần phiên giáo viên hợp lệ, và lớp MUST thuộc giáo viên đó. Thiếu hoặc sai phiên trả lỗi chưa xác thực; lớp, học sinh hay bài làm của giáo viên khác trả không tìm thấy, không tiết lộ là có tồn tại.

#### Scenario: Giáo viên mở lớp của người khác
- **WHEN** giáo viên A đã đăng nhập mở bảng điểm của lớp 8C thuộc giáo viên B
- **THEN** yêu cầu trả không tìm thấy

#### Scenario: Phiên hết hạn
- **WHEN** giáo viên mở lớp của mình bằng mã phiên đã hết hạn
- **THEN** yêu cầu trả lỗi chưa xác thực và giao diện đưa giáo viên về màn đăng nhập
