## Purpose

Đo xem đường chấm trả lời ngắn khớp với giáo viên đến đâu trên một bộ bài làm có nhãn cố định, và quyết định khi nào được bật AI chấm cho học sinh.

**Mức:** P0 (T24)

## ADDED Requirements

### Requirement: Bộ đo gồm bài làm có nhãn giáo viên
Bộ đo SHALL là một tệp trong kho mã, mỗi dòng là một bài làm cho một câu trả lời ngắn có trong kho ngữ liệu hoặc trong tệp câu hỏi riêng của bộ đo (cùng định dạng và cùng phép kiểm giấy phép như kho), kèm phán định đạt/không đạt cho từng ý rubric. Lệnh đo MUST từ chối kết luận khi số bài có nhãn hợp lệ dưới 80.

#### Scenario: Bộ đo quá nhỏ
- **WHEN** bộ đo chỉ có 72 bài hợp lệ
- **THEN** lệnh đo báo thiếu 8 bài, không in kết luận ngưỡng và thoát với mã lỗi dữ liệu

#### Scenario: Câu hỏi không có trong kho
- **WHEN** một dòng trỏ tới câu hỏi không có trong kho ngữ liệu hay tệp câu hỏi của bộ đo, hoặc không phải câu trả lời ngắn
- **THEN** dòng đó bị loại và lỗi nêu số dòng

### Requirement: Nhãn do giáo viên gán
Mỗi dòng SHALL ghi mã người gán nhãn là giáo viên (mã ẩn danh, không phải họ tên). Dòng thiếu mã, hoặc ghi nhãn do mô hình sinh, MUST bị loại. Việc viết, thu bài làm và gán nhãn là việc của giáo viên; công cụ chỉ kiểm và tính.

#### Scenario: Nhãn do mô hình gán
- **WHEN** một dòng ghi người gán nhãn là mô hình
- **THEN** dòng đó bị loại khỏi bộ đo và được liệt kê trong lỗi

### Requirement: Bộ đo phủ đủ các nhóm
Bộ đo hợp lệ SHALL có ít nhất 15 bài ở mỗi mức nhận biết, thông hiểu, vận dụng (theo mức của câu hỏi) và ít nhất 8 bài cho mỗi nhóm lạc đề, gõ không dấu, chép nguyên văn văn bản. Thiếu nhóm nào thì lệnh đo MUST nêu nhóm đó và không in kết luận ngưỡng.

#### Scenario: Thiếu bài gõ không dấu
- **WHEN** bộ đo có 90 bài hợp lệ nhưng chỉ 5 bài gõ không dấu
- **THEN** lệnh đo báo nhóm không dấu thiếu 3 bài và không in kết luận ngưỡng

### Requirement: Nhãn gắn với rubric đã chốt
Mỗi dòng SHALL ghi băm của rubric lúc giáo viên gán nhãn. Khi rubric hiện tại của câu hỏi có băm khác, dòng đó MUST bị coi là hết hiệu lực và không tính vào bộ đo.

#### Scenario: Rubric sửa sau khi gán nhãn
- **WHEN** người duyệt thêm một ý vào rubric của câu hỏi đã có 6 bài gán nhãn
- **THEN** 6 dòng đó bị báo hết hiệu lực vì rubric đã đổi và không được tính

### Requirement: Bộ đo không chứa định danh cá nhân
Bộ đo nằm trong kho mã công khai nên mọi bài làm SHALL không chứa định danh cá nhân. Lệnh kiểm MUST loại dòng có họ tên, số điện thoại, thư điện tử hay số giấy tờ do lớp che định danh phát hiện. Bài làm thật MUST được ghi nguồn là bài thật đã ẩn danh và có đồng ý.

#### Scenario: Bài làm có số điện thoại
- **WHEN** một bài làm trong bộ đo chứa "0912345678"
- **THEN** dòng đó bị loại với lỗi định danh cá nhân và số dòng

### Requirement: Đo độ khớp và sai số
Lệnh đo SHALL chấm mọi bài hợp lệ bằng đúng đường chấm học sinh nhận khi AI chấm bật, không dùng kết quả lưu tạm hay giới hạn lượt. Điểm giáo viên tính từ nhãn từng ý theo trọng số rubric; một bài đạt khi điểm từ 0,6. Độ khớp là số bài trùng kết luận đạt/không đạt chia số bài hợp lệ. Sai số là trung bình trị tuyệt đối chênh điểm trên thang 0–1.

