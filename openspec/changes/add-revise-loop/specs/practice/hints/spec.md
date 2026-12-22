## Purpose

Gợi ý từng bước để học sinh tự tìm ra ý còn thiếu trong văn bản, đi từ chỉ chỗ cần đọc lại tới câu hỏi gợi mở rồi tới câu căn cứ, mà không bao giờ đưa đáp án.

**Mức:** P0 (T26)

## ADDED Requirements

### Requirement: Ba bậc gợi ý mở theo thứ tự
Mỗi câu chờ sửa SHALL có gợi ý theo bậc: bậc 1 chỉ đoạn cần đọc lại, bậc 2 đặt một câu hỏi gợi mở dựa trên bản nháp hiện tại, bậc 3 tô câu căn cứ. Giao diện MUST mở bậc sau chỉ khi học sinh đã xem bậc trước. Câu trắc nghiệm chỉ có bậc 1 và bậc 3. Gợi ý chỉ có sau lần nộp đầu, cho câu chờ sửa.

#### Scenario: Mở bậc theo thứ tự
- **WHEN** học sinh mới xem gợi ý bậc 1 của một câu trả lời ngắn
- **THEN** nút bậc 2 dùng được, nút bậc 3 chưa dùng được

#### Scenario: Chưa nộp lần đầu
- **WHEN** học sinh xin gợi ý cho một câu trước khi nộp bài
- **THEN** yêu cầu bị từ chối và giao diện không có nút gợi ý

#### Scenario: Câu trắc nghiệm
- **WHEN** học sinh xin gợi ý bậc 2 cho câu trắc nghiệm
- **THEN** yêu cầu bị từ chối với mã 400 và giao diện chuyển thẳng từ bậc 1 sang bậc 3

### Requirement: Bậc 1 chỉ đoạn cần đọc lại
Gợi ý bậc 1 SHALL cho biết đoạn (văn xuôi) hoặc khổ (thơ) chứa câu căn cứ đầu tiên, không chỉ ra câu cụ thể; giao diện cuộn tới và viền nhẹ đoạn đó. Câu hỏi không gắn căn cứ thì bậc 1 nhắc đọc lại cả bài và bậc 3 không có.

#### Scenario: Câu căn cứ ở đoạn 2
- **WHEN** câu căn cứ đầu tiên của câu hỏi nằm ở đoạn 2
- **THEN** gợi ý bậc 1 trả về đoạn 2 và không chứa số câu căn cứ

### Requirement: Bậc 2 là câu hỏi gợi mở dựa trên bản nháp
Gợi ý bậc 2 SHALL là một câu hỏi ngắn nhắm vào một ý còn thiếu, dựa trên bản nháp học sinh đang viết. Khi mô hình dùng được, câu hỏi do mô hình soạn qua cửa gọi mô hình chung (bản nháp được che định danh); khi mô hình không dùng được, bản nháp trống hoặc câu mô hình trả bị loại, gợi ý là gợi ý soạn sẵn của ý còn thiếu đầu tiên. Kết quả ghi cách tạo gợi ý.

#### Scenario: Mô hình soạn câu hỏi gợi mở
- **WHEN** bản nháp thiếu ý về âm thanh và mô hình dùng được
- **THEN** gợi ý bậc 2 là một câu hỏi kết thúc bằng dấu hỏi và cách tạo là `model`

#### Scenario: Hết trần ngày
- **WHEN** trần lời gọi mô hình trong ngày đã hết
- **THEN** gợi ý bậc 2 là gợi ý soạn sẵn của ý còn thiếu đầu tiên, cách tạo là `rule`, kèm lý do dự phòng

### Requirement: Bậc 3 tô câu căn cứ
Gợi ý bậc 3 SHALL trả về các câu căn cứ của câu hỏi để giao diện tô bằng kiểu riêng, khác kiểu tô của học sinh và kiểu căn cứ đúng sau khi chốt. Bậc 3 MUST NOT kèm đáp án đúng, giải thích hay nội dung ý rubric.

#### Scenario: Xem câu căn cứ
- **WHEN** học sinh xin gợi ý bậc 3 cho câu có căn cứ là câu 2 và câu 6
- **THEN** giao diện tô câu 2 và câu 6 bằng kiểu gợi ý, câu hỏi vẫn ở trạng thái chờ sửa

### Requirement: Không bậc nào đưa đáp án
Không gợi ý nào SHALL chứa đáp án trắc nghiệm, giải thích chung, đáp án mẫu, nội dung ý rubric hay từ khoá của ý còn thiếu. Câu do mô hình soạn MUST bị loại và thay bằng gợi ý soạn sẵn khi chứa trọn từ khoá của một ý còn thiếu (so sánh bỏ dấu theo âm tiết), không có dấu hỏi, hoặc dài quá 200 ký tự.

#### Scenario: Mô hình lộ từ khoá
- **WHEN** ý còn thiếu có từ khoá "hy sinh" và mô hình trả "Mẹ đã hy sinh điều gì cho em?"
- **THEN** gợi ý trả về là gợi ý soạn sẵn của ý đó, cách tạo là `rule`

### Requirement: Gợi ý tuân theo giới hạn mô hình và quyền riêng tư
Lời gọi mô hình cho gợi ý SHALL tính vào trần ngày, giới hạn theo người gửi và giới hạn đồng thời như lời gọi chấm. Máy chủ MUST NOT lưu bản nháp gửi kèm yêu cầu gợi ý. Với bài giao của lớp, máy chủ chỉ ghi bậc gợi ý cao nhất học sinh đã xem cho từng câu; với tự luyện không ghi gì.

#### Scenario: Học sinh trong lớp xem đến bậc 2
- **WHEN** học sinh trong lớp xem gợi ý bậc 1 rồi bậc 2 cho câu 3
- **THEN** bài nộp ghi bậc gợi ý cao nhất của câu 3 là 2 và không lưu bản nháp
