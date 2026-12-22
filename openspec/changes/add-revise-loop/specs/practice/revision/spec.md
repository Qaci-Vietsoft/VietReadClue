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
Với câu chờ sửa, kết quả trả cho học sinh SHALL NOT chứa đáp án đúng, giải thích chung hay câu căn cứ đúng; được phép chứa điểm, danh sách ý đã nêu / còn thiếu, góp ý gợi mở, căn cứ đã tô đúng hay chưa, và giải thích của phương án sai đã chọn. Các phần bị giữ lại SHALL hiện khi câu đã sửa hoặc bỏ sửa; giải thích chung của câu trả lời ngắn chỉ hiện khi điểm cao hơn trong hai lần đạt từ 0,6.

#### Scenario: Dữ liệu câu chờ sửa
- **WHEN** công cụ bất kỳ đọc kết quả lần nộp đầu của một câu trắc nghiệm chọn sai
- **THEN** kết quả không có đáp án đúng, giải thích chung hay số câu căn cứ đúng

#### Scenario: Sửa xong thì hiện đáp án
- **WHEN** học sinh nộp lần sửa cho câu trắc nghiệm đó
- **THEN** kết quả lần sửa kèm đáp án đúng, giải thích và căn cứ đúng

#### Scenario: Trả lời ngắn vẫn dưới ngưỡng sau khi sửa
- **WHEN** câu trả lời ngắn đạt 0,3 lần đầu và 0,5 lần sửa
- **THEN** học sinh thấy căn cứ đúng và gợi ý của mọi ý, không thấy giải thích chung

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
