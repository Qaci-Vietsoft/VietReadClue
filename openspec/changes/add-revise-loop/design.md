# Design

## Context

- T23 (`add-rubric-item-grading`) đã chốt kết quả chấm từng ý `GradedAnswer.cham_y = {y: [{i, goi_y, dat, trich}], diem, nhan_xet, goi_y, cach_cham, du_phong}`, `choice_explanation` cho phương án sai, `submission_answers.items`, bộ lọc từ khoá, bộ nhớ tạm, và hàm gọi mô hình có ngân sách `model_budget::call` với lỗi `ModelCallError` (xem `add-rubric-item-grading/design.md` D1, D4, D6, D7). Change này phụ thuộc T23.
- `POST /api/passages/:id/grade` là không trạng thái: chấm và trả luôn `correct_index`, `explanation`, `expected_evidence`. Học sinh tự luyện không có bản ghi trên máy chủ, nên máy chủ không biết một học sinh đã nộp lần đầu hay chưa.
- Căn cứ hiện là danh sách số câu (`evidence: number[]`). `text.rs::Anchor {i, quote}` neo lại theo trích dẫn đã bỏ dấu (`squash`).
- `PassageView` chia văn bản theo câu và cho bấm cả câu. `Practice.tsx` hiện văn bản và câu hỏi cùng lúc, có nút "Làm lại bài này". `Review.tsx` dùng chung `QuestionCard` và gọi `grade` cho một câu.
- Các change song song đã ghi giả định về change này: T33 đọc điểm theo khoá `(submission_id, question_id, attempt)` với `attempt ∈ {1, 2}` qua view `effective_answer_scores`; T31 gọi chung hàm lưu lần sửa và đường gợi ý; T34 chờ `progress.ts` có `revisedScore` và `recordRevision`; T30 dùng điểm lần đầu.

## Goals / Non-Goals

**Goals:**
- Không lộ đáp án trước khi học sinh sửa hoặc bỏ sửa, mà vẫn không lưu gì cho học sinh tự luyện.
- Một hình dạng "lần làm" dùng chung cho bài luyện, ôn tập (Review) và đề thi thử (T31).
- Tô cụm từ mà không đổi cách kiểm căn cứ theo câu của `practice/grading`.

**Non-Goals:**
- Học khi mất mạng (C5, P1). Mã lần làm có hạn 24 giờ nên sau này C5 vẫn xếp hàng nộp được.
- Nhiệm vụ hằng ngày và cách tính "câu sửa được" cho thống kê (T34).
- Màn GV xem lần sửa (T33). Change này chỉ lưu dữ liệu và cung cấp view.
- Chặn gợi ý trong đề thi thử (T31 thêm kiểm `exam_id` vào đường gợi ý).

## Decisions

### D1. Mã lần làm có chữ ký (`attempt.rs`)

Lần nộp đầu trả `lan_lam`: chuỗi `base64url(payload).base64url(HMAC-SHA256(secret, payload))`. `payload` là JSON:

```json
{"v": 1, "p": "<passage_id>", "s": "<submission_id hoặc null>", "iat": 1766400000, "exp": 1766486400,
 "jti": "<12 byte ngẫu nhiên, base64url>",
 "q": [{"id": "<question_id>", "t": "cho_sua", "d": 0.5, "y": [true, false]},
       {"id": "<question_id>", "t": "da_sua",  "d": 0.0, "y": null, "r": 1.0},
       {"id": "<question_id>", "t": "chot",    "d": 1.0, "y": null}]}
```

