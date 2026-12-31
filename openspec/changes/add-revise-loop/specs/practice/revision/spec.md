## Purpose

Cho học sinh tự sửa câu chưa đúng đúng một lần trước khi xem đáp án, đồng thời giữ nguyên điểm lần đầu làm số liệu chính cho thống kê, báo cáo và đề thi.

**Mức:** P0 (T26)

## ADDED Requirements

### Requirement: Điểm lần đầu được khoá
Điểm của lần nộp đầu SHALL được khoá cho từng câu và cho cả bài, và MUST NOT bị thay đổi bởi lần sửa hay bởi gợi ý. Mức đọc, hàng ôn, thống kê kỹ năng × thể loại, bảng điểm lớp và báo cáo SHALL dùng điểm lần đầu; điểm lần sửa được ghi và hiện riêng.

#### Scenario: Sửa đúng không đổi điểm lần đầu
- **WHEN** câu trả lời ngắn đạt 0,5 ở lần đầu và đạt 1 ở lần sửa
- **THEN** điểm lần đầu của câu vẫn là 0,5, điểm lần sửa là 1, và câu vào hàng ôn theo điểm 0,5

### Requirement: Câu nào được sửa
Sau lần nộp đầu, câu trắc nghiệm chọn sai hoặc bỏ trống và câu trả lời ngắn chưa đạt đủ mọi ý SHALL ở trạng thái chờ sửa. Câu đúng hoặc đủ ý SHALL được chốt ngay. Mỗi câu ở một trong bốn trạng thái: chốt ngay, chờ sửa, đã sửa, bỏ sửa.

#### Scenario: Trả lời ngắn thiếu một ý
- **WHEN** câu trả lời ngắn đạt 1 trong 2 ý ở lần nộp đầu
- **THEN** câu ở trạng thái chờ sửa

#### Scenario: Câu đúng ngay
- **WHEN** câu trắc nghiệm chọn đúng ở lần nộp đầu
- **THEN** câu được chốt ngay và hiện đáp án cùng giải thích

### Requirement: Mỗi câu sửa tối đa một lần
Học sinh SHALL được nộp lại mỗi câu chờ sửa đúng một lần; sau đó câu chuyển sang đã sửa. Giao diện MUST NOT cho nộp lại lần hai. Với bài giao của lớp, máy chủ MUST từ chối lần sửa thứ hai của cùng câu với mã lỗi 409 và giữ kết quả lần sửa đầu tiên.

#### Scenario: Gửi lần sửa thứ hai cho bài giao
- **WHEN** học sinh trong lớp đã sửa câu 3 rồi gửi lần sửa nữa cho câu 3
- **THEN** yêu cầu bị từ chối với mã 409 và điểm lần sửa vẫn là điểm của lần sửa đầu

### Requirement: Đáp án chỉ hiện khi câu đã chốt
Với câu chờ sửa, kết quả trả cho học sinh SHALL NOT chứa đáp án đúng, giải thích chung hay câu căn cứ đúng; được phép chứa điểm, danh sách ý đã nêu / còn thiếu, góp ý gợi mở, căn cứ đã tô đúng hay chưa, và giải thích của phương án sai đã chọn. Các phần bị giữ lại SHALL hiện khi câu đã sửa hoặc bỏ sửa, kể cả câu trả lời ngắn chưa đạt.

#### Scenario: Dữ liệu câu chờ sửa
- **WHEN** công cụ bất kỳ đọc kết quả lần nộp đầu của một câu trắc nghiệm chọn sai
- **THEN** kết quả không có đáp án đúng, giải thích chung hay số câu căn cứ đúng

#### Scenario: Sửa xong thì hiện đáp án
- **WHEN** học sinh nộp lần sửa cho câu trắc nghiệm đó
- **THEN** kết quả lần sửa kèm đáp án đúng, giải thích và căn cứ đúng

#### Scenario: Trả lời ngắn vẫn dưới ngưỡng sau khi sửa
- **WHEN** câu trả lời ngắn đạt 0,3 lần đầu và 0,5 lần sửa
- **THEN** học sinh thấy căn cứ đúng, các ý cần có và giải thích chung

