# T38 · Kho đề thật có nguồn (Phase 1)

- **Mức** P0, MVP 1 tháng: Đọc hiểu lớp 9, đề vào 10 năm 2025–2026
- **Ai làm** Cả hai
- **Trạng thái** Đang làm
- **Change OpenSpec** `openspec/changes/add-exam-bank/`
- **Người nhận / PR** (điền khi bắt đầu)

## Mục tiêu

Từ 2025 đề Ngữ văn lấy ngữ liệu ngoài SGK (Công văn 3175/BGDĐT-GDTrH). Gom đề thật đã công bố thành kho có nguồn rõ (năm, địa phương, đơn vị ra đề, link gốc, đáp án chính thức hay tham khảo) để học sinh làm trực tiếp, luyện theo dạng câu hỏi qua nhiều đề, và để Phase 2 cho AI tạo câu/đề tương đương khi đã hết câu thật.

## Đã có (23/12/2026)

- Danh mục `content/exams/catalog/2025.csv`: đề chính thức 61/63 tỉnh (58 đối chiếu 2 nguồn; đáp án chính thức của Sở chỉ có Hà Nội, TP.HCM), thêm 9 đề minh họa/tham khảo. Thiếu Cà Mau, Vĩnh Long (xét tuyển).
- Danh mục `content/exams/catalog/2026.csv`: đề chính thức 29/34 tỉnh (cả 29 đối chiếu 2 nguồn, chưa có đáp án chính thức), thêm 6 đề minh họa. Thiếu Cao Bằng, Điện Biên, Vĩnh Long; Lâm Đồng, Cà Mau xét tuyển.
- Toàn văn ở `corpus/private/exams/{2025,2026}/` (gitignore, chưa kiểm bản quyền).
- Lưu ý nguồn: Sở gần như không đăng đề lên web; bản chữ từ trang tổng hợp (Loigiaihay/Tuyensinh247 cùng hệ thống, HOCMAI, HoaTieu), đối chiếu bằng ảnh đề trên VietJack. Bình Thuận 2025 là đề "phỏng lại theo lời kể", cần soát.

## Chia nhỏ

| Ticket | Việc | Nhóm task | Ai làm |
|---|---|---|---|
| T38-1 | Danh mục (xong), bảng dạng câu hỏi, chuẩn hoá toàn văn sang JSON | 1 | Agent |
| T38-2 | Lược đồ `0006`, nạp đề thật, cổng quyền sử dụng, API kho đề và luyện theo dạng | 2, 3 | Agent |
| T38-3 | Web: trang Kho đề, làm đề thật có/không giờ, nhãn đáp án, link đề gốc | 4.1, 4.2 | Agent |
| T38-4 | Web: luyện theo dạng, lịch sử và dạng hay mất điểm trên máy | 4.3, 4.4 | Agent |
| T38-5 | Xác nhận quyền sử dụng ngữ liệu; giáo viên duyệt dạng câu và barem | 5 | Người |

## Xong khi

- [ ] Trên máy (bật xem trước): lọc thơ 2026, tìm "thanh thao", làm đề Hà Nội 2026 có giờ, xem chữa có nhãn "Đáp án tham khảo".
- [ ] Luyện 10 câu "Biện pháp tu từ và tác dụng" trong thơ từ nhiều tỉnh; hết câu thật thì báo rõ.
- [ ] Tiến độ hiện dạng hay mất điểm.
- [ ] Bản mạng không hiện toàn văn chưa xác nhận quyền; repo không chứa toàn văn đề thật.

## Phase 2 (ticket sau)

AI Question/Exam Generator theo cấu trúc và dạng câu của đề thật, AI Reading Practice theo chủ đề và trình độ, AI Feedback tự luận, Adaptive theo dạng hay mất điểm, Teacher Workspace xuất Word/PDF. Nội dung AI tạo luôn mang nhãn riêng.