- `t`: `chot` | `cho_sua` | `da_sua` | `bo_sua`. `d`: điểm lần đầu (khoá). `y`: phán định từng ý lần đầu (cho gợi ý bậc 2 nhắm đúng ý thiếu). `r` (T26-2 thêm): điểm lần sửa, chỉ có khi `da_sua`, để tính điểm sau sửa của cả bài khi học sinh sửa từng câu bằng nhiều yêu cầu. `jti` (T26-2 thêm): mã ngẫu nhiên của lần làm.
- Mã mới sau sửa hoặc bỏ sửa giữ nguyên `iat`, `exp`, `jti`: hạn 24 giờ tính từ lần nộp đầu.
- `secret` = `READCLUE_ATTEMPT_SECRET` (≥ 32 byte). Chưa đặt thì sinh ngẫu nhiên lúc khởi động và ghi cảnh báo. Khởi động lại làm mất hiệu lực các mã đang dùng, học sinh chỉ mất quyền sửa của bài đang làm dở.
- Sửa hoặc bỏ sửa trả mã mới, trong đó câu tương ứng đã chuyển sang `da_sua`/`bo_sua`.
- Kiểm: chữ ký (so sánh hằng thời gian), `exp`, `p` khớp đường dẫn, câu đang `cho_sua`. Sai thì trả 400, không chấm, không trả đáp án.
- Hàm công khai `attempt::issue(passage_or_exam_id, submission_id, &[QuestionState])` và `attempt::verify`, để T31 phát mã cho bài đề, nhờ đó đường gợi ý dùng chung được.

Phương án đã cân nhắc: (a) lưu lần làm của mọi học sinh trong Postgres. Cách này trái quy định học sinh tự luyện không để lại dữ liệu trên máy chủ. (b) Trả đáp án đã mã hoá cho trình duyệt rồi giải mã sau. Cách này vẫn là gửi đáp án trước khi nộp, và khoá giải mã phải nằm ở đâu đó. (c) Tin giao diện. Cách này để bất kỳ ai gọi `reveal` lấy đáp án mà không cần nộp. Chọn HMAC không trạng thái.

Chặn sửa lần hai (T26-2 chốt, để đạt TC-061-2 "gửi lần 2 cùng mã lần làm thì bị từ chối" cả khi tự luyện): bài giao do cơ sở dữ liệu chặn (D4). Tự luyện: máy chủ nhớ trong bộ nhớ (`attempt::SpentQuestions`) cặp (`jti`, câu) đã sửa hoặc bỏ sửa cho tới khi mã hết hạn, nên gửi lại mã cũ trả 409. Bộ nhớ này chỉ có mã ngẫu nhiên và mã câu hỏi, không có bài làm hay định danh học sinh, không ghi đĩa, có trần 200.000 mục. Giới hạn còn lại: khởi động lại máy chủ, hoặc chạy nhiều máy chủ không chung bộ nhớ, thì mã cũ của người tự luyện lại sửa được. Việc này chỉ ảnh hưởng tiến độ trên máy của chính học sinh, vì điểm lần đầu đã khoá trong mã và trong `progress.ts`.

### D2. API

| Đường | Vào | Ra |
|---|---|---|
| `POST /api/passages/:id/grade` (đổi) | như cũ, `answers[].highlights` mới | `{score, results, lan_lam}`. Mỗi `GradedAnswer` thêm `trang_thai`. Câu `cho_sua` có `correct_index = null`, `explanation = null`, `expected_evidence = []` |
| `POST /api/passages/:id/revise` (mới) | `{lan_lam, answers: [AnswerIn]}`, mỗi câu phải `cho_sua` | `{results: [{question_id, lan_dau: {score, correct}, lan_sua: GradedAnswer}], score_lan_dau, score_sau_sua, lan_lam}`. `lan_sua` có đủ đáp án theo D3 |
| `POST /api/passages/:id/reveal` (mới) | `{lan_lam, question_ids}` | `{results: [{question_id, trang_thai: "bo_sua", correct_index, explanation, expected_evidence, cham_y_day_du}], lan_lam}` |
| `POST /api/questions/:id/hint` (mới) | `{lan_lam, level: 1\|2\|3, draft?: string}` | `{level, doan: number\|null, cau_hoi: string\|null, can_cu: number[]\|null, cach_goi_y: "rule"\|"model", du_phong: null\|"het_tran_ngay"\|"qua_nhanh"\|"ban"\|"loi_mo_hinh"}` |

