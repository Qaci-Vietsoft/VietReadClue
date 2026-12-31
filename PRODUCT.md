# Product

<!-- impeccable:product-schema 1 -->

> Nguồn: README, `docs/product-brief.md`, mã đang chạy và các quyết định đã chốt. Mục ghi *(suy ra)* là đọc từ các nguồn đó, chưa được xác nhận riêng.

## Platform

web

## Users

- **Học sinh lớp 6–9 (11–15 tuổi), người dùng chính.** Tự luyện ở nhà, phần lớn trên điện thoại *(suy ra)*. Lớp 9 ôn Đọc hiểu vào lớp 10; lớp 6–7 luyện đọc hằng ngày, chưa nghĩ tới thi.
- **Thầy cô dạy Ngữ văn.** Tạo lớp, giao bài, xem ai cần chú ý, mở bài làm để xem câu trả lời và căn cứ học sinh đã tô.
- **Phụ huynh.** Đồng ý cho con vào lớp và cần biết dữ liệu của con đi đâu. Nhận báo cáo tuần do thầy cô đọc, chốt rồi tự chép hoặc in để gửi; không có trang riêng.

## Product Purpose

Giúp học sinh trả lời câu hỏi đọc hiểu bằng bằng chứng trong văn bản, rồi tự sửa chỗ chưa đúng. Thành công là em tự sửa được và lần sau làm tốt hơn, không phải em ở trong app lâu hơn.

## Positioning

Mỗi câu trả lời đi cùng **câu căn cứ em tự tô trong văn bản**. Chưa đúng thì có gợi ý ba bậc (đoạn cần đọc lại, câu hỏi gợi mở, câu căn cứ) và một lần sửa; điểm lần đầu luôn được giữ. AI gợi mở, không làm hộ.

## Operating Context

- Một lượt luyện: đọc hết văn bản, mở câu hỏi, viết câu trả lời và tô căn cứ, nộp, sửa một lần. Câu chưa đạt quay lại sau 1, 3, 7 ngày.
- Làm đề: có đồng hồ như phòng thi, không có gợi ý trong lúc làm; bài tự lưu trên máy sau mỗi lần gõ.
- Lớp học: học sinh vào bằng mã lớp và biệt danh, không cần tài khoản. Thầy cô đăng nhập Google.

## Capabilities and Constraints

- Bốn thể loại (thơ, truyện, nghị luận, thông tin), ba mức (nhận biết, thông hiểu, vận dụng), mức đọc 1–10.
- Mọi câu học sinh làm (luyện, ôn lại, kiểm tra đầu vào, đề tự soạn) là tự luận. Câu chọn đáp án chỉ còn trong bài nộp cũ và đề thật đã công bố.
- Đề tự soạn phải theo khung đề thật và được giáo viên Ngữ văn duyệt.
- AI chấm chỉ bật khi đã qua bộ đo; khi tắt thì chấm theo từ khoá và phải nói rõ.
- Ngữ liệu: văn bản hết thời hạn bảo hộ hoặc nhóm tự viết; đề thật phải ghi nguồn.
- Một thang điểm cho mọi trang: từ 80%, 60–79%, dưới 60%.
- **Chưa quyết:** cách xác minh phụ huynh (hiện chỉ là ô tích trong máy của em, ticket T14); trang giới thiệu nhóm nghiên cứu.

## Brand Commitments

- Tên: **ReadClue**. Anh em với VietNotion. Từ 31/12/2026 ReadClue cũng dùng màu tím (chủ dự án chọn theo ảnh mẫu), nên hai app phân biệt bằng biểu trưng, bốn màu thể loại và bố cục.
- Giọng với học sinh: gọi "em", câu ngắn, từ thường ngày, nói việc làm tiếp theo. Khen đúng việc em làm được; không chê, không doạ mất chuỗi ngày.
- Giọng với thầy cô và phụ huynh: rõ, đủ thông tin, không quảng cáo. Viết đủ tên kỹ năng khi có chỗ.
- Nhận xét và câu hỏi do AI làm đều có nhãn ghi rõ là AI.

## Evidence on Hand

- 21 văn bản và 105 câu hỏi mẫu trong `content/seed/`; câu mẫu do AI soạn, cần giáo viên duyệt trước khi dùng thật.
- **Không có, không được bịa:** số người dùng, kết quả học tập, lời khen của trường hay phụ huynh, bài báo, giải thưởng, đối tác.

## Product Principles

1. **Căn cứ trước, điểm sau.** Màn nào có câu trả lời thì phải dẫn em về được chỗ trong văn bản.
2. **Mời sửa, không phán xét.** Kết quả luôn kèm một việc em làm được ngay.
3. **Nói thật.** Điểm là ước tính thì ghi là ước tính; chấm theo từ khoá thì nói là theo từ khoá; đáp án tham khảo thì không gọi là chính thức.
4. **Lấy ít dữ liệu nhất.** Tự luyện thì tiến độ chỉ nằm trên máy của em. Vào lớp chỉ cần biệt danh, và bài làm chỉ dùng để thầy cô chấm và theo dõi.
5. **Màn của ai chỉ có việc của người đó.** Học sinh không thấy công cụ của giáo viên.

## Accessibility & Inclusion

- Hướng tới WCAG 2.2 AA: chữ ≥ 4,5:1, viền ô nhập và ô chọn ≥ 3:1, dùng được hết bằng bàn phím, vùng chạm 44px trên điện thoại khi đủ chỗ.
- Màu luôn đi cùng chữ. Học sinh chỉnh được cỡ chữ bài đọc 85–150%. Tôn trọng cài đặt giảm chuyển động.
