# Bài đọc nháp, chờ người biên tập và giáo viên duyệt

12 văn bản, 60 câu hỏi. **Học sinh chưa thấy bài nào ở đây.** Khi nạp, mọi câu đều ở trạng thái nháp (`origin: "ai"`, chưa có `review`).

- 9 văn bản do AI viết nháp. Người biên tập cần đọc, sửa rồi thay trường `editor` bằng tên nhóm hoặc người chịu trách nhiệm.
- 3 bài thơ lấy từ Wikisource tiếng Việt, tác giả đã hết thời hạn bảo hộ. Cần đối chiếu với bản in.
- 3 văn bản thông tin cần giáo viên bộ môn soát kiến thức.

| Bài | Thể loại | Lớp | Tác giả |
|---|---|---|---|
| Chợ Đồng | Thơ | 7 | Nguyễn Khuyến |
| Sông Lấp | Thơ | 8 | Trần Tế Xương |
| Cuốc kêu cảm hứng | Thơ | 9 | Nguyễn Khuyến |
| Chiếc xe đạp của bố | Truyện | 6 | Nhóm ReadClue |
| Tủ sách cuối hành lang | Truyện | 7 | Nhóm ReadClue |
| Chuyến đò cuối | Truyện | 8 | Nhóm ReadClue |
| Chuyện xếp hàng | Nghị luận | 6 | Nhóm ReadClue |
| Nói “em chưa biết” | Nghị luận | 7 | Nhóm ReadClue |
| Đừng vội tin một tấm ảnh | Nghị luận | 8 | Nhóm ReadClue |
| Đom đóm phát sáng để làm gì? | Thông tin | 6 | Nhóm ReadClue |
| Vì sao muối giữ được cá? | Thông tin | 7 | Nhóm ReadClue |
| Con nước lên, con nước xuống | Thông tin | 9 | Nhóm ReadClue |

## Cách duyệt

Chạy trong `server/`:

```sh
cargo run --bin seed -- ../content/drafts --check   # kiểm tệp
cargo run --bin seed -- ../content/drafts           # nạp vào kho ở trạng thái nháp
# giáo viên duyệt từng câu ở trang /duyet
cargo run --bin seed -- --export-approved ../content/drafts --to ../content/seed
```
