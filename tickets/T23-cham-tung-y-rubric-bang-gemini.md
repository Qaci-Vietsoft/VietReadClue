# T23 · Chấm trả lời ngắn theo từng ý rubric bằng Gemini

- **Mức** P0, đợt A (A1, A2, A4, A6), đợt feature 1
- **Ai làm** Agent
- **Trạng thái** Đang làm: T23-1 xong (PR #4), T23-3 mở PR, T23-2 chưa làm
- **Ước lượng** 3–4 ngày
- **Phụ thuộc** T22. Mở khoá T24 (chạy đo), T26, T31, T33.
- **Change OpenSpec** `openspec/changes/add-rubric-item-grading/`
- **Người nhận / PR** Agent · T23-1 PR #4 · T23-3 nhánh `feat/t23-3-ket-qua-theo-y`

## Mục tiêu

Học sinh nộp câu trả lời ngắn thì biết mình đã nêu ý nào, còn thiếu ý nào. Mỗi ý đạt có cụm từ trích từ chính bài làm, và điểm tính từ các ý đạt thay vì điểm mô hình tự cho. Gemini được nối bằng cấu hình, có trần chi phí, và chỉ chấm cho học sinh sau khi T24 đạt ngưỡng. Câu trắc nghiệm có giải thích riêng cho phương án sai. Hình dạng dữ liệu `cham_y` trong `design.md` là hợp đồng cho T26, T31 và T33.

## Xong khi

- [ ] Kết quả chấm mỗi câu trả lời ngắn có `cham_y` đúng hình dạng trong design D1, ở cả đường từ khoá và đường mô hình. Dữ liệu trả cho học sinh không có nội dung ý, từ khoá hay trọng số (test API).
- [ ] Ý mô hình báo đạt với `trich` không có trong bài làm thì bị tính không đạt. Bài gõ không dấu vẫn đạt, và `trich` trả về đúng nguyên văn học sinh viết (test đơn vị `merge_model`).
- [ ] Nộp lại cùng câu trả lời thì không gọi lại mô hình. Sửa rubric thì chấm lại. Luyện tự do không để lại bài làm trong cơ sở dữ liệu (test API với nhà cung cấp giả đếm lời gọi).
- [ ] Hết `READCLUE_LLM_DAILY_CAP` hoặc vượt `READCLUE_LLM_PER_MIN` thì chấm theo từ khoá, kết quả ghi `du_phong`, giao diện báo rõ. Học sinh cùng lớp dùng chung IP không chung giới hạn. AI soạn nháp khi hết trần trả 429 `het_tran_ngay`, khác 502 `loi_mo_hinh` (test API).
- [x] Học sinh chọn sai phương án C thì thấy đúng giải thích của C. Giải thích chứa nguyên văn phương án đúng bị từ chối khi nạp và khi duyệt (test `content::check` và test API duyệt).
- [ ] Với Gemini thật và `READCLUE_AI_GRADING=on`, câu trả lời có số điện thoại chỉ gửi đi chỗ giữ `[SDT_1]`, `tests/no_bypass.rs` vẫn xanh.

## Tệp liên quan

- [Đợt A: A1, A2, A4, A6](../docs/roadmap.md)
- [UC-01, UC-02, UC-06](../docs/use-cases.md)
- `server/crates/readclue-server/src/{grading.rs, routes/practice.rs, routes/review.rs, content.rs, lib.rs, main.rs}`, mới `model_budget.rs`, `grade_cache.rs`
- `server/crates/llm-gateway/src/{local_model.rs, fake.rs}`
- `server/migrations/0002_rubric_item_grading.sql`
- `web/src/{api.ts, components/QuestionCard.tsx, pages/Practice.tsx, pages/Review.tsx}`

## Chia nhỏ (22/12/2026)

| Ticket | Giai đoạn | Việc | Feature | Nhóm task | Phụ thuộc |
|---|---|---|---|---|---|
| T23-1 | Draft | Chấm từng ý bằng máy chấm giả | FR-011 | 2, 5 | — |
| T23-3 | Draft | Màn kết quả theo ý, giải thích đáp án sai | FR-014, FR-015 | 1, 6 | — (dùng dữ liệu giả theo mẫu cham_y) |
| T23-2 | MVP | Gemini thật, lọc lộ ý, trần lượt gọi | FR-010, FR-012, FR-013 | 3, 4, 7 | T23-1 |

Test case của từng phần: tab Test case trong `docs/readclue-features.xlsx`.
