## Purpose

Đề thi thử Đọc hiểu vào lớp 10 theo đúng mẫu của từng tỉnh và năm: học sinh làm có giờ, nhận điểm lần đầu theo thang của đề cùng nhận xét từng câu, rồi mới được chữa bài, để biết mình mất điểm ở đâu và tự sửa.

**Mức:** P0 (T31)

## ADDED Requirements

### Requirement: Mẫu đề gắn tỉnh và năm
Mỗi mẫu đề SHALL ghi tỉnh, năm thi, năm học, thời gian làm phần Đọc hiểu, số văn bản, và danh sách câu theo thứ tự, mỗi câu có văn bản gắn với, mức (nhận biết, thông hiểu, vận dụng), loại câu và điểm. Tổng điểm MUST bằng tổng điểm các câu; mẫu sai tổng bị từ chối khi nạp. Tên hiển thị MUST gồm tỉnh và năm của chính mẫu.

#### Scenario: Mẫu Hà Nội 2026
- **WHEN** nạp mẫu Hà Nội 2026 gồm 1 văn bản và 5 câu trả lời ngắn 0,5; 0,5; 1; 1; 1 điểm
- **THEN** mẫu được nạp với tổng 4 điểm và hiện tên "Hà Nội · tuyển sinh 10 năm 2026"

#### Scenario: Tổng điểm khai sai
- **WHEN** một mẫu khai tổng 4 nhưng các câu cộng lại 3,5
- **THEN** lệnh nạp từ chối mẫu, nêu mã mẫu và hai con số

### Requirement: Thêm tỉnh khác bằng dữ liệu
Hệ thống SHALL nhận mẫu đề có nhiều văn bản và tổng điểm khác 4 mà không cần đổi mã. Mọi điểm hiển thị và lưu MUST theo thang của chính mẫu, không quy đổi về thang 4 hay thang 10.

#### Scenario: Mẫu hai văn bản
- **WHEN** nạp mẫu có văn bản 1 (văn học, các câu cộng 3 điểm) và văn bản 2 (nghị luận, các câu cộng 1 điểm)
- **THEN** đề theo mẫu này hiện hai văn bản, mỗi câu gắn đúng văn bản của nó, tổng 4 điểm

#### Scenario: Mẫu tổng 3 điểm
- **WHEN** học sinh làm đề theo mẫu có tổng 3 điểm và đạt một nửa số điểm
- **THEN** điểm hiện là 1,5/3, không phải 2/4

### Requirement: Đề chỉ mở khi đủ câu đã duyệt đúng cấu trúc
Một đề thi thử SHALL gồm một mẫu, đúng số văn bản của mẫu và mỗi câu của mẫu có đúng một câu hỏi đã duyệt cùng mức và loại. Đề thiếu câu, thừa câu đã duyệt cho cùng một vị trí, hoặc lệch mức MUST NOT hiện cho học sinh. Câu của đề do AI soạn MUST qua người duyệt như mọi câu khác.

#### Scenario: Còn một câu nháp
- **WHEN** đề Hà Nội có 4 câu đã duyệt và câu 5 còn ở trạng thái nháp
- **THEN** đề không có trong danh sách đề thi thử của học sinh

#### Scenario: Câu duyệt lệch mức
- **WHEN** vị trí câu 5 (vận dụng) được gắn một câu đã duyệt ở mức thông hiểu
- **THEN** đề không hiện cho học sinh và chế độ kiểm của lệnh nạp báo lệch mức ở câu 5

### Requirement: Đề thi thử tách khỏi bài luyện
Văn bản và câu hỏi của đề thi thử SHALL NOT xuất hiện trong thư viện, bài luyện, đề xếp mức hay hàng ôn câu sai, và đường chấm bài luyện MUST từ chối câu của đề. Một văn bản chỉ thuộc tối đa một đề. Học sinh chỉ gặp văn bản của đề lần đầu khi bắt đầu làm đề.

