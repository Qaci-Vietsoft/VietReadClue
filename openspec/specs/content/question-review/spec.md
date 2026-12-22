# content/question-review Specification

## Purpose

Quy trình đưa câu hỏi vào kho: mọi câu hỏi, kể cả do AI soạn, chỉ đến tay học sinh sau khi người duyệt kiểm và chấp nhận.

**Mức:** P0 (T05, T06)

## Requirements

### Requirement: Chỉ câu hỏi đã duyệt đến học sinh
Mỗi câu hỏi SHALL có trạng thái `draft`, `approved` hoặc `rejected` và nguồn `seed`, `ai` hoặc `teacher`. Bài luyện, xếp mức và chấm bài MUST chỉ dùng câu hỏi `approved`.

#### Scenario: Câu nháp không hiện cho học sinh
- **WHEN** một câu hỏi đang ở trạng thái `draft`
- **THEN** câu đó không có trong bài luyện, bài xếp mức, và không chấm được

### Requirement: Người duyệt sửa và đổi trạng thái câu hỏi
Người có khoá duyệt SHALL xem câu hỏi theo trạng thái kèm văn bản, đáp án, rubric và căn cứ; sửa nội dung câu hỏi, lựa chọn, đáp án, rubric, căn cứ (chọn bằng số câu), giải thích; và chuyển trạng thái. Hệ thống MUST ghi người duyệt và thời điểm.

#### Scenario: Câu trắc nghiệm sửa thành không hợp lệ
- **WHEN** người duyệt lưu câu trắc nghiệm có ít hơn 2 lựa chọn hoặc đáp án ngoài khoảng
- **THEN** yêu cầu bị từ chối với lời báo rõ, câu hỏi không đổi

#### Scenario: Rubric thiếu từ khoá
- **WHEN** người duyệt lưu câu trả lời ngắn có một ý rubric không có từ khoá nào
- **THEN** yêu cầu bị từ chối

#### Scenario: Căn cứ ngoài văn bản
- **WHEN** người duyệt đặt căn cứ là số câu vượt quá số câu của văn bản
- **THEN** yêu cầu bị từ chối

### Requirement: AI soạn nháp câu hỏi
Khi máy chủ có cấu hình mô hình, người duyệt SHALL nhờ AI soạn câu hỏi cho một văn bản theo khung 3 mức (nhận biết, thông hiểu, vận dụng). Câu AI soạn MUST vào trạng thái `draft` với nguồn `ai`; câu không hợp lệ (thiếu lựa chọn, đáp án sai khoảng, kỹ năng lạ, trả lời ngắn không có rubric) bị bỏ qua. Không có mô hình thì yêu cầu trả lời là dịch vụ chưa sẵn sàng.

#### Scenario: Chưa cấu hình mô hình
- **WHEN** người duyệt yêu cầu AI soạn nháp mà máy chủ chưa cấu hình mô hình
- **THEN** hệ thống trả lỗi "chưa cấu hình mô hình ngôn ngữ" và không tạo câu nào

#### Scenario: Câu AI soạn vào hàng chờ
- **WHEN** AI trả về 5 câu hợp lệ
- **THEN** 5 câu ở trạng thái `draft`, nguồn `ai`, học sinh chưa thấy
