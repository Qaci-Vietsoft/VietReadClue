# platform/model-gateway Specification

## Purpose

Một đường duy nhất để gọi mô hình ngôn ngữ, bảo đảm không văn bản nào của học sinh hay giáo viên tới mô hình mà chưa qua lớp che định danh.

**Mức:** P0 (T09, T05)

## Requirements

### Requirement: Mọi văn bản gửi mô hình qua lớp che định danh
Mọi lời gọi mô hình SHALL đi qua một cửa duy nhất, che định danh cá nhân tiếng Việt (họ tên, số điện thoại, căn cước, thư điện tử…) trước khi gửi và khôi phục chỗ giữ trong câu trả lời. Khi bước che lỗi, MUST không byte nào được gửi đi. Không thành phần nào khác của máy chủ được mở kết nối mạng ra ngoài.

#### Scenario: Câu trả lời của học sinh có số điện thoại
- **WHEN** học sinh viết số điện thoại trong câu trả lời ngắn và câu đó được gửi chấm bằng mô hình
- **THEN** mô hình chỉ nhận chỗ giữ thay cho số điện thoại

#### Scenario: Thêm đường gọi mô hình thứ hai
- **WHEN** mã mới gọi mô hình không qua cửa chung
- **THEN** bộ kiểm thử bất biến thất bại

### Requirement: Mô hình là tuỳ chọn và có giới hạn tải
Máy chủ SHALL chạy đủ chức năng khi không cấu hình mô hình (chấm theo từ khoá, tắt AI soạn nháp). Khi có mô hình (chuẩn OpenAI, cấu hình bằng địa chỉ, tên mô hình, khoá), số lời gọi chấm đồng thời MUST bị giới hạn; khi hết chỗ thì chấm theo từ khoá thay vì chờ. Mỗi lời gọi có thời hạn.

#### Scenario: Nhiều học sinh nộp cùng lúc
- **WHEN** số bài chờ chấm bằng mô hình vượt giới hạn đồng thời
- **THEN** các bài vượt giới hạn được chấm theo từ khoá ngay
