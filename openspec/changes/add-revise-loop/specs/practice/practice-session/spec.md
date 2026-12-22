## MODIFIED Requirements

### Requirement: Bài luyện gồm văn bản và câu hỏi đã duyệt
Bài luyện SHALL hiện văn bản trước (chia đơn vị tô căn cứ, giữ đoạn/khổ); các câu hỏi đã duyệt của văn bản chỉ hiện sau khi học sinh bấm "Đã đọc xong", và văn bản vẫn nhìn thấy khi làm bài. Mỗi câu ghi kỹ năng (nhận biết, thông hiểu, vận dụng) và loại (trắc nghiệm hoặc trả lời ngắn). Bài luyện MUST NOT chứa đáp án, rubric hay căn cứ trước khi nộp.

#### Scenario: Mở bài luyện
- **WHEN** học sinh mở một văn bản trong thư viện
- **THEN** học sinh thấy văn bản và nút "Đã đọc xong", chưa thấy câu hỏi, và không thấy đáp án hay câu căn cứ

#### Scenario: Đọc xong thì hiện câu hỏi
- **WHEN** học sinh bấm "Đã đọc xong"
- **THEN** các câu hỏi hiện ra và văn bản vẫn nằm trên màn hình

### Requirement: Tô câu căn cứ cho từng câu hỏi
Học sinh SHALL chọn một câu hỏi rồi tô một hay nhiều cụm từ bất kỳ trong văn bản làm căn cứ cho câu đó, và bỏ tô được; mỗi câu hỏi giữ danh sách cụm riêng, mỗi cụm ghi số câu, vị trí ký tự trong câu và trích dẫn. Cụm vắt qua nhiều câu được tách thành một cụm cho mỗi câu. Thao tác tô MUST dùng được bằng bàn phím: Enter hoặc phím cách trên một câu tô hoặc bỏ tô cả câu đó.

#### Scenario: Căn cứ gắn theo câu hỏi đang chọn
- **WHEN** học sinh tô cụm "chiếc áo len" trong câu 2 khi đang ở câu hỏi 1, rồi chuyển sang câu hỏi 3 và tô câu 5 bằng bàn phím
- **THEN** câu hỏi 1 có một cụm thuộc câu 2, câu hỏi 3 có một cụm là cả câu 5

#### Scenario: Cụm vắt qua hai câu
- **WHEN** học sinh tô một đoạn bắt đầu ở cuối câu 3 và kết thúc ở đầu câu 4
- **THEN** câu hỏi đang chọn có hai cụm, một thuộc câu 3 và một thuộc câu 4

### Requirement: Nộp bài và xem kết quả
Học sinh SHALL nộp bài khi đã trả lời ít nhất một câu. Sau khi nộp, mỗi câu hiện kết quả lần đầu (đúng/chưa đúng với trắc nghiệm; đạt, đạt một phần, cần sửa với trả lời ngắn) và góp ý; câu trả lời ngắn hiện danh sách ý đã nêu / còn thiếu. Đáp án đúng, giải thích và căn cứ đúng chỉ hiện khi câu đã chốt theo vòng sửa; khi chọn câu đã chốt, căn cứ đúng được tô nổi bật cạnh các cụm học sinh đã tô.

#### Scenario: Chưa trả lời câu nào
- **WHEN** học sinh chưa chọn đáp án hay viết câu trả lời nào
- **THEN** nút nộp bài bị vô hiệu

#### Scenario: Câu chưa đúng không lộ đáp án
- **WHEN** học sinh nộp bài và câu trắc nghiệm 2 chọn sai
- **THEN** câu 2 hiện "chưa đúng" cùng nút sửa và gợi ý, không hiện đáp án đúng, giải thích hay căn cứ đúng

#### Scenario: Xem căn cứ đúng sau khi nộp
- **WHEN** học sinh chọn một câu đã chốt
- **THEN** văn bản tô nổi bật các câu căn cứ đúng và đánh dấu các cụm học sinh đã tô cho câu đó

## ADDED Requirements

### Requirement: Bố cục màn đọc trên điện thoại
Trên màn hình hẹp (từ 720px trở xuống), sau khi bấm "Đã đọc xong", các câu hỏi SHALL nằm trong một ngăn kéo kéo lên từ cạnh dưới, thu gọn và mở rộng được, còn văn bản luôn nhìn thấy và cuộn được phía trên. Ngăn kéo MUST dùng được bằng bàn phím và trình đọc màn hình.

#### Scenario: Làm bài trên điện thoại
- **WHEN** học sinh mở bài trên màn hình rộng 390px và bấm "Đã đọc xong"
- **THEN** câu hỏi hiện trong ngăn kéo dưới, phần văn bản phía trên vẫn đọc và tô được

### Requirement: Cụm từ tô được quy về câu khi chấm
Máy chủ SHALL quy mỗi cụm học sinh tô về câu chứa nó để kiểm căn cứ. Khi đoạn chữ ở vị trí đã gửi không khớp trích dẫn (so sánh bỏ dấu, không phân biệt hoa thường), máy chủ MUST tìm trích dẫn trong văn bản và lấy chỗ gần vị trí đã gửi nhất. Không tìm thấy thì bỏ qua cụm đó. Mỗi câu hỏi nhận tối đa 10 cụm, mỗi cụm tối đa 300 ký tự.

#### Scenario: Trích dẫn gõ không dấu
- **WHEN** câu 0 là "Áo thu lạnh lẽo." và cụm gửi lên có trích dẫn "ao thu lanh leo" ở câu 0
- **THEN** cụm được quy về câu 0 và tính vào kiểm căn cứ

#### Scenario: Vị trí lệch vì văn bản đã sửa
- **WHEN** cụm ghi câu 3 nhưng văn bản vừa chèn thêm một câu ở đầu nên trích dẫn nằm ở câu 4
- **THEN** cụm được quy về câu 4

#### Scenario: Trích dẫn không có trong văn bản
- **WHEN** cụm gửi lên có trích dẫn không xuất hiện ở đâu trong văn bản
- **THEN** cụm bị bỏ qua và bài vẫn được chấm
