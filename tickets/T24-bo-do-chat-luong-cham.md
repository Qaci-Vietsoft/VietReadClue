# T24 · Bộ đo chất lượng chấm và ngưỡng bật AI chấm

- **Mức** P0, đợt A5, đợt feature 1
- **Ai làm** Cả hai. Agent dựng công cụ và bài nháp, giáo viên gán nhãn.
- **Trạng thái** Chưa làm
- **Ước lượng** 2 ngày Agent + 3–4 giờ giáo viên gán nhãn
- **Phụ thuộc** Không chặn khi bắt đầu. Đường đo bằng mô hình cần T23 merge. Kết quả quyết định có bật `READCLUE_AI_GRADING` của T23 hay không. Số liệu dùng cho chỉ số E2 ở T29.
- **Change OpenSpec** `openspec/changes/add-grading-eval/`
- **Người nhận / PR** (điền khi bắt đầu)

## Mục tiêu

Biết chắc AI chấm trả lời ngắn khớp giáo viên đến đâu trước khi học sinh nhìn thấy điểm AI. Bộ đo cố định gồm ít nhất 80 bài làm có nhãn từng ý do giáo viên gán. Lệnh `eval-grading` in độ khớp đạt/không đạt và sai số. Chỉ bật AI chấm khi độ khớp ≥ 85% và sai số tuyệt đối trung bình ≤ 0,2 trên đúng mô hình đang chạy. **Gán nhãn là việc của người.** Agent không tự gán nhãn.

## Xong khi

- [ ] `content/eval/grading.jsonl` có ≥ 80 bài hợp lệ do giáo viên gán nhãn: ≥ 15 bài mỗi mức, ≥ 8 bài mỗi nhóm lạc đề, gõ không dấu, chép nguyên văn. `cargo run --bin eval-grading -- --kiem` thoát mã 0 và chạy trong CI.
- [ ] Dòng có định danh cá nhân, nhãn do mô hình gán, hoặc rubric đã đổi sau khi gán nhãn đều bị loại kèm số dòng (test đơn vị).
- [ ] Lệnh in độ khớp, sai số, bảng theo mức và nhóm, độ khớp từng ý và các bài lệch. Lỗi mô hình được đếm riêng, tính là không khớp, không thay bằng chấm từ khoá (test với nhà cung cấp giả luôn lỗi).
- [ ] Mã thoát đúng quy ước: 88% và 0,24 cho mã 1; 86% và 0,15 cho mã 0; bộ đo thiếu nhóm cho mã 2 (test đơn vị).
- [ ] Có báo cáo đường từ khoá và hai báo cáo Gemini trong `content/eval/reports/`, không chứa nội dung bài làm. Ticket ghi rõ quyết định bật hay giữ tắt AI chấm.

## Tệp liên quan

- [Đợt A5 và mục Kiểm chứng](../docs/roadmap.md)
- [Phụ lục E2](../docs/use-cases.md)
- `server/crates/readclue-server/src/{eval.rs, bin/eval_grading.rs}`, `Cargo.toml`
- `content/eval/{grading.jsonl, README.md, questions/, reports/}`
- `.github/workflows/ci.yml`
- Giao diện chấm dùng chung: `openspec/changes/add-rubric-item-grading/design.md` (D1–D3, D8)

## Chia nhỏ (22/12/2026)

| Ticket | Giai đoạn | Việc | Feature | Nhóm task | Phụ thuộc |
|---|---|---|---|---|---|
| T24-1 | Draft | Công cụ đo chất lượng chấm | FR-020, FR-021 | 1, 2 | — (dùng hàm chấm hiện có, đổi sang T23-1 khi merge) |
| T24-2 | Draft | GV gán nhãn 80 bài mẫu | FR-022 | 4 | — (việc người, bắt đầu ngay vì lâu) |
| T24-3 | MVP | Đo thật và quyết định bật máy chấm | FR-023 | 3, 5 | T23-2, T24-1, T24-2 |

Test case của từng phần: tab Test case trong `docs/readclue-features.xlsx`.