### Requirement: Cô chữa từng câu đã chốt
Câu đã chốt, đã sửa hoặc bỏ sửa SHALL kèm lời chữa do máy chủ soạn từ căn cứ, ý cần có và giải thích đã duyệt; mỗi lời ghi câu văn cô chỉ vào. Câu chờ sửa MUST NOT có lời chữa. Máy chủ SHALL chỉ đọc thành tiếng những lời này, cùng lời mở đầu và gợi ý soạn sẵn của câu chờ sửa; chữ khác do trình duyệt gửi lên MUST NOT được đọc.

#### Scenario: Câu chờ sửa
- **WHEN** trình duyệt xin nghe lời chữa của một câu còn chờ sửa
- **THEN** yêu cầu bị từ chối và không lộ đáp án

#### Scenario: Máy chủ không có giọng đọc
- **WHEN** câu đã chốt nhưng máy chủ không có giọng đọc
- **THEN** lời chữa vẫn hiện đủ bằng chữ

### Requirement: Cô không nói lặp
Trong cùng một bài hoặc một đề, lời không nói gì riêng về câu đang chữa (lời mở đầu, câu dẫn, cách làm từng dạng) SHALL chỉ nói một lần. Câu học sinh đã làm đúng, kể cả nhờ sửa, SHALL chỉ kèm một lời khen, không giảng lại; lời giải vẫn mở được ở thẻ câu.

#### Scenario: Câu làm đúng
- **WHEN** học sinh mở một câu đạt đủ điểm
- **THEN** cô chỉ khen một lời, không khoanh và không đọc lời giải

#### Scenario: Sang câu tiếp theo trong cùng đề
- **WHEN** cô đã nói lời mở đầu ở câu 1 và học sinh mở câu 2 còn chờ sửa
- **THEN** cô không nói gì tới khi học sinh chọn gợi ý hoặc xem đáp án, và khi đó chỉ nói phần riêng của câu 2

### Requirement: Kho lời giải dùng chung
Mỗi câu hỏi SHALL có một kho lời giải dùng chung cho mọi học sinh, gồm các lời ghép từ đáp án đã duyệt và các lời mô hình sinh thêm. Lời được chọn ngẫu nhiên có trọng số theo số lần hiện và số lần bị bấm "Chưa hiểu"; mỗi lần làm chỉ được tính một lượt cho mỗi lời. Kho MUST NOT ghi học sinh nào đã nghe hay đã bấm.

#### Scenario: Bấm "Chưa hiểu" khi kho còn lời chưa nghe
- **WHEN** học sinh bấm "Chưa hiểu" và kho còn lời em chưa nghe
- **THEN** em nghe một lời chưa nghe, không gọi mô hình

#### Scenario: Học sinh sau dùng lại lời đã sinh
- **WHEN** một học sinh nghe hết hai lời gốc và hệ thống sinh lời thứ ba, sau đó học sinh khác tới cùng câu
- **THEN** học sinh sau có ba lời trong kho và không phải sinh lại lời thứ ba

#### Scenario: Giáo viên sửa đáp án
- **WHEN** đáp án hoặc lời giải đã duyệt của câu thay đổi
- **THEN** các lời sinh theo đáp án cũ thôi được dùng

### Requirement: Lời giải soạn sẵn phải được duyệt
Lời giải soạn sẵn SHALL nạp từ tệp vào kho ở trạng thái chờ duyệt. Học sinh MUST NOT nghe lời chưa được duyệt. Người duyệt duyệt, sửa rồi duyệt, hoặc ẩn từng lời. Tệp kịch bản không nằm trong repo công khai.

#### Scenario: Nạp tệp lời giải
- **WHEN** chạy `seed` với thư mục lời giải soạn sẵn
- **THEN** mọi lời qua cùng phép kiểm với lời AI sinh, một lời sai thì không nạp lời nào, và lời mới nằm ở mục chờ duyệt

#### Scenario: Nạp lại sau khi đã duyệt
- **WHEN** tệp được nạp lại sau khi giáo viên đã duyệt, sửa hoặc ẩn một lời
- **THEN** quyết định và chữ của giáo viên được giữ nguyên, không có bản thứ hai

#### Scenario: Đáp án đổi sau khi duyệt
- **WHEN** đáp án của câu đổi sau khi lời giải đã duyệt
- **THEN** học sinh thôi nghe lời ấy, và lời trở lại mục chờ duyệt kèm ghi chú đáp án đã đổi

