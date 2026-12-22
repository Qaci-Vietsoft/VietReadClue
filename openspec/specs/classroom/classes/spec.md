# classroom/classes Specification

## Purpose

Lớp học tối thiểu: giáo viên tạo lớp không cần tài khoản, học sinh vào lớp bằng mã và biệt danh khi có phụ huynh đồng ý, giáo viên giao bài từ kho.

**Mức:** P0 (T10, T14)

## Requirements

### Requirement: Tạo lớp có mã lớp và khoá giáo viên
Giáo viên SHALL tạo lớp bằng tên (1–80 ký tự) và nhận một mã lớp 6 ký tự không chứa ký tự dễ nhầm (0, O, 1, I, L) cùng một khoá giáo viên. Máy chủ MUST chỉ lưu băm của khoá; khoá chỉ hiện một lần lúc tạo.

#### Scenario: Tạo lớp
- **WHEN** giáo viên tạo lớp "9A"
- **THEN** giáo viên nhận mã lớp 6 ký tự và khoá giáo viên, giao diện nhắc lưu khoá vì không khôi phục được

### Requirement: Vào lớp bằng mã, biệt danh và phụ huynh đồng ý
Học sinh SHALL vào lớp bằng mã lớp (không phân biệt hoa thường) và biệt danh 1–30 ký tự, duy nhất trong lớp. Yêu cầu MUST bị từ chối khi chưa xác nhận phụ huynh đồng ý, và khi biệt danh chứa từ 6 chữ số trở lên (tránh số điện thoại, số giấy tờ). Hệ thống chỉ lưu biệt danh và thời điểm đồng ý, không thu họ tên, ngày sinh, liên lạc.

#### Scenario: Chưa có phụ huynh đồng ý
- **WHEN** học sinh gửi yêu cầu vào lớp không có xác nhận đồng ý
- **THEN** yêu cầu bị từ chối với lời báo cần phụ huynh đồng ý

#### Scenario: Biệt danh trùng
- **WHEN** biệt danh đã có người dùng trong lớp
- **THEN** yêu cầu bị từ chối và học sinh được mời chọn biệt danh khác

#### Scenario: Biệt danh giống số điện thoại
- **WHEN** biệt danh là "0912345678"
- **THEN** yêu cầu bị từ chối

### Requirement: Giao bài từ kho
Giáo viên SHALL giao một văn bản trong kho cho lớp, có hoặc không có hạn nộp; giao lại cùng văn bản thì cập nhật hạn. Học sinh trong lớp thấy danh sách bài giao kèm hạn và điểm cao nhất của mình; giáo viên thấy số học sinh đã nộp mỗi bài.

#### Scenario: Học sinh xem bài giao
- **WHEN** giáo viên giao một văn bản và học sinh mở trang lớp
- **THEN** học sinh thấy bài đó ở trạng thái chưa làm; sau khi nộp thì thấy điểm cao nhất

### Requirement: Bài nộp chỉ gắn với bài giao của đúng lớp
Bài nộp kèm mã bài giao SHALL chỉ được gắn với bài giao khi bài giao thuộc lớp của học sinh và đúng văn bản; ngược lại bài vẫn được lưu nhưng không gắn bài giao.

#### Scenario: Mã bài giao của lớp khác
- **WHEN** học sinh nộp bài kèm mã bài giao của một lớp khác
- **THEN** bài làm không được tính là đã nộp cho bài giao đó
