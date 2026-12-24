# T26 · Vòng sửa một lần, gợi ý ba bậc, màn đọc mới và tô cụm từ

- **Mức** P0, đợt A3 + C2 + C3, đợt feature 2
- **Ai làm** Agent
- **Trạng thái** Gần xong: T26-1 → T26-5 đã làm (nhóm task 1–5). Còn nhóm 6: chạy trọn UC-02 ở 390px và ghi ảnh chụp
- **Ước lượng** 1–1,5 tuần
- **Phụ thuộc** T23 (`cham_y`, bộ lọc từ khoá, `model_budget::call`). Phối hợp với T31 (mã lần làm, hàm lưu lần sửa, móc chặn gợi ý), T33 (view `answer_attempts` / `effective_answer_scores`), T34 (`recordRevision`), T30 (phán định từng ý lần sửa). C5 học khi mất mạng **không** thuộc ticket này (P1).
- **Change OpenSpec** `openspec/changes/add-revise-loop/`
- **Người nhận / PR** T26-2: agent, nhánh `feat/t26-2-lan-lam-khoa-diem`, PR #19

## Mục tiêu

Làm UC-02 chạy trọn vẹn. Học sinh đọc trước rồi mới thấy câu hỏi, và tô dẫn chứng theo cụm từ. Nộp lần đầu thì điểm bị khoá. Câu chưa đúng không lộ đáp án mà chỉ hiện ý đã nêu / còn thiếu, kèm ba bậc gợi ý: đoạn cần đọc lại → câu hỏi gợi mở dựa trên bản nháp → câu căn cứ. Học sinh sửa một lần hoặc bỏ sửa, rồi mới xem đáp án và so hai điểm. Không lưu gì cho học sinh tự luyện. Bài giao lưu riêng điểm lần đầu và lần sửa.

## Xong khi

- [ ] Mở bài chỉ thấy văn bản và nút "Đã đọc xong". Ở 390px câu hỏi nằm trong ngăn kéo dưới, văn bản vẫn đọc và tô được (test thành phần + ảnh chụp 1280px/390px trong PR).
- [ ] Tô cụm từ lưu `{i, start, end, quote}`. Trích dẫn gõ không dấu hoặc vị trí lệch vẫn quy về đúng câu. Trích dẫn lạ bị bỏ qua (test `resolve_span` và test API).
- [ ] Kết quả lần đầu của câu chưa đúng không có `correct_index`, `explanation`, `expected_evidence`. `revise`/`reveal`/`hint` thiếu hoặc sai `lan_lam` trả 400 và không lộ đáp án. Bài giao sửa lần hai trả 409 (test API).
- [ ] Gợi ý mở theo thứ tự. Trắc nghiệm không có bậc 2. Câu mô hình trả chứa từ khoá ý thiếu bị thay bằng gợi ý soạn sẵn. Hết trần thì dùng gợi ý soạn sẵn và báo rõ. Bản nháp không được lưu (test API với nhà cung cấp giả).
- [ ] Điểm lần đầu không đổi sau sửa và vẫn là điểm dùng cho mức đọc, hàng ôn, bảng điểm. Tổng kết hiện "lần đầu 62,5% → sau sửa 87,5%" với dữ liệu của scenario. `answer_attempts` có hai hàng cho câu đã sửa, `revised_items` đủ ý (test API + `npm test`).
- [ ] Chạy trọn UC-02 bằng Gemini hoặc nhà cung cấp giả ở 1280px và 390px, cả tự luyện lẫn bài giao.

## Tệp liên quan

- [Đợt A3, C2, C3](../docs/roadmap.md)
- [UC-02](../docs/use-cases.md)
- `server/crates/readclue-server/src/{attempt.rs, revision.rs, text.rs, routes/practice.rs, routes/hints.rs, routes/mod.rs}`
- `server/crates/llm-gateway/src/{sealed.rs, local_model.rs, fake.rs}`
- `server/migrations/0004_revision_and_highlights.sql`
- `web/src/{api.ts, progress.ts, pages/Practice.tsx, pages/Review.tsx, components/PassageView.tsx, components/QuestionCard.tsx, components/HintPanel.tsx, components/BottomSheet.tsx, components/ItemChecklist.tsx}`
- Giao diện chấm dùng chung: `openspec/changes/add-rubric-item-grading/design.md` (D1, D4, D7)

## Chia nhỏ (22/12/2026)

| Ticket | Giai đoạn | Việc | Feature | Nhóm task | Phụ thuộc |
|---|---|---|---|---|---|
| T26-1 | Draft | Màn đọc mới | FR-064 | 5 (phần màn đọc) | — |
| T26-3 | Draft | Tô theo cụm từ | FR-062 | 3 | — |
| T26-2 | MVP | Lần làm, khoá điểm, sửa một lần | FR-060, FR-061 | 1, 2 | T23-1 |
| T26-4 | MVP | Gợi ý 3 bậc (xong 24/12) | FR-063 | 4 | T26-2, T23-2 |
| T26-5 | MVP | Giao diện vòng sửa (xong 24/12, còn ảnh chụp 390px) | FR-065 | 5, 6 | T23-3, T26-1, T26-2, T26-4 |

Test case của từng phần: tab Test case trong `docs/readclue-features.xlsx`.
