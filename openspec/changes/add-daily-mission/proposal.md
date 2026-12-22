# Proposal

## Why

Học sinh hiện không có lý do để quay lại ngoài chuỗi ngày: trang chủ chỉ có nút "Luyện bài tiếp theo", gợi ý theo thể loại yếu nhất mà bỏ qua kỹ năng, câu sai đến hạn nằm ở trang riêng, và lần đầu mở app học sinh bị đưa thẳng vào bài xếp mức mà không được hỏi lớp hay mục tiêu. Thử nghiệm cần quay lại ngày 7 ≥ 40% (phụ lục E3) và UC-03 cần "Nhiệm vụ hôm nay" đúng kỹ năng × thể loại yếu cùng câu sai đến hạn 1, 3, 7 ngày (roadmap C1, C4).

## What Changes

- **Làm quen 3 bước** khi mở lần đầu: chọn lớp 6–9 → mục tiêu (ôn thi vào 10 hoặc luyện mỗi ngày) và số phút mỗi ngày → xếp mức (làm ngay hoặc để sau). Bước nào cũng bỏ qua được; không hỏi tên, tuổi, trường; lưu trên máy, đổi lại được.
- **Nhiệm vụ hôm nay** ở trang chủ: 1 bài mới vừa sức thuộc thể loại của ô kỹ năng × thể loại yếu nhất (kèm lý do chọn) và các câu sai đến hạn, giới hạn theo số phút mỗi ngày, có ước lượng phút; giữ nguyên trong ngày, đánh dấu phần đã xong.
- **Mục tiêu tuần**: số ngày hoàn thành bài mới của nhiệm vụ trên mục tiêu (mặc định 5, chỉnh 3–7), tuần bắt đầu thứ Hai; hụt mục tiêu không bị trừ hay chê.
- **Tổng kết tuần** tạo trên máy từ số liệu: số ngày đạt, số bài, ô tiến bộ nhất và ô cần luyện nhất, số câu ôn đã thuộc; câu nhận xét theo mẫu, không gửi dữ liệu lên máy chủ; thiếu dữ liệu thì ghi "chưa đủ bài để nhận xét".
- **Không bảng xếp hạng**, không so sánh với học sinh khác, không chia sẻ công khai.
- **Tiến độ dùng điểm lần đầu**: thống kê, lên/xuống mức và hàng ôn dùng điểm lần đầu; điểm sau sửa (T26) lưu riêng. Ô yếu nhất chỉ xét ô có ít nhất 3 câu quan sát (cùng quy tắc T30 dùng trên dữ liệu lớp).
- Chỉ sửa web; không đổi API, không migration. Câu nhận xét do AI viết và huy hiệu (roadmap C4) chưa làm: AI cần gửi số liệu học sinh tự luyện lên máy chủ, trái ràng buộc lưu trên máy; huy hiệu thuộc T19 (P1).

## Capabilities

### New Capabilities

- `adaptive/onboarding`: làm quen 3 bước lần đầu mở app (lớp, mục tiêu và số phút, xếp mức), bỏ qua được, lưu trên máy, và cách hồ sơ đó điều chỉnh gợi ý.
- `adaptive/daily-mission`: nhiệm vụ hôm nay (bài mới theo ô yếu nhất + câu sai đến hạn, ước lượng phút, ổn định trong ngày), mục tiêu tuần, tổng kết tuần trên máy, không xếp hạng công khai.

### Modified Capabilities

- `adaptive/learner-progress`: thống kê và gợi ý chuyển từ "thể loại yếu nhất" sang "ô kỹ năng × thể loại yếu nhất có đủ 3 câu quan sát", có mức mặc định theo lớp đã chọn; thêm quy tắc mọi thống kê, lên/xuống mức và hàng ôn dùng điểm lần đầu.

## Impact

- Web: `web/src/progress.ts` (hồ sơ làm quen, ô yếu nhất, điểm lần đầu/lần sửa, nhật ký ôn), mới `web/src/mission.ts` (chọn nhiệm vụ, ước lượng phút, mục tiêu và tổng kết tuần), mới `pages/Onboarding.tsx`, sửa `pages/Home.tsx`, `pages/ProgressPage.tsx`, `App.tsx` (đường `/lam-quen`), `progress.test.ts` + `mission.test.ts`.
- Dữ liệu trên máy: thêm trường tuỳ chọn vào `readclue.progress.v1`; tiến độ cũ đọc được, không mất.
- Máy chủ: không đổi. Dùng `GET /api/passages` và `GET /api/passages/:id` sẵn có.
- Giao diện với change khác: T26 truyền điểm lần sửa vào `recordAttempt` qua trường tuỳ chọn; T31 lưu lịch sử đề ở khoá riêng và gọi xoá cùng "Xoá tiến độ"; T30 dùng cùng quy tắc ô yếu nhất (≥ 3 câu) trên dữ liệu lớp.
