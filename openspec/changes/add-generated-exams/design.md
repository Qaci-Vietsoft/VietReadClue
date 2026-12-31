# Design

## 1. Hai nhóm văn bản

| Nhóm | Điều kiện | Nơi để đề | Học sinh thấy |
|---|---|---|---|
| A | tác giả mất trên 50 năm, có trong `content/sources.json` | `content/exams/` | khi giáo viên duyệt đủ câu |
| B | tác giả còn được bảo hộ, `license: unverified` | `corpus/private/de-moi/` (gitignore) | khi có phép và giáo viên duyệt đủ câu |

Mặc định là từ chối: `ExamFile.noi_bo` là `false`, chỉ `seed` và `draft-content` bật khi thư mục nằm dưới `corpus/private/`. Cổng ẩn đề `unverified` ở `routes/exam.rs` dùng lại của `add-exam-bank`.

## 2. Khung

Khung lấy số câu, điểm, mức và dạng hay gặp nhất của nhóm đề cùng kỳ thi, lớp, thể loại. Đề đều là tự luận, dù đề thật lớp 6–7 có lẫn trắc nghiệm (quyết định cũ của nhóm). Đề vào 10 năm 2023 thuộc chương trình cũ nên không dùng để lập khung. Mức và dạng trong đề thật do mô hình gắn: soát nhanh 30 câu thấy khoảng 2 câu lệch.

## 3. Chống chép

- Câu hỏi có cụm 10 âm tiết trùng với lời hỏi của đề thật thì báo lỗi. Cụm xuất hiện ở từ ba đề thật trở lên là cách nói chung nên không tính.
- Văn bản được so với mục lục SGK (tên bài) và với toàn bộ đề, kho và 825 trang SGK đang có (cụm 8 chữ).

## 4. Ai soạn câu hỏi

Sáu đề đầu chạy qua `draft-content` với mô hình đang cấu hình (Gemini flash-lite). Trong 32 câu có 2 câu sai kiến thức (từ láy không có trong dòng thơ, gọi nhầm đảo ngữ) và từ khoá chấm quá dài để khớp bài làm. Vì vậy 160 câu của 30 đề do một mô hình AI khác, lớn hơn soạn, rồi qua đúng bộ kiểm của `seed --check`. Lệnh `draft-content` vẫn giữ cho lần sau. Dù máy nào soạn, đề đều mang nhãn AI soạn và chờ giáo viên duyệt.
