## MODIFIED Requirements

### Requirement: Mô hình là tuỳ chọn và có giới hạn tải
Máy chủ SHALL chạy đủ chức năng khi không cấu hình mô hình (chấm theo từ khoá, tắt AI soạn nháp). Khi có mô hình (chuẩn OpenAI, cấu hình bằng địa chỉ, tên mô hình, khoá), số lời gọi đồng thời phục vụ học sinh (chấm, gợi ý) MUST bị giới hạn; khi hết chỗ thì dùng đường dự phòng không cần mô hình thay vì chờ. Mỗi lời gọi có thời hạn.

#### Scenario: Nhiều học sinh nộp cùng lúc
- **WHEN** số bài chờ chấm bằng mô hình vượt giới hạn đồng thời
- **THEN** các bài vượt giới hạn được chấm theo từ khoá ngay

#### Scenario: Dùng dịch vụ mô hình ngoài có khoá
- **WHEN** người vận hành đặt địa chỉ cổng chuẩn OpenAI của Gemini, tên mô hình và khoá
- **THEN** máy chủ gọi được mô hình mà không cần đổi mã

## ADDED Requirements

### Requirement: Hai chế độ mô hình
Người vận hành SHALL chọn nơi chạy mô hình bằng cấu hình, không đổi mã: mô hình tự chạy (`local`) hoặc dịch vụ của một hãng (`provider`). Cả hai MUST đi qua cùng lớp che định danh và cùng cách tính điểm. Khoá của một hãng MUST chỉ gửi tới địa chỉ của hãng đó. Đặt chế độ mà cấu hình thiếu hoặc sai thì máy chủ MUST dừng khi khởi động và nêu tên phần thiếu.

#### Scenario: Không đặt chế độ
- **WHEN** cấu hình cũ chỉ có địa chỉ, tên mô hình và khoá
- **THEN** máy chủ gọi mô hình như trước khi có hai chế độ

#### Scenario: Đổi hãng khi còn địa chỉ cũ
- **WHEN** cấu hình chọn hãng Claude nhưng địa chỉ Gemini của lần trước vẫn còn
- **THEN** khoá và văn bản đã che chỉ được gửi tới địa chỉ của Claude

#### Scenario: Thiếu khoá
- **WHEN** chế độ là `provider`, hãng là GPT và chưa đặt khoá
- **THEN** máy chủ không khởi động và lời báo nêu tên biến còn thiếu

#### Scenario: Mô hình không nhận trường tuỳ chọn
- **WHEN** dịch vụ trả HTTP 400 cho yêu cầu có trường tuỳ chọn
- **THEN** máy chủ gửi lại đúng một lần không có các trường đó

### Requirement: Trần số lời gọi mô hình mỗi ngày
Máy chủ SHALL đếm mọi lời gọi mô hình thực sự gửi đi trong một ngày theo giờ Việt Nam và MUST NOT gửi thêm khi đã chạm trần do người vận hành đặt; khi đó việc cần mô hình dùng đường dự phòng. Kết quả lấy lại từ bộ nhớ tạm không tính vào trần. Bộ đếm dùng chung cho mọi bản chạy của máy chủ và chỉ lưu số đếm theo ngày.

#### Scenario: Chạm trần
- **WHEN** trần là 500 và hôm nay đã có 500 lời gọi
- **THEN** lời gọi thứ 501 không được gửi và bài được chấm theo từ khoá

#### Scenario: Sang ngày mới
- **WHEN** hôm qua đã chạm trần và đồng hồ qua 0 giờ theo giờ Việt Nam
- **THEN** lời gọi đầu tiên hôm nay được gửi bình thường

### Requirement: Giới hạn lời gọi mô hình theo người gửi
Máy chủ SHALL giới hạn số lời gọi mô hình mỗi phút cho từng người gửi: học sinh trong lớp tính theo thẻ học sinh, người tự luyện tính theo địa chỉ IP; IP do cổng web chuyển tiếp chỉ được tin khi kèm khoá cổng hợp lệ, không thì dùng địa chỉ kết nối. Vượt giới hạn thì dùng đường dự phòng ngay. Địa chỉ IP MUST chỉ nằm trong bộ nhớ để đếm, không ghi vào cơ sở dữ liệu hay nhật ký.

#### Scenario: Gửi dồn từ một địa chỉ
- **WHEN** giới hạn là 20 lời gọi mỗi phút và một địa chỉ IP tự luyện gửi lời gọi thứ 21 trong cùng phút
- **THEN** lời gọi đó được chấm theo từ khoá với lý do gửi quá nhanh

#### Scenario: Cả lớp chung một mạng
- **WHEN** 30 học sinh trong lớp cùng nộp bài từ một địa chỉ IP của trường
- **THEN** mỗi học sinh được tính riêng theo thẻ của mình, không chung một giới hạn

#### Scenario: Header IP giả mạo
- **WHEN** một yêu cầu gửi thẳng tới máy chủ kèm header IP người dùng nhưng thiếu hoặc sai khoá cổng web
- **THEN** giới hạn tính theo địa chỉ kết nối thực, không theo IP trong header

### Requirement: Phân biệt hết lượt gọi với lỗi mô hình
Khi một việc cần mô hình không có đường dự phòng (như AI soạn nháp câu hỏi), lỗi trả về SHALL có mã riêng để giao diện báo đúng lý do: `het_tran_ngay` (HTTP 429) khi chạm trần ngày, `qua_nhanh` (HTTP 429) khi vượt giới hạn người gửi, `loi_mo_hinh` (HTTP 502) khi mô hình lỗi, quá giờ hoặc trả sai định dạng, và HTTP 503 khi chưa cấu hình mô hình. Lời báo MUST bằng tiếng Việt và không chứa văn bản đã gửi.

#### Scenario: Soạn nháp khi hết trần
- **WHEN** trần ngày đã hết và người duyệt nhờ AI soạn nháp câu hỏi
- **THEN** yêu cầu bị từ chối với HTTP 429, mã `het_tran_ngay` và lời báo đã hết lượt gọi mô hình hôm nay

#### Scenario: Mô hình quá giờ khi soạn nháp
- **WHEN** mô hình không trả lời trong thời hạn khi người duyệt nhờ AI soạn nháp
- **THEN** yêu cầu bị từ chối với HTTP 502 và mã `loi_mo_hinh`, khác với mã hết trần
