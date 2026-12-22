# Spec Delta

## Purpose

Cho giáo viên mở, kiểm và gửi riêng một báo cáo tuần ngắn để phụ huynh biết con đang mất điểm Đọc hiểu ở đâu và chọn được một việc cho tuần tới, dựa trên bài con đã làm trong lớp.

**Mức:** P0 (T30)

## ADDED Requirements

### Requirement: Mở báo cáo một học sinh từ bảng lớp
Giáo viên sở hữu lớp SHALL mở được báo cáo tuần của từng học sinh từ hàng của em trên bảng lớp, chọn tuần lịch theo giờ Việt Nam (thứ Hai đến Chủ nhật, mặc định tuần hiện tại). Báo cáo MUST chỉ dùng bài làm của học sinh đó trong tuần đã chọn, gọi em bằng biệt danh, và MUST NOT chứa biệt danh, bài làm, điểm trung bình hay thứ hạng của bạn cùng lớp.

#### Scenario: Không lẫn dữ liệu bạn cùng lớp
- **WHEN** giáo viên mở báo cáo của học sinh "Mây" trong lớp có 25 học sinh
- **THEN** mọi con số và ví dụ trong báo cáo lấy từ bài làm của "Mây", không có biệt danh hay số liệu của học sinh khác

#### Scenario: Giáo viên lớp khác mở báo cáo
- **WHEN** giáo viên không sở hữu lớp 9A yêu cầu báo cáo của một học sinh lớp 9A
- **THEN** yêu cầu trả không tìm thấy

### Requirement: Điểm Đọc hiểu ước tính theo lần làm đầu đề thi thử
Báo cáo SHALL hiện điểm lần làm đầu của đề thi thử gần nhất học sinh nộp trong tuần, theo thang của đề (ví dụ Hà Nội 2026: /4), tính từ phán định từng ý sau khi giáo viên kiểm. Điểm sau sửa, nếu có, MUST ghi riêng và không thay điểm lần đầu. Phần điểm MUST luôn kèm câu "điểm ước tính trên bài đã làm, không dự báo điểm thi thật" và tên mẫu đề.

#### Scenario: Có đề thi thử trong tuần
- **WHEN** học sinh làm đề thử Hà Nội lần đầu đạt 2,5 điểm rồi sửa lên 3 điểm
- **THEN** báo cáo ghi "2,5/4 ở lần làm đầu" và ghi riêng "sau khi sửa: 3/4", kèm câu không dự báo điểm thi thật

#### Scenario: Giáo viên đổi phán định một ý
- **WHEN** giáo viên đổi một ý AI chấm "đạt" thành "chưa đạt" ở câu 1 điểm có hai ý trọng số bằng nhau
- **THEN** điểm lần đầu trong báo cáo giảm 0,5 điểm

#### Scenario: Đề theo thang khác
- **WHEN** đề thi thử học sinh làm có tổng điểm Đọc hiểu là 3
- **THEN** báo cáo ghi điểm trên /3, không quy đổi về /4

### Requirement: Kỹ năng yếu nhất kèm bằng chứng
Báo cáo SHALL nêu một ô kỹ năng × thể loại yếu nhất: ô có điểm lần đầu trung bình thấp nhất trong các ô có ít nhất 3 câu quan sát trong tuần. Kèm số câu quan sát, số câu còn thiếu ý, một ví dụ ý còn thiếu diễn đạt bằng gợi ý của ý, và số câu học sinh tự bổ sung đúng sau gợi ý. Báo cáo MUST NOT hiện từ khoá rubric hay đáp án mẫu.

#### Scenario: Báo kỹ năng yếu theo mẫu
- **WHEN** trong tuần học sinh làm 3 câu thông hiểu thuộc văn nghị luận, thiếu ý ở 2 câu và sửa đúng 1 câu
- **THEN** báo cáo nêu "thông hiểu trong văn nghị luận", ghi 3 câu quan sát, thiếu ý ở 2 câu, tự bổ sung đúng 1 câu, kèm gợi ý của một ý còn thiếu

#### Scenario: Không lộ từ khoá
- **WHEN** ý còn thiếu có từ khoá chấm "điệp ngữ"
- **THEN** báo cáo chỉ hiện gợi ý của ý đó, chuỗi "điệp ngữ" không xuất hiện trừ khi nằm trong gợi ý

### Requirement: Thiếu dữ liệu thì nói rõ, không suy đoán
Khi không đủ dữ liệu cho một phần, báo cáo SHALL ghi "chưa đủ bài để nhận xét" ở phần đó thay vì suy ra nhận xét. Phần điểm thiếu khi học sinh chưa nộp đề thi thử nào trong tuần; phần kỹ năng thiếu khi không ô nào có ít nhất 3 câu quan sát. Báo cáo MUST luôn ghi tổng số câu đã quan sát trong tuần, kể cả khi bằng 0.

#### Scenario: Học sinh chưa làm bài nào trong tuần
- **WHEN** giáo viên mở báo cáo của học sinh không có bài nộp trong tuần đã chọn
- **THEN** cả phần điểm và phần kỹ năng ghi "chưa đủ bài để nhận xét", tổng số câu quan sát là 0

