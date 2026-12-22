# practice/practice-session Specification

## Purpose

Một lượt luyện đọc hiểu: học sinh đọc văn bản, trả lời câu hỏi theo 3 mức, tô câu căn cứ cho từng câu trả lời, nộp bài và xem lại kết quả cùng căn cứ đúng.

**Mức:** P0 (T07, T08)

## Requirements

### Requirement: Bài luyện gồm văn bản và câu hỏi đã duyệt
Bài luyện SHALL hiện văn bản (chia đơn vị tô căn cứ, giữ đoạn/khổ) cùng các câu hỏi đã duyệt của văn bản, mỗi câu ghi kỹ năng (nhận biết, thông hiểu, vận dụng) và loại (trắc nghiệm hoặc trả lời ngắn). Bài luyện MUST NOT chứa đáp án, rubric hay căn cứ trước khi nộp.

#### Scenario: Mở bài luyện
- **WHEN** học sinh mở một văn bản trong thư viện
- **THEN** học sinh thấy văn bản và các câu hỏi, không thấy đáp án hay câu căn cứ

### Requirement: Tô câu căn cứ cho từng câu hỏi
Học sinh SHALL chọn một câu hỏi rồi bấm vào các câu trong văn bản để tô hoặc bỏ tô làm căn cứ cho câu đó; mỗi câu hỏi giữ danh sách căn cứ riêng. Thao tác tô MUST dùng được bằng bàn phím (Enter hoặc phím cách).

#### Scenario: Căn cứ gắn theo câu hỏi đang chọn
- **WHEN** học sinh tô câu 2 khi đang ở câu hỏi 1, rồi chuyển sang câu hỏi 3 và tô câu 5
- **THEN** câu hỏi 1 có căn cứ [2], câu hỏi 3 có căn cứ [5]

### Requirement: Nộp bài và xem kết quả
Học sinh SHALL nộp bài khi đã trả lời ít nhất một câu. Sau khi nộp, mỗi câu hiện kết quả (đúng/chưa đúng với trắc nghiệm; đạt, đạt một phần, cần sửa với trả lời ngắn), góp ý, và khi chọn câu đó thì căn cứ đúng được tô nổi bật trong văn bản cạnh câu học sinh đã tô. Câu trắc nghiệm hiện đáp án đúng và giải thích; câu trả lời ngắn chỉ hiện giải thích khi đạt từ 60%.

#### Scenario: Chưa trả lời câu nào
- **WHEN** học sinh chưa chọn đáp án hay viết câu trả lời nào
- **THEN** nút nộp bài bị vô hiệu

#### Scenario: Xem căn cứ đúng sau khi nộp
- **WHEN** học sinh đã nộp và chọn một câu hỏi
- **THEN** văn bản tô nổi bật các câu căn cứ đúng và đánh dấu các câu học sinh đã tô cho câu đó

### Requirement: Bài giao của lớp gửi kết quả cho giáo viên
Khi học sinh làm bài từ danh sách bài giao của lớp, bài nộp SHALL được ghi lại cho giáo viên; giao diện MUST báo rằng kết quả sẽ gửi cho giáo viên. Luyện tự do MUST NOT ghi bài làm lên máy chủ.

#### Scenario: Luyện tự do không lưu trên máy chủ
- **WHEN** học sinh chưa vào lớp nộp một bài luyện
- **THEN** máy chủ chấm và trả kết quả nhưng không lưu bài làm