- `trang_thai` ∈ `chot` | `cho_sua` | `da_sua` | `bo_sua` (trùng `t` trong mã).
- Học sinh trong lớp gửi thêm header `x-member-token` như hiện nay. `s` trong mã phải thuộc đúng học sinh đó.
- `cham_y_day_du` (khi bỏ sửa câu trả lời ngắn) vẫn theo hình dạng `cham_y` dành cho học sinh: có `goi_y` của mọi ý, không có `y`/`tu_khoa`.
- T26-2 thêm: `reveal` trả thêm `score_lan_dau`, `score_sau_sua` như `revise`. Câu đã chốt ngay thì `revise`/`reveal` trả 400; câu đã sửa hoặc bỏ sửa thì 409. `GET /api/teacher/submissions/:id` thêm `revised_score` của bài, và mỗi câu thêm `highlights` cùng `lan_sua` (`null` khi câu chưa qua vòng sửa; có `score`, `choice`, `text`, `evidence`, `highlights`, `evidence_ok`, `feedback`, `graded_by`, `revised_at`, `skipped_at`).
- `AnswerIn.highlights: [{i, start, end, quote}]` (D5). `evidence: number[]` cũ vẫn nhận, được gộp vào như cụm cả câu.

### D3. Quy tắc trạng thái và hiện đáp án (một hàm thuần `revision::finalize`)

- Chờ sửa: trắc nghiệm `!correct`; trả lời ngắn `diem < 1`. Còn lại là `chot`.
- `cho_sua`: giữ lại `correct_index`, `explanation`, `expected_evidence`. Vẫn trả `score`, `correct`, `cham_y`, `feedback`, `evidence_ok`, `choice_explanation`. T23 đã bảo đảm giải thích phương án sai không chứa phương án đúng.
- `chot`, `da_sua`, `bo_sua`: trắc nghiệm trả đủ. Trả lời ngắn trả `expected_evidence` và `explanation`. (Trước 31/12/2026 lời giải chỉ hiện khi đạt từ 0,6; chủ dự án đổi để cô chữa được từng câu.)
- Kho lời giải (`explanation_variants`): số 0, 1 là lời gốc dựng lại lúc cần, từ 2 là lời soạn sẵn (có `ma`) hoặc lời mô hình sinh. Lời soạn sẵn ở `corpus/private/giai-thich/<slug>.json`, nạp bằng `seed` (`giai_soan.rs`) với `trang_thai = cho_duyet`; chỉ `dung` mới tới học sinh. `GET`/`PATCH /api/review/giai-thich` cho người duyệt. Trọng số = ((hiện − chưa hiểu + 2) / (hiện + 3))². AI chỉ sinh thêm khi câu có dưới 6 lời thêm còn tốt và dưới 20 lời từng có; lời hiện từ 10 lần mà từ 60% chưa hiểu thì không chiếm chỗ. `POST /api/questions/:id/giai-thich {lan_lam, da_nghe}` trả `{giai, loi_co}` hoặc `{het: true}`; `co-doc` nhận thêm `giai`, `lan`. Tiếng của lời dùng chung giữ ở `voice_clips`. Bật sinh thêm bằng `READCLUE_EXPLAIN=on`.
- Câu đã chốt có thêm `loi_co: [{loi, cau}]` (`chua_bai::script`): lời cô chữa từng bước, `cau` là câu văn cô chỉ vào. `cho_sua` thì `loi_co` rỗng. `POST /api/questions/:id/co-doc {lan_lam, giong, doan}` trả tiếng của lời thứ `doan`, chỉ khi mã lần làm cho thấy câu đã chốt. Câu còn chờ sửa thì gửi `loi` thay cho `doan`: lời mở đầu hay gợi ý đang hiện, chỉ đọc khi khớp `loi_goi_y.json` (web ghép chữ từ cùng tệp này) hoặc là một phần `goi_y` của câu.
- Điểm sau sửa của bài = trung bình theo câu, lấy điểm lần sửa nếu có, không thì điểm lần đầu.

