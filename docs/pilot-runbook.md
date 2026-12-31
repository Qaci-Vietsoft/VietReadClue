# Sổ tay chạy lớp thử nghiệm (bản nháp)

20 học sinh lớp 9, 14 ngày. Người vận hành làm theo thứ tự; bước sau chỉ bắt đầu khi bước trước đạt.

## 1. Trước khi nhận học sinh thật

1. **Người phụ trách pháp chế duyệt chính sách và phiếu.** Nội dung nháp ở `web/src/policyText.ts` (trang `/chinh-sach`) và `web/public/phieu-dong-y.html`. Bốn điểm phải chốt trước khi duyệt:
   - thời hạn giữ dữ liệu sau thử nghiệm (đề xuất 30 ngày rồi xoá lớp);
   - thời hạn xử lý yêu cầu xoá (đề xuất 72 giờ);
   - địa chỉ liên hệ chính thức;
   - có gửi câu trả lời cho mô hình AI ở nước ngoài hay không.
2. Sửa hai tệp theo ý kiến duyệt, bỏ dòng "Bản nháp" ở phiếu, dựng lại giao diện.
3. Dựng bản thử nghiệm riêng (cơ sở dữ liệu riêng, **không** đặt `READCLUE_DEMO_MODE`). Đặt `READCLUE_POLICY_VERSION`, `READCLUE_POLICY_APPROVED_ON` theo văn bản duyệt và `READCLUE_PILOT_KEY` (ít nhất 12 ký tự).
4. Kiểm `/api/health` có `demo: false`; `/chinh-sach` hiện đúng phiên bản và ngày.
5. Hai đề trước/sau đã được giáo viên Ngữ văn duyệt. Trong lúc thử nghiệm, hai đề này tự ẩn khỏi Kho đề chung.
6. Các bài sẽ giao trong ngày 2–13 đã được duyệt đủ 5 câu tự luận (phiếu: `content/PHIEU-DUYET.md`). Bài chưa duyệt đủ chỉ có 1 hoặc 2 câu.
7. Nói trước với thầy cô: máy chấm theo từ khoá, em trả lời đúng bằng từ khác có thể bị chấm thiếu. Thầy cô xem lại ý bị chấm "chưa đạt" trước khi bấm "Duyệt xong".

> Chưa đặt phiên bản chính sách thì máy chủ vẫn chấm bài nhưng **không lưu bài của lớp nào**, kể cả lớp đang dùng từ trước.

## 2. Tuần 0: thầy cô và phiếu

1. Thầy cô tạo lớp, gửi liên kết hoặc QR, phát phiếu giấy.
2. Nhận phiếu nào thì bấm "Xác nhận phiếu" cho em đó, chọn đúng kênh gia đình đã đánh dấu. ReadClue không giữ bản chụp phiếu.
3. Em quá 7 ngày chưa có phiếu và chưa có bài lưu sẽ tự bị xoá khỏi lớp.
4. Thầy cô bấm giờ một buổi soạn và chấm theo cách cũ, nhập ở khối "Lớp thử nghiệm từ …" trong trang lớp (khối này hiện sau khi ghi danh).
5. Diễn tập trọn luồng với 3 tài khoản thử rồi xoá lớp diễn tập.

## 3. Lịch 14 ngày

Các lệnh chạy trong `server/`, có `DATABASE_URL` của bản thử nghiệm.

| Khi nào | Lệnh hoặc việc | Kiểm |
|---|---|---|
| Đủ phiếu, trước ngày 1 | `cargo run --bin pilot -- enroll --class <MÃ> --day1 <YYYY-MM-DD> --exam-a <id> --exam-b <id>` | In số học sinh. Còn em thiếu phiếu thì lệnh từ chối. |
| Ngày 1 | Cả lớp làm "Đề đầu" ở trang Lớp của em | Bảng điểm đủ bài nộp |
| Cuối ngày 1 | `… pilot -- group --class <MÃ>` | Hai nhóm chênh nhau không quá 1 em ở mỗi nửa điểm |
| Ngày 2–13 | Một nhóm làm bài thầy cô giao, nhóm kia tự chọn. Họp nhanh 10 phút mỗi ngày. | Lỗi chặn học sinh được sửa trong 24 giờ |
| Mỗi lần chấm xong | Thầy cô bấm "Duyệt xong", điền phút chờ và phút làm ngoài ứng dụng | `/thong-ke-thu-nghiem` có số phút |
| Ngày 7 | Xem tỉ lệ quay lại | Ngưỡng 40% |
| Ngày 14 | "Đề cuối" tự mở | Đếm em làm đủ hai đề |
| Sau ngày 14 | `… pilot -- price --class <MÃ>`; thầy cô chốt báo cáo và gửi riêng liên kết hỏi giá | Bấm "Đã gửi" cho từng nhà: chỉ nhà đã đánh dấu gửi mới vào mẫu số |
| 72 giờ sau | Đọc tỉ lệ chấp nhận giá | Ngưỡng 30% |
| Cuối cùng | `… pilot -- end --class <MÃ>` | Số liệu được chốt, đường nối mã ẩn danh với học sinh bị xoá. **Không hoàn tác được.** |

## 4. Khi gia đình đổi ý

- Phụ huynh nhắn thầy cô, hoặc gửi mẫu ở `/chinh-sach`. Mẫu này không tự xoá vì ai có mã lớp cũng gửi được.
- Thầy cô hỏi lại qua kênh quen thuộc, rồi bấm "Phiếu" ở dòng của em, chọn "Rút đồng ý và xoá". Bài làm, báo cáo, phiếu và sự kiện của em mất ngay, không khôi phục được.

## 5. Dừng khẩn cấp

Bỏ trống `READCLUE_POLICY_VERSION` rồi khởi động lại: mọi lớp quay về trạng thái không lưu thêm dữ liệu. Dữ liệu đã có không mất.

## Còn thiếu

Tên người trực, kênh nhận góp ý và ngày bắt đầu. Cần một người khác trong nhóm đọc và nêu lại được các bước.
