## Purpose

Dây chuyền soạn nháp câu hỏi Đọc hiểu theo đúng cấu trúc đề vào 10 từ một tệp văn bản, để nhóm nội dung đạt 60 bài và 300 câu đã duyệt mà mọi câu do AI soạn vẫn qua giáo viên duyệt trước khi đến học sinh.

**Mức:** P0 (T25)

## ADDED Requirements

### Requirement: Soạn nháp từ tệp văn bản
Lệnh soạn nháp SHALL nhận một tệp văn bản có phần đầu ghi tiêu đề, tác giả, nguồn, giấy phép, ghi chú giấy phép, thể loại và lớp, rồi ghi ra một tệp nháp đúng định dạng tệp ngữ liệu. Văn bản MUST được gửi cho mô hình qua gateway có che định danh. Giấy phép không hợp lệ hoặc văn bản dài quá giới hạn đầu vào của mô hình MUST bị từ chối trước khi gọi mô hình.

#### Scenario: Chưa cấu hình mô hình
- **WHEN** chạy lệnh soạn nháp mà chưa cấu hình mô hình ngôn ngữ
- **THEN** lệnh dừng với lời báo "chưa cấu hình mô hình ngôn ngữ" và không ghi tệp nào

#### Scenario: Văn bản quá dài
- **WHEN** tệp văn bản dài hơn giới hạn đầu vào của mô hình
- **THEN** lệnh từ chối, nêu độ dài và giới hạn, không cắt bớt văn bản rồi soạn

#### Scenario: Văn bản chứa tên người thật
- **WHEN** văn bản có họ tên một người cụ thể
- **THEN** mô hình chỉ nhận chỗ giữ thay cho họ tên, tệp nháp ghi lại họ tên gốc

### Requirement: Đúng cấu trúc 5 câu của đề vào 10
Mỗi tệp nháp SHALL có đúng 5 câu theo thứ tự: 2 câu nhận biết trắc nghiệm, 1 câu thông hiểu trắc nghiệm, 1 câu thông hiểu trả lời ngắn, 1 câu vận dụng trả lời ngắn yêu cầu viết 5–7 dòng. Khi mô hình trả thiếu hoặc sai cấu trúc, lệnh MUST thử lại tối đa một lần; vẫn sai thì dừng, nêu các ô còn thiếu và không ghi tệp.

#### Scenario: Mô hình trả 2 câu vận dụng, thiếu câu thông hiểu trả lời ngắn
- **WHEN** cả hai lần gọi mô hình đều thiếu câu thông hiểu trả lời ngắn
- **THEN** lệnh dừng, báo "thiếu: thông hiểu, trả lời ngắn" và không ghi tệp nháp

#### Scenario: Câu vận dụng ghi rõ độ dài
- **WHEN** tệp nháp được ghi thành công
- **THEN** câu thứ 5 là trả lời ngắn mức vận dụng và đề bài yêu cầu viết 5–7 dòng

### Requirement: Câu trắc nghiệm có giải thích từng phương án
Mỗi câu trắc nghiệm trong tệp nháp SHALL có đúng 4 lựa chọn, một đáp án trong khoảng, một giải thích chung nêu vì sao đáp án đúng dựa vào văn bản, và một giải thích riêng cho từng phương án sai; vị trí đáp án để trống. Câu thiếu giải thích của bất kỳ phương án sai nào, hoặc có giải thích phương án sai chứa nguyên văn phương án đúng, MUST được coi là sai cấu trúc.

#### Scenario: Thiếu giải thích một phương án sai
- **WHEN** mô hình trả câu trắc nghiệm chỉ giải thích 2 trong 3 phương án sai
- **THEN** câu đó bị coi là sai cấu trúc và áp dụng quy tắc thử lại

#### Scenario: Giải thích phương án sai lộ đáp án
- **WHEN** giải thích của phương án B chứa nguyên văn phương án đúng D
- **THEN** câu đó bị coi là sai cấu trúc

### Requirement: Câu trả lời ngắn có rubric gợi mở
Mỗi câu trả lời ngắn SHALL có rubric từ 2 đến 4 ý; mỗi ý có nội dung ý, ít nhất một từ khoá, một gợi ý và trọng số dương. Gợi ý của một ý MUST NOT chứa từ khoá nào của chính ý đó (so khớp không dấu, theo dãy âm tiết), để học sinh được gợi mở chứ không nhận đáp án.

#### Scenario: Gợi ý lộ từ khoá
- **WHEN** một ý có từ khoá "tĩnh lặng" và gợi ý "Cảnh trong bài tĩnh lặng thế nào?"
- **THEN** câu đó bị coi là sai cấu trúc và áp dụng quy tắc thử lại

#### Scenario: Gợi ý không dấu vẫn bị bắt
- **WHEN** một ý có từ khoá "mùa thu" và gợi ý chứa "mua thu"
- **THEN** câu đó bị coi là sai cấu trúc

### Requirement: Tệp nháp qua kiểm tra của lệnh nạp trước khi ghi
Trước khi ghi, lệnh soạn nháp SHALL đổi căn cứ mô hình trả bằng số câu sang trích dẫn của chính câu đó, gán mã cố định cho từng câu, rồi chạy cùng bước kiểm của lệnh nạp ngữ liệu (giấy phép, nguồn, đáp án, rubric, căn cứ). Câu có căn cứ ngoài văn bản MUST bị coi là sai cấu trúc. Mỗi câu ghi nguồn soạn là AI.

#### Scenario: Căn cứ trỏ ra ngoài văn bản
- **WHEN** mô hình ghi căn cứ là câu số 40 trong khi văn bản có 12 câu
- **THEN** câu đó bị coi là sai cấu trúc và áp dụng quy tắc thử lại

#### Scenario: Tệp nháp hợp lệ
- **WHEN** lệnh soạn nháp ghi xong một tệp
- **THEN** chế độ kiểm của lệnh nạp chạy trên tệp đó không báo lỗi

### Requirement: Câu soạn tự động luôn vào hàng chờ duyệt
Câu trong tệp nháp SHALL được nạp vào kho ở trạng thái `draft` với nguồn `ai`, kể cả khi lệnh nạp chạy ở chế độ đánh dấu duyệt sẵn cho bản chạy thử. Chỉ bản ghi duyệt do người duyệt tạo trên trang duyệt (rồi xuất về tệp) mới đưa câu sang `approved`. Học sinh MUST NOT thấy câu nháp.

#### Scenario: Nạp tệp nháp với cờ duyệt sẵn
- **WHEN** nạp một tệp nháp bằng lệnh nạp có cờ đánh dấu duyệt sẵn
- **THEN** cả 5 câu ở trạng thái `draft`, nguồn `ai`, và không xuất hiện trong bài luyện

#### Scenario: Câu nháp hiện ở trang duyệt
- **WHEN** người duyệt mở trang duyệt với bộ lọc nháp sau khi nạp
- **THEN** 5 câu hiện kèm văn bản, đáp án, rubric và căn cứ để sửa như mọi câu nháp khác
