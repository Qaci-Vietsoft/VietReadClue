# Tasks

Chỉ sửa web; lệnh chạy trong `web/`. Không cần change nào khác merge trước. Hàm thuần nhận `now` làm tham số để test được ngày/tuần.

## 1. Dữ liệu tiến độ

- [x] 1.1 Thêm vào `progress.ts` các kiểu và trường tuỳ chọn `profile`, `missions`, `reviewLog`, `summarySeen`, `AttemptResult.revisedScore`/`kind` (giữ `version: 1`); cắt `missions` còn 14 ngày, `reviewLog` còn 200 mục khi ghi. Kiểm: `npm test` có ca nạp tiến độ v1 cũ (không có trường mới) giữ nguyên bài và hàng ôn; `clearAll` xoá cả hồ sơ.
- [x] 1.2 `recordReview` ghi thêm `reviewLog` (đúng/sai, đã thuộc); thêm `recordRevision` lưu `revisedScore` mà không đổi `score`, mức hay hàng ôn. Kiểm: test "Sai lần đầu, sửa đạt" (30% → 80%: vào hàng ôn sau 1 ngày, ô kỹ năng × thể loại tính 30%, đếm 1 câu sửa được) và "Bài có sửa không làm lên mức".
- [x] 1.3 `weakestCell` (chưa thử trước, rồi ô ≥ 3 câu thấp nhất, hoà theo số câu rồi VD → TH → NB), `defaultLevelForGrade` (2 × (lớp − 5)), `recommend` dùng ô yếu nhất và điểm phụ theo mục tiêu; `weakestGenre` thành hàm bọc. Kiểm: test "Gợi ý tránh bài vừa làm" (giữ nguyên), "Ô yếu nhất cần đủ 3 câu", "Chưa xếp mức nhưng đã chọn lớp" (lớp 7 → mức 4); `ProgressPage.tsx` vẫn chạy.

## 2. Làm quen 3 bước

- [x] 2.1 `pages/Onboarding.tsx` tại `/lam-quen` (thêm route trong `App.tsx`): bước lớp → mục tiêu + phút (mặc định theo lớp, 15 phút) → xếp mức hoặc "Để sau"; mọi bước có "Để sau"; không ô nhập tên/tuổi/trường. Kiểm: test vitest chọn lớp 9 thấy sẵn "ôn thi vào 10" và 15 phút; bấm "Để sau" ở bước 1 lưu `status: "skipped"`; thử tay đi hết bằng bàn phím.
- [x] 2.2 `Home.tsx` chuyển tới `/lam-quen` khi chưa có hồ sơ, chưa có bài và chưa có mức; có tiến độ cũ thì hiện thẻ mời đóng được. `Placement.tsx` nhận `?tu=lam-quen` để xong thì về trang chủ (chỉ đổi đích quay về). Kiểm: test vitest ba trường hợp (máy trống, đã có tiến độ cũ, đã làm quen); mở DevTools Network khi làm quen: không yêu cầu nào chứa lớp/mục tiêu/phút.
- [x] 2.3 Mục "Hồ sơ của em" ở `ProgressPage.tsx`: sửa lớp, mục tiêu, phút, số ngày mục tiêu tuần (3–7), nút mở lại làm quen. Kiểm: test vitest đổi phút từ 15 sang 30 thì nhiệm vụ ngày mới dùng 30; xoá tiến độ rồi về trang chủ thấy bước 1.

## 3. Nhiệm vụ hôm nay

- [ ] 3.1 `web/src/mission.ts`: `estimateMinutes` (150 âm tiết/phút, trắc nghiệm 1, trả lời ngắn 3, vận dụng 5, ôn 2, làm tròn lên từng phần), `pickReviews` (hạn ≤ cuối hôm nay, quá hạn lâu nhất trước, vừa số phút, bài mới luôn có), `todayMission` (giữ nguyên trong ngày, thay bài đã bị gỡ), `missionStatus` (suy ra từ `attempts`/`reviewLog`), lý do chọn bài. Kiểm: `npm test mission` có ca 300 âm tiết + 3 trắc nghiệm + 1 TH + 1 VD + 2 câu ôn = 17 phút, ca 15 phút với 4 câu đến hạn chỉ lấy 1 câu, ca gọi hai lần trong ngày cùng kết quả, ca bài bị gỡ được thay, ca học sinh mới nhận lý do "thể loại em chưa thử", ca ô yếu nhất vận dụng × nghị luận.
- [ ] 3.2 Thẻ "Nhiệm vụ hôm nay" ở đầu `Home.tsx`: bài mới + lý do + phút, câu ôn (mở trang ôn đúng câu), trạng thái xong, "Đã xong nhiệm vụ hôm nay" + luyện thêm, trạng thái rỗng khi kho trống, "Hôm nay chưa có câu cần ôn". Kiểm: test vitest với dữ liệu giả lập 4 trạng thái; thử tay trên 390px và 1280px: nộp bài mới rồi quay lại thấy dấu xong, tải lại trang không đổi bài.

## 4. Mục tiêu và tổng kết tuần

- [ ] 4.1 `weekKey`, `weeklyProgress` (ngày đạt = ngày xong bài mới của nhiệm vụ, thứ Hai → Chủ nhật), `weeklySummary` (ngày đạt/mục tiêu, số bài, số câu, ô tiến bộ nhất và cần luyện nhất theo `score` với ngưỡng 3 câu, câu sửa được, câu ôn đã thuộc, câu nhận xét từ mẫu). Kiểm: `npm test mission` có ca thứ Năm 2/5, ca tuần mới về 0/5 không có chuỗi chê, ca ô vận dụng × nghị luận 40% → 65% là tiến bộ nhất, ca 2 câu ghi "chưa đủ bài để nhận xét".
- [ ] 4.2 Dải mục tiêu tuần và thẻ tổng kết (đóng được, ghi `summarySeen`) ở `Home.tsx`; mục "Tuần trước" ở `ProgressPage.tsx`; rà các chuỗi trong `mission.ts` không có lời chê, thứ hạng hay so sánh. Kiểm: test vitest thẻ tổng kết hiện từ thứ Hai và mất sau khi đóng; `grep -i "xếp hạng\|hạng\|bạn khác" web/src` không có chuỗi giao diện nào như vậy.

## 5. Kiểm tích hợp

- [ ] 5.1 Luồng UC-03 trên bản chạy với dữ liệu giả lập: máy trống → làm quen 3 bước → nhiệm vụ hôm nay → làm bài mới → ôn câu đến hạn → "Đã xong"; đổi giờ máy sang thứ Hai tuần sau thấy tổng kết. Kiểm: `npm test`, `npm run build` xanh; thử tay 390px và 1280px, chế độ riêng tư (chặn lưu) vẫn luyện được.

## Workflow follow-up

- Sau khi review xong và merge: `openspec archive add-daily-mission`.
- Lệnh archive ghi capability mới vào `openspec/specs/onboarding/` và `openspec/specs/daily-mission/` một cấp: chuyển hai thư mục vào `openspec/specs/adaptive/onboarding/` và `openspec/specs/adaptive/daily-mission/`; kiểm `openspec list --specs` thấy hai capability mới và `adaptive/learner-progress` đã cập nhật.
- Cập nhật trạng thái T34 trong `tickets/README.md` và tệp ticket.
