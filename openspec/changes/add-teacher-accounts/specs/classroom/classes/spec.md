# Spec Delta

## ADDED Requirements

### Requirement: Tạo lớp gắn với tài khoản giáo viên
Giáo viên đã đăng nhập SHALL tạo lớp bằng tên (1–80 ký tự) và nhận một mã lớp 6 ký tự không chứa ký tự dễ nhầm (0, O, 1, I, L). Lớp MUST thuộc tài khoản giáo viên đã tạo; lớp mới không có khoá giáo viên. Yêu cầu tạo lớp không có phiên giáo viên bị từ chối là chưa xác thực.

#### Scenario: Tạo lớp khi đã đăng nhập
- **WHEN** giáo viên đã đăng nhập tạo lớp "9A"
- **THEN** giáo viên nhận mã lớp 6 ký tự, lớp 9A xuất hiện trong danh sách lớp của giáo viên, không có khoá nào hiện ra

#### Scenario: Tạo lớp không đăng nhập
- **WHEN** một yêu cầu tạo lớp không kèm phiên giáo viên
- **THEN** yêu cầu trả lỗi chưa xác thực và không lớp nào được tạo

### Requirement: Link mời và mã QR vào lớp
Giáo viên SHALL thấy cho mỗi lớp một link vào lớp chứa mã lớp và mã QR của link đó, tạo ngay trên trình duyệt. Giáo viên SHALL đổi được mã lớp; link, QR và mã cũ MUST hết hiệu lực ngay, học sinh đã vào lớp không bị ảnh hưởng. Trang mở từ link chỉ hiện tên lớp, không hiện thông tin giáo viên hay học sinh.

#### Scenario: Đổi mã khi link bị lộ
- **WHEN** giáo viên đổi mã lớp 9A rồi một người mở link cũ
- **THEN** trang báo link không còn hiệu lực, còn học sinh đã trong lớp vẫn thấy bài giao

#### Scenario: Mở link hợp lệ
- **WHEN** học sinh quét mã QR của lớp 9A
- **THEN** trang vào lớp hiện tên "9A" với mã lớp đã điền sẵn, chỉ còn ô biệt danh và xác nhận phụ huynh đồng ý

### Requirement: Giáo viên xoá học sinh khỏi lớp
Giáo viên SHALL xoá một học sinh khỏi lớp của mình sau khi xác nhận. Máy chủ MUST xoá cùng lúc biệt danh, thẻ học sinh và mọi bài làm của em đó trong lớp; bảng điểm và số bài đã nộp không còn tính em đó. Thiết bị của học sinh bị xoá nhận lời báo không còn trong lớp; tiến độ tự luyện trên máy không bị xoá.

#### Scenario: Xoá học sinh đã có bài làm
- **WHEN** giáo viên xoá học sinh "Mèo" đã nộp 3 bài trong lớp 9A
- **THEN** 3 bài làm của "Mèo" không còn trên máy chủ, bảng điểm lớp không còn hàng "Mèo"

#### Scenario: Học sinh bị xoá mở lại trang lớp
- **WHEN** thiết bị của học sinh đã bị xoá gọi lại trang lớp bằng thẻ cũ
- **THEN** yêu cầu trả lỗi chưa xác thực và giao diện báo em không còn trong lớp, mời vào lại bằng link mới

#### Scenario: Xoá học sinh của lớp khác
- **WHEN** giáo viên lớp 9B gửi yêu cầu xoá một học sinh của lớp 9A
- **THEN** yêu cầu trả không tìm thấy và không dữ liệu nào bị xoá

## MODIFIED Requirements

### Requirement: Vào lớp bằng mã, biệt danh và phụ huynh đồng ý
Học sinh SHALL vào lớp bằng link hoặc mã QR do giáo viên chia sẻ (mã lớp điền sẵn) hoặc gõ mã lớp (không phân biệt hoa thường), cùng biệt danh 1–30 ký tự, duy nhất trong lớp. Yêu cầu MUST bị từ chối khi chưa xác nhận phụ huynh đồng ý, và khi biệt danh chứa từ 6 chữ số trở lên (tránh số điện thoại, số giấy tờ). Hệ thống chỉ lưu biệt danh và thời điểm đồng ý, không thu họ tên, ngày sinh, liên lạc.

#### Scenario: Chưa có phụ huynh đồng ý
- **WHEN** học sinh gửi yêu cầu vào lớp không có xác nhận đồng ý
- **THEN** yêu cầu bị từ chối với lời báo cần phụ huynh đồng ý

#### Scenario: Biệt danh trùng
- **WHEN** biệt danh đã có người dùng trong lớp
- **THEN** yêu cầu bị từ chối và học sinh được mời chọn biệt danh khác

#### Scenario: Biệt danh giống số điện thoại
- **WHEN** biệt danh là "0912345678"
- **THEN** yêu cầu bị từ chối

#### Scenario: Vào lớp từ link
- **WHEN** học sinh mở link vào lớp, nhập biệt danh "Mèo" và xác nhận phụ huynh đồng ý
- **THEN** học sinh vào lớp mà không phải gõ mã lớp

## REMOVED Requirements

### Requirement: Tạo lớp có mã lớp và khoá giáo viên
**Reason**: Lớp nay thuộc tài khoản giáo viên đăng nhập Google; khoá chép tay dễ mất và mỗi khoá chỉ mở một lớp.
**Migration**: Lớp mới tạo theo requirement "Tạo lớp gắn với tài khoản giáo viên". Lớp tạo bằng khoá cũ được nhận về tài khoản theo requirement "Nhận lớp cũ về tài khoản bằng khoá giáo viên" của `platform/teacher-accounts`; khoá hết hiệu lực sau khi nhận.
