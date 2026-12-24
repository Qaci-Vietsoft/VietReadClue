# Tasks

Bắt đầu sau khi T23 (`add-rubric-item-grading`) đã merge: cần `cham_y`, `rule_items`, bộ lọc từ khoá, `model_budget::call`, bộ nhớ tạm.

## 1. Lược đồ và mã lần làm

- [x] 1.1 Viết `server/migrations/0004_revision_and_highlights.sql` theo design D4 (cột lần sửa, `highlights`, `hint_level`, ràng buộc `revision_once`, view `answer_attempts`); kiểm bằng `cargo test --test api` trên Postgres sạch, và chạy thêm một lần trên cơ sở dữ liệu đã có migration của T33 nếu T33 đã merge (xác nhận sqlx áp dụng được) (T26-2: T33 chưa có migration; test `migration_0004_chay_sau_khi_da_co_migration_so_lon_hon` chạy `0004` trên cơ sở dữ liệu đã có `0005`. Cột `items` thêm bằng `ADD COLUMN IF NOT EXISTS` vì `0002` của T23 chưa merge)
- [x] 1.2 Viết `attempt.rs` (`issue`, `verify`, HMAC-SHA256, hạn 24 giờ, đọc `READCLUE_ATTEMPT_SECRET`, sinh ngẫu nhiên kèm cảnh báo khi thiếu); kiểm bằng test đơn vị: mã đúng qua; đổi một ký tự trong payload (đổi `chot` thành `cho_sua`) thì sai chữ ký; hết hạn; khác `passage_id` đều bị từ chối (T26-2 thêm `jti`, `r` vào payload và `SpentQuestions` trong bộ nhớ để gửi lại mã cũ khi tự luyện cũng bị từ chối, xem design D1)
- [x] 1.3 Thêm `READCLUE_ATTEMPT_SECRET` vào `server/.env.example` kèm giải thích; kiểm bằng đọc lại tệp

## 2. Chấm lần đầu, sửa, bỏ sửa

- [x] 2.1 Viết `revision::finalize` (hàm thuần, design D3): trạng thái từng câu, giữ lại đáp án của câu `cho_sua`, quy tắc giải thích của trả lời ngắn theo `max(lần đầu, lần sửa) ≥ 0,6`, điểm sau sửa của bài; kiểm bằng test đơn vị cho các scenario "Câu nào được sửa", "Trả lời ngắn vẫn dưới ngưỡng sau khi sửa" và "Tổng kết sau khi sửa" (62,5% → 87,5%)
- [x] 2.2 Đổi `POST /api/passages/:id/grade`: thêm `trang_thai`, `lan_lam`, bỏ đáp án ở câu `cho_sua`; ghi `highlights` cho bài giao; kiểm bằng test API: câu trắc nghiệm sai không có `correct_index`, `explanation`, `expected_evidence`; câu đúng vẫn có đủ; luyện tự do không tạo hàng nào
- [x] 2.3 Viết `POST /api/passages/:id/revise` và `POST /api/passages/:id/reveal` dùng `attempt::verify` và `revision::save_revision`/`save_skip` (công khai cho T31); kiểm bằng test API: thiếu mã thì 400 và không có đáp án; sửa xong thì có đáp án; bài giao sửa lần hai thì 409 và giữ kết quả cũ; bỏ sửa thì `revised_score` trống, `score` không đổi; sửa câu trả lời ngắn thì `revised_items` có số ý bằng rubric và cùng `rubric_sha` với `items`, kể cả khi điểm không đổi; hai yêu cầu sửa đồng thời chỉ một yêu cầu thành công
- [x] 2.4 Phối hợp view với T33 (design D4): nếu T33 đã merge thì thêm migration `CREATE OR REPLACE VIEW effective_answer_scores` đọc từ `answer_attempts` (số trống tiếp theo, đề xuất `0010`); kiểm bằng test API: bảng điểm và chi tiết bài nộp có cả `attempt = 1` và `attempt = 2`, điểm cả bài trên bảng điểm vẫn là lần đầu. Nếu T33 chưa merge, ghi vào PR rằng T33 dựng view trên `answer_attempts` (T26-2: T33 chưa có `0007`, đã ghi vào PR; test `tc_060_1_bai_giao_giu_diem_lan_dau` canh chi tiết bài nộp có cả hai lần và bảng điểm dùng lần đầu)

## 3. Tô theo cụm từ

- [x] 3.1 Thêm `SpanAnchor` và `resolve_span` trong `text.rs` (design D5); kiểm bằng test đơn vị: trích dẫn "ao thu lanh leo" quy về câu 0 của "Áo thu lạnh lẽo."; vị trí ghi câu 3 nhưng trích dẫn ở câu 4 thì về câu 4; trích dẫn không có thì `None` (T26-3: `resolve_span` trả danh sách cụm, rỗng thay cho `None`, để quy được cụm vắt nhiều câu)
- [x] 3.2 Nhận `answers[].highlights` ở `grade` và `revise`, giới hạn 10 cụm và 300 ký tự, gộp với `evidence` cũ trước khi gọi `evidence_ok`; kiểm bằng test API: tô một cụm trong câu căn cứ cho `evidence_ok = true`; 11 cụm thì 400; cụm có trích dẫn lạ bị bỏ qua mà bài vẫn được chấm (T26-3 làm ở `grade`; `revise` chưa có, task 2.3 dùng lại `resolve_evidence`)
- [x] 3.3 Web `PassageView.tsx`: hiển thị `<mark>` theo cụm, nút nổi "Tô căn cứ" khi chọn chữ, tách cụm theo câu, bấm cụm để bỏ, Enter/phím cách tô cả câu; đổi vị trí UTF-16 sang code point; kiểm bằng test thành phần (`npm test`) cho tách cụm vắt hai câu và chuỗi NFD, và thử bàn phím bằng tay