### D4. Lưu cho bài giao: migration `0004_revision_and_highlights.sql`

```sql
ALTER TABLE submissions ADD COLUMN revised_score real;            -- điểm cả bài sau sửa; score giữ là lần đầu
ALTER TABLE submission_answers
  ADD COLUMN highlights          jsonb NOT NULL DEFAULT '[]',     -- cụm đã tô lần đầu [{i,start,end,quote}]
  ADD COLUMN revised_choice      integer,
  ADD COLUMN revised_text        text,
  ADD COLUMN revised_evidence    jsonb,                            -- số câu sau khi quy cụm
  ADD COLUMN revised_highlights  jsonb,
  ADD COLUMN revised_score       real,
  ADD COLUMN revised_evidence_ok boolean,
  ADD COLUMN revised_items       jsonb,                            -- cùng hình dạng items của T23
  ADD COLUMN revised_feedback    text,
  ADD COLUMN revised_graded_by   text,
  ADD COLUMN revised_at          timestamptz,
  ADD COLUMN revision_skipped_at timestamptz,
  ADD COLUMN hint_level          smallint NOT NULL DEFAULT 0 CHECK (hint_level BETWEEN 0 AND 3),
  ADD CONSTRAINT revision_once CHECK (revised_at IS NULL OR revision_skipped_at IS NULL);

-- Mỗi câu thành tối đa hai hàng theo lần làm, cho T33/T30/T31 đọc thống nhất.
CREATE VIEW answer_attempts AS
  SELECT submission_id, question_id, 1::smallint AS attempt, choice, text, evidence, highlights,
         score, evidence_ok, items, feedback, graded_by
    FROM submission_answers
  UNION ALL
  SELECT submission_id, question_id, 2::smallint, revised_choice, revised_text, revised_evidence,
         revised_highlights, revised_score, revised_evidence_ok, revised_items, revised_feedback, revised_graded_by
    FROM submission_answers WHERE revised_at IS NOT NULL;
```

- Lưu lần sửa: `UPDATE submission_answers SET revised_… = …, revised_at = now() WHERE submission_id = $1 AND question_id = $2 AND revised_at IS NULL AND revision_skipped_at IS NULL`. Không hàng nào bị cập nhật thì trả 409 (bảo đảm "một lần" ngay cả khi hai yêu cầu đến cùng lúc). Cùng giao dịch, cập nhật `submissions.revised_score`.
- Hàm công khai `revision::save_revision(tx, submission_id, question_id, &RevisionOutcome)` và `revision::save_skip(...)`, để T31 gọi cho bài đề.
- Cột `score` không đổi nghĩa (lần đầu), nên bảng điểm hiện tại và `/api/me` tự dùng điểm lần đầu.
- Mọi cột mới nằm trong `submission_answers`/`submissions`, nên xoá học sinh (T27) xoá theo qua `ON DELETE CASCADE` sẵn có. Không có bảng mới tham chiếu học sinh. View không giữ dữ liệu.
- **Phối hợp với view `effective_answer_scores` của T33** (migration `0007`):
  - Nếu T26 merge trước: T33 dựng `effective_answer_scores` trên `answer_attempts` (khoá `(submission_id, question_id, attempt)`).
  - Nếu T33 merge trước (view chỉ có `attempt = 1` từ `submission_answers.score`): T26 thêm một migration sau `0007`, dùng số trống tiếp theo khi merge (đề xuất `0010_effective_scores_revision.sql`). Migration đó `CREATE OR REPLACE VIEW effective_answer_scores` để đọc từ `answer_attempts`, giữ nguyên tên và thứ tự cột T33 đã chốt. Test API của task 2.4 canh bảng điểm có cả hai lần.
