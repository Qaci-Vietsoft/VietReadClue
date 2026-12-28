# Tasks

## 1. Đọc và kiểm bộ đo (làm được trước khi T23 merge)

- [x] 1.1 Tạo `src/eval.rs` với kiểu dòng theo design D1, đọc JSONL, nạp câu hỏi từ `content/seed/` và `content/eval/questions/` qua `content::check`; kiểm bằng test đơn vị: dòng trỏ câu không tồn tại, câu trắc nghiệm, `id` trùng, `gv.y` sai số phần tử đều bị loại kèm số dòng
- [x] 1.2 Kiểm `rubric_sha` (dùng hàm của T23; nếu T23 chưa merge thì viết tạm cùng thuật toán trong `eval.rs` và thay khi merge) và `nguoi_gan` dạng `GV<số>`; kiểm bằng test đơn vị: rubric thêm một ý thì dòng bị báo hết hiệu lực; `nguoi_gan = "model"` bị loại
- [x] 1.3 Kiểm độ phủ (≥ 80 hợp lệ; ≥ 15 mỗi mức; ≥ 8 mỗi nhóm `lac_de`, `khong_dau`, `chep_nguyen_van`) và `that_an_danh` phải có `dong_y: true`; kiểm bằng test đơn vị với bộ đo giả 72 bài (báo thiếu 8) và 90 bài có 5 bài không dấu (báo thiếu 3)
- [x] 1.4 Kiểm định danh bằng `PiiShield::mask` cục bộ (design D5), có danh sách tên nhân vật được phép; kiểm bằng test đơn vị: bài có "0912345678" bị loại và lỗi không in lại số; tên "Lan" trong danh sách được phép thì không bị loại; `cargo test -p llm-gateway --test no_bypass` vẫn xanh

## 2. Tính chỉ số và lệnh `eval-grading`

- [x] 2.1 Viết phần tính trong `eval.rs` theo D3 (độ khớp, sai số, độ khớp từng ý, theo mức và nhóm, lỗi mô hình tính là không khớp); kiểm bằng test đơn vị với số liệu của các scenario: 70/80 cho 87,5%; điểm (1; 0,5) so với (0,5; 0,5) cho 0,25; 4 lỗi trên 80 cho sai số tính trên 76 bài
- [x] 2.2 Viết kết luận ngưỡng và mã thoát (0/1/2); kiểm bằng test đơn vị: 88% và 0,24 cho chưa đạt (mã 1); 86% và 0,15 cho đạt (mã 0); bộ đo thiếu nhóm cho mã 2
- [x] 2.3 Tạo `src/bin/eval_grading.rs` và `[[bin]] eval-grading` trong `Cargo.toml` với `--kiem`, `--chi-tu-khoa`, `--tep`, `--bao-cao`; kiểm bằng `cargo run --bin eval-grading -- --kiem --tep <bộ đo mẫu trong tests/fixtures>` thoát mã 0 mà không đặt `READCLUE_LLM_URL`
- [x] 2.4 Báo cáo JSON chỉ chứa `id`, nhóm, phán định từng ý và chỉ số, không chứa `bai_lam`, `trich`, `nhan_xet`; kiểm bằng test đơn vị đọc lại tệp báo cáo và tìm chuỗi bài làm mẫu thì không thấy

## 3. Đường mô hình (sau khi T23 merge)

- [x] 3.1 Nối đường chấm mô hình: `gateway_from_env`, lời nhắc và `merge_model` của T23, hạn 20 giây, thử lại 2 lần (2 giây rồi 4 giây), không dùng bộ nhớ tạm hay trần; kiểm bằng test với `DeterministicFakeProvider` (đếm đúng 1 lời gọi mỗi bài) và một nhà cung cấp giả luôn lỗi (mọi bài là lỗi mô hình, độ khớp 0, mã 1)
- [ ] 3.2 Chạy thử với Gemini trên bộ đo mẫu nhỏ (10 bài, `tests/fixtures`) để xác nhận lời gọi và bảng in ra; ghi đầu ra vào PR (không commit khoá)

## 4. Bộ đo và tài liệu

- [ ] 4.1 Viết `content/eval/README.md`: khuôn dòng, định nghĩa ba nhóm, quy trình gán nhãn D6, luật hai lần chạy trước khi bật, cách đặt `READCLUE_AI_GRADING=on`; kiểm bằng cách người gán nhãn đọc và làm theo được 5 dòng đầu mà không hỏi lại
- [x] 4.2 Thêm câu trả lời ngắn mức nhận biết và câu kiểu đề Hà Nội vào `content/eval/questions/*.json` (văn bản `public-domain` hoặc `original`, ít nhất 4 câu nhận biết); kiểm bằng `eval-grading --kiem` (qua `content::check`) và `seed --check` không nạp các tệp này **(28/12/2026: thay bằng 63 câu tự luận trong content/seed, gồm câu nhận biết; bản nháp gán nhãn dùng 16 câu của kho)**
- [x] 4.3 Agent sinh bản nháp bài làm giả lập theo mức và nhóm vào `content/eval/nhap/` (không có nhãn) và tập lệnh chuyển CSV → JSONL có tính `rubric_sha`; kiểm bằng chạy tập lệnh trên CSV mẫu ra JSONL qua `--kiem`
- [ ] 4.4 **Việc của người:** giáo viên sửa bài nháp, thêm bài thật ẩn danh nếu có đồng ý, gán đạt/không đạt từng ý cho ≥ 80 bài phủ đủ nhóm, ghi mã `GV<số>`; kiểm bằng `cargo run --bin eval-grading -- --kiem` thoát mã 0 trên `content/eval/grading.jsonl`
- [ ] 4.5 Thêm bước CI `eval-grading --kiem` có điều kiện tệp tồn tại (design, mục Migration Plan); kiểm bằng CI xanh trên nhánh có và không có `grading.jsonl`

## 5. Đo thật và quyết định

- [ ] 5.1 Chạy `eval-grading --chi-tu-khoa --bao-cao content/eval/reports/<ngày>-tu-khoa.json` để có mốc so sánh; kiểm bằng tệp báo cáo được commit
- [ ] 5.2 Chạy `eval-grading --bao-cao content/eval/reports/<ngày>-<mô hình>.json` hai lần với Gemini đã cấu hình; kiểm bằng hai tệp báo cáo được commit. Chỉ khi cả hai lần in "ĐẠT NGƯỠNG" mới ghi vào ticket T23/T24 rằng được bật `READCLUE_AI_GRADING=on`; chưa đạt thì ghi các bài lệch chính vào ticket và giữ công tắc tắt

## Workflow follow-up

- Sau khi review và merge: `openspec archive add-grading-eval`.
- Lệnh archive tạo `openspec/specs/grading-eval/` một cấp: chuyển thành `openspec/specs/practice/grading-eval/` rồi kiểm bằng `openspec list --specs` thấy `practice/grading-eval`.
- Mỗi lần đổi mô hình (`READCLUE_LLM_MODEL`) hoặc sửa lời dặn `Task::Grade`: chạy lại 5.2 trước khi bật lại công tắc.