#### Scenario: Văn bản của đề không có trong thư viện
- **WHEN** học sinh mở thư viện bài đọc
- **THEN** không có văn bản nào thuộc một đề thi thử

#### Scenario: Nộp câu của đề qua đường bài luyện
- **WHEN** một yêu cầu chấm bài luyện chứa mã câu hỏi của đề thi thử
- **THEN** yêu cầu bị từ chối với mã lỗi 400

### Requirement: Làm đề có đồng hồ
Khi học sinh bấm bắt đầu, hệ thống SHALL đếm ngược theo thời gian của mẫu và luôn hiện thời gian còn lại; còn 5 phút thì nhắc một lần; hết giờ thì tự nộp các câu đã viết. Bài đang làm và mốc bắt đầu MUST lưu trên máy để tải lại trang không mất chữ và đồng hồ vẫn chạy theo mốc cũ. Trong lúc làm, giao diện MUST NOT hiện gợi ý, đáp án hay đúng/sai.

#### Scenario: Hết giờ
- **WHEN** đồng hồ về 0 khi học sinh đã viết 4 câu
- **THEN** bài tự nộp với 4 câu đó, câu còn lại tính 0 điểm và kết quả ghi là nộp do hết giờ

#### Scenario: Tải lại trang giữa chừng
- **WHEN** học sinh bắt đầu lúc 0 phút, tải lại trang ở phút 12
- **THEN** các câu đã viết còn nguyên và đồng hồ còn đúng thời gian của mẫu trừ 12 phút

#### Scenario: Nộp sớm khi còn câu trống
- **WHEN** học sinh bấm nộp khi còn 1 câu chưa viết
- **THEN** hệ thống hỏi xác nhận, nêu số câu còn trống, rồi mới nộp

### Requirement: Chấm theo thang của đề
Điểm mỗi câu trả lời ngắn SHALL bằng điểm chấm từng ý (tổng trọng số ý đạt chia tổng trọng số, 0–1) nhân điểm của câu trong mẫu; câu trắc nghiệm được đủ điểm khi đúng, 0 khi sai. Tổng là tổng điểm các câu, hiện tối đa 2 chữ số thập phân với dấu phẩy và MUST NOT làm tròn theo bước 0,25. Điểm không lấy điểm mô hình tự cho.

#### Scenario: Câu 1 điểm đạt 2 trong 3 ý bằng trọng số
- **WHEN** câu 3 (1 điểm) có rubric 3 ý trọng số bằng nhau và học sinh đạt 2 ý
- **THEN** câu 3 được 0,67 điểm, không làm tròn thành 0,75

#### Scenario: Chấm dự phòng
- **WHEN** mô hình hết trần hoặc lỗi khi chấm đề
- **THEN** câu được chấm từ khoá theo cùng thang điểm và kết quả ghi rõ câu đó chấm bằng từ khoá

### Requirement: Khoá điểm lần đầu
Kết quả của lần nộp đầu tiên một đề SHALL là điểm lần đầu và MUST NOT đổi sau khi chữa bài hay làm lại. Kết quả luôn kèm câu "điểm ước tính trên bài đã làm, không dự báo điểm thi thật". Làm lại một đề đã làm được ghi là làm lại và không thay điểm lần đầu.

#### Scenario: Sửa xong không đổi điểm lần đầu
- **WHEN** học sinh được 2,5/4 ở lần đầu rồi sửa hai câu và đạt 3/4 sau sửa
- **THEN** điểm lần đầu vẫn là 2,5/4 và điểm sau sửa 3/4 được ghi riêng

#### Scenario: Làm lại đề đã làm
- **WHEN** học sinh làm lại một đề đã có điểm lần đầu
- **THEN** lần mới được ghi là làm lại, điểm lần đầu cũ giữ nguyên

### Requirement: Nhận xét từng câu
Sau khi nộp, mỗi câu SHALL hiện điểm đạt trên điểm tối đa, danh sách ý đã nêu và còn thiếu bằng gợi ý của từng ý, và nhận xét gợi mở. Học sinh MUST NOT thấy từ khoá rubric, nội dung ý, đáp án mẫu hay giải thích trước khi sửa hoặc bỏ sửa câu đó.

