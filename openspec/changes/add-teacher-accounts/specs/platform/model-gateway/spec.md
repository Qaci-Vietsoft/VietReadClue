## MODIFIED Requirements

### Requirement: Mọi văn bản gửi mô hình qua lớp che định danh
Mọi lời gọi mô hình SHALL đi qua một cửa duy nhất, che định danh cá nhân tiếng Việt (họ tên, số điện thoại, căn cước, thư điện tử…) trước khi gửi và khôi phục chỗ giữ trong câu trả lời. Khi bước che lỗi, MUST không byte nào được gửi đi. Ngoài cửa này, máy chủ chỉ được mở đúng một kết nối mạng ra ngoài là tải khoá công khai của nhà cung cấp đăng nhập, không mang dữ liệu người dùng (xem `platform/teacher-accounts`).

#### Scenario: Câu trả lời của học sinh có số điện thoại
- **WHEN** học sinh viết số điện thoại trong câu trả lời ngắn và câu đó được gửi chấm bằng mô hình
- **THEN** mô hình chỉ nhận chỗ giữ thay cho số điện thoại

#### Scenario: Thêm đường gọi mô hình thứ hai
- **WHEN** mã mới gọi mô hình không qua cửa chung
- **THEN** bộ kiểm thử bất biến thất bại