### Requirement: Sinh thêm lời giải có kiểm soát
Sinh thêm SHALL tắt mặc định và có trần số lời cho mỗi câu. Lời nhắc MUST NOT chứa chữ của học sinh. Lời mới MUST trích đúng văn bản, nêu đủ ý của đáp án đã duyệt và khác các lời đã có thì mới vào kho; người duyệt ẩn được lời sai.

#### Scenario: Lời mới trích câu không có trong bài
- **WHEN** mô hình trả lời giải có chữ trong ngoặc kép không có trong văn bản
- **THEN** lời ấy bị loại, không tới học sinh và không vào kho

#### Scenario: Hết lời và không sinh thêm được
- **WHEN** học sinh đã nghe hết kho mà việc sinh thêm đang tắt hoặc đã tới trần
- **THEN** màn hình mời em chọn nghe lại một trong các cách đã nghe rồi thử nói lại bằng lời của mình; bong bóng của cô có nút “Cách khác” để đi qua lại các cách ấy

### Requirement: Bỏ sửa để xem đáp án
Học sinh SHALL bỏ sửa được một câu chờ sửa; câu chuyển sang bỏ sửa, các phần bị giữ lại hiện ra như khi đã sửa, và câu không có điểm lần sửa. Bỏ sửa MUST NOT đổi điểm lần đầu.

#### Scenario: Bỏ sửa câu trắc nghiệm
- **WHEN** học sinh bấm "Bỏ sửa, xem đáp án" ở câu trắc nghiệm chờ sửa
- **THEN** câu hiện đáp án đúng và giải thích, không còn nút sửa, điểm lần sửa để trống

### Requirement: Sửa và bỏ sửa cần bằng chứng đã nộp lần đầu
Lần nộp đầu SHALL trả về một mã lần làm có chữ ký của máy chủ, ghi văn bản, các câu, trạng thái và điểm lần đầu, có hạn 24 giờ. Yêu cầu sửa, bỏ sửa và gợi ý MUST kèm mã này; mã thiếu, sai chữ ký, hết hạn, khác văn bản hoặc câu không ở trạng thái chờ sửa thì bị từ chối mà không trả đáp án. Máy chủ MUST NOT lưu gì cho học sinh tự luyện để làm việc này.

#### Scenario: Xin đáp án khi chưa nộp
- **WHEN** một yêu cầu bỏ sửa được gửi không kèm mã lần làm
- **THEN** yêu cầu bị từ chối với mã lỗi 400 và không có đáp án nào được trả về

#### Scenario: Mã bị sửa
- **WHEN** mã lần làm bị sửa để đổi một câu từ chốt ngay sang chờ sửa
- **THEN** chữ ký không khớp và yêu cầu bị từ chối

### Requirement: Ghi điểm hai lần cho bài giao
Với bài giao của lớp, máy chủ SHALL ghi bài làm và điểm lần đầu như hiện nay, rồi ghi riêng bài làm, cụm đã tô, điểm, kết quả từng ý và thời điểm của lần sửa, hoặc thời điểm bỏ sửa, vào cùng bài nộp; điểm cả bài sau sửa ghi riêng. Luyện tự do MUST NOT ghi lần sửa lên máy chủ; tiến độ trên máy học sinh ghi cả hai điểm.

#### Scenario: Giáo viên xem bài đã sửa
- **WHEN** học sinh trong lớp sửa câu 3 từ 0,5 lên 1 rồi giáo viên mở bài nộp
- **THEN** bài nộp có điểm lần đầu 0,5 và điểm lần sửa 1 cho câu 3, điểm cả bài lần đầu không đổi

#### Scenario: Tự luyện có sửa
- **WHEN** học sinh chưa vào lớp sửa một câu
- **THEN** máy chủ chấm lần sửa nhưng không lưu gì, và tiến độ trên máy ghi điểm lần đầu và điểm lần sửa

### Requirement: So sánh hai điểm
Khi mọi câu trong bài đã chốt, giao diện SHALL hiện điểm cả bài lần đầu và điểm sau sửa, cùng danh sách câu đã sửa kèm điểm hai lần. Điểm sau sửa tính bằng điểm lần sửa cho câu đã sửa và điểm lần đầu cho các câu còn lại.

#### Scenario: Tổng kết sau khi sửa
- **WHEN** bài 4 câu có điểm lần đầu 1; 0; 0,5; 1 và học sinh sửa câu 2 thành 1, bỏ sửa câu 3
- **THEN** giao diện hiện lần đầu 62,5% và sau sửa 87,5%, câu 2 ghi "0% → 100%"