#### Scenario: Câu thiếu một ý
- **WHEN** câu 4 đạt ý 1, thiếu ý 2
- **THEN** câu 4 hiện "đã nêu" kèm gợi ý của ý 1, "còn thiếu" kèm gợi ý của ý 2, không có câu trả lời mẫu

### Requirement: Điểm theo mức
Kết quả SHALL có bảng điểm theo mức nhận biết, thông hiểu, vận dụng: mỗi mức là tổng điểm đạt trên tổng điểm tối đa của các câu thuộc mức đó trong mẫu. Mức không có câu trong mẫu MUST NOT hiện.

#### Scenario: Bảng điểm theo mức đề Hà Nội
- **WHEN** học sinh đạt 0,5 + 0,5 ở hai câu nhận biết, 1 + 0,5 ở hai câu thông hiểu và 0 ở câu vận dụng
- **THEN** bảng ghi nhận biết 1/1, thông hiểu 1,5/2, vận dụng 0/1

### Requirement: Chế độ chữa sau khi khoá điểm
Chỉ sau khi điểm lần đầu đã khoá, học sinh SHALL mở được chế độ chữa: mỗi câu xem gợi ý theo bậc và sửa tối đa một lần theo quy tắc lần làm chung; điểm sau sửa của câu và của đề hiện riêng. Đáp án, giải thích và căn cứ đúng của một câu hiện sau khi câu đó đã sửa hoặc học sinh chọn bỏ sửa. Máy chủ MUST NOT trả gợi ý câu của đề cho học sinh trong lớp chưa nộp lần đầu.

#### Scenario: Xin gợi ý khi chưa nộp
- **WHEN** học sinh trong lớp gọi gợi ý cho câu của đề đang làm, chưa nộp lần đầu
- **THEN** yêu cầu bị từ chối và không có gợi ý nào được trả

#### Scenario: Bỏ sửa một câu
- **WHEN** trong chế độ chữa học sinh chọn bỏ sửa câu 2
- **THEN** câu 2 hiện giải thích và căn cứ đúng, điểm sau sửa của câu 2 bằng điểm lần đầu và câu đó không sửa được nữa

### Requirement: Chỉ chấm phần Đọc hiểu
Trang đề và trang kết quả SHALL ghi rõ đây chỉ là phần Đọc hiểu của mẫu, nêu đề thật còn phần Viết mà ReadClue chưa chấm, và MUST NOT quy điểm Đọc hiểu thành điểm toàn bài.

#### Scenario: Trang giới thiệu đề
- **WHEN** học sinh mở một đề thi thử trước khi bắt đầu
- **THEN** trang ghi tên mẫu, thời gian, thang điểm Đọc hiểu và dòng "Đề thật còn phần Viết, ReadClue chưa chấm phần này"

### Requirement: Đề thi thử qua lớp được ghi cho giáo viên
Giáo viên SHALL giao được một đề thi thử đã mở cho lớp mình. Khi học sinh trong lớp làm đề từ bài giao, lần nộp đầu, lần sửa, thời gian làm và việc nộp do hết giờ MUST được ghi cho giáo viên. Làm đề ngoài bài giao, hoặc khi chưa vào lớp, MUST NOT ghi bài làm lên máy chủ; lịch sử điểm chỉ lưu trên máy học sinh.

#### Scenario: Học sinh trong lớp làm đề được giao
- **WHEN** học sinh trong lớp có phụ huynh đồng ý nộp đề thi thử từ bài giao
- **THEN** giáo viên của lớp thấy được lần nộp đầu với điểm từng câu theo thang của đề và thời gian làm

#### Scenario: Tự luyện đề không lưu trên máy chủ
- **WHEN** học sinh chưa vào lớp nộp một đề thi thử
- **THEN** máy chủ chấm và trả kết quả nhưng không lưu bài làm, điểm lần đầu được lưu trên máy học sinh
