## Purpose

Làm quen ba bước khi học sinh mở ReadClue lần đầu (chọn lớp, chọn mục tiêu và số phút mỗi ngày, xếp mức) để gợi ý và nhiệm vụ hằng ngày vừa sức ngay từ đầu, mà không cần tài khoản hay thông tin cá nhân.

**Mức:** P0 (T34)

## ADDED Requirements

### Requirement: Làm quen ba bước khi mở lần đầu
Khi trên máy chưa có hồ sơ làm quen và chưa có bài nào, trang chủ SHALL đưa học sinh vào ba bước theo thứ tự: chọn lớp 6, 7, 8 hoặc 9; chọn mục tiêu "ôn thi vào 10" hoặc "luyện mỗi ngày" cùng số phút mỗi ngày (10, 15, 20 hoặc 30); rồi làm bài xếp mức hoặc để sau. Mục tiêu mặc định là ôn thi vào 10 với lớp 9, luyện mỗi ngày với lớp 6–8; số phút mặc định là 15.

#### Scenario: Mở app lần đầu
- **WHEN** học sinh mở trang chủ trên máy chưa có tiến độ nào
- **THEN** bước 1 "Em đang học lớp mấy?" hiện ra trước mọi nội dung khác

#### Scenario: Mặc định theo lớp
- **WHEN** học sinh chọn lớp 9 ở bước 1
- **THEN** bước 2 chọn sẵn "ôn thi vào 10" và 15 phút, học sinh đổi được trước khi sang bước 3

#### Scenario: Đã có tiến độ từ bản cũ
- **WHEN** máy đã có mức đọc và bài đã làm nhưng chưa có hồ sơ làm quen
- **THEN** học sinh không bị đưa vào ba bước; trang chủ hiện một thẻ đóng được mời chọn lớp và mục tiêu, và bước xếp mức được bỏ

### Requirement: Bỏ qua được mọi bước
Mỗi bước SHALL có lựa chọn "Để sau". Bỏ qua MUST NOT chặn việc luyện: lớp chưa chọn thì gợi ý dùng mức chung như hiện nay, mục tiêu và số phút nhận giá trị mặc định. Đã hoàn thành hoặc bỏ qua thì ba bước không tự hiện lại; học sinh mở lại được từ trang tiến độ.

#### Scenario: Bỏ qua cả ba bước
- **WHEN** học sinh bấm "Để sau" ở bước 1
- **THEN** học sinh về trang chủ có nhiệm vụ hôm nay với 15 phút, và lần mở sau không bị hỏi lại

#### Scenario: Để sau bài xếp mức
- **WHEN** học sinh chọn lớp 8, chọn mục tiêu rồi bấm "Để sau" ở bước xếp mức
- **THEN** hồ sơ được lưu, mức đọc vẫn trống và gợi ý dùng mức mặc định của lớp 8

### Requirement: Hồ sơ làm quen chỉ lưu trên máy
Lớp, mục tiêu, số phút và số ngày mục tiêu tuần SHALL lưu trong trình duyệt cùng tiến độ và MUST NOT gửi lên máy chủ. Ba bước MUST NOT hỏi tên, tuổi, trường hay thông tin liên lạc. Học sinh đổi được từng mục ở trang tiến độ; xoá toàn bộ tiến độ xoá luôn hồ sơ làm quen. Trình duyệt chặn lưu thì học sinh vẫn luyện được.

#### Scenario: Không có yêu cầu mạng chứa hồ sơ
- **WHEN** học sinh hoàn thành ba bước
- **THEN** không yêu cầu nào gửi tới máy chủ chứa lớp, mục tiêu hay số phút đã chọn

#### Scenario: Xoá tiến độ
- **WHEN** học sinh xoá toàn bộ tiến độ trên trang tiến độ
- **THEN** lần mở trang chủ tiếp theo hiện lại bước 1 của làm quen

#### Scenario: Trình duyệt chặn lưu
- **WHEN** trình duyệt từ chối ghi bộ nhớ cục bộ trong lúc làm quen
- **THEN** học sinh vẫn đi hết ba bước và luyện được trong phiên đó
