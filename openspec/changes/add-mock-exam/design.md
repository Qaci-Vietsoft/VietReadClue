# Design

## Context

- Câu hỏi nằm trong `questions` (kind `mcq|short`, skill, rubric, evidence, status, origin); bài luyện lấy câu qua `routes/mod.rs::approved_questions`, thư viện qua `routes/practice.rs::list_passages`, xếp mức qua `placement_items`. Không có khái niệm "đề".
- T23 đã chốt hình dạng chấm từng ý (`add-rubric-item-grading/design.md` D1): `GradedAnswer.cham_y = {y: [{i, goi_y, dat, trich}], diem, nhan_xet, goi_y, cach_cham, du_phong}`; bài giao lưu `submission_answers.items jsonb` (có `y`, `trong_so` chụp lại, `rubric_sha`). Hàm chấm công khai trong `grading.rs`.
- T26 định nghĩa "lần làm": điểm lần đầu khoá, tối đa một lần sửa, đáp án/giải thích chỉ hiện sau khi sửa hoặc bỏ sửa; gợi ý 3 bậc `POST /api/questions/:id/hint`. Migration `0004`. Khi viết design này T26 chưa có design; tên cột lần sửa lấy theo T26 khi merge (xem Decision 6).
- T27: `current_teacher`, `owned_class`, đường `/api/teacher/classes/:id/...`; bảng mới tham chiếu học sinh/bài làm phải `ON DELETE CASCADE`.
- T25: `draft-content`, `content::check` mở rộng, nạp theo mã câu, xuất câu đã duyệt.
- Ràng buộc: tự luyện không ghi bài làm lên máy chủ; câu AI soạn phải được duyệt; không đáp án mẫu cho trả lời ngắn.

## Goals / Non-Goals

**Goals:**
- Mẫu đề là dữ liệu; thêm tỉnh = thêm một tệp JSON và một đề.
- Dùng lại nguyên đường chấm từng ý của T23 và lần làm của T26, không có đường chấm thứ hai.
- Cung cấp cho T30 đủ dữ liệu: mẫu (tên, thang từng câu, tổng), điểm lần đầu/lần sửa từng câu theo thang, thời gian làm.

**Non-Goals:**
- Chấm phần Viết (P2), quy đổi thang 10, dự báo điểm thi.
- Giao diện xem kết quả đề của giáo viên và báo cáo phụ huynh: T33/T30 đọc dữ liệu change này ghi.
- Chống gian lận khi thi (đổi tab, sao chép): ngoài phạm vi luyện tập.
- Đưa câu đề vào hàng ôn hay thống kê kỹ năng trên máy: để T34/sau thử nghiệm quyết định.

## Decisions

### 1. Mẫu đề: tệp JSON → bảng `exam_templates`
`content/exams/templates/ha-noi-2026.json`:
```json
{"code": "ha-noi-2026", "tinh": "Hà Nội", "nam_thi": 2026, "nam_hoc": "2026–2027",
 "ten": "Hà Nội · tuyển sinh 10 năm 2026", "thoi_gian_phut": 40, "tong": 4,
 "van_ban": [{"so": 1, "goi_y_the_loai": ["tho"]}],
 "cau": [{"so": 1, "van_ban": 1, "muc": "nhan_biet", "loai": "short", "diem": 0.5},
         {"so": 2, "van_ban": 1, "muc": "nhan_biet", "loai": "short", "diem": 0.5},
         {"so": 3, "van_ban": 1, "muc": "thong_hieu", "loai": "short", "diem": 1},
         {"so": 4, "van_ban": 1, "muc": "thong_hieu", "loai": "short", "diem": 1},
         {"so": 5, "van_ban": 1, "muc": "van_dung", "loai": "short", "diem": 1}],
 "phan_viet": "Đề thật còn phần Viết, ReadClue chưa chấm phần này.",
 "nguon": "<URL đề đã đối chiếu trong docs/use-cases.md phụ lục C>"}
```
Điểm dùng `numeric(4,2)` ở DB và số nguyên phần trăm điểm (`diem × 100`) khi cộng trong mã để tránh sai số dấu phẩy động (0,5 + 0,5 + 1 + 1 + 1 = 400 phần trăm điểm). Phân mức câu 1–2 nhận biết, 3–4 thông hiểu, 5 vận dụng là giả định theo use-cases (5 câu NB → TH → VD); giáo viên xác nhận trước khi duyệt đề (Open Questions).
*Phương án khác:* mã hoá mẫu trong Rust: thêm tỉnh phải sửa mã và phát hành, trái mục tiêu.

