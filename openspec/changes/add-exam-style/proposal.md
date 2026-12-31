# Proposal

## Why

Đề thật gần như toàn tự luận: 88/90 đề vào 10 chính thức 2025–2026 trong danh mục không có câu trắc nghiệm nào, hai ma trận cuối kì I lớp 6 và 7 giáo viên cung cấp cũng vậy. ReadClue đang ra 60% trắc nghiệm (63/105 câu) trên văn bản ngắn (thơ trung vị 56 chữ so với 132 chữ ở đề thật), nhiều câu tra cứu là trả lời được. Học sinh làm lần đầu thấy dễ rồi bỏ.

Nguyên nhân nằm trong mã: lệnh soạn câu cố định 3 trắc nghiệm + 2 trả lời ngắn cho mọi văn bản, không biết điểm, dạng câu hay độ dài của đề thật.

## What Changes

- **Khung đề ghi cả phong cách.** Mẫu đề có thêm kỳ thi, khối, khoảng số chữ của văn bản và các dạng câu được phép ở từng vị trí. Thêm khung cuối kì I lớp 6 và lớp 7; bổ sung khung Hà Nội 2026.
- **Bộ kiểm chặn đề lệch khung hoặc quá dễ.** Chạy trong `seed --check` nên CI chặn: sai dạng, sai độ dài, câu vận dụng không ghi độ dài đoạn viết, chép lại văn bản mà được quá nửa điểm câu thông hiểu/vận dụng.
- **`draft-content --exam <mã khung>`** soạn cả đề tự luận theo khung, luôn là bản nháp.
- **Câu đếm số lượng** ("ghi lại ba hình ảnh") có `so_can`, điểm chia theo số đáp án đúng.
- **Điểm theo mô hình khi mô hình đã chấm**, từ khoá không còn kéo điểm lên (sửa trong `add-rubric-item-grading`).
- **Bài luyện, bài giao và bài xếp mức chỉ còn tự luận**, dù AI chấm bật hay tắt. 63 câu trắc nghiệm của 21 bài được rút khỏi kho luyện (giữ lại trong cơ sở dữ liệu để bài đã nộp vẫn đọc được); 63 câu tự luận thay thế ở trạng thái nháp, chờ giáo viên duyệt.
- 10 đề nháp (4 lớp 9, 3 lớp 6, 3 lớp 7) và phiếu duyệt cho giáo viên Ngữ văn.

## Capabilities

### New Capabilities

- `content/exam-style`: phong cách ra đề theo khung đề thật, bộ kiểm quá dễ, soạn đề theo khung.

### Modified Capabilities

- `practice/practice-session`: bài luyện chỉ có câu tự luận; bài đã nộp có trắc nghiệm vẫn đọc được.
- `adaptive/placement`: xếp mức bằng câu tự luận nhận biết, chấm bằng từ khoá.

## Impact

- Máy chủ: `exam.rs`, mới `exam_style.rs`, `drafting.rs`, `bin/{seed,draft_content}.rs`, `grading.rs`, `routes/practice.rs`; `llm-gateway` thêm `Task::DraftExam`. Không có migration.
- Nội dung: `content/exams/`, `content/exams/templates/`, `content/seed/`.
- Web: trang chủ mời đề đúng lớp, Kho đề xếp đề luyện lên đầu. `GET /api/exams` trả thêm `khoi`, `ky_thi`, `loai`.
- Người: giáo viên Ngữ văn duyệt 10 đề và 73 câu của bài đang mở (63 câu mới, 10 câu viết lại); chốt các giả định ghi trong `gia_dinh` của khung; gán nhãn ít nhất 80 bài để đạt ngưỡng T24 trước khi bật AI chấm.
