## MODIFIED Requirements

### Requirement: Mức độ khó tính từ đặc trưng văn bản
Hệ thống SHALL tính mức độ khó từ độ dài câu (số âm tiết mỗi câu), độ hiếm của âm tiết theo bảng tần suất lấy từ một kho tiếng Việt mở, độ dài văn bản và thể loại thơ, với hệ số khớp bằng hồi quy tuyến tính theo nhãn lớp. Lớp dự đoán MUST được ánh xạ đơn điệu sang mức 1–10 sao cho văn bản lớp 6–9 trải trên mức 2–9. Bảng tần suất và hệ số MUST được lưu cùng mã nguồn, không chứa văn bản gốc.

#### Scenario: Văn bản câu dài, nhiều từ ít gặp khó hơn
- **WHEN** so hai văn bản, một gồm câu ngắn từ thông dụng, một gồm câu dài nhiều từ chuyên môn
- **THEN** văn bản thứ hai có mức cao hơn

#### Scenario: Âm tiết không có trong bảng tần suất
- **WHEN** văn bản chứa âm tiết không có trong bảng tần suất (tên riêng, từ cổ)
- **THEN** âm tiết đó được tính là hiếm nhất, mức vẫn nằm trong 1–10 và lệnh nạp không lỗi

#### Scenario: Chuẩn hoá Unicode không đổi mức
- **WHEN** tính mức cho cùng một văn bản ở hai dạng Unicode NFC và NFD
- **THEN** hai kết quả có cùng mức

### Requirement: Nạp ngữ liệu có kiểm giấy phép, đáp án và căn cứ
Lệnh nạp ngữ liệu SHALL từ chối cả lô khi một văn bản có giấy phép khác `public-domain`, `original`, `permission`; khi câu trắc nghiệm thiếu lựa chọn hoặc đáp án nằm ngoài khoảng; khi câu trả lời ngắn thiếu rubric hoặc có ý rubric không có từ khoá; hoặc khi một trích dẫn căn cứ không tìm thấy trong văn bản. Lỗi MUST nêu tên văn bản và số câu. Chế độ kiểm tra MUST chạy được mà không cần cơ sở dữ liệu.

#### Scenario: Căn cứ không có trong văn bản
- **WHEN** một câu hỏi ghi căn cứ là một trích dẫn không xuất hiện trong văn bản
- **THEN** lệnh nạp dừng, báo văn bản và số câu bị lỗi, không ghi gì vào kho

#### Scenario: Nạp lại thay câu hỏi mẫu
- **WHEN** nạp lại một văn bản đã có (cùng `slug`)
- **THEN** văn bản được cập nhật và câu mẫu còn trong tệp giữ nguyên mã; câu mẫu không còn trong tệp và mọi câu trắc nghiệm của bài luyện nguồn mẫu hoặc AI được cất đi (`rejected`), không xoá, để bài đã nộp vẫn đọc lại được; câu tự luận đã có người duyệt và câu của giáo viên giữ nguyên

## ADDED Requirements

### Requirement: Hiệu chỉnh độ khó đạt ngưỡng tương quan hạng
Mô hình độ khó SHALL chỉ được dùng khi tương quan hạng (Spearman) giữa mức tính ra và nhãn lớp trên tập kiểm giữ riêng gồm văn bản lớp 6–9 đạt ít nhất 0,6. Tập kiểm MUST lưu dưới dạng chỉ số đặc trưng kèm nhãn lớp, không chứa văn bản, để kiểm được trong CI mà không cần kho gốc.

#### Scenario: Kiểm ngưỡng trong CI
- **WHEN** bộ kiểm chạy mô hình độ khó trên tập kiểm giữ riêng
- **THEN** tương quan hạng được in ra và bộ kiểm thất bại nếu dưới 0,6

#### Scenario: Hệ số mới làm giảm tương quan
- **WHEN** người bảo trì khớp lại hệ số và tương quan trên tập kiểm còn 0,55
- **THEN** bộ kiểm thất bại, hệ số cũ vẫn được dùng cho tới khi sửa