### 2. Đề: văn bản riêng + câu trong `questions`
- `exams(id, slug, template_id, title)`, `exam_passages(exam_id, slot, passage_id UNIQUE)`.
- Câu của đề vẫn ở `questions` với `exam_id` và `exam_part` (số câu trong mẫu). Lợi: dùng lại `/duyet`, `content::check`, neo căn cứ, hàm chấm T23, lần làm T26 không đổi.
- Đề "mở" khi với mọi `cau.so` có đúng một câu `approved` cùng `muc`/`loai` và mọi `van_ban.so` có văn bản. Tính lúc đọc (`exam::is_open`), không lưu cờ, nên duyệt/loại câu trên `/duyet` tự phản ánh. Không dùng unique index trên câu đã duyệt để màn duyệt (T32) không gặp lỗi 500; trùng thì đề đóng và `seed --check` báo.
- Lọc khỏi bài luyện: `approved_questions` thêm `AND exam_id IS NULL`; `list_passages` và `placement_items` loại văn bản có trong `exam_passages`. Đường chấm bài luyện tự từ chối câu đề vì không có trong danh sách câu của văn bản (400 như hiện nay).
*Phương án khác:* bảng `exam_questions` riêng: phải nhân đôi duyệt, kiểm, chấm. Cờ `passages.exam_only`: thừa so với suy ra từ `exam_passages`.

### 3. Soạn đề bằng `draft-content --exam <code>`
Mở rộng bin của T25: với `--exam`, lời nhắc `DraftQuestions` nhận thêm khối "CẤU TRÚC ĐỀ" (từng câu: mức, loại, điểm, gợi ý độ dài: câu 1 điểm trả lời 3–5 dòng, câu vận dụng 5–7 dòng); `validate_structure` kiểm theo `cau` của mẫu thay cho cấu trúc 5 câu bài luyện. Đầu ra `content/exams/<slug>.json`:
```json
{"slug": "ha-noi-2026-de-01", "mau": "ha-noi-2026", "ten": "Đề thử Hà Nội số 1",
 "van_ban": [{"so": 1, "passage": { …SeedPassage không có questions… }}],
 "cau": [{"so": 1, …SeedQuestion có id, origin "ai", review… }]}
```
Nạp bằng `seed content/exams` (nhận biết tệp đề qua khoá `mau`), cùng quy tắc nạp theo mã, luôn nháp với nguồn `ai`, xuất câu đã duyệt bằng `--export-approved` như T25. Lời nhắc chấm cho câu đề giữ nguyên của T23 (rubric từng ý); điểm của câu chỉ dùng khi quy đổi.

### 4. API (`routes/exam.rs`)
| Đường | Việc |
|---|---|
| `GET /api/exams` | danh sách đề đang mở: id, tên, mẫu (tên, tỉnh, năm, thời gian, tổng, số câu) |
| `GET /api/exams/:id` | mẫu + văn bản (câu đã tách) + câu công khai (`so`, `muc`, `diem`, đề bài; không rubric/đáp án/căn cứ) |
| `POST /api/exams/:id/submit` | `{answers: [{question_id, text, choice, evidence}], elapsed_seconds, timed_out, assignment_id?}` → `{lan: "dau"|"lam_lai", tong, thang, theo_muc, cau: [{so, question_id, muc, diem_toi_da, diem, cham_y, evidence_ok}], submission_id?}` |
| `POST /api/exams/:id/revise` | `{question_id, text, evidence, bo_sua: bool, submission_id?}` → câu sau sửa + `explanation`, `expected_evidence`, `tong_sau_sua` |
| `POST /api/teacher/classes/:id/exam-assignments` | `{exam_id, due_at}`; `current_teacher` + `owned_class` của T27 |

