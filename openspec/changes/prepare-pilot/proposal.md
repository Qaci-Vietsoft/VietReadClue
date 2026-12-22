# Proposal

## Why

Sau demo, ReadClue phải chạy thử với 20 học sinh lớp 9 trong 14 ngày để quyết định có đi tiếp không (roadmap mục F, docs/use-cases.md phụ lục E). Hai thứ đang thiếu: (1) điều kiện pháp lý để nhận dữ liệu trẻ 11–15 tuổi (Luật BVDLCN 91/2025, NĐ 356/2025) mới chỉ là một ô tick học sinh tự bấm khi vào lớp, chưa có xác nhận của giáo viên, trang chính sách, đường rút lại và xoá; (2) chưa có cách đo bốn ngưỡng quyết định (GV tiết kiệm ≥ 30% thời gian, AI khớp GV ≥ 85%, quay lại ngày 7 ≥ 40%, ≥ 30% PH chấp nhận 79.000đ/tháng) với tử số, mẫu số rõ ràng mà không ghi nội dung bài làm.

## What Changes

- **Đồng ý của phụ huynh cho lớp thật:** trên bản thật (không phải chế độ dữ liệu giả lập), học sinh vào lớp ở trạng thái chờ; giáo viên xác nhận "đã có phiếu đồng ý" (hình thức phiếu, kênh nhận báo cáo, phiên bản chính sách) thì máy chủ mới lưu bài làm. Chưa có phiên bản chính sách đã duyệt thì không xác nhận được.
- **Trang chính sách quyền riêng tư** công khai và mẫu phiếu đồng ý tải được; nội dung do mentor/pháp chế duyệt (việc của người).
- **Rút lại đồng ý và xoá dữ liệu:** GV thực hiện theo yêu cầu của PH, xoá ngay mọi dữ liệu của học sinh; PH gửi được yêu cầu từ trang chính sách mà không cần tài khoản hay mua gì. GV xoá tài khoản thì mọi lớp và dữ liệu học sinh trong đó bị xoá sau khi GV xem số bị ảnh hưởng và xác nhận.
- **Ghi danh lớp thử nghiệm:** chỉ khi 100% học sinh có xác nhận; mỗi em nhận mã giả ngẫu nhiên, thứ tự đề trước/sau (2 đề thi thử tương đương của T31), và sau đề trước được chia ngẫu nhiên phân tầng vào nhóm "GV giao" hoặc "tự chọn".
- **Bảng sự kiện ẩn danh** chỉ cho học sinh lớp thử nghiệm: mã giả, nhóm, loại sự kiện, thời điểm, không có biệt danh hay nội dung bài làm.
- **Trang thống kê cho nhóm** (khoá vận hành): quay lại ngày 7, thời gian GV, tỉ lệ ý GV sửa, tỉ lệ duyệt câu AI soạn, chênh điểm đề trước/sau, tỉ lệ chấp nhận giá; mỗi số kèm tử số, mẫu số và dữ liệu thiếu.
- **Trang "Đặt trước gói 79.000đ/tháng"** chưa thu tiền: liên kết riêng cho từng hộ gửi kèm báo cáo T30, chọn chấp nhận/từ chối giá rồi mới mời đặt trước, chốt sau 72 giờ.
- Dựng bản thử nghiệm (chế độ thật, cơ sở dữ liệu riêng) theo công thức của `deploy-demo`.

## Capabilities

### New Capabilities
- `platform/parental-consent`: phiên bản chính sách đã duyệt, trang chính sách, giáo viên xác nhận phiếu đồng ý khi thêm học sinh vào lớp thật, không lưu bài làm khi chưa xác nhận, rút lại đồng ý và xoá dữ liệu, yêu cầu xoá từ phụ huynh, xoá tài khoản giáo viên thì xoá dữ liệu học sinh các lớp đó.
- `platform/pilot-metrics`: ghi danh lớp thử nghiệm và chia nhóm, đề trước/sau, sự kiện ẩn danh, trang thống kê bốn chỉ số theo phụ lục E, trang đặt trước giá và ẩn danh hoá khi kết thúc.

### Modified Capabilities
- (không có: không sửa requirement của `classroom/classes`, `platform/access-control` hay `classroom/parent-report`; các ràng buộc thêm cho lớp thật được ghi như requirement mới của `platform/parental-consent`)

## Impact

- Migration `server/migrations/0009_consent_pilot.sql`: hồ sơ đồng ý, yêu cầu xoá, nhật ký xoá, lớp/thành viên/giáo viên thử nghiệm, sự kiện, mốc thời gian GV, lời mời giá.
- Máy chủ: route mới `routes/consent.rs`, `routes/pilot.rs`; chặn ghi bài làm của thành viên chưa xác nhận trong `routes/practice.rs`; ghi sự kiện học sinh tại các điểm nộp bài, gợi ý, sửa; thời gian GV đọc từ `passages.pasted_at`/`first_assigned_at`, `assignments.reviewed_at`; tỉ lệ ý sửa từ `answer_item_reviews`, tỉ lệ duyệt từ `questions.edited_before_review`; lệnh mới `cargo run --bin pilot` (ghi danh, chia nhóm, mở đo giá, kết thúc); `consent_channel` của T30 đọc hồ sơ đồng ý.
- Web: `pages/Policy.tsx` (`/chinh-sach`), xác nhận phiếu trong trang lớp của GV, `pages/PilotStats.tsx`, `pages/Preorder.tsx`, mục đề trước/sau và nhiệm vụ cho nhóm tự chọn trên trang lớp của học sinh, gửi sự kiện tự luyện của thành viên lớp thử nghiệm.
- Tài liệu: `docs/chinh-sach-quyen-rieng-tu.md`, `docs/phieu-dong-y.md`, `docs/pilot-runbook.md`.
- Hạ tầng: bản `readclue-pilot` (Pages + Container App + database Neon `readclue_pilot`), `READCLUE_POLICY_VERSION`, `READCLUE_PILOT_KEY`.
- Phụ thuộc: T28 `deploy-demo` (công thức triển khai, chế độ giả lập), T14 (luồng không tài khoản), T27 (GV, xoá HS), T31 (2 đề tương đương), T33 (phán định ý trước/sau), T32/T25 (trạng thái duyệt và cờ đã sửa của câu AI soạn), T34 (nhiệm vụ hôm nay), T30 (báo cáo gửi kèm giá).
