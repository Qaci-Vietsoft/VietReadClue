# Spec Delta

## MODIFIED Requirements

### Requirement: Người duyệt sửa và đổi trạng thái câu hỏi
Người có khoá duyệt SHALL xem câu hỏi của kho dùng chung theo trạng thái kèm văn bản, đáp án, rubric và căn cứ; sửa nội dung câu hỏi, lựa chọn, đáp án, rubric, căn cứ (chọn bằng số câu), giải thích; và chuyển trạng thái. Hệ thống MUST ghi người duyệt và thời điểm. Câu của văn bản riêng giáo viên không nằm trong hàng duyệt này.

#### Scenario: Câu trắc nghiệm sửa thành không hợp lệ
- **WHEN** người duyệt lưu câu trắc nghiệm có ít hơn 2 lựa chọn hoặc đáp án ngoài khoảng
- **THEN** yêu cầu bị từ chối với lời báo rõ, câu hỏi không đổi

#### Scenario: Rubric thiếu từ khoá
- **WHEN** người duyệt lưu câu trả lời ngắn có một ý rubric không có từ khoá nào
- **THEN** yêu cầu bị từ chối

#### Scenario: Căn cứ ngoài văn bản
- **WHEN** người duyệt đặt căn cứ là số câu vượt quá số câu của văn bản
- **THEN** yêu cầu bị từ chối

#### Scenario: Khoá duyệt không thấy câu của văn bản riêng
- **WHEN** người có khoá duyệt xem hàng câu nháp hoặc sửa một câu của văn bản riêng giáo viên
- **THEN** câu đó không có trong hàng, yêu cầu sửa trả không tìm thấy

### Requirement: AI soạn nháp câu hỏi
Khi máy chủ có cấu hình mô hình, người duyệt (với văn bản kho chung) hoặc giáo viên sở hữu (với văn bản riêng) SHALL nhờ AI soạn câu hỏi cho văn bản theo khung 3 mức (nhận biết, thông hiểu, vận dụng). Câu AI soạn MUST vào trạng thái `draft` với nguồn `ai`; câu không hợp lệ (câu trắc nghiệm, kỹ năng lạ, câu không có rubric) bị bỏ qua. Không có mô hình thì yêu cầu trả lời là dịch vụ chưa sẵn sàng.

#### Scenario: Chưa cấu hình mô hình
- **WHEN** người duyệt yêu cầu AI soạn nháp mà máy chủ chưa cấu hình mô hình
- **THEN** hệ thống trả lỗi "chưa cấu hình mô hình ngôn ngữ" và không tạo câu nào

#### Scenario: Câu AI soạn vào hàng chờ
- **WHEN** AI trả về 5 câu hợp lệ
- **THEN** 5 câu ở trạng thái `draft`, nguồn `ai`, học sinh chưa thấy

#### Scenario: Giáo viên khác nhờ AI soạn cho văn bản riêng
- **WHEN** giáo viên B yêu cầu AI soạn nháp cho văn bản riêng của giáo viên A
- **THEN** yêu cầu trả không tìm thấy và không lời gọi mô hình nào được gửi

## ADDED Requirements

### Requirement: Giáo viên duyệt câu hỏi của văn bản riêng bằng tài khoản
Giáo viên sở hữu văn bản riêng SHALL xem, sửa và đổi trạng thái câu hỏi của văn bản đó bằng phiên tài khoản, trên cùng màn duyệt và với cùng quy tắc hợp lệ như người duyệt kho chung; không cần khoá duyệt. Hệ thống MUST ghi giáo viên duyệt và thời điểm. Giáo viên khác và khoá duyệt MUST NOT xem hay sửa các câu này.

#### Scenario: Giáo viên duyệt câu AI soạn
- **WHEN** giáo viên sửa gợi ý một ý rubric rồi chuyển câu sang `approved`
- **THEN** câu được lưu với người duyệt là giáo viên đó và xuất hiện trong bài giao của lớp

#### Scenario: Giáo viên khác sửa câu
- **WHEN** giáo viên B gửi yêu cầu sửa một câu của văn bản riêng giáo viên A
- **THEN** yêu cầu trả không tìm thấy và câu không đổi

### Requirement: Giáo viên thêm câu tự soạn cho văn bản riêng
Giáo viên sở hữu SHALL thêm câu tự luận tự soạn cho văn bản riêng, với cùng quy tắc hợp lệ (mỗi ý rubric có từ khoá, căn cứ trong văn bản). Hệ thống MUST từ chối câu trắc nghiệm mới, kèm lời nhắc chọn loại Tự luận; câu trắc nghiệm đã có được giữ lại nhưng không tới học sinh. Câu tự soạn có nguồn `teacher`, vào trạng thái `draft` cho tới khi giáo viên duyệt.

#### Scenario: Tự thêm câu khi không có mô hình
- **WHEN** máy chủ không có mô hình và giáo viên thêm một câu trả lời ngắn có rubric 2 ý
- **THEN** câu được lưu ở trạng thái `draft`, nguồn `teacher`, và giáo viên duyệt được ngay

#### Scenario: Thêm câu trắc nghiệm
- **WHEN** giáo viên gửi một câu có các lựa chọn A, B
- **THEN** yêu cầu bị từ chối với lời nhắc bài luyện chỉ dùng câu tự luận, không câu nào được lưu

### Requirement: Ghi câu AI soạn bị sửa trước khi duyệt
Với mỗi câu nguồn `ai`, hệ thống SHALL ghi câu đã được sửa nội dung (đề, lựa chọn, đáp án, rubric, căn cứ, giải thích) trước khi duyệt hay chưa, để đếm câu duyệt nguyên, sửa rồi duyệt và bị loại. Chỉ đổi trạng thái không tính là sửa.

#### Scenario: Duyệt nguyên
- **WHEN** giáo viên chuyển một câu AI soạn sang `approved` mà không đổi nội dung
- **THEN** câu được đếm là duyệt nguyên

#### Scenario: Sửa rồi duyệt
- **WHEN** giáo viên đổi một lựa chọn của câu AI soạn rồi duyệt
- **THEN** câu được đếm là sửa rồi duyệt