- `submit` gọi đúng hàm chấm của T23 cho từng câu (cùng trần, bộ nhớ tạm, dự phòng), rồi `exam::score(template, graded)` quy đổi. Không trả `explanation`, `expected_evidence`, `correct_index` ở lần đầu.
- Học sinh trong lớp (header thẻ + `assignment_id` thuộc đúng lớp và có `exam_id`): ghi `submissions` (`exam_id`, `passage_id` = văn bản slot 1, `elapsed_seconds`, `timed_out`, `score` = tổng/thang trong 0–1 để bảng điểm cũ không vỡ) và `submission_answers` (điểm lần đầu, `items` của T23). Lần nộp thứ hai cùng bài giao trả `lan: "lam_lai"` và không ghi đè lần đầu.
- `elapsed_seconds` do máy học sinh gửi; máy chủ kẹp vào `[0, thời gian mẫu × 60 + 120]` và đặt `timed_out` khi vượt. Chấp nhận tin máy khách vì là luyện tập (Risks).
- `/api/me` (T27 sở hữu tệp `routes/classroom.rs`): thêm `exam_id` vào mỗi bài giao, chỉ thêm trường.

### 5. Đồng hồ và lưu trên máy (`web/src/exam.ts`)
- Khoá `readclue.exam.v1`: `{inProgress: {examId, startedAt, answers, evidence} | null, history: [{examId, ten, thang, at, lan, tong, theoMuc, cau: [{so, diem, diemSauSua?}], tongSauSua?, timedOut}]}`. Tách khỏi `readclue.progress.v1` (T34 sở hữu `progress.ts`) để hai change không sửa cùng tệp; "Xoá tiến độ" trên trang tiến độ gọi thêm `exam.clearAll()` (sửa một dòng, báo T34).
- Thời gian còn lại = `startedAt + phút × 60 − now`, tính lại mỗi giây và khi trang hiện lại (`visibilitychange`), nên tải lại hay ngủ máy không dừng đồng hồ. Về 0 → gọi `submit` với `timed_out: true`. Nhắc 5 phút bằng vùng `aria-live="polite"`.
- Một đề dở dang tại một thời điểm; mở đề khác khi đang dở thì hỏi bỏ bài đang làm.
- Lần đầu/làm lại trên máy: `lan` lấy từ `history` (đã có `examId` thì là làm lại); với học sinh trong lớp, máy chủ quyết định.

### 6. Lần sửa dùng cơ chế của T26
- Giả định giao diện T26: mỗi câu trong bài nộp có điểm lần đầu (không đổi) và tối đa một bản sửa (điểm, `items`, có/không bỏ sửa); đường gợi ý `POST /api/questions/:id/hint`. `revise` của đề gọi cùng hàm lưu lần sửa của T26 với `submission_id` của bài đề; điểm sau sửa của đề = Σ điểm sau sửa từng câu (câu không sửa giữ điểm lần đầu).
- Chặn gợi ý: trong đường gợi ý của T26 thêm kiểm "câu có `exam_id` và người gọi là học sinh trong lớp chưa có lần nộp đề này" → 403. Người tự luyện: máy chủ không có trạng thái nên chỉ giao diện chặn (Risks).
- Nếu T26 đổi tên/kiểu khi merge, chỉ bộ chuyển trong `routes/exam.rs` đổi theo; spec không đổi.

### 7. Hiển thị điểm
Dấu phẩy thập phân, tối đa 2 chữ số, bỏ số 0 thừa ("2,5/4", "0,67/1"), giống T30. Kèm cố định câu "điểm ước tính trên bài đã làm, không dự báo điểm thi thật". Câu chấm từ khoá có nhãn "chấm bằng từ khoá" lấy từ `cham_y.cach_cham`/`du_phong`.