#### Scenario: Có bài luyện nhưng chưa có đề thi thử
- **WHEN** học sinh làm 6 câu bài luyện trong tuần nhưng chưa nộp đề thi thử
- **THEN** phần điểm ghi "chưa đủ bài để nhận xét", phần kỹ năng vẫn hiện nếu có ô đủ 3 câu

### Requirement: Một việc cho tuần tới
Báo cáo SHALL đề xuất đúng một việc cho tuần tới gồm một bài luyện đã duyệt thuộc thể loại của ô yếu nhất, học sinh chưa làm, và một thao tác đọc gắn với kỹ năng đó. Giáo viên MUST đổi được bài đề xuất sang bài đã duyệt khác trước khi kiểm. Khi phần kỹ năng thiếu dữ liệu, việc tuần tới là làm bài được giao tiếp theo.

#### Scenario: Đề xuất theo ô yếu nhất
- **WHEN** ô yếu nhất là thông hiểu trong văn nghị luận
- **THEN** việc tuần tới là một bài nghị luận đã duyệt học sinh chưa làm, kèm thao tác "gạch chân câu làm bằng chứng trước khi trả lời"

#### Scenario: Giáo viên đổi bài
- **WHEN** giáo viên chọn bài nghị luận khác trong danh sách bài đã duyệt
- **THEN** báo cáo hiện bài giáo viên chọn thay cho bài đề xuất

### Requirement: Giáo viên kiểm trước khi gửi
Báo cáo SHALL có trạng thái nháp, đã kiểm, đã gửi. Giáo viên chỉ đánh dấu đã kiểm khi mọi ý của đề thi thử dùng trong báo cáo đã được kiểm trên bảng lớp. Khi đã kiểm, nội dung MUST được chốt; bản gửi đúng bản đã chốt. Giáo viên không sửa tay các con số; muốn đổi điểm thì sửa phán định ý rồi kiểm lại.

#### Scenario: Còn ý AI chấm chưa kiểm
- **WHEN** đề thi thử trong báo cáo còn 2 ý AI chấm giáo viên chưa kiểm
- **THEN** nút "Đã kiểm" bị khoá và báo cáo ghi còn 2 ý cần kiểm

#### Scenario: Dữ liệu đổi sau khi đã kiểm
- **WHEN** giáo viên sửa phán định một ý sau khi báo cáo đã ở trạng thái đã kiểm
- **THEN** bản đã chốt giữ nguyên, báo cáo hiện lời nhắc có số liệu mới và phải kiểm lại mới gửi bản mới

### Requirement: Chỉ gửi qua kênh phụ huynh đã đồng ý
Báo cáo đã kiểm SHALL chỉ được đánh dấu đã gửi khi hồ sơ đồng ý của học sinh ghi một kênh nhận báo cáo (Zalo, email hoặc giấy); hệ thống ghi kênh và thời điểm gửi. Không có hồ sơ, hồ sơ ghi không nhận báo cáo hoặc đồng ý đã rút thì nút gửi MUST bị khoá kèm lý do. Mỗi lần gửi chỉ chứa báo cáo của một học sinh.

#### Scenario: Chưa có hồ sơ đồng ý
- **WHEN** giáo viên muốn gửi báo cáo đã kiểm của học sinh chưa có hồ sơ đồng ý ghi kênh nhận báo cáo
- **THEN** nút gửi bị khoá với lời báo "chưa có kênh phụ huynh đã đồng ý"

#### Scenario: Gửi qua Zalo đã đồng ý
- **WHEN** hồ sơ đồng ý ghi kênh Zalo và giáo viên chép nội dung rồi bấm "Đã gửi qua Zalo"
- **THEN** báo cáo chuyển sang đã gửi, lưu kênh Zalo và thời điểm gửi

### Requirement: Không yêu cầu mua để xem báo cáo
Toàn bộ nội dung báo cáo SHALL xem được mà không cần mua gói, đăng ký tài khoản hay để lại thông tin liên lạc. Lời mời về giá, nếu có, MUST nằm tách khỏi nội dung báo cáo và bỏ qua được mà không mất phần nào của báo cáo. Rút đồng ý không bao giờ gắn với việc mua.

#### Scenario: Phụ huynh từ chối giá
- **WHEN** báo cáo được gửi kèm lời mời đặt trước và phụ huynh không mở lời mời
- **THEN** phụ huynh vẫn đọc đủ điểm, kỹ năng yếu nhất và việc tuần tới

### Requirement: Báo cáo bị xoá cùng dữ liệu học sinh
Khi học sinh bị xoá khỏi lớp hoặc phụ huynh rút đồng ý, mọi báo cáo của học sinh đó, kể cả bản đã chốt và lịch sử gửi, SHALL bị xoá cùng lúc với bài làm.

#### Scenario: Xoá học sinh khỏi lớp
- **WHEN** giáo viên xoá học sinh đã có hai báo cáo đã gửi
- **THEN** không còn bản ghi báo cáo nào của học sinh đó trên máy chủ
