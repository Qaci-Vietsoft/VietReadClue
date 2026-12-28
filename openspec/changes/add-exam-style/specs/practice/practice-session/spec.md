## ADDED Requirements

### Requirement: Bài luyện chuyển sang tự luận khi đủ điều kiện
Văn bản có cả câu trắc nghiệm lẫn câu tự luận nhận biết đã duyệt thì khi AI chấm bật, bài luyện SHALL chỉ đưa câu tự luận, xếp nhận biết, thông hiểu, vận dụng. Khi AI chấm tắt, bài luyện SHALL giữ các câu như trước khi có câu thay thế. Số câu trên thẻ văn bản MUST bằng số câu học sinh thực làm.

#### Scenario: AI chấm bật
- **WHEN** AI chấm bật và giáo viên đã duyệt câu tự luận nhận biết của văn bản
- **THEN** bài luyện chỉ có câu tự luận, bắt đầu bằng câu nhận biết

#### Scenario: AI chấm tắt
- **WHEN** AI chấm tắt và văn bản đã có câu tự luận thay thế được duyệt
- **THEN** học sinh vẫn thấy câu trắc nghiệm, một câu tự luận thông hiểu và một câu vận dụng

#### Scenario: Câu thay thế còn là nháp
- **WHEN** câu tự luận thay thế chưa được duyệt
- **THEN** bài luyện không đổi

#### Scenario: Bài xếp mức
- **WHEN** văn bản đã chuyển sang tự luận
- **THEN** bài xếp mức vẫn dùng câu trắc nghiệm của văn bản