## 4. Gợi ý ba bậc

- [x] 4.1 `llm-gateway`: thêm `Task::Hint` (nhãn `hint`, lời dặn gợi mở, `max_tokens` 120) và câu trả lời tiền định trong `fake.rs`; kiểm bằng `cargo test -p llm-gateway` (gồm test lời dặn giữ chỗ định danh và `no_bypass.rs`)
- [x] 4.2 Viết `routes/hints.rs` theo design D7 (cần `lan_lam`, bậc 1 đoạn, bậc 2 qua `model_budget::call` có lọc và dự phòng, bậc 3 câu căn cứ, ghi `hint_level` cho bài giao); kiểm bằng test API với nhà cung cấp giả: không có mã thì 400; bậc 1 trả đoạn và không có số câu; trắc nghiệm bậc 2 thì 400; mô hình trả câu chứa từ khoá ý thiếu thì nhận `goi_y` soạn sẵn với `cach_goi_y = "rule"`; trần 0 thì có `du_phong = "het_tran_ngay"`; học sinh trong lớp xem bậc 1 rồi 2 thì `hint_level = 2`; không có hàng nào chứa bản nháp; có hàm `hints::precheck` chạy trước bước kiểm mã (test đơn vị với một luật giả trả 403 thì đường gợi ý trả 403 kể cả khi thiếu mã), để T31 gắn luật chặn câu đề thi (T26-4: `tests/hints.rs` 5 test; thêm `TỪ KHÔNG ĐƯỢC DÙNG` vào lời nhắc vì Gemini hay chép lại từ khoá có sẵn trong văn bản; mã cũ sau khi sửa/bỏ sửa cũng bị từ chối nhờ `SpentQuestions::is_spent`; chưa dùng bộ nhớ tạm cho gợi ý)
- [x] 4.3 Web `components/HintPanel.tsx`: ba nút mở theo thứ tự (trắc nghiệm bỏ bậc 2), cuộn và viền đoạn ở bậc 1, tô kiểu gợi ý ở bậc 3, báo khi `du_phong` khác `null`; kiểm bằng test thành phần: nút bậc 3 bị vô hiệu khi chưa xem bậc 2

## 5. Màn đọc và vòng sửa trên web

- [x] 5.1 `api.ts`: kiểu `TrangThai`, `lan_lam`, `revise`, `reveal`, `hint`, `highlights`; kiểm bằng `npm run build`
- [x] 5.2 `pages/Practice.tsx`: trạng thái `doc → lam → ket_qua`, nút "Đã đọc xong", `components/BottomSheet.tsx` ở ≤ 720px, bỏ "Làm lại bài này", lưu `lan_lam` vào `sessionStorage`; kiểm bằng test thành phần (T26-5: màn đọc đã có từ T26-1; ảnh chụp chưa ghi): mở bài chưa thấy câu hỏi, bấm "Đã đọc xong" thì thấy; xem tay ở 1280px và 390px, ghi ảnh chụp vào PR
- [x] 5.3 `components/QuestionCard.tsx` và mới `ItemChecklist.tsx`: câu `cho_sua` hiện "đã nêu / còn thiếu", nút "Nộp lại câu này" (một lần) và "Bỏ sửa, xem đáp án"; câu đã chốt hiện đáp án và căn cứ đúng; tổng kết "lần đầu → sau sửa"; kiểm bằng test thành phần: sau khi nộp lại thì nút sửa biến mất; tổng kết hiện 62,5% và 87,5% với dữ liệu của scenario
- [x] 5.4 `progress.ts` theo design D8 (`revisedScore`, `hintLevel`, `recordRevision` đúng chữ ký T34); kiểm bằng `npm test`: sửa từ 0,5 lên 1 thì hàng ôn và mức đọc vẫn tính theo 0,5
- [x] 5.5 `pages/Review.tsx` dùng cùng vòng sửa, `recordReview` theo lần đầu; kiểm bằng test thành phần: ôn sai rồi sửa đúng thì câu vẫn quay lại sau 1 ngày

## 6. Kiểm tích hợp

- [ ] 6.1 Chạy toàn bộ UC-02 trên bản chạy máy cá nhân với Gemini (hoặc nhà cung cấp giả): đọc → nộp → thiếu ý → bậc 1, 2, 3 → tô cụm → sửa → so hai điểm, ở 1280px và 390px; học sinh trong lớp làm lại để kiểm `answer_attempts` có hai hàng; ghi ảnh chụp vào PR
- [ ] 6.2 `cargo test`, `npm test`, `seed --check` xanh trong CI; `openspec validate add-revise-loop --strict` qua

## Workflow follow-up

- Sau khi review và merge: `openspec archive add-revise-loop`.
- Lệnh archive tạo `openspec/specs/hints/` và `openspec/specs/revision/` một cấp: chuyển thành `openspec/specs/practice/hints/` và `openspec/specs/practice/revision/`, kiểm `openspec/specs/practice/practice-session/spec.md` đã nhận delta, rồi chạy `openspec list --specs` để xác nhận.
- Báo T31 (dùng `attempt::issue`, `revision::save_revision`, đường gợi ý), T33 (view `answer_attempts`), T34 (`recordRevision`) rằng giao diện đã merge.
