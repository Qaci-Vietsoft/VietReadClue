# T34 · Làm quen 3 bước và "Nhiệm vụ hôm nay"

- **Mức** P0, đợt C (C1, C4), đợt feature 2, chạy song song bất cứ lúc nào
- **Ai làm** Agent
- **Trạng thái** Đang làm: T34-1 đã merge; T34-2 (Nhiệm vụ hôm nay) chờ review; T34-3 chưa làm
- **Ước lượng** 3–4 ngày
- **Phụ thuộc** Chỉ bản nền (T22). Chỉ sửa web, không migration. Điểm sau sửa từ T26 vào qua trường tuỳ chọn khi T26 merge.
- **Change OpenSpec** `openspec/changes/add-daily-mission/`
- **Người nhận / PR** (điền khi bắt đầu)

## Mục tiêu

Cho học sinh lý do quay lại mỗi ngày (UC-03, chỉ số ngày 7 ≥ 40%): lần đầu mở app được hỏi lớp, mục tiêu và số phút; trang chủ có "Nhiệm vụ hôm nay" gồm một bài mới đúng ô kỹ năng × thể loại còn yếu và các câu sai đến hạn 1, 3, 7 ngày, vừa số phút đã chọn; có mục tiêu tuần và tổng kết tuần. Mọi thứ lưu trên máy, không tài khoản, không bảng xếp hạng.

## Xong khi

- [ ] Máy trống mở trang chủ thì vào làm quen 3 bước (lớp → mục tiêu + phút → xếp mức hoặc để sau), mọi bước bỏ qua được, không hỏi tên/tuổi/trường, và không yêu cầu mạng nào chứa hồ sơ; máy có tiến độ cũ không bị bắt làm lại.
- [x] "Nhiệm vụ hôm nay" hiện bài mới kèm lý do theo ô yếu nhất (ô ≥ 3 câu, thể loại chưa thử trước), câu ôn đến hạn vừa số phút, ước lượng phút đúng công thức (ví dụ 300 âm tiết + 3 trắc nghiệm + 1 TH + 1 VD + 2 câu ôn = 17 phút), giữ nguyên khi tải lại trong ngày.
- [ ] Thống kê, lên/xuống mức và hàng ôn dùng điểm lần đầu: câu 30% sửa lên 80% vẫn vào hàng ôn và tính 30% (test `npm test`).
- [ ] Mục tiêu tuần hiện n/m ngày (thứ Hai → Chủ nhật), hụt không bị chê; thẻ tổng kết tuần nêu ô tiến bộ nhất, ghi "chưa đủ bài để nhận xét" khi ô dưới 3 câu; không có thứ hạng hay so sánh.
- [ ] Thử tay luồng UC-03 trên 390px và 1280px, kể cả chế độ trình duyệt chặn lưu; `npm test` và `npm run build` xanh.

## Tệp liên quan

- [Change OpenSpec](../openspec/changes/add-daily-mission/) (proposal, design, specs `adaptive/learner-progress`, `adaptive/onboarding`, `adaptive/daily-mission`, tasks)
- [C1, C4 và đợt feature](../docs/roadmap.md), [UC-03 và phép đo E3](../docs/use-cases.md)
- `web/src/progress.ts`, `web/src/progress.test.ts`, mới `web/src/mission.ts`, `web/src/mission.test.ts`, `web/src/pages/Onboarding.tsx`; sửa `web/src/pages/{Home,ProgressPage,Placement}.tsx`, `web/src/App.tsx`
- [T19](T19-p1-tro-choi-hoa-nhe-chuoi-ngay-muc-tieu-tuan.md) (huy hiệu và trò chơi hoá còn lại ở P1), [T30](T30-bao-cao-phu-huynh-toi-thieu.md) (cùng quy tắc ô yếu nhất)

## Chia nhỏ (22/12/2026)

| Ticket | Giai đoạn | Việc | Feature | Nhóm task | Phụ thuộc |
|---|---|---|---|---|---|
| T34-1 | Draft | Làm quen 3 bước, tiến độ theo ô | FR-100, FR-101 | 1, 2 | — |
| T34-2 | MVP | Nhiệm vụ hôm nay | FR-102 | 3 | T34-1 |
| T34-3 | Thử nghiệm | Mục tiêu và tổng kết tuần | FR-103 | 4, 5 | T34-2 |

Test case của từng phần: tab Test case trong `docs/readclue-features.xlsx`.
