# Design

## D1. Bộ kiểm chỉ áp cho khung có khai dạng câu

`exam_style::problems` chạy khi khung có `cau[].dang`. Khung cũ và đề thật trong ngân hàng không khai dạng ở khung nên không bị chặn. Gọi từ `bin/seed.rs` và `drafting.rs`, không gọi trong `ExamFile::check`, vì `check` còn dùng cho đề thật (đề thật không cần "không quá dễ").

## D2. "Quá dễ" đo bằng cách nộp chính văn bản làm bài

Lấy toàn văn làm câu trả lời rồi chấm từ khoá. Câu thông hiểu, vận dụng được quá 50% điểm là câu hỏi điều có sẵn trong bài. Mức 50% chừa chỗ cho nửa "chỉ ra từ ngữ" của câu "chỉ ra và nêu tác dụng". Đây là chặn dưới, không thay giáo viên đánh giá độ khó: phiếu duyệt vẫn hỏi độ khó 1–5.

## D3. Mức, loại, điểm lấy từ khung

`draft-content --exam` chỉ nhận từ mô hình số câu, dạng, lời hỏi, hướng dẫn chấm, căn cứ và giải thích. Mô hình không đổi được cấu trúc đề. Sai thì thử lại một lần kèm danh sách lỗi, vẫn sai thì không ghi tệp. Hiện chỉ hỗ trợ khung một văn bản, toàn tự luận.

## D4. Bài luyện chỉ có tự luận

Quyết định cuối tháng 12/2026 của chủ dự án, thay quy tắc cũ "AI chấm tắt thì vẫn dùng trắc nghiệm". `practice_order` chỉ giữ câu `short`, xếp nhận biết → thông hiểu → vận dụng, không phụ thuộc AI chấm. Bài luyện, bài giao, xếp mức, độ phủ, dữ liệu demo và `question_count` cùng dùng quy tắc này.

- **Đường chấm vẫn nhận mọi câu đã duyệt**, kể cả trắc nghiệm, nên lần làm đang dở không hỏng.
- **Nạp tệp không xoá câu nữa.** Câu không còn trong tệp chuyển sang `rejected`. Trước đây lệnh nạp `DELETE` rồi chèn lại, kéo theo xoá `submission_answers` của bài đã nộp. Câu cùng loại, cùng đề bài giữ nguyên mã.
- **Xếp mức chấm bằng từ khoá** ở `POST /api/questions/:id/check` với `{ "text" }`. Vẫn nhận `{ "choice" }` cho trang cũ còn mở.
- **Câu trắc nghiệm mới bị từ chối** ở đường giáo viên tự soạn và ở nút duyệt; câu của đề thật không bị ảnh hưởng.

Đánh đổi: khi AI chấm tắt, câu tự luận được chấm bằng từ khoá. Bộ chấm này đọc đúng bài thiếu ý, lạc đề, chép văn bản, phủ định, ra lệnh cho máy, nhưng vẫn báo thiếu khi học sinh diễn đạt khác hẳn (xem `soi-cham --chi-tu-khoa`). Giáo viên sửa được từng ý ở bài giao.

## D5. Câu do AI soạn có nguồn `ai`

63 câu tự luận và 4 đề mang `origin: "ai"`, không có `review`. `--approve-demo` không duyệt sẵn câu `ai`, nên không câu nào tới học sinh trước khi giáo viên duyệt trên `/duyet`. Vì vậy cho tới khi 63 câu này được duyệt, mỗi bài trong kho chỉ có 2 câu (1 thông hiểu, 1 vận dụng).

## Rủi ro

- Điểm và độ dài của khung lớp 6, 7 là giả định, ghi trong `gia_dinh`.
- 29 bài thử chấm là bài giả lập do người phát triển gán nhãn, không phải bằng chứng đạt ngưỡng T24.
- Khi AI chấm bật mà mô hình lỗi hoặc hết trần, câu tự luận vẫn được chấm bằng từ khoá (có thông báo cho học sinh).
