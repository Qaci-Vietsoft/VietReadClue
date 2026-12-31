# Ghi chú phát hành (bản nháp, chưa gắn phiên bản)

Gồm những thay đổi sau v0.4.1.

## Học sinh

- Bài luyện, bài giao, câu ôn và bài xếp mức chỉ còn câu tự luận, xếp từ nhận biết đến vận dụng như đề thật. Đề thật đã công bố giữ nguyên câu của đề.
- Bài đã nộp trước đây có câu trắc nghiệm vẫn mở lại được, điểm không đổi.
- Danh sách bài hiện câu mở đầu của từng văn bản.
- Chấm theo từ khoá chặt hơn: chép lại văn bản, trả lời phủ định hoặc lạc đề không còn được điểm oan trong bộ thử. Từ ngắn phải đúng dấu khi em gõ có dấu ("bỏ" không bị nhận là "bố").

- Sáu buổi học có cô Mây (cô giáo ảo) giảng bằng lời soạn sẵn và clip giọng dựng sẵn; cô cũng có mặt ở các màn đọc, luyện, đề. Lời do AI soạn, chủ dự án duyệt ngày 31/12/2026, chưa có giáo viên Ngữ văn nào duyệt.
- Giao diện mới; giới thiệu ReadClue chuyển sang trang riêng.

## Giáo viên

- Lớp học, sửa điểm từng ý, nhập văn bản riêng, báo cáo phụ huynh, phiếu đồng ý và lớp thử nghiệm.
- Câu mới của thầy cô là tự luận. Câu trắc nghiệm đã duyệt trong văn bản riêng được giữ lại nhưng không đưa cho học sinh nữa.
- Văn bản riêng đã thu hồi khỏi lớp thì học sinh lớp đó cũng không mở được gợi ý.
- Phiếu duyệt chung cho mọi bài đọc và câu hỏi: `content/PHIEU-DUYET.md`.

## Cần biết trước khi đưa lên

- Các câu do AI soạn chờ giáo viên duyệt. Trước khi duyệt, mỗi bài đang mở chỉ có 1 hoặc 2 câu.
- Máy chấm theo từ khoá còn chấm thiếu khi em diễn đạt bằng từ khác.
- AI chấm vẫn tắt cho tới khi đạt bộ đo 80 bài do giáo viên chấm.
- Chưa có chính sách quyền riêng tư được duyệt thì máy chủ không lưu bài của lớp nào.
- Các bước triển khai: `deploy/README.md`, mục "Khi đưa bản bài luyện toàn tự luận lên".
- Hỏi đáp AI với cô Mây (`READCLUE_TUTOR`) để tắt trên trang thật. [Điều khoản Gemini API](https://ai.google.dev/gemini-api/terms) (bản hiệu lực 23/3/2026) không cho dùng trong dịch vụ hướng tới người dưới 18 tuổi, và chính sách nháp chưa nói gì tới việc gửi lời học sinh hỏi. Tắt thì cô giảng theo kịch bản, chưa rẽ theo câu trả lời em viết.