- **Hợp đồng tên cho T30, T31, T33** (không đổi tên khi merge, nếu đổi thì báo các change đó):
  - Lần đầu (`attempt = 1`): các cột sẵn có `submission_answers.{choice, text, evidence, score, evidence_ok, items, feedback, graded_by}` cộng cột mới `highlights`. `submissions.score` là điểm cả bài lần đầu.
  - Lần sửa (`attempt = 2`): `submission_answers.{revised_choice, revised_text, revised_evidence, revised_highlights, revised_score, revised_evidence_ok, revised_items, revised_feedback, revised_graded_by, revised_at}`. `submissions.revised_score` là điểm cả bài sau sửa.
  - Bỏ sửa: `submission_answers.revision_skipped_at` khác NULL. Khi đó mọi cột `revised_*` là NULL.
  - Gợi ý: `submission_answers.hint_level` (0–3, bậc cao nhất đã xem).
  - Đọc theo lần làm: view `answer_attempts(submission_id, question_id, attempt, choice, text, evidence, highlights, score, evidence_ok, items, feedback, graded_by)`.
  - **Phán định từng ý của lần sửa** (T30 đếm "tự bổ sung đúng"): `revised_items` có cùng hình dạng `items` của T23 (`{y: [{i, y, trong_so, dat, trich}], diem, nhan_xet, goi_y, cach_cham, du_phong, rubric_sha}`), ghi cho mọi lần sửa câu trả lời ngắn, kể cả khi điểm không đổi. Câu trắc nghiệm có `revised_items = NULL`. "Tự bổ sung đúng" = ý `i` có `items.y[i].dat = false` và `revised_items.y[i].dat = true` (cùng `rubric_sha`).
- Phương án bảng riêng `answer_revisions` bị loại: phải thêm ràng buộc duy nhất và join ở mọi chỗ đọc, trong khi "tối đa một lần sửa" khớp tự nhiên với cột trên cùng hàng.

### D5. Tô theo cụm từ

- Mỏ neo mới trong `text.rs`: `SpanAnchor {i, start, end, quote}`. `start`/`end` đếm theo **ký tự Unicode (code point)** trong `sentences[i].text` (NFC, đúng như API trả). Ở web, chuyển từ vị trí UTF-16 của `Selection` sang code point bằng `Array.from(text.slice(0, k)).length`.
- Quy về câu (`text::resolve_span`): (1) `i` hợp lệ và `fold(text[start..end]) == fold(quote)` thì giữ `i`. (2) Không thì tìm `fold(quote)` trong mọi câu bằng `squash` hiện có, chọn câu có chỉ số gần `i` nhất. (3) Không thấy thì bỏ cụm. `fold` = bỏ dấu, chữ thường, gộp khoảng trắng, bỏ dấu câu, nên trích dẫn gõ không dấu vẫn khớp.
- Giới hạn: tối đa 10 cụm mỗi câu hỏi, `quote` 1–300 ký tự. Vượt thì 400 như lỗi đầu vào hiện có.
- Tập câu căn cứ đưa vào `grading::evidence_ok` = hợp của các câu đã quy từ cụm và `evidence` cũ. `practice/grading` không đổi.
- Web: `PassageView` hiển thị cụm bằng `<mark>` trong từng câu. Chọn chữ bằng chuột hoặc chạm thì hiện nút nổi "Tô căn cứ". Cụm vắt nhiều câu được tách theo ranh giới câu ở trình duyệt. Bấm vào cụm đã tô thì hiện "Bỏ tô". Bàn phím: mỗi câu vẫn là phần tử `tabIndex=0`, Enter hoặc phím cách tô hoặc bỏ tô cả câu (`start = 0`, `end = độ dài`).