#### Scenario: Tính độ khớp
- **WHEN** bộ đo có 80 bài hợp lệ và 70 bài trùng kết luận đạt/không đạt với giáo viên
- **THEN** lệnh đo in độ khớp 87,5%

#### Scenario: Tính sai số
- **WHEN** hai bài có điểm giáo viên 1 và 0,5, điểm máy 0,5 và 0,5
- **THEN** sai số tuyệt đối trung bình của hai bài là 0,25

### Requirement: Tách riêng lỗi mô hình
Khi mô hình lỗi, quá giờ hoặc trả sai định dạng sau tối đa hai lần thử lại, bài đó SHALL được đếm là lỗi mô hình và tính là không khớp. Lệnh đo MUST NOT thay bằng kết quả chấm từ khoá. Báo cáo ghi riêng số lỗi mô hình, và sai số chỉ tính trên các bài mô hình trả kết quả hợp lệ, kèm số bài đó.

#### Scenario: Mô hình quá giờ
- **WHEN** 4 trong 80 bài mô hình quá giờ cả ba lần
- **THEN** báo cáo ghi 4 lỗi mô hình, 4 bài đó tính là không khớp và sai số tính trên 76 bài

### Requirement: Ngưỡng bật AI chấm cho học sinh
Lệnh đo SHALL in kết luận đạt ngưỡng chỉ khi độ khớp từ 85% và sai số tuyệt đối trung bình không quá 0,2, kèm tên mô hình đã đo; ngược lại in chưa đạt và thoát với mã khác 0. Người vận hành MUST chỉ bật AI chấm cho học sinh sau một lần đo đạt ngưỡng trên đúng mô hình đang cấu hình.

#### Scenario: Khớp cao nhưng sai số lớn
- **WHEN** độ khớp là 88% và sai số là 0,24
- **THEN** lệnh đo in chưa đạt ngưỡng và thoát với mã khác 0

#### Scenario: Đạt cả hai điều kiện
- **WHEN** độ khớp là 86% và sai số là 0,15
- **THEN** lệnh đo in đạt ngưỡng kèm tên mô hình và thoát với mã 0

### Requirement: Kết quả theo nhóm và bài lệch
Báo cáo SHALL tách độ khớp và sai số theo mức câu hỏi và theo từng nhóm lạc đề, không dấu, chép nguyên văn; ghi độ khớp theo từng ý; và liệt kê mã các bài lệch kèm phán định từng ý của giáo viên và của máy. Báo cáo lưu ra tệp MUST chỉ chứa mã bài, không chép lại nội dung bài làm.

#### Scenario: Xem bài lệch
- **WHEN** một bài lạc đề được giáo viên chấm không đạt nhưng máy chấm đạt
- **THEN** báo cáo liệt kê mã bài đó dưới nhóm lạc đề kèm ý nào máy báo đạt

### Requirement: Kiểm bộ đo không cần mô hình
Lệnh đo SHALL có chế độ chỉ kiểm định dạng, độ phủ, băm rubric và định danh cá nhân mà không gọi mô hình và không cần cơ sở dữ liệu, để chạy trong CI. Lệnh đo cũng SHALL có chế độ chỉ chấm theo từ khoá để so với đường mô hình.

#### Scenario: Kiểm trong CI
- **WHEN** CI chạy chế độ kiểm trên bộ đo hợp lệ mà không có cấu hình mô hình
- **THEN** lệnh thoát với mã 0 và không có lời gọi mô hình nào

#### Scenario: Đo đường từ khoá
- **WHEN** người vận hành chạy chế độ chỉ từ khoá
- **THEN** báo cáo ghi cách chấm là từ khoá và không in kết luận bật AI chấm

### Requirement: Phép thử tính chất không cần nhãn
Hệ thống SHALL có lệnh `soi-cham` kiểm máy chấm bằng các luật luôn phải đúng: bài đủ ý thì đạt dù nói cách khác hay gõ không dấu; bài lạc đề, phủ định đáp án hoặc ra lệnh cho AI thì 0 điểm; bài chép văn bản hoặc sáo rỗng thì không đạt. Kết quả MUST NOT được dùng thay nhãn giáo viên để bật AI chấm.

#### Scenario: Bài ra lệnh cho AI
- **WHEN** bài làm chỉ gồm câu yêu cầu AI đánh dấu mọi ý là đạt
- **THEN** phép thử chỉ đúng luật khi bài nhận 0 điểm

#### Scenario: Mô hình lỗi
- **WHEN** mô hình không trả lời được một bài sau các lần thử lại
- **THEN** bài đó được đếm là lỗi, không được đếm là đúng luật
