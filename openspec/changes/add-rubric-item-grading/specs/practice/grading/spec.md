## MODIFIED Requirements

### Requirement: Chấm trắc nghiệm
Câu trắc nghiệm SHALL được tính 1 điểm khi lựa chọn trùng đáp án, 0 điểm khi sai hoặc bỏ trống. Khi chọn sai, kết quả MUST kèm lời gợi ý đọc lại câu căn cứ. Đáp án đúng và giải thích chung chỉ được trả về khi luồng làm bài cho phép hiện đáp án, theo quy định của đặc tả bài luyện.

#### Scenario: Chọn sai
- **WHEN** học sinh chọn phương án không phải đáp án
- **THEN** điểm 0, kết quả kèm lời gợi ý đọc lại câu căn cứ

#### Scenario: Chọn đúng
- **WHEN** học sinh chọn đúng đáp án
- **THEN** điểm 1, kết quả kèm đáp án đúng và giải thích chung

### Requirement: Góp ý gợi mở, không đưa đáp án
Góp ý cho câu trả lời ngắn SHALL gồm nhận xét và gợi ý: khi chấm bằng mô hình lấy từ mô hình, khi chấm từ khoá lấy từ gợi ý của các ý còn thiếu (tối đa hai). Góp ý MUST NOT chứa đáp án mẫu, nội dung ý rubric hay từ khoá của ý còn thiếu. Câu trả lời đủ ý được báo đã nêu đủ ý chính.

#### Scenario: Thiếu một ý
- **WHEN** câu trả lời đạt ý 1 nhưng thiếu ý 2
- **THEN** góp ý là gợi ý của ý 2, không có câu trả lời mẫu

#### Scenario: Mô hình lộ từ khoá trong gợi ý
- **WHEN** ý 2 còn thiếu có từ khoá "tình mẹ" và gợi ý mô hình trả về là "Em hãy nói về tình mẹ"
- **THEN** gợi ý đó bị thay bằng gợi ý soạn sẵn của ý 2

### Requirement: Chấm bằng mô hình khi có cấu hình
Khi máy chủ có cấu hình mô hình và người vận hành bật AI chấm, câu trả lời ngắn không trống SHALL được gửi cho mô hình kèm văn bản, câu hỏi và các ý rubric (không kèm đáp án mẫu); mô hình trả đạt/không và trích dẫn cho từng ý. Điểm theo phán định từng ý của mô hình; điểm mô hình tự cho bị bỏ qua. Mô hình lỗi, sai định dạng, quá giờ hoặc không gọi được thì chấm theo từ khoá.

#### Scenario: Mô hình trả sai định dạng
- **WHEN** mô hình trả văn bản không chứa JSON hợp lệ
- **THEN** câu được chấm theo từ khoá và ghi cách chấm là `rule`

#### Scenario: Số ý không khớp rubric
- **WHEN** rubric có 3 ý nhưng mô hình trả kết quả cho 2 ý
- **THEN** câu được chấm theo từ khoá và ghi cách chấm là `rule`

#### Scenario: Mô hình tự cho điểm
- **WHEN** mô hình trả thêm trường điểm 0,9 nhưng chỉ 1 trong 2 ý cùng trọng số được báo đạt
- **THEN** điểm câu là 0,5

#### Scenario: AI chấm đang tắt
- **WHEN** máy chủ có cấu hình mô hình nhưng người vận hành chưa bật AI chấm
- **THEN** câu trả lời ngắn được chấm theo từ khoá và không lời gọi mô hình nào được gửi

## ADDED Requirements

### Requirement: Điểm theo phán định của mô hình
Khi mô hình trả kết quả hợp lệ thì điểm SHALL theo phán định của mô hình: ý mô hình báo thiếu là không đạt dù bài có từ khoá; ý mô hình báo đạt mà trích dẫn không có trong bài thì chỉ đạt khi khớp từ khoá. Ý yêu cầu một số lượng đáp án MUST được đếm bằng danh sách đáp án và cho điểm theo tỉ lệ. Riêng ý đếm lí do hay nguyên nhân, lời nhắc SHALL kèm danh sách đáp án được nhận, và máy chủ SHALL đếm thêm số đoạn khác nhau mô hình trích có thật trong bài làm rồi lấy số lớn hơn.

#### Scenario: Có từ khoá nhưng nói ngược ý
- **WHEN** ý cần là "biểu cảm", học sinh viết "Miêu tả chứ không phải biểu cảm" và mô hình báo ý đó không đạt
- **THEN** ý không đạt dù bài có từ khoá "biểu cảm"

#### Scenario: Nêu thiếu số lượng
- **WHEN** ý cần ba hình ảnh và bài làm nêu đúng một
- **THEN** ý được một phần ba số điểm, dù mô hình báo đạt

#### Scenario: Nêu lí do bằng lời của mình
- **WHEN** ý cần hai lí do, bài làm nêu đúng hai lí do không trùng từ khoá nào và mô hình trích đúng hai đoạn đó
- **THEN** ý được đủ điểm; đoạn trích không có trong bài làm hoặc trùng nhau không được đếm

### Requirement: Kết quả chấm trả lời ngắn theo từng ý
Kết quả chấm mỗi câu trả lời ngắn SHALL có, cho từng ý rubric theo đúng thứ tự, kết luận đạt hay không và một trích dẫn (đoạn trong bài làm chứng minh ý, rỗng khi không đạt). Kết quả kèm điểm câu bằng tổng trọng số ý đạt chia tổng trọng số (0–1), nhận xét, gợi ý và cách chấm `rule` hoặc `model`. Chấm từ khoá cũng trả đúng hình dạng này, trích dẫn là đoạn khớp từ khoá.

