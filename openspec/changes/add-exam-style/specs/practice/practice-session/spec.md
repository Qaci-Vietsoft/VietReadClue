## ADDED Requirements

### Requirement: Bài luyện chỉ có câu tự luận
Bài luyện, bài giao, câu ôn và số câu trên thẻ văn bản SHALL chỉ dùng câu tự luận đã duyệt, xếp nhận biết, thông hiểu, vận dụng, dù AI chấm bật hay tắt. Khuôn của một bài là 2 câu nhận biết, 2 câu thông hiểu, 1 câu vận dụng. Văn bản chưa đủ 5 câu MUST hiện đúng những câu đã duyệt đang có. Câu trắc nghiệm cũ MUST NOT tới học sinh, kể cả câu giáo viên từng duyệt cho văn bản riêng.

#### Scenario: AI chấm bật hay tắt
- **WHEN** văn bản có đủ 5 câu tự luận đã duyệt
- **THEN** bài luyện có 2 câu nhận biết, 2 câu thông hiểu, 1 câu vận dụng, giống nhau khi AI chấm bật và khi tắt

#### Scenario: Mới duyệt một phần
- **WHEN** văn bản chỉ có một câu thông hiểu và một câu vận dụng đã duyệt
- **THEN** bài luyện có đúng hai câu đó và thẻ văn bản ghi 2 câu

#### Scenario: Câu trắc nghiệm đã duyệt còn trong kho
- **WHEN** văn bản còn câu trắc nghiệm đã duyệt từ trước
- **THEN** học sinh không thấy câu đó trong bài luyện, bài giao hay bài xếp mức

#### Scenario: Thứ tự trong bài giao
- **WHEN** học sinh mở bài được giao và giáo viên mở bài học sinh đã nộp
- **THEN** cả hai thấy các câu theo thứ tự nhận biết, thông hiểu, vận dụng, còn đề thi giữ đúng thứ tự câu của đề

### Requirement: Danh sách bài có lời mở đầu
Danh sách văn bản SHALL trả kèm `opening` cho từng bài: câu đầu của văn xuôi, hoặc hai dòng đầu của thơ ngăn bằng ` / `, để giao diện không phải tải từng văn bản khi hiện danh sách.

#### Scenario: Thơ và văn xuôi
- **WHEN** học sinh mở danh sách bài
- **THEN** bài thơ có hai dòng đầu, bài văn xuôi có câu đầu, đúng như trong văn bản

### Requirement: Đề thật giữ nguyên câu hỏi đã công bố
Đề thật đã công bố (đề có nguồn) SHALL giữ nguyên văn câu hỏi của đề, kể cả câu trắc nghiệm nếu đề có. Quy tắc chỉ dùng tự luận chỉ áp cho nội dung ReadClue và giáo viên tự soạn.

#### Scenario: Đề thật có câu trắc nghiệm
- **WHEN** một đề thật có câu trắc nghiệm và đã được duyệt
- **THEN** học sinh làm đề thấy câu đó đúng như đề đã công bố

### Requirement: Bài đã nộp có câu trắc nghiệm vẫn đọc được
Câu trắc nghiệm rút khỏi bài luyện SHALL được giữ trong kho, không bị xoá. Bài đã nộp có câu ấy MUST còn đủ câu trả lời và điểm khi học sinh hoặc giáo viên mở lại, và lần làm đang dở có câu ấy vẫn chấm, sửa được.

#### Scenario: Nạp lại ngữ liệu sau khi bỏ trắc nghiệm
- **WHEN** lớp đã nộp bài gồm 3 câu trắc nghiệm, 2 câu tự luận và kho được nạp tệp mới không còn trắc nghiệm
- **THEN** học sinh mở bài chỉ thấy câu tự luận, còn giáo viên mở bài đã nộp vẫn thấy đủ 5 câu
