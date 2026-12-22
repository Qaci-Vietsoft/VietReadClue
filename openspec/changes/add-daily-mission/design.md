# Design

## Context

- `web/src/progress.ts` giữ toàn bộ tiến độ tự luyện ở khoá `readclue.progress.v1` (`Progress { version: 1, level, attempts, review }`); `mastery`, `weakestGenre`, `recommend` (mức hiện tại hoặc 4, tránh 5 bài gần nhất, thưởng −1,5 cho thể loại yếu), `recordAttempt`, `recordReview`, `dueReviews`, `streak`. `store.tsx` bọc `load/save` trong context.
- `pages/Home.tsx` hiện nút xếp mức hoặc "Luyện bài tiếp theo", thẻ thống kê và nút ôn câu đến hạn.
- `GET /api/passages` trả `PassageSummary` (không có số âm tiết hay loại câu); `GET /api/passages/:id` trả các câu đã tách và câu hỏi công khai (`kind`, `skill`).
- Ràng buộc: tự luyện không gửi gì lên máy chủ; không thu thông tin cá nhân; trình duyệt chặn lưu vẫn luyện được; change này chỉ sửa web.
- Change song song: T26 viết lại `pages/Practice.tsx` và thêm lần sửa; T31 thêm `web/src/exam.ts` (khoá riêng) và sửa một dòng ở `ProgressPage.tsx`; T30 dùng cùng quy tắc ô yếu nhất ở máy chủ.

## Goals / Non-Goals

**Goals:**
- Mọi quy tắc chọn nhiệm vụ là hàm thuần trong `mission.ts`/`progress.ts`, test được bằng vitest với thời điểm truyền vào.
- Tương thích ngược: tiến độ v1 cũ đọc được, không mất bài hay hàng ôn.
- Không chặn T26: điểm sau sửa vào qua trường tuỳ chọn, không đổi chữ ký hàm đang dùng.

**Non-Goals:**
- Câu nhận xét tuần do AI viết, huy hiệu (T19, P1), thông báo đẩy/nhắc giờ học, đồng bộ nhiều máy (C6).
- Đưa đề thi thử (T31) vào nhiệm vụ: xem lại sau khi T31 merge.
- Đổi trang ôn tập `Review.tsx` hay bài xếp mức `Placement.tsx` (ngoài việc gọi từ bước 3).

## Decisions

### 1. Mở rộng `Progress` v1 bằng trường tuỳ chọn
```ts
interface Profile { grade: 6|7|8|9|null; goal: "on_thi_10"|"moi_ngay"; minutesPerDay: 10|15|20|30;
                    weeklyDays: number /*3–7*/; status: "done"|"skipped"; at: string }
interface MissionDay { day: string /*YYYY-MM-DD giờ máy*/; passageId: string|null; reason: Reason;
                       reviewIds: string[]; minutes: { read: number; questions: number; review: number } }
interface ReviewLog { questionId: string; at: string; correct: boolean; graduated: boolean }
interface AttemptResult { questionId; skill; score /*= điểm lần đầu*/; revisedScore?: number }
interface Progress { version: 1; level; attempts; review;
                     profile?: Profile; missions?: MissionDay[] /*14 ngày gần nhất*/;
                     reviewLog?: ReviewLog[] /*200 mục*/; summarySeen?: string /*tuần đã đóng thẻ*/ }
```
Giữ `version: 1` vì chỉ thêm trường tuỳ chọn; `load` cũ vẫn nhận, `clearAll` xoá hết một khoá nên hồ sơ cũng mất. `kind` của từng câu cần cho tổng kết nên `AttemptResult` thêm `kind?` (tuỳ chọn, bài cũ coi là không rõ).
*Phương án khác:* khoá `readclue.profile.v1` riêng: hai khoá phải xoá đồng bộ và dễ lệch; lên `version: 2` có hàm chuyển: không cần khi chỉ thêm trường.

