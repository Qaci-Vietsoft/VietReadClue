-- Vòng sửa một lần và tô theo cụm từ (T26, change add-revise-loop, design D4).
--
-- Chỉ thêm cột cho phép NULL hoặc có mặc định, và một view. Cột `score` hiện có vẫn là điểm lần
-- đầu (khoá), nên bảng điểm, /api/me và mọi chỗ đọc cũ không đổi nghĩa. Mọi cột mới nằm trong
-- `submissions`/`submission_answers`, nên xoá học sinh vẫn xoá theo qua ON DELETE CASCADE sẵn có.

-- Kết quả từng ý của lần đầu (T23, design D10 của add-rubric-item-grading). Migration 0002 của T23
-- cũng thêm cột này; dùng IF NOT EXISTS để hai migration chạy theo thứ tự nào cũng được.
ALTER TABLE submission_answers ADD COLUMN IF NOT EXISTS items jsonb;

-- Điểm cả bài sau sửa; `score` giữ là lần đầu.
ALTER TABLE submissions ADD COLUMN revised_score real;

ALTER TABLE submission_answers
    -- Cụm đã tô lần đầu [{i, start, end, quote}] (đã quy về câu).
    ADD COLUMN highlights          jsonb NOT NULL DEFAULT '[]',
    ADD COLUMN revised_choice      integer,
    ADD COLUMN revised_text        text,
    -- Số câu căn cứ lần sửa, sau khi quy cụm.
    ADD COLUMN revised_evidence    jsonb,
    ADD COLUMN revised_highlights  jsonb,
    ADD COLUMN revised_score       real,
    ADD COLUMN revised_evidence_ok boolean,
    -- Cùng hình dạng `items` của T23; NULL với câu trắc nghiệm.
    ADD COLUMN revised_items       jsonb,
    ADD COLUMN revised_feedback    text,
    ADD COLUMN revised_graded_by   text,
    ADD COLUMN revised_at          timestamptz,
    ADD COLUMN revision_skipped_at timestamptz,
    -- Bậc gợi ý cao nhất đã xem (0–3).
    ADD COLUMN hint_level          smallint NOT NULL DEFAULT 0 CHECK (hint_level BETWEEN 0 AND 3),
    -- Một câu hoặc đã sửa, hoặc đã bỏ sửa, không cả hai.
    ADD CONSTRAINT revision_once CHECK (revised_at IS NULL OR revision_skipped_at IS NULL);

-- Mỗi câu thành tối đa hai hàng theo lần làm (1 = lần đầu, 2 = lần sửa), cho T30/T31/T33 đọc
-- thống nhất. View không giữ dữ liệu.
CREATE VIEW answer_attempts AS
    SELECT submission_id, question_id, 1::smallint AS attempt, choice, text, evidence, highlights,
           score, evidence_ok, items, feedback, graded_by
      FROM submission_answers
    UNION ALL
    SELECT submission_id, question_id, 2::smallint, revised_choice, revised_text, revised_evidence,
           revised_highlights, revised_score, revised_evidence_ok, revised_items, revised_feedback, revised_graded_by
      FROM submission_answers WHERE revised_at IS NOT NULL;