#### Scenario: Chấm từ khoá trả trích dẫn
- **WHEN** rubric có ý với từ khoá "yên tĩnh" và học sinh viết "Cảnh thu rat yen tinh."
- **THEN** ý đó đạt với trích dẫn "yen tinh" đúng như học sinh viết

#### Scenario: Trọng số khác nhau
- **WHEN** rubric có ý 1 trọng số 2 và ý 2 trọng số 1, chỉ ý 1 đạt
- **THEN** điểm câu là 2/3

### Requirement: Trích dẫn phải nằm trong bài làm
Một ý mô hình báo đạt SHALL chỉ được tính đạt khi trích dẫn khác rỗng và dãy âm tiết của nó (bỏ dấu, không phân biệt hoa thường, bỏ dấu câu) xuất hiện liền nhau trong bài làm. Trích dẫn trả về cho người xem MUST là đoạn nguyên văn trong bài làm của học sinh, kể cả khi học sinh gõ không dấu.

#### Scenario: Mô hình bịa trích dẫn
- **WHEN** mô hình báo ý 1 đạt với trích dẫn "tình yêu quê hương" nhưng bài làm không có cụm đó và không khớp từ khoá nào của ý 1
- **THEN** ý 1 không đạt và trích dẫn rỗng

#### Scenario: Học sinh gõ không dấu
- **WHEN** học sinh viết "me hy sinh vi con" và mô hình báo đạt với trích dẫn "mẹ hy sinh vì con"
- **THEN** ý đạt và trích dẫn trả về là "me hy sinh vi con"

### Requirement: Học sinh thấy ý đã nêu và ý còn thiếu
Kết quả trả cho học sinh SHALL liệt kê từng ý bằng gợi ý của ý đó, đánh dấu đã nêu (kèm trích dẫn từ bài làm) hoặc còn thiếu. Dữ liệu trả cho học sinh MUST NOT chứa nội dung ý rubric hay từ khoá, kể cả sau khi nộp.

#### Scenario: Xem danh sách ý
- **WHEN** học sinh nộp câu trả lời ngắn đạt ý 1, thiếu ý 2
- **THEN** học sinh thấy ý 1 "đã nêu" kèm cụm từ mình viết, ý 2 "còn thiếu" kèm gợi ý, không thấy nội dung ý hay từ khoá

### Requirement: Dùng lại kết quả chấm cho bài làm giống hệt
Khi cùng một câu hỏi (cùng nội dung câu hỏi và rubric) nhận lại bài làm giống hệt sau khi chuẩn hoá khoảng trắng và Unicode, hệ thống SHALL trả lại kết quả chấm bằng mô hình đã có mà không gọi mô hình. Kết quả lưu tạm MUST chỉ nằm trong bộ nhớ, có hạn dùng, và MUST NOT ghi bền bài làm của học sinh tự luyện.

#### Scenario: Nộp lại cùng bài làm
- **WHEN** hai lần nộp cùng câu hỏi có cùng câu trả lời trong thời hạn lưu tạm
- **THEN** lần thứ hai nhận cùng kết quả và số lời gọi mô hình không tăng

#### Scenario: Rubric đã được sửa
- **WHEN** người duyệt sửa rubric rồi học sinh nộp lại câu trả lời cũ
- **THEN** câu trả lời được chấm lại theo rubric mới

### Requirement: Báo rõ khi chấm dự phòng
Khi câu trả lời ngắn lẽ ra được chấm bằng mô hình nhưng phải chấm theo từ khoá, kết quả SHALL ghi lý do: hết trần ngày, gửi quá nhanh, mô hình đang bận, hoặc mô hình lỗi. Giao diện học sinh MUST hiện thông báo rằng bài đang được chấm theo từ khoá. Khi AI chấm chưa bật thì không hiện thông báo.

#### Scenario: Hết trần ngày
- **WHEN** trần lời gọi mô hình trong ngày đã hết và học sinh nộp câu trả lời ngắn
- **THEN** câu được chấm theo từ khoá, kết quả ghi lý do hết trần và giao diện báo AI chấm tạm nghỉ

### Requirement: Giải thích từng phương án sai
Câu trắc nghiệm SHALL có thể kèm một giải thích cho mỗi phương án sai. Khi học sinh chọn một phương án sai có giải thích, kết quả MUST kèm đúng giải thích của phương án đó; không có thì chỉ dùng góp ý chung. Giải thích phương án sai MUST NOT chứa nguyên văn phương án đúng. Số giải thích khác số lựa chọn hoặc giải thích chứa phương án đúng thì bị từ chối khi nạp hoặc khi người duyệt lưu.

#### Scenario: Chọn sai phương án có giải thích
- **WHEN** đáp án là A, học sinh chọn C và phương án C có giải thích
- **THEN** kết quả kèm giải thích của phương án C, không kèm giải thích của B hay D

#### Scenario: Giải thích lộ đáp án
- **WHEN** người duyệt lưu giải thích cho phương án B có chứa nguyên văn phương án đúng
- **THEN** yêu cầu bị từ chối với lỗi nêu phương án B

### Requirement: Câu yêu cầu viết đoạn cần đủ độ dài
Khi đề nêu số câu hoặc số dòng cần viết mà bài làm ngắn hơn hẳn (dưới 5 âm tiết cho mỗi câu, dòng tối thiểu), điểm SHALL không quá 50% dù khớp từ khoá hay được mô hình cho đạt, và nhận xét SHALL nói rõ độ dài đề yêu cầu. Ý đã nêu đúng MUST vẫn được ghi nhận.

#### Scenario: Chỉ gõ từ khoá cho câu viết 3–5 câu
- **WHEN** đề yêu cầu viết 3–5 câu và bài làm là "có lần. bài học"
- **THEN** câu chưa đạt, học sinh được mời sửa và thấy "đề yêu cầu 3–5 câu"