### D6. Màn đọc (`pages/Practice.tsx`)

- Trạng thái `doc` → `lam` → `ket_qua`. Ở `doc` chỉ có văn bản và nút "Đã đọc xong". Câu hỏi chưa được render (dữ liệu đã tải nhưng không hiện).
- Từ 721px trở lên: hai cột như hiện nay. Từ 720px trở xuống: `components/BottomSheet.tsx` không chặn tương tác với phần dưới (non-modal), có tay nắm, `aria-expanded`, nút thu gọn/mở rộng, cao tối đa 60% màn hình. Văn bản phía trên vẫn cuộn và tô được.
- Bỏ nút "Làm lại bài này". Sau khi mọi câu đã chốt chỉ còn "Chọn bài tiếp theo".
- Lưu `lan_lam` và trạng thái bài đang sửa vào `sessionStorage` theo `passage_id`, để tải lại trang không mất quyền sửa. Mục này tự xoá khi chốt xong hoặc hết hạn.

### D7. Gợi ý (`routes/hints.rs`, `Task::Hint`)

- Bậc 1: `para` của câu căn cứ đầu tiên (sau khi neo lại). Câu hỏi không có căn cứ thì `doan = null` kèm lời nhắc đọc lại cả bài, và bậc 3 trả 404 "câu này không gắn căn cứ".
- Bậc 2 (chỉ trả lời ngắn, trắc nghiệm trả 400): ý còn thiếu = ý `y[k] = false` trong mã lần làm mà `rule_items(draft)` chưa khớp. Bản nháp trống hoặc không còn ý thiếu thì trả `goi_y` soạn sẵn (hoặc câu "Em thử thêm một dẫn chứng từ văn bản."), `cach_goi_y = "rule"`. Ngược lại gọi `model_budget::call(Task::Hint)` với lời nhắc CÂU HỎI → Ý CẦN GỢI MỞ (chỉ `y` của ý thiếu đầu tiên) → TỪ KHÔNG ĐƯỢC DÙNG (từ khoá của ý đó; T26-4 thêm vì thử với Gemini thì mô hình hay chép lại từ khoá có sẵn trong văn bản và mọi câu đều bị lọc) → BẢN NHÁP → VĂN BẢN. Lời dặn: "đặt đúng một câu hỏi gợi mở, không nêu đáp án, không dùng từ trong ý cần gợi mở". Kết quả qua bộ lọc (dùng lại hàm lọc từ khoá của T23): loại khi chứa trọn từ khoá của ý thiếu, không có `?`, hoặc dài quá 200 ký tự. Bị loại thì dùng `goi_y` soạn sẵn. Lỗi ngân sách đổi thành `du_phong` như D7 của T23.
- Bậc 3: `can_cu` = số câu căn cứ đã neo lại.
- Gợi ý dùng chung bộ nhớ tạm của T23 với khoá có `task = hint` và bản nháp đã chuẩn hoá, chỉ trong bộ nhớ. Bản nháp không được ghi vào nhật ký hay cơ sở dữ liệu.
- Bài giao: `UPDATE submission_answers SET hint_level = GREATEST(hint_level, $level)` theo `s` trong mã.
- **Thứ tự kiểm và chỗ móc cho T31:** (1) nạp câu hỏi (không có thì 404); (2) `hints::precheck(&state, &question, member.as_ref())`, trả `Result<(), ApiError>`. T26 để hàm này rỗng. T31 thêm luật: câu có `exam_id` và người gọi là học sinh trong lớp chưa có lần nộp đầu của đề đó thì trả **403**. Hàm chạy trước bước kiểm mã nên T31 trả đúng 403 cả khi yêu cầu không kèm mã. (3) `attempt::verify` (thiếu hoặc sai thì 400); (4) câu phải `cho_sua` trong mã; (5) xử lý theo bậc. Người tự luyện làm đề thì máy chủ không có trạng thái, chỉ giao diện chặn, như T31 đã ghi.
- `llm-gateway`: thêm `Task::Hint` (nhãn `hint`) trong `sealed.rs`, lời dặn và `max_tokens` 120 trong `local_model.rs`, câu trả lời tiền định trong `fake.rs`. Không thêm chỗ gọi mô hình mới nên `no_bypass.rs` không đổi.

