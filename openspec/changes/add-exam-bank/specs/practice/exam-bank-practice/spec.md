## Purpose

Học sinh lớp 9 luyện trên đề thật đã công bố: tìm đề theo năm, địa phương, thể loại; làm cả đề hoặc luyện riêng một dạng câu hỏi gom từ nhiều đề; biết đáp án là chính thức hay tham khảo; thấy mình hay mất điểm ở dạng nào.

**Mức:** P0 (T38)

## ADDED Requirements

### Requirement: Lọc và tìm trong kho đề
Kho đề SHALL lọc được theo năm, địa phương, kỳ thi, loại đề, thể loại ngữ liệu và dạng câu hỏi, và tìm theo tên tác phẩm hoặc tác giả (khớp cả khi gõ không dấu). Mỗi thẻ đề MUST hiện loại đề, kỳ thi, địa phương, năm, tác phẩm, tác giả và nhãn đáp án.

#### Scenario: Lọc thơ năm 2026
- **WHEN** học sinh chọn năm 2026 và thể loại "Thơ"
- **THEN** chỉ hiện đề năm 2026 có ít nhất một văn bản thơ, mỗi thẻ ghi "Đề chính thức · Vào 10 · <địa phương> 2026"

#### Scenario: Tìm không dấu
- **WHEN** học sinh gõ "thanh thao"
- **THEN** kết quả có đề Hà Nội 2026 (tác giả Thanh Thảo)

### Requirement: Làm đề thật và xem hướng dẫn chấm có nhãn
Học sinh SHALL làm được đề thật có giờ (theo mẫu của đề) hoặc không giờ, chấm theo thang của đề như đề thi thử. Sau khi nộp, hướng dẫn chấm MUST hiện kèm nhãn "Hướng dẫn chấm chính thức", "Đáp án tham khảo (nguồn …)" hoặc "Barem do AI soạn, giáo viên đã duyệt", và trang đề MUST có link "Xem đề gốc". Đề thật MUST NOT có lượt sửa vì hướng dẫn chấm đã hiện; học sinh SHALL mở được màn chữa để nghe cô chữa từng câu bằng lời soạn sẵn từ hướng dẫn chấm.

#### Scenario: Nghe cô chữa đề thật
- **WHEN** học sinh nộp đề thật rồi bấm "Nghe cô chữa từng câu"
- **THEN** mọi câu ở trạng thái đã chốt, cô đọc lời chữa của câu đang mở, và không có nút nộp lại hay gợi ý

#### Scenario: Đề có đáp án tham khảo
- **WHEN** học sinh nộp đề chỉ có đáp án tham khảo
- **THEN** phần chữa ghi "Đáp án tham khảo" và tên nguồn ở đầu, không ghi "chính thức"

#### Scenario: Làm không giờ
- **WHEN** học sinh chọn "Luyện không tính giờ"
- **THEN** đề không có đồng hồ và điểm vẫn tính theo thang của đề

### Requirement: Luyện theo dạng câu hỏi qua nhiều đề
Học sinh SHALL chọn một dạng câu hỏi (và tuỳ chọn thể loại) để luyện các câu thật thuộc dạng đó gom từ nhiều đề, mỗi câu hiện cùng văn bản của nó, nguồn đề (địa phương, năm) và điểm theo thang của câu trong đề gốc. Khi đã làm hết câu thật của lựa chọn, ứng dụng MUST báo hết câu thật và không tự trộn câu AI tạo vào mà không ghi nhãn.

#### Scenario: Mười câu biện pháp tu từ trong thơ
- **WHEN** học sinh chọn dạng "Biện pháp tu từ và tác dụng", thể loại "Thơ", 10 câu
- **THEN** ứng dụng đưa tối đa 10 câu thật thuộc dạng đó, mỗi câu ghi "Vào 10 · <địa phương> <năm>"

#### Scenario: Hết câu thật
- **WHEN** kho chỉ có 4 câu thật phù hợp và học sinh đã làm cả 4
- **THEN** ứng dụng báo "Em đã làm hết câu thật của dạng này" và không hiện câu nào không có nhãn nguồn

### Requirement: Lịch sử và dạng hay mất điểm lưu trên máy
Lịch sử làm đề và luyện theo dạng SHALL lưu trên máy học sinh, không gửi lên máy chủ khi tự luyện. Trang Tiến độ MUST hiện các dạng có tỉ lệ điểm thấp nhất, chỉ xét dạng đã làm ít nhất 3 câu, mỗi dạng có nút luyện tiếp dạng đó.

#### Scenario: Dạng hay mất điểm
- **WHEN** học sinh đã làm 5 câu "Biện pháp tu từ" đạt 40% và 4 câu "Thông điệp" đạt 90%
- **THEN** "Biện pháp tu từ và tác dụng" đứng đầu danh sách dạng hay mất điểm, kèm nút "Luyện dạng này"

#### Scenario: Tự luyện không ghi lên máy chủ
- **WHEN** học sinh không ở trong lớp làm xong một đề thật
- **THEN** số bài làm lưu trên máy chủ không đổi
