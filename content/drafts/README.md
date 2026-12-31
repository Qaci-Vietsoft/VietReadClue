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
