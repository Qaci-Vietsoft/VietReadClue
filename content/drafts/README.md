# Bài đọc nháp, chờ người biên tập và giáo viên duyệt

32 văn bản, 160 câu hỏi, tất cả là tự luận. **Học sinh chưa thấy bài nào ở đây.** Khi nạp, mọi câu đều ở trạng thái nháp (`origin: "ai"`, chưa có `review`).

- 24 văn bản do AI viết nháp. Người biên tập cần đọc, sửa rồi thay trường `editor` bằng tên nhóm hoặc người chịu trách nhiệm.
- 8 bài thơ lấy từ Wikisource tiếng Việt, tác giả đã hết thời hạn bảo hộ. Cần đối chiếu với bản in và xem bài có trong SGK đang dùng không.
- 8 văn bản thông tin cần giáo viên bộ môn soát kiến thức. Bài “Khi biển kéo bạn ra xa” là hướng dẫn an toàn, cần soát kĩ nhất.

Phiếu để đọc và ghi chú nằm ở [../PHIEU-DUYET.md](../PHIEU-DUYET.md).

| Bài | Thể loại | Lớp | Tác giả |
|---|---|---|---|
| Chiếc xe đạp của bố | Truyện | 6 | Nhóm ReadClue |
| Con thuyền chở khách | Truyện | 6 | Nhóm ReadClue |
| Rổ khế trên bờ tường | Truyện | 6 | Nhóm ReadClue |
| Khung cửa có vạch | Truyện | 7 | Nhóm ReadClue |
| Tủ sách cuối hành lang | Truyện | 7 | Nhóm ReadClue |
| Chiếc đồng hồ chạy chậm | Truyện | 8 | Nhóm ReadClue |
| Chuyến đò cuối | Truyện | 8 | Nhóm ReadClue |
| Đêm canh đê | Truyện | 9 | Nhóm ReadClue |
| Chổi rơm của bà | Thơ | 6 | Nhóm ReadClue |
| Chợ Đồng | Thơ | 7 | Nguyễn Khuyến |
| Lên lão | Thơ | 7 | Nguyễn Khuyến |
| Áo bông che bạn | Thơ | 7 | Trần Tế Xương |
| Chiều hôm nhớ nhà | Thơ | 8 | Bà Huyện Thanh Quan |
| Nước lụt Hà Nam | Thơ | 8 | Nguyễn Khuyến |
| Sông Lấp | Thơ | 8 | Trần Tế Xương |
| Cuốc kêu cảm hứng | Thơ | 9 | Nguyễn Khuyến |
| Thăng Long thành hoài cổ | Thơ | 9 | Bà Huyện Thanh Quan |
| Chuyện xếp hàng | Nghị luận | 6 | Nhóm ReadClue |
| Hai tiếng cảm ơn | Nghị luận | 6 | Nhóm ReadClue |
| Nói “em chưa biết” | Nghị luận | 7 | Nhóm ReadClue |
| Sau một trận thua | Nghị luận | 7 | Nhóm ReadClue |
| Có máy tìm kiếm rồi, cần gì phải nhớ? | Nghị luận | 8 | Nhóm ReadClue |
| Đừng vội tin một tấm ảnh | Nghị luận | 8 | Nhóm ReadClue |
| Khác ý kiến không phải là chống nhau | Nghị luận | 9 | Nhóm ReadClue |
| Vì sao gà mái đảo trứng? | Thông tin | 6 | Nhóm ReadClue |
| Đom đóm phát sáng để làm gì? | Thông tin | 6 | Nhóm ReadClue |
| Ngôi nhà đứng trên cột | Thông tin | 7 | Nhóm ReadClue |
| Vì sao muối giữ được cá? | Thông tin | 7 | Nhóm ReadClue |
| Cây tre trong gió bão | Thông tin | 8 | Nhóm ReadClue |
| Khi biển kéo bạn ra xa | Thông tin | 8 | Nhóm ReadClue |
| Con nước lên, con nước xuống | Thông tin | 9 | Nhóm ReadClue |
| Học bài trong lúc ngủ | Thông tin | 9 | Nhóm ReadClue |

## Cách duyệt

Chạy trong `server/`:

```sh
cargo run --bin seed -- ../content/drafts --check   # kiểm tệp
cargo run --bin seed -- ../content/drafts           # nạp vào kho ở trạng thái nháp
# giáo viên duyệt từng câu ở trang /duyet
cargo run --bin seed -- --export-approved ../content/drafts --to ../content/seed
```

## Văn bản trong SGK Ngữ văn 7

Sáu bài có `in_textbook: true`, bộ Kết nối tri thức, tính thêm ngoài số ở đầu trang. Mục lục cả sách ở [../sgk/lop-7.json](../sgk/lop-7.json): 23 bài còn bản quyền chỉ có tên, tác giả và ba câu gợi mở, không có toàn văn.

| Bài | Nguồn | Người duyệt cần xem |
|---|---|---|
| Đẽo cày giữa đường | Truyện dân gian, kể lại | Câu kết là phần nhóm thêm |
| Ếch ngồi đáy giếng | Trang Tử, kể lại | So với bản dịch trong SGK, tránh trùng lời |
| Con mối và con kiến | Nam Hương (1899–1960), nguyên văn | “Kiến ở các chú” có thể in nhầm chữ “ơi” |
| Tục ngữ về thiên nhiên, lao động và con người | Dân gian, chọn 12 câu | Lời từng câu so với bản in |
| Con hổ có nghĩa | Vũ Trinh, kể lại | So với bản dịch trong SGK, tránh trùng lời |
| Cuộc chạm trán trên đại dương (trích) | Giuyn Véc-nơ, dịch mới từ tiếng Pháp và rút gọn | Bản dịch, tên phiên âm |

“Gò Me” (Hoàng Tố Nguyên) có thể đã hết thời hạn bảo hộ từ đầu năm 2026, cần xác nhận năm mất của tác giả trước khi đưa toàn văn.
