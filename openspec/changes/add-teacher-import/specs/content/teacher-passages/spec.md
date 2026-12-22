# Spec Delta

## Purpose

Cho giáo viên đưa văn bản của chính mình vào ReadClue, nhờ AI soạn câu hỏi, duyệt rồi giao cho lớp, trong khi văn bản đó vẫn thuộc riêng giáo viên và không vào kho chung.

**Mức:** P0 (T32)

## ADDED Requirements

### Requirement: Giáo viên nhập văn bản bằng dán chữ hoặc PDF có lớp chữ
Giáo viên đã đăng nhập SHALL tạo văn bản riêng bằng cách dán chữ hoặc chọn tệp PDF có lớp chữ, kèm tiêu đề, thể loại, lớp 6–9 và xác nhận được dùng văn bản trong lớp mình. Nội dung MUST dài 50–6.000 ký tự. Hệ thống tính mức độ khó và chia đơn vị tô căn cứ như văn bản kho chung. Chỉ phần chữ được gửi lên máy chủ, không gửi tệp PDF.

#### Scenario: Dán văn bản
- **WHEN** giáo viên dán một bài nghị luận 1.200 ký tự, chọn thể loại nghị luận, lớp 9 và xác nhận quyền dùng
- **THEN** văn bản được tạo với mức độ khó 1–10 và danh sách câu để tô căn cứ

#### Scenario: PDF không có lớp chữ
- **WHEN** giáo viên chọn một PDF chỉ gồm ảnh chụp, không tách được chữ
- **THEN** giao diện báo PDF không có lớp chữ, mời dán chữ, và không gửi gì lên máy chủ

#### Scenario: Chưa xác nhận quyền dùng
- **WHEN** giáo viên gửi văn bản mà không xác nhận được dùng trong lớp mình
- **THEN** yêu cầu bị từ chối với lời báo rõ

### Requirement: Văn bản riêng chỉ chủ và lớp được giao thấy
Văn bản riêng SHALL NOT xuất hiện trong thư viện, bài xếp mức, hàng duyệt bằng khoá duyệt hay danh sách văn bản của giáo viên khác. Chỉ giáo viên sở hữu và học sinh thuộc lớp đã được giao văn bản đó mở, nộp và kiểm đáp án được; mọi người khác nhận không tìm thấy.

#### Scenario: Học sinh ngoài lớp mở văn bản riêng
- **WHEN** một người không có thẻ học sinh của lớp được giao mở mã văn bản riêng
- **THEN** yêu cầu trả không tìm thấy, kể cả khi họ biết mã văn bản hay mã câu hỏi

#### Scenario: Thư viện không có văn bản riêng
- **WHEN** học sinh tự luyện xem thư viện sau khi giáo viên đã nhập và duyệt một văn bản riêng
- **THEN** văn bản riêng không có trong danh sách

#### Scenario: Học sinh trong lớp làm bài giao
- **WHEN** học sinh lớp 9A mở bài giao là văn bản riêng của giáo viên lớp mình
- **THEN** học sinh thấy văn bản và câu hỏi đã duyệt, không thấy đáp án, nộp và được chấm như bài giao từ kho

### Requirement: AI soạn câu hỏi ngay khi nhập văn bản
Khi văn bản riêng được tạo và máy chủ có cấu hình mô hình, hệ thống SHALL nhờ AI soạn 5 câu theo 3 mức nhận biết, thông hiểu, vận dụng, câu trả lời ngắn có rubric từng ý, mọi câu có căn cứ. Văn bản MUST đi qua lớp che định danh trước khi tới mô hình. Câu soạn ra ở trạng thái nháp. Không có mô hình, mô hình lỗi hay hết trần lượt gọi thì văn bản vẫn được lưu và giao diện báo rõ lý do.

#### Scenario: Soạn thành công
- **WHEN** giáo viên nhập văn bản và mô hình trả về 5 câu hợp lệ
- **THEN** màn duyệt của văn bản hiện 5 câu nháp, học sinh chưa thấy câu nào

#### Scenario: Văn bản có số điện thoại
- **WHEN** văn bản giáo viên dán có một số điện thoại
- **THEN** mô hình chỉ nhận chỗ giữ thay cho số điện thoại

#### Scenario: Hết trần lượt gọi mô hình
- **WHEN** máy chủ đã hết trần lượt gọi mô hình trong ngày lúc giáo viên nhập văn bản
- **THEN** văn bản được lưu, không có câu nháp nào, giao diện báo AI tạm hết lượt và mời giáo viên tự thêm câu

### Requirement: Giao văn bản riêng cho lớp của mình
Giáo viên SHALL giao văn bản riêng của mình cho một hoặc nhiều lớp của mình, có hoặc không có hạn nộp, như giao bài từ kho. Văn bản MUST có ít nhất một câu đã duyệt mới giao được. Giáo viên MUST NOT giao văn bản riêng của giáo viên khác.

#### Scenario: Chưa có câu đã duyệt
- **WHEN** giáo viên giao văn bản riêng mà mọi câu còn ở trạng thái nháp
- **THEN** yêu cầu bị từ chối với lời báo cần duyệt ít nhất một câu

#### Scenario: Giao văn bản của người khác
- **WHEN** giáo viên A gửi yêu cầu giao văn bản riêng của giáo viên B cho lớp của A
- **THEN** yêu cầu trả không tìm thấy

### Requirement: Giáo viên xem và xoá văn bản riêng
Giáo viên SHALL xem danh sách văn bản riêng của mình kèm số câu theo trạng thái, các lớp đã giao và thời gian từ dán đến giao. Giáo viên SHALL xoá văn bản chưa có bài nộp nào; xoá thì mất luôn câu hỏi và bài giao của văn bản. Văn bản đã có bài nộp MUST NOT bị xoá, giao diện báo lý do.

#### Scenario: Xoá văn bản đã có bài nộp
- **WHEN** giáo viên xoá văn bản riêng mà một học sinh đã nộp bài
- **THEN** yêu cầu bị từ chối và văn bản, bài nộp còn nguyên

### Requirement: Ghi mốc thời gian từ dán văn bản đến giao bài
Hệ thống SHALL ghi cho mỗi văn bản riêng mốc giáo viên bắt đầu dán hoặc chọn tệp và mốc giao lần đầu cho một lớp, để tính phút soạn đến giao (chỉ số E1). Mốc bắt đầu do trình duyệt gửi MUST không ở tương lai và không sớm hơn 24 giờ, sai thì bỏ trống. Các mốc này không chứa nội dung văn bản hay bài làm.

#### Scenario: Dán lúc 8:00, giao lúc 8:12
- **WHEN** giáo viên dán văn bản lúc 8:00, duyệt câu và giao cho lớp 9A lúc 8:12
- **THEN** danh sách văn bản của giáo viên ghi thời gian soạn đến giao là 12 phút

#### Scenario: Mốc bắt đầu không hợp lệ
- **WHEN** trình duyệt gửi mốc bắt đầu sớm hơn 2 ngày
- **THEN** văn bản vẫn được tạo, mốc bắt đầu để trống và thời gian soạn đến giao hiện "chưa đo được"
