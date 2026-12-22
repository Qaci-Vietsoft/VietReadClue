# Proposal

## Why

Học sinh lớp 9 ôn vào 10 cần làm đề Đọc hiểu đúng cấu trúc thật, có giờ, biết mình mất điểm ở câu nào rồi chuyển thẳng sang sửa (UC-01). Bài luyện hiện có trộn trắc nghiệm với trả lời ngắn và chấm trên thang 0–1, không giống đề Hà Nội 2026 (5 câu tự luận, 0,5 + 0,5 + 1 + 1 + 1 = 4 điểm). Demo tuần 3 mở đầu bằng đề thi thử (B4), báo cáo phụ huynh (T30) cần điểm lần đầu theo thang của đề, và thử nghiệm (T29) cần hai đề tương đương cho ngày 1 và ngày 14.

## What Changes

- **Mẫu đề gắn tỉnh và năm.** Mỗi mẫu ghi tỉnh, năm thi, thời gian, số văn bản, từng câu với mức (nhận biết, thông hiểu, vận dụng) và điểm; tổng điểm là tổng các câu. Làm mẫu Hà Nội 2026 trước; cấu trúc dữ liệu đủ để thêm TP.HCM (2 văn bản, 3 + 1) hay Thanh Hoá (tổng 3) mà không đổi mã. Không gọi một mẫu bằng tên tỉnh khác.
- **Đề thi thử tách khỏi bài luyện.** Một đề gồm mẫu, văn bản riêng và câu hỏi đã duyệt cho từng câu của mẫu. Văn bản và câu của đề không xuất hiện trong thư viện, bài luyện, xếp mức hay ôn tập. Đề chỉ hiện khi đủ câu đã duyệt đúng cấu trúc. Câu đề do AI soạn bằng `draft-content` (T25) theo mẫu và qua giáo viên duyệt.
- **Làm đề có đồng hồ.** Đếm ngược theo thời gian của mẫu, nhắc khi còn 5 phút, hết giờ tự nộp; tải lại trang không mất bài và không dừng đồng hồ. Không có gợi ý trong lúc làm.
- **Chấm theo thang của đề, khoá điểm lần đầu.** Mỗi câu = tỉ lệ ý đạt có trọng số (kết quả chấm từng ý của T23) × điểm của câu; tổng theo thang của đề, không làm tròn bước 0,25. Điểm lần nộp đầu được khoá (theo "lần làm" của T26) trước khi mở chế độ chữa; luôn ghi "điểm ước tính trên bài đã làm, không dự báo điểm thi thật".
- **Nhận xét từng câu và điểm theo mức.** Mỗi câu hiện điểm đạt/điểm tối đa, các ý "đã nêu / còn thiếu" bằng gợi ý của ý, nhận xét; bảng điểm theo mức nhận biết/thông hiểu/vận dụng.
- **Chế độ chữa.** Sau khi khoá, mỗi câu được xem gợi ý 3 bậc và sửa một lần (T26); điểm sau sửa ghi riêng; đáp án, giải thích, căn cứ đúng chỉ hiện sau khi sửa hoặc bỏ sửa.
- **Qua lớp.** Giáo viên giao đề thi thử cho lớp; bài làm của học sinh trong lớp (đã có phụ huynh đồng ý) được ghi cùng thời gian làm để T30/T33 dùng. Tự luyện không ghi gì lên máy chủ; lịch sử điểm lưu trên máy.
- Phần Viết ngoài phạm vi (P2): trang đề ghi rõ đề thật còn phần Viết chưa chấm.
- Migration `0005_mock_exam.sql`.

## Capabilities

### New Capabilities

- `practice/mock-exam`: đề thi thử Đọc hiểu vào 10 theo mẫu tỉnh và năm: mẫu đề có thang điểm, đề tách khỏi bài luyện, đồng hồ, chấm theo thang của đề từ kết quả chấm từng ý, khoá điểm lần đầu, nhận xét từng câu, điểm theo mức, chế độ chữa, giao qua lớp.

### Modified Capabilities

- (không có: không đổi requirement của `practice/grading`, `practice/practice-session`, `content/corpus` hay `classroom/classes`; việc ẩn văn bản và câu của đề khỏi bài luyện được đặc tả trong `practice/mock-exam`.)

## Impact

- Migration `0005_mock_exam.sql`: bảng `exam_templates`, `exams`, `exam_passages`; cột `questions.exam_id`, `questions.exam_part`, `assignments.exam_id`, `submissions.exam_id`, `submissions.elapsed_seconds`, `submissions.timed_out`.
- Máy chủ: mới `routes/exam.rs`, `src/exam.rs` (tính điểm theo thang, kiểm cấu trúc); sửa nhỏ `routes/mod.rs`/`routes/practice.rs` (lọc câu và văn bản của đề khỏi bài luyện, xếp mức), `routes/classroom.rs` (bài giao có `exam_id` trong `/api/me`), đường gợi ý của T26 (chặn gợi ý câu đề trước khi nộp); `content.rs`/`bin/seed.rs` nạp mẫu đề và đề; `bin/draft-content.rs` thêm `--exam <mẫu>`.
- Web: mới `pages/Exam.tsx`, `pages/ExamList.tsx`, `web/src/exam.ts` (bài nháp, đồng hồ, lịch sử điểm trên máy); thêm mục "Đề thi thử" vào điều hướng; `pages/ClassPage.tsx` mở bài giao là đề; `pages/Teacher.tsx` giao đề.
- Nội dung: `content/exams/templates/ha-noi-2026.json`, ít nhất 2 đề Hà Nội tương đương trong `content/exams/`.
- Phụ thuộc: T23 (kết quả chấm từng ý `cham_y`, `submission_answers.items`), T25 (`draft-content`, kiểm nạp), T26 (lần làm, lần sửa, gợi ý) cho phần chữa bài, T27 (`current_teacher`, `owned_class`) cho giao đề.
