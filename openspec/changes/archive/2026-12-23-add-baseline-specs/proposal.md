# Proposal

## Why

Bản P0 của ReadClue (nhánh `feat/p0-khung`, PR #2) được viết trước khi dự án dùng OpenSpec, nên `openspec/specs/` đang trống. Các đợt A–F trong `docs/roadmap.md` sẽ sửa sâu vào chấm bài, luyện tập và lớp học; cần một bản nền mô tả đúng hành vi hiện có để mỗi change sau chỉ ghi phần chênh (delta) và để biết thay đổi nào phá hành vi cũ.

## What Changes

- Viết đặc tả nền cho **hành vi đang có** trong `server/crates/readclue-server/src` và `web/src`, không thêm tính năng mới.
- Những chỗ mã hiện tại còn thiếu so với brief (ví dụ chấm bằng mô hình chưa được đo, luồng phụ huynh đồng ý mới là một ô tick) được ghi đúng như đang chạy; phần nâng cấp thuộc các change sau (`add-ai-grading`, `prepare-pilot`…).
- Bổ sung test cho kịch bản trong đặc tả mà chưa có test nào canh.

## Capabilities

### New Capabilities
- `content/corpus`: kho văn bản có thể loại, lớp, mức độ khó; nạp ngữ liệu có kiểm giấy phép, đáp án và neo căn cứ.
- `content/question-review`: duyệt, sửa, loại câu hỏi; AI soạn nháp luôn vào hàng chờ duyệt.
- `practice/practice-session`: bài luyện theo văn bản, câu hỏi 3 mức, tô câu căn cứ, xem kết quả.
- `practice/grading`: chấm trắc nghiệm, chấm trả lời ngắn theo rubric (từ khoá và mô hình), kiểm căn cứ, góp ý gợi mở.
- `adaptive/placement`: bài xếp mức bậc thang tối đa 8 câu.
- `adaptive/learner-progress`: mức đọc lên/xuống, ôn câu sai 1–3–7 ngày, thống kê kỹ năng × thể loại, gợi ý bài, lưu trên máy.
- `classroom/classes`: tạo lớp, vào lớp bằng mã và biệt danh có phụ huynh đồng ý, giao bài.
- `classroom/gradebook`: bảng điểm lớp theo kỹ năng × thể loại, xem từng bài làm.
- `platform/model-gateway`: mọi lời gọi mô hình ngôn ngữ đi qua lớp che định danh; giới hạn tải.
- `platform/access-control`: phân quyền học sinh, giáo viên, người duyệt; không lộ đáp án cho học sinh.

### Modified Capabilities
- (không có: chưa có đặc tả nào trước change này)

## Impact

- Chỉ thêm tệp dưới `openspec/`; sau khi lưu trữ, đặc tả nằm ở `openspec/specs/<nhóm>/<capability>/`.
- Có thể thêm test trong `server/crates/readclue-server/tests/api.rs` và `web/src/progress.test.ts` cho kịch bản chưa được canh. Không đổi hành vi của mã.
