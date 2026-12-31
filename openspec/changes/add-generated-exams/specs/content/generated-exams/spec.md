## Purpose

Đề Đọc hiểu mới trên tác phẩm có thật, đã công bố, ra theo cách hỏi rút từ đề thật, để học sinh gặp văn bản mới mà vẫn sát với bài thi.

## ADDED Requirements

### Requirement: Văn bản là tác phẩm đã công bố ngoài SGK
Đề mới SHALL dùng tác phẩm có thật, ghi tên tác giả và nơi công bố. Tác phẩm có tên trong danh sách loại trừ SGK hoặc đã có trong kho đề thật MUST NOT được dùng.

#### Scenario: Trùng tên bài trong SGK
- **WHEN** chạy `kiem_trung.py` với văn bản có tên trùng một bài trong danh sách loại trừ
- **THEN** script báo TRÙNG và trả mã lỗi

#### Scenario: Tên gần giống
- **WHEN** tên văn bản chỉ gần giống một bài trong SGK
- **THEN** script báo XEM LẠI để người quyết định

### Requirement: Văn bản chưa xin phép chỉ ở nội bộ
Văn bản `unverified` SHALL chỉ nạp được từ thư mục dưới `corpus/private/`. Máy chủ không bật xem trước MUST NOT trả toàn văn của đề đó.

#### Scenario: Đặt nhầm vào thư mục công khai
- **WHEN** một đề tự soạn trong `content/` dùng văn bản `unverified`
- **THEN** `seed --check` báo lỗi và không nạp

#### Scenario: Học sinh mở đề chưa có phép
- **WHEN** máy chủ không bật `READCLUE_EXAM_BANK_PREVIEW` và học sinh mở thẳng đường dẫn đề đó
- **THEN** máy chủ trả 404

### Requirement: Không chép lời hỏi của đề thật
Lệnh kiểm SHALL từ chối câu hỏi có cụm dài trùng với lời hỏi của đề thật. Cách nói chung có ở nhiều đề MUST NOT bị tính là chép.

#### Scenario: Chép nguyên câu
- **WHEN** câu hỏi mới giống nguyên một câu chỉ có ở một đề thật
- **THEN** lệnh kiểm báo lỗi, nêu số câu và đề bị trùng

### Requirement: Nhãn nói đúng phần nào do AI soạn
Đề dùng tác phẩm thật SHALL ghi tên tác giả và nói rõ câu hỏi do AI soạn. Đề MUST NOT nói bài đọc do AI soạn khi bài đọc là tác phẩm thật, và MUST NOT mang nhãn của trường hay sở nào.

#### Scenario: Đề trên truyện Nam Cao
- **WHEN** học sinh mở đề đã duyệt dùng truyện của Nam Cao
- **THEN** trang ghi "Tác phẩm của Nam Cao; câu hỏi do AI soạn, giáo viên đã duyệt."

### Requirement: Giáo viên duyệt trước khi mở
Mọi câu của đề mới SHALL ở trạng thái nháp khi nạp. Đề MUST NOT mở cho học sinh khi còn câu chưa duyệt.

#### Scenario: Vừa nạp xong
- **WHEN** nạp một đề mới
- **THEN** đề ở trạng thái chưa mở và mọi câu nằm trong hàng chờ duyệt