### 2. Điểm lần đầu là `score`, điểm sau sửa là `revisedScore`
Giao diện cho T26: `recordAttempt(p, attempt)` giữ nguyên; T26 điền `score` = điểm lần đầu và `revisedScore` khi học sinh sửa (gọi `recordRevision(p, passageId, questionId, revisedScore)` nếu lần sửa đến sau khi đã ghi bài). `mastery`, `adjustLevel`, điều kiện vào hàng ôn chỉ đọc `score`. "Câu sửa được" = `score < 0,6 && revisedScore >= 0,6`. Trước khi T26 merge, không có `revisedScore` và mọi thứ chạy như hiện nay.

### 3. Ô yếu nhất (`weakestCell`) thay `weakestGenre`
- Thể loại có trong kho mà chưa có câu nào → trả `{genre, skill: null, reason: "chua_thu"}`; nhiều thể loại như vậy thì theo thứ tự cố định nghị luận → thông tin → truyện → thơ (ưu tiên dạng gặp nhiều ở đề vào 10, giữ kết quả ổn định).
- Ngược lại: ô có `n ≥ 3` (hằng `MIN_OBS = 3`, cùng T30), trung bình thấp nhất; hoà → `n` lớn hơn → vận dụng, thông hiểu, nhận biết. Không ô nào đủ 3 câu → thể loại có ít câu nhất, lý do "chua_du".
- `recommend` dùng thể loại của ô yếu nhất thay `weakestGenre`, giữ trọng số cũ; thêm điểm phụ nhỏ (−0,5) theo mục tiêu: `on_thi_10` cho văn bản lớp 9, `moi_ngay` cho văn bản đúng lớp đã chọn. `weakestGenre` giữ làm hàm bọc để không vỡ chỗ gọi cũ (`ProgressPage.tsx`).
- Mức mặc định khi `level === null`: có lớp thì `2 × (lớp − 5)` (lớp 6 → 2 … lớp 9 → 8, cùng ánh xạ lớp → mức của T25), không thì 4 như hiện nay.

### 4. Chọn nhiệm vụ (`mission.ts`)
- `todayMission(p, passages, now)`: nếu `missions` có ngày hôm nay và bài vẫn còn trong `passages` → trả lại nguyên; bài đã bị gỡ → chọn lại phần bài mới, giữ câu ôn. Không thì chọn mới và trả kèm bản `Progress` để `store.update` lưu.
- Bài mới = `recommend(...)` loại bài đã làm hôm nay; cần `GET /api/passages/:id` của bài đó để đếm âm tiết (tách theo khoảng trắng trên các câu đã tách) và loại câu. Ước lượng tính lại khi chi tiết bài về; trong lúc chờ hiện "đang ước lượng".
- Câu ôn: `p.review` có `due ≤ cuối ngày hôm nay`, sắp `due` tăng dần (quá hạn lâu nhất trước), thêm từng câu khi `bài mới + 2 × (k+1) ≤ minutesPerDay`.
- Hằng số ước lượng trong một chỗ: `READ_SYLLABLES_PER_MIN = 150`, `MCQ = 1`, `SHORT = 3`, `SHORT_VAN_DUNG = 5`, `REVIEW = 2`; làm tròn lên ở phần đọc, phần câu hỏi, phần ôn.
- Trạng thái xong suy ra, không lưu cờ: bài mới xong khi có `attempt` của `passageId` đó trong ngày; câu ôn xong khi `reviewLog` có mục trong ngày. Vì vậy `Practice.tsx`/`Review.tsx` không phải sửa; `recordReview` (cùng tệp `progress.ts`) ghi thêm `reviewLog`.
- "Ngày" = ngày lịch theo giờ máy (`YYYY-MM-DD` từ `getFullYear/Month/Date`), giống `streak`.

