# Kịch bản demo ReadClue (dưới 7 phút)

Chạy trên bản demo dùng dữ liệu giả lập (`READCLUE_DEMO_MODE=true`). Nói rõ ngay từ đầu: lớp, học sinh và điểm đều là dữ liệu bịa.

## Trước giờ demo

| Lúc | Việc | Đạt khi |
|---|---|---|
| 1 ngày | `az containerapp update … --min-replicas 1` | Mở trang không phải chờ máy khởi động |
| 1 ngày | Giáo viên duyệt đủ 5 câu của một đề "Vào 10 theo mẫu Hà Nội" và phần 1 của `content/PHIEU-DUYET.md` trên `/duyet` | Kho đề có đề Hà Nội để làm; bài luyện có đủ 5 câu |
| 1 ngày | Quay sẵn video toàn bộ kịch bản | Có tệp trên máy, mở được khi mất mạng |
| 1 giờ | `READCLUE_DEMO_MODE=true cargo run --bin seed -- --demo --teacher-email <email người trình bày>` | In ra "lớp mẫu DEMQ9A với 25 học sinh giả lập" |
| 1 giờ | Mở `/api/health` | `db: true`, `demo: true`; `model: true` nếu muốn cho xem AI soạn câu |
| 30 phút | Đăng nhập Google ở `/giao-vien`, để sẵn một thẻ trình duyệt | Thấy lớp mẫu |
| 30 phút | Mở thẻ ẩn danh thứ hai làm học sinh, gõ trả lời 3 câu làm quen, chọn lớp 9 và mục tiêu ôn vào 10 | Trang Hôm nay có "Nhiệm vụ hôm nay" |
| 30 phút | Chép sẵn một văn bản nghị luận khoảng 250 chữ mình có quyền dùng | Dán được ngay |

Lệnh nạp lại lớp mẫu xoá mọi thay đổi của lần demo trước. Nó từ chối chạy nếu cơ sở dữ liệu có lớp thật.

## Các bước

| Phút | Thao tác | Người xem thấy | Use case |
|---|---|---|---|
| 0:00–1:00 | Thẻ học sinh: Kho đề → "Vào 10 theo mẫu Hà Nội" → Bắt đầu. Gõ hai câu, câu 3 cố tình thiếu ý. Nộp. | Đề có đồng hồ. Có điểm lần đầu trên thang 4 và điểm theo mức. Mỗi câu ghi ý đã nêu, ý còn thiếu; không lộ đáp án. | UC-01 |
| 1:00–2:45 | Bấm "Chữa bài". Ở câu 3 mở gợi ý 1, rồi gợi ý 2. Tô câu căn cứ trong văn bản, viết lại, "Nộp lại câu này". | Gợi ý mở từng bước. Điểm sau sửa hiện bên cạnh, điểm lần đầu giữ nguyên. | UC-02 |
| 2:45–3:30 | Mở "Hôm nay", rồi "Tiến độ". | Nhiệm vụ hôm nay kèm lý do chọn bài, câu cần ôn, tổng kết tuần trước. | UC-03 |
| 3:30–4:30 | Thẻ giáo viên: lớp mẫu, Bảng điểm. Chỉ ba thẻ "Ai cần chú ý". | Kỹ năng yếu nhất của lớp, em chưa nộp, em tụt điểm. | UC-06 |
| 4:30–5:15 | Bài làm → "Kiểm bài" một bài chưa kiểm. Đổi một ý sang "Đạt", bấm "Đã kiểm, bài tiếp theo". | Chỗ em viết được gạch chân theo từng ý. Điểm đổi ngay. | UC-06 |
| 5:15–6:00 | Danh sách lớp → "Nhập văn bản", dán, "Lưu và soạn câu hỏi". Duyệt một câu. | AI soạn 5 câu tự luận nháp (2 nhận biết, 2 thông hiểu, 1 vận dụng); học sinh chỉ thấy câu thầy cô đã duyệt. | UC-05 |
| 6:00–6:45 | Học sinh → em **Mây** → "Báo cáo". Sau đó mở em **Đom Đóm**. | Mây: 2,5/4 lần đầu, 3/4 sau khi sửa, một kỹ năng cần luyện, một việc tuần tới. Đom Đóm chưa có bài nên ghi "chưa đủ bài để nhận xét". | UC-08 |

Tổng: 6 phút 45 giây.

## Khi có sự cố

| Sự cố | Làm gì |
|---|---|
| Mô hình lỗi hoặc hết lượt | Tiếp tục bình thường: máy chấm theo từ khoá và ghi rõ như vậy. Bước nhập văn bản báo chưa soạn được; bấm "Thêm câu" để tự viết một câu. |
| Trang ghi "Đang khởi động máy chủ" | Chờ 10–20 giây, trong lúc đó nói về vấn đề của giáo viên. |
| Mất mạng | Mở video quay sẵn. |
| Bấm nhầm, lớp mẫu bị đổi | Chạy lại lệnh `seed --demo`. |

## Câu hỏi hay gặp

- **Sao không có trắc nghiệm?** Đề thật vào 10 là tự luận, nên bài luyện cũng toàn tự luận. Đề thật đã công bố thì giữ nguyên câu của đề.
- **Máy chấm bằng gì?** Hiện chấm theo từ khoá của từng ý. Em diễn đạt đúng nhưng dùng từ khác vẫn có thể bị chấm thiếu, nên thầy cô sửa được điểm từng ý. AI chấm chỉ bật khi đạt bộ đo 80 bài do giáo viên chấm.

## Chưa kiểm

Thời lượng trên là ước tính theo thao tác, chưa bấm giờ trên bản đã đưa lên mạng. Cần chạy trọn hai lần (máy tính và điện thoại) rồi ghi lại thời gian từng phần.
