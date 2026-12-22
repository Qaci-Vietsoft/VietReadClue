# practice/grading Specification

## Purpose

Chấm bài đọc hiểu: trắc nghiệm, trả lời ngắn theo rubric, và kiểm câu căn cứ học sinh tô, với góp ý gợi mở thay vì đưa đáp án mẫu.

**Mức:** P0 (T09)

## Requirements

### Requirement: Chấm trắc nghiệm
Câu trắc nghiệm SHALL được tính 1 điểm khi lựa chọn trùng đáp án, 0 điểm khi sai hoặc bỏ trống. Kết quả sau khi nộp MUST kèm đáp án đúng và giải thích.

#### Scenario: Chọn sai
- **WHEN** học sinh chọn phương án không phải đáp án
- **THEN** điểm 0, kết quả kèm đáp án đúng và lời gợi ý đọc lại câu căn cứ

### Requirement: Chấm trả lời ngắn theo từ khoá rubric
Mỗi câu trả lời ngắn có rubric gồm các ý, mỗi ý có danh sách từ khoá thay thế nhau, một gợi ý và trọng số. Một ý SHALL được tính đạt khi câu trả lời chứa trọn một từ khoá theo dãy âm tiết; so khớp MUST đúng cả khi học sinh gõ không dấu và MUST NOT khớp một phần âm tiết (ví dụ "thu" không khớp "thuyền"). Điểm là tổng trọng số ý đạt chia tổng trọng số; câu đạt khi điểm từ 0,6.

#### Scenario: Gõ không dấu
- **WHEN** rubric có ý với từ khoá "yên tĩnh" và học sinh viết "canh thu rat yen tinh"
- **THEN** ý đó được tính đạt

#### Scenario: Không khớp nhầm âm tiết
- **WHEN** rubric có từ khoá "mùa thu" và học sinh viết "con thuyền nhỏ"
- **THEN** ý đó không đạt

#### Scenario: Bỏ trống
- **WHEN** học sinh để trống câu trả lời ngắn
- **THEN** điểm 0, góp ý báo chưa viết và kèm gợi ý cho các ý

### Requirement: Góp ý gợi mở, không đưa đáp án
Góp ý cho câu trả lời ngắn SHALL lấy từ gợi ý của các ý còn thiếu (tối đa hai) hoặc nhận xét của mô hình; MUST NOT chứa đáp án mẫu. Câu trả lời đủ ý được báo đã nêu đủ ý chính.

#### Scenario: Thiếu một ý
- **WHEN** câu trả lời đạt ý 1 nhưng thiếu ý 2
- **THEN** góp ý là gợi ý của ý 2, không có câu trả lời mẫu

### Requirement: Chấm bằng mô hình khi có cấu hình
Khi máy chủ có cấu hình mô hình, câu trả lời ngắn không trống SHALL được gửi cho mô hình kèm văn bản, câu hỏi và các ý rubric (không kèm đáp án mẫu). Điểm cuối MUST không thấp hơn điểm từ khoá. Mô hình lỗi, trả sai định dạng, điểm ngoài 0–1, quá thời gian, hoặc đang bận hết chỗ thì dùng điểm từ khoá. Kết quả ghi rõ cách chấm (`rule` hoặc `model`).

#### Scenario: Mô hình trả sai định dạng
- **WHEN** mô hình trả văn bản không chứa JSON hợp lệ
- **THEN** câu được chấm theo từ khoá và ghi cách chấm là `rule`

### Requirement: Kiểm câu căn cứ
Với câu hỏi có căn cứ, hệ thống SHALL báo căn cứ đúng khi học sinh tô ít nhất một câu căn cứ, sai khi tô nhưng không trúng câu nào, và nhắc tô căn cứ khi học sinh không tô. Kiểm căn cứ không làm thay đổi điểm câu hỏi.

#### Scenario: Tô trúng một trong hai căn cứ
- **WHEN** căn cứ đúng là câu 2 và 6, học sinh tô câu 6 và câu 3
- **THEN** kết quả báo căn cứ đúng

### Requirement: Kiểm tra đầu vào khi chấm
Hệ thống SHALL từ chối bài nộp có câu hỏi không thuộc văn bản đang chấm và câu trả lời dài quá 2.000 ký tự.

#### Scenario: Câu hỏi của văn bản khác
- **WHEN** bài nộp cho văn bản A chứa mã câu hỏi của văn bản B
- **THEN** yêu cầu bị từ chối với mã lỗi 400
