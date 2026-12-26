# Design

## D1. Bộ kiểm chỉ áp cho khung có khai dạng câu

`exam_style::problems` chạy khi khung có `cau[].dang`. Khung cũ và đề thật trong ngân hàng không khai dạng ở khung nên không bị chặn. Gọi từ `bin/seed.rs` và `drafting.rs`, không gọi trong `ExamFile::check`, vì `check` còn dùng cho đề thật (đề thật không cần "không quá dễ").

## D2. "Quá dễ" đo bằng cách nộp chính văn bản làm bài

Lấy toàn văn làm câu trả lời rồi chấm từ khoá. Câu thông hiểu, vận dụng được quá 50% điểm là câu hỏi điều có sẵn trong bài. Mức 50% chừa chỗ cho nửa "chỉ ra từ ngữ" của câu "chỉ ra và nêu tác dụng". Đây là chặn dưới, không thay giáo viên đánh giá độ khó: phiếu duyệt vẫn hỏi độ khó 1–5.

## D3. Mức, loại, điểm lấy từ khung

`draft-content --exam` chỉ nhận từ mô hình số câu, dạng, lời hỏi, hướng dẫn chấm, căn cứ và giải thích. Mô hình không đổi được cấu trúc đề. Sai thì thử lại một lần kèm danh sách lỗi, vẫn sai thì không ghi tệp. Hiện chỉ hỗ trợ khung một văn bản, toàn tự luận.

## D4. Chọn câu cho bài luyện

Không thêm cột. Văn bản "đã chuyển" là văn bản có cả trắc nghiệm lẫn câu tự luận **nhận biết** đã duyệt.

| | AI chấm bật | AI chấm tắt |
|---|---|---|
| Đã chuyển | chỉ câu tự luận, nhận biết → thông hiểu → vận dụng | trắc nghiệm + câu tự luận đầu tiên của thông hiểu và của vận dụng (như trước) |
| Chưa chuyển | mọi câu | mọi câu |

AI chấm tắt thì không chuyển, vì chấm từ khoá chỉ đúng 17/29 bài trong lần thử. Đường chấm vẫn nhận mọi câu đã duyệt, nên bài đang làm dở không hỏng khi cấu hình đổi. `question_count` trên thẻ tính bằng cùng một hàm.

## D5. Câu do AI soạn có nguồn `ai`

63 câu tự luận và 4 đề mang `origin: "ai"`, không có `review`. `--approve-demo` không duyệt sẵn câu `ai`, nên không câu nào tới học sinh trước khi giáo viên duyệt trên `/duyet`.

## Rủi ro

- Điểm và độ dài của khung lớp 6, 7 là giả định, ghi trong `gia_dinh`.
- 29 bài thử chấm là bài giả lập do người phát triển gán nhãn, không phải bằng chứng đạt ngưỡng T24.
- Khi AI chấm bật mà mô hình lỗi hoặc hết trần, câu tự luận vẫn được chấm bằng từ khoá (có thông báo cho học sinh).
