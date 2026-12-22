# Proposal

## Why

Chỉ tiêu "AI chấm khớp giáo viên ≥ 85%" (use-cases phụ lục E2) là một trong bốn ngưỡng quyết định của thử nghiệm, và roadmap A5 cấm bật AI chấm cho học sinh khi chưa đo. Hiện chưa có bộ bài làm nào có nhãn giáo viên và chưa có lệnh đo. Vì vậy không ai biết Gemini, hay bất kỳ mô hình nào thay thế, chấm tiếng Việt đúng đến đâu. Cần một bộ đo cố định, chạy lại được với mọi mô hình, để T23 có căn cứ bật công tắc `READCLUE_AI_GRADING`.

## What Changes

- Thêm bộ đo `content/eval/grading.jsonl` gồm ít nhất 80 bài làm có nhãn từng ý do giáo viên gán. Bộ đo phủ đủ ba mức nhận biết, thông hiểu, vận dụng và có bài lạc đề, bài gõ không dấu, bài chép nguyên văn văn bản.
- Mỗi dòng nhãn gắn với băm rubric lúc gán nhãn. Rubric đổi thì nhãn bị coi là hết hiệu lực.
- Thêm lệnh `cargo run --bin eval-grading`. Lệnh chấm từng bài bằng đúng đường chấm học sinh nhận (T23), rồi in độ khớp đạt/không đạt, sai số tuyệt đối trung bình trên thang 0–1, kết quả theo nhóm, độ khớp từng ý, số lỗi mô hình và danh sách bài lệch.
- Ngưỡng bật AI chấm cho học sinh: độ khớp ≥ 85% **và** sai số tuyệt đối trung bình ≤ 0,2. Lệnh in kết luận và trả mã thoát khác 0 khi chưa đạt.
- Lỗi mô hình được đếm riêng và tính là không khớp, không thay bằng kết quả chấm từ khoá.
- Chế độ `--kiem` kiểm định dạng, độ phủ và định danh cá nhân của bộ đo mà không gọi mô hình, chạy được trong CI.
- **Phần gán nhãn là việc của người:** giáo viên viết hoặc thu bài làm, gán đạt/không đạt cho từng ý. Agent chỉ dựng công cụ, khuôn tệp và bài làm giả lập để giáo viên gán nhãn. Agent không tự gán nhãn.

## Capabilities

### New Capabilities
- `practice/grading-eval`: bộ bài làm có nhãn giáo viên, lệnh đo độ khớp và sai số của đường chấm trả lời ngắn, và ngưỡng để được bật AI chấm cho học sinh.

### Modified Capabilities
- (không có: hành vi chấm thuộc `practice/grading` do T23 sửa. Change này chỉ gọi hàm chấm đó.)

## Impact

- Mã mới: `server/crates/readclue-server/src/bin/eval_grading.rs`, `src/eval.rs` (đọc và kiểm bộ đo, tính chỉ số). Thêm `[[bin]] eval-grading` vào `Cargo.toml`.
- Dữ liệu mới: `content/eval/grading.jsonl`, `content/eval/README.md` (cách gán nhãn, định nghĩa nhóm), thư mục báo cáo `content/eval/reports/`.
- CI: thêm bước `cargo run --bin eval-grading -- --kiem` vào `.github/workflows/ci.yml`. CI không gọi mô hình.
- Không migration, không đổi API.
- Phụ thuộc mã: dùng `grading::{rule_items, merge_model, rubric_sha}` và lời nhắc của T23. Phần kiểm bộ đo và đường `--chi-tu-khoa` làm được trước khi T23 merge.
- Việc người: giáo viên gán nhãn ≥ 80 bài (ước 3–4 giờ). Bài làm thật phải ẩn danh và có đồng ý trước khi đưa vào repo công khai.