### 8. Migration `0005_mock_exam.sql`
```sql
CREATE TABLE exam_templates (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  code text NOT NULL UNIQUE, province text NOT NULL, exam_year smallint NOT NULL,
  school_year text NOT NULL, title text NOT NULL,
  duration_minutes integer NOT NULL CHECK (duration_minutes > 0),
  total_points numeric(4,2) NOT NULL CHECK (total_points > 0),
  texts jsonb NOT NULL, parts jsonb NOT NULL, writing_note text, source text,
  created_at timestamptz NOT NULL DEFAULT now());
CREATE TABLE exams (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(), slug text NOT NULL UNIQUE,
  template_id uuid NOT NULL REFERENCES exam_templates(id), title text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now());
CREATE TABLE exam_passages (
  exam_id uuid NOT NULL REFERENCES exams(id) ON DELETE CASCADE, slot smallint NOT NULL,
  passage_id uuid NOT NULL UNIQUE REFERENCES passages(id), PRIMARY KEY (exam_id, slot));
ALTER TABLE questions ADD COLUMN exam_id uuid REFERENCES exams(id) ON DELETE CASCADE,
  ADD COLUMN exam_part smallint,
  ADD CONSTRAINT questions_exam_part CHECK ((exam_id IS NULL) = (exam_part IS NULL));
CREATE INDEX questions_exam ON questions (exam_id, exam_part) WHERE exam_id IS NOT NULL;
ALTER TABLE assignments ADD COLUMN exam_id uuid REFERENCES exams(id) ON DELETE CASCADE;
ALTER TABLE submissions ADD COLUMN exam_id uuid REFERENCES exams(id),
  ADD COLUMN elapsed_seconds integer, ADD COLUMN timed_out boolean NOT NULL DEFAULT false;
```
Chỉ thêm bảng và cột cho phép NULL/mặc định; không bảng mới nào tham chiếu học sinh nên ràng buộc cascade của T27 giữ nguyên qua `submissions`. Số `0005` theo bảng giữ chỗ; chạy sau `0004` của T26.

## Risks / Trade-offs

- [T26 chưa merge khi bắt đầu] → làm trước nhóm 1–4 của tasks (mẫu, đề, đồng hồ, chấm, khoá điểm lần đầu chỉ cần T23 + T25); nhóm chế độ chữa chờ T26.
- [Người tự luyện gọi thẳng `revise`/gợi ý để xem giải thích trước khi nộp] → chấp nhận: không có dữ liệu nào bị lộ ngoài đề luyện của chính em; học sinh trong lớp bị máy chủ chặn.
- [Thời gian do máy khách báo] → kẹp ở máy chủ, đánh dấu `timed_out`; đề trước/sau của T29 làm trong buổi có GV.
- [Hai đề "tương đương" cho ngày 1/14 không thật sự tương đương] → cùng mẫu, văn bản cùng thể loại và chênh mức độ khó (T25) ≤ 1; T29 đảo thứ tự hai đề giữa các em (phụ lục E3).
- [Sửa nhỏ ở tệp của change khác (`approved_questions`, `list_passages`, `/api/me`, đường gợi ý)] → mỗi chỗ là một điều kiện/trường thêm, có test riêng; ghi trong ticket để T26/T27 biết khi rebase.
- [Bảng điểm lớp (T33) gộp câu đề vào ma trận kỹ năng × thể loại] → câu đề có `exam_id` để T33 lọc hoặc gộp theo quyết định của T33.
- [Mô hình chấm chặt câu vận dụng 5–7 dòng] → cùng bộ đo T24 và GV sửa ý ở T33; điểm luôn ghi "ước tính".

## Migration Plan

Merge `0005` cùng mã (chỉ thêm). Nạp mẫu Hà Nội và đề bằng `seed content/exams`; duyệt; xuất. Rollback: tắt mục "Đề thi thử" ở web; bảng mới để trống không ảnh hưởng bài luyện (bộ lọc `exam_id IS NULL` vẫn đúng).

## Open Questions

- Thời gian phần Đọc hiểu của mẫu Hà Nội (đặt tạm 40 phút trong tệp mẫu) và phân mức từng câu: giáo viên chốt trước khi duyệt đề; chỉ đổi dữ liệu.
- Thời điểm thêm mẫu TP.HCM/Thanh Hoá: sau thử nghiệm, chỉ thêm tệp.