### D8. Tiến độ trên máy (`progress.ts`) — theo giao diện T34 đã chốt

- `AttemptResult` thêm `revisedScore?: number` và `hintLevel?: number`. `Attempt` thêm `revisedScore?: number`. `score` vẫn là điểm lần đầu.
- Lần nộp đầu gọi `recordAttempt` như cũ (mức đọc, hàng ôn tính ngay theo điểm lần đầu). Mỗi lần sửa gọi `recordRevision(p, passageId, questionId, revisedScore)` (T34 thêm hàm này; nếu T26 merge trước thì T26 thêm với đúng chữ ký đó). Không đổi `version` vì chỉ thêm trường tuỳ chọn.
- `Review.tsx` dùng cùng vòng sửa: `recordReview` dùng kết quả lần đầu (`score ≥ 0,6`). Sửa trong lúc ôn chỉ hiện so sánh, không đổi bước ôn.

## Risks / Trade-offs

- [Mã lần làm bị dùng lại để sửa nhiều lần khi tự luyện] → bộ nhớ `jti` ngắn hạn chặn trong một tiến trình máy chủ (D1). Sau khi khởi động lại thì chỉ ảnh hưởng máy của chính học sinh. Bài giao do cơ sở dữ liệu chặn.
- [Khởi động lại làm mất hiệu lực mã khi chưa đặt `READCLUE_ATTEMPT_SECRET`] → bắt buộc đặt biến này khi triển khai (T28). Khởi động thiếu biến thì ghi cảnh báo.
- [Bậc 3 gần như lộ đáp án ở câu nhận biết] → đúng như roadmap A3 cho phép. Câu vẫn ở trạng thái chờ sửa và T33/T30 thấy `hint_level`, nên không tính "tự sửa" như khi không dùng gợi ý.
- [Tô cụm từ trên điện thoại khó chọn chính xác] → nút nổi "Tô căn cứ" và chạm vào câu để tô cả câu. Kiểm tay ở 390px trước khi merge.
- [Lệch vị trí UTF-16 / code point / NFC] → test web với chuỗi có dấu tổ hợp (NFD) và test máy chủ `resolve_span` với vị trí sai lệch. Máy chủ luôn kiểm lại bằng trích dẫn.
- [Thứ tự migration khi T33 (`0007`) đã chạy trên cơ sở dữ liệu trước khi `0004` có mặt] → sqlx áp dụng mọi migration chưa chạy theo thứ tự số. Task 1.1 kiểm cả cơ sở dữ liệu sạch lẫn cơ sở dữ liệu đã có `0007`. Nếu sqlx từ chối thứ tự này thì đổi `0004` thành số trống tiếp theo và ghi vào bảng giữ chỗ.
- [Thay đổi API làm Review và web cũ hỏng giữa chừng] → đổi `grade`, `Practice.tsx`, `Review.tsx` trong cùng một PR. Test API canh câu `cho_sua` không có đáp án.

## Migration Plan

1. Merge `0004` (chỉ thêm cột cho phép NULL hoặc có mặc định, và một view).
2. Đặt `READCLUE_ATTEMPT_SECRET` trong môi trường triển khai trước khi bật mã mới.
3. Triển khai máy chủ và web cùng lúc, vì API `grade` đổi hành vi cho câu chưa đúng.
4. Quay lui: triển khai lại bản trước. Các cột mới bị bỏ qua, `score` vẫn là lần đầu nên không mất dữ liệu.
