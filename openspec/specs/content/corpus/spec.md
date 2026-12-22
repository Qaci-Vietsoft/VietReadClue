# content/corpus Specification

## Purpose

Kho văn bản đọc hiểu có thể loại, lớp và mức độ khó, chỉ gồm văn bản được phép dùng, làm nguồn cho mọi bài luyện, xếp mức và bài giao.

**Mức:** P0 (T03, T04)

## Requirements

### Requirement: Văn bản có thể loại, lớp và mức độ khó
Mỗi văn bản trong kho SHALL có tiêu đề, thể loại thuộc một trong `tho`, `truyen`, `nghi_luan`, `thong_tin`, lớp từ 6 đến 9, và mức độ khó từ 1 đến 10 do hệ thống tính từ chính văn bản.

#### Scenario: Liệt kê kho theo bộ lọc
- **WHEN** người dùng xem danh sách văn bản với thể loại `tho`
- **THEN** chỉ văn bản thể loại thơ được trả về, mỗi văn bản kèm lớp, mức và số câu hỏi đã duyệt

#### Scenario: Ẩn văn bản chưa có câu hỏi đã duyệt
- **WHEN** một văn bản chưa có câu hỏi nào ở trạng thái đã duyệt
- **THEN** văn bản đó không xuất hiện trong danh sách cho học sinh

### Requirement: Mức độ khó tính từ đặc trưng văn bản
Hệ thống SHALL tính mức độ khó từ độ dài câu (số âm tiết mỗi câu), tỉ lệ âm tiết ít gặp và độ dài văn bản; thơ được cộng thêm vì nghĩa hàm ẩn. Kết quả MUST nằm trong khoảng 1–10. Công thức hiện tại là tạm, chưa hiệu chỉnh với dữ liệu có nhãn.

#### Scenario: Văn bản câu dài, nhiều từ ít gặp khó hơn
- **WHEN** so hai văn bản, một gồm câu ngắn từ thông dụng, một gồm câu dài nhiều từ chuyên môn
- **THEN** văn bản thứ hai có mức cao hơn

### Requirement: Văn bản được chia thành đơn vị tô căn cứ
Hệ thống SHALL chia văn xuôi thành câu theo dấu kết câu (`.`, `!`, `?`, `…`), giữ dấu ngoặc kép đóng đi liền câu và không cắt ở chữ viết tắt kiểu "TP.HCM"; thơ chia theo dòng, khổ ngăn bằng dòng trống. Mỗi đơn vị có số thứ tự và số đoạn/khổ.

#### Scenario: Không cắt nhầm chữ viết tắt
- **WHEN** đoạn văn chứa "Đoạn hai ở TP.HCM rất đông."
- **THEN** cả câu là một đơn vị, không bị tách tại "TP."

#### Scenario: Thơ chia theo dòng
- **WHEN** văn bản thể loại thơ có 8 dòng
- **THEN** văn bản có 8 đơn vị, mỗi dòng một đơn vị

### Requirement: Nạp ngữ liệu có kiểm giấy phép, đáp án và căn cứ
Lệnh nạp ngữ liệu SHALL từ chối cả lô khi một văn bản có giấy phép khác `public-domain`, `original`, `permission`; khi câu trắc nghiệm thiếu lựa chọn hoặc đáp án nằm ngoài khoảng; khi câu trả lời ngắn thiếu rubric hoặc có ý rubric không có từ khoá; hoặc khi một trích dẫn căn cứ không tìm thấy trong văn bản. Lỗi MUST nêu tên văn bản và số câu. Chế độ kiểm tra MUST chạy được mà không cần cơ sở dữ liệu.

#### Scenario: Căn cứ không có trong văn bản
- **WHEN** một câu hỏi ghi căn cứ là một trích dẫn không xuất hiện trong văn bản
- **THEN** lệnh nạp dừng, báo văn bản và số câu bị lỗi, không ghi gì vào kho

#### Scenario: Nạp lại thay câu hỏi mẫu
- **WHEN** nạp lại một văn bản đã có (cùng `slug`)
- **THEN** văn bản được cập nhật và các câu hỏi nguồn mẫu của nó được thay mới, câu hỏi do giáo viên hoặc AI tạo được giữ nguyên

### Requirement: Căn cứ được neo bằng số câu và trích dẫn
Mỗi câu hỏi SHALL lưu căn cứ dưới dạng số thứ tự đơn vị kèm trích dẫn. Khi văn bản được sửa làm lệch số thứ tự, hệ thống MUST tìm lại đơn vị đúng theo trích dẫn (so sánh không dấu, không phân biệt hoa thường).

#### Scenario: Văn bản thêm câu ở đầu
- **WHEN** văn bản được chèn thêm một câu mở đầu sau khi câu hỏi đã gắn căn cứ
- **THEN** căn cứ vẫn trỏ đúng câu chứa trích dẫn