### Requirement: Văn bản ghi nguồn và căn cứ giấy phép
Lệnh nạp SHALL từ chối văn bản thiếu nguồn hoặc thiếu ghi chú giấy phép. Văn bản `public-domain` có tác giả MUST có tác giả trong danh sách nguồn hợp lệ kèm năm mất, và năm mất cộng 50 phải nhỏ hơn năm hiện tại; văn học dân gian ghi tác giả trống. Văn bản `original` MUST ghi người biên tập. Văn bản có trong SGK MUST được đánh dấu và không tính vào mục tiêu kho.

#### Scenario: Tác giả còn trong thời hạn bảo hộ
- **WHEN** nạp văn bản `public-domain` của tác giả mất năm 1980
- **THEN** lệnh nạp dừng, báo tên văn bản và lý do còn thời hạn bảo hộ, không ghi gì vào kho

#### Scenario: Tác giả chưa có trong danh sách nguồn
- **WHEN** nạp văn bản `public-domain` có tác giả không nằm trong danh sách nguồn hợp lệ
- **THEN** lệnh nạp dừng và yêu cầu bổ sung tác giả vào danh sách nguồn trước

#### Scenario: Văn bản nhóm tự viết
- **WHEN** nạp văn bản `original` có ghi người biên tập
- **THEN** văn bản được nạp, ghi chú giấy phép hiện cho người xem như hiện nay

### Requirement: Nạp lại giữ câu hỏi người duyệt đã sửa
Câu hỏi trong tệp ngữ liệu có mã cố định SHALL được nạp theo mã: chưa có thì thêm, đã có thì chỉ cập nhật khi tệp mang bản ghi duyệt mới hơn bản trong kho. Câu ghi đã duyệt trong tệp MUST được nạp ở trạng thái `approved` kèm người duyệt và thời điểm; câu chưa có bản ghi duyệt vào `draft`. Câu không có mã giữ cách nạp hiện tại.

#### Scenario: Người duyệt đã sửa câu trong kho
- **WHEN** người duyệt sửa một câu trên `/duyet` rồi lệnh nạp chạy lại với tệp nháp cũ của câu đó
- **THEN** bản người duyệt đã sửa được giữ nguyên

#### Scenario: Nạp vào kho trống từ tệp đã duyệt
- **WHEN** nạp vào cơ sở dữ liệu mới một tệp có 5 câu ghi đã duyệt
- **THEN** 5 câu ở trạng thái `approved` với đúng người duyệt và thời điểm trong tệp

### Requirement: Xuất câu hỏi đã duyệt về tệp ngữ liệu
Hệ thống SHALL có lệnh xuất ghi các câu đã duyệt của những văn bản có tệp trong thư mục ngữ liệu về đúng tệp đó, kèm mã câu, nguồn soạn, nhãn người duyệt (không ghi khoá duyệt) và thời điểm duyệt; căn cứ ghi bằng trích dẫn. Câu nháp và câu bị loại MUST NOT được ghi. Văn bản riêng của giáo viên MUST NOT được xuất.

#### Scenario: Xuất sau buổi duyệt
- **WHEN** người duyệt đã duyệt 4 câu và loại 1 câu của một văn bản rồi chạy lệnh xuất
- **THEN** tệp của văn bản đó chứa đúng 4 câu đã duyệt, tệp vẫn qua chế độ kiểm của lệnh nạp

### Requirement: Báo cáo độ phủ kho
Chế độ kiểm của lệnh nạp SHALL in số văn bản theo thể loại × lớp (không tính văn bản có trong SGK), tổng số câu đã duyệt theo bản ghi duyệt trong tệp, và số câu dùng được cho xếp mức (câu tự luận nhận biết hoặc thông hiểu đã duyệt) ở từng mức 1–10. Báo cáo MUST cảnh báo khi một mức từ 2 đến 9 có dưới 3 câu xếp mức hoặc khi kho chưa đạt 60 văn bản, 15 mỗi thể loại, 300 câu đã duyệt.

#### Scenario: Thiếu câu xếp mức ở mức 8
- **WHEN** kho chỉ có 2 câu xếp mức ở mức 8
- **THEN** báo cáo ghi cảnh báo "mức 8: 2/3 câu xếp mức"

#### Scenario: Bài trong SGK không được tính
- **WHEN** kho có 61 văn bản trong đó 2 văn bản đánh dấu có trong SGK
- **THEN** báo cáo tính 59 văn bản và cảnh báo chưa đạt 60