### 5. Mục tiêu và tổng kết tuần
- Tuần = thứ Hai 00:00 → Chủ nhật 23:59 giờ máy (`weekKey` = ngày thứ Hai). Ngày đạt = ngày có `MissionDay` mà bài mới xong trong ngày đó.
- `weeklySummary(p, weekKey)` trả số liệu: ngày đạt/mục tiêu, số bài, số câu, `mastery` theo `score` của tuần đó so với tuần trước (ô ≥ 3 câu ở cả hai tuần mới so tiến bộ), câu sửa được, câu ôn đã thuộc (`graduated`). Câu nhận xét ghép từ mẫu cố định trong `mission.ts` (ví dụ "Tuần này em tiến bộ nhất ở {kỹ năng} trong {thể loại}: từ {a}% lên {b}%."), không gọi máy chủ.
- Thẻ hiện từ thứ Hai khi `summarySeen !== weekKey(tuần trước)` và tuần trước có ít nhất một bài; đóng thẻ ghi `summarySeen`. Trang tiến độ có mục "Tuần trước".
*Phương án khác:* AI viết nhận xét từ số liệu tổng hợp (roadmap C4): cần gửi số liệu tự luyện lên máy chủ, trái `adaptive/learner-progress`; để mở (Open Questions).

### 6. Giao diện
- `pages/Onboarding.tsx` tại `/lam-quen`: 3 bước, nút lớn, "Để sau" ở mọi bước, bước 3 dẫn tới `/xep-muc?tu=lam-quen` (xong thì về trang chủ). `Home.tsx` chuyển hướng tới `/lam-quen` khi `!profile && attempts.length === 0 && level === null`; có tiến độ cũ mà chưa có hồ sơ thì hiện thẻ mời đóng được.
- `Home.tsx`: thẻ "Nhiệm vụ hôm nay" ở đầu (bài mới + lý do + phút, danh sách câu ôn, trạng thái xong), dải mục tiêu tuần (n/m ngày, không đỏ khi hụt), thẻ tổng kết tuần. Giữ phần giới thiệu bên dưới.
- `ProgressPage.tsx`: mục "Hồ sơ của em" sửa lớp/mục tiêu/phút/số ngày mục tiêu, mở lại làm quen, mục "Tuần trước".
- Không có thành phần nào hiện thứ hạng hay so sánh; lời lẽ theo giọng khích lệ (danh sách chuỗi nằm trong `mission.ts` để rà soát một chỗ). Kiểm 390px và 1280px, điều hướng bàn phím ở 3 bước.

## Risks / Trade-offs

- [Nhiệm vụ cần thêm một yêu cầu `GET /api/passages/:id` mỗi lần mở trang chủ] → chỉ gọi khi chưa có `minutes` cho ngày hôm nay; lưu kết quả ước lượng vào `MissionDay`.
- [Giờ máy sai hoặc đổi múi giờ làm ngày/tuần lệch] → chấp nhận; nhiệm vụ chỉ là gợi ý; ngày 7 của T29 đo ở máy chủ bằng sự kiện, không dùng số liệu này.
- [Kho ít bài (trước khi T25 xong) làm nhiệm vụ lặp bài] → `recommend` vẫn tránh 5 bài gần nhất; hết bài mới thì chọn bài cũ có điểm thấp nhất và ghi "Làm lại để củng cố".
- [T26 sửa `Practice.tsx` cùng lúc] → change này không sửa `Practice.tsx`; chỉ thêm trường tuỳ chọn trong `progress.ts`, T26 rebase lên.
- [Ánh xạ lớp → mức mặc định đổi khi T25 hiệu chỉnh] → hằng số một chỗ (`defaultLevelForGrade`), sửa cùng PR của T25 nếu ánh xạ khác.
- [Dữ liệu `missions`/`reviewLog` phình] → cắt còn 14 ngày và 200 mục khi ghi.

## Migration Plan

Không có migration. Phát hành web; người dùng cũ giữ tiến độ, thấy thẻ mời chọn lớp/mục tiêu. Rollback: hoàn tác bản web; trường tuỳ chọn thừa trong localStorage bị bỏ qua.

## Open Questions

- Có muốn thêm câu nhận xét tuần do AI viết cho học sinh trong lớp (đã có đồng ý của phụ huynh, dữ liệu đã ở máy chủ) sau thử nghiệm không: không ảnh hưởng change này.
