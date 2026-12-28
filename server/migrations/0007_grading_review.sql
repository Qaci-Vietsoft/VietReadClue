-- Giáo viên kiểm và sửa phán định từng ý (T33, change add-class-grading-review, design D1, D2, D5).
--
-- Phán định của giáo viên nằm ở bảng riêng, không ghi đè kết quả AI, để đo được mức khớp giữa AI
-- và thầy cô. Mọi nơi đọc điểm đi qua hai view "điểm hiệu lực". Chỉ thêm bảng, cột cho phép NULL,
-- hàm và view. Hai bảng mới xoá theo bài làm (ON DELETE CASCADE) khi xoá học sinh.

CREATE TABLE answer_item_reviews (
    submission_id uuid NOT NULL,
    question_id   uuid NOT NULL,
    attempt       smallint NOT NULL CHECK (attempt IN (1, 2)),
    item_index    integer NOT NULL,
    -- Chép từ kết quả chấm lúc kiểm lần đầu: rubric có thể bị sửa sau.
    item_text     text NOT NULL,
    weight        real NOT NULL,
    ai_dat        boolean NOT NULL,
    teacher_dat   boolean NOT NULL,
    cach_cham     text NOT NULL CHECK (cach_cham IN ('rule', 'model')),
    reviewed_by   uuid REFERENCES teachers(id) ON DELETE SET NULL,
    reviewed_at   timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (submission_id, question_id, attempt, item_index),
    FOREIGN KEY (submission_id, question_id) REFERENCES submission_answers ON DELETE CASCADE
);

CREATE TABLE answer_reviews (
    submission_id uuid NOT NULL,
    question_id   uuid NOT NULL,
    attempt       smallint NOT NULL CHECK (attempt IN (1, 2)),
    ai_score      real NOT NULL,
    teacher_score real NOT NULL,
    reviewed_by   uuid REFERENCES teachers(id) ON DELETE SET NULL,
    reviewed_at   timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (submission_id, question_id, attempt),
    FOREIGN KEY (submission_id, question_id) REFERENCES submission_answers ON DELETE CASCADE
);

ALTER TABLE submissions
    ADD COLUMN reviewed_at timestamptz,
    ADD COLUMN reviewed_by uuid REFERENCES teachers(id) ON DELETE SET NULL;
ALTER TABLE assignments
    ADD COLUMN reviewed_at timestamptz,
    ADD COLUMN reviewed_by uuid REFERENCES teachers(id) ON DELETE SET NULL;

CREATE INDEX submissions_member ON submissions (member_id, created_at);
CREATE INDEX submissions_assignment ON submissions (assignment_id);

-- Trọng số của một câu khi cộng điểm cả bài: câu của đề thi mang điểm trong mẫu đề, câu bài luyện
-- bằng nhau (1).
CREATE FUNCTION question_points(q uuid) RETURNS float8 LANGUAGE sql STABLE AS $$
    SELECT coalesce((
        SELECT (part ->> 'diem')::float8
          FROM questions x
          JOIN exams e ON e.id = x.exam_id
          JOIN exam_templates t ON t.id = e.template_id
          CROSS JOIN LATERAL jsonb_array_elements(t.parts) part
         WHERE x.id = q AND (part ->> 'so')::int = x.exam_part
         LIMIT 1), 1)
$$;

-- Điểm hiệu lực của từng câu, từng lần làm: điểm giáo viên sửa nếu có, không thì điểm AI.
CREATE VIEW effective_answer_scores AS
    SELECT a.submission_id, a.question_id, a.attempt, sa.skill,
           a.score AS ai_score, coalesce(r.teacher_score, a.score) AS score,
           r.submission_id IS NOT NULL AS reviewed
      FROM answer_attempts a
      JOIN submission_answers sa ON sa.submission_id = a.submission_id AND sa.question_id = a.question_id
      LEFT JOIN answer_reviews r ON r.submission_id = a.submission_id AND r.question_id = a.question_id AND r.attempt = a.attempt;

-- Điểm hiệu lực cả bài: chỉ tính lại khi giáo viên đã kiểm ít nhất một câu, nếu không giữ đúng
-- điểm đã lưu lúc nộp (đề thi làm tròn từng câu theo thang của mẫu).
CREATE VIEW effective_submission_scores AS
    WITH per_submission AS (
        SELECT f.submission_id,
               bool_or(f.reviewed) AS first_reviewed,
               bool_or(f.reviewed OR coalesce(r.reviewed, false)) AS any_reviewed,
               sum(question_points(f.question_id) * f.score) / nullif(sum(question_points(f.question_id)), 0) AS first_score,
               sum(question_points(f.question_id) * coalesce(r.score, f.score)) / nullif(sum(question_points(f.question_id)), 0) AS revised_score
          FROM effective_answer_scores f
          LEFT JOIN effective_answer_scores r
                 ON r.submission_id = f.submission_id AND r.question_id = f.question_id AND r.attempt = 2
         WHERE f.attempt = 1
         GROUP BY f.submission_id)
    SELECT s.id AS submission_id,
           (CASE WHEN p.first_reviewed THEN p.first_score ELSE s.score END)::real AS score,
           (CASE WHEN s.revised_score IS NULL THEN NULL WHEN p.any_reviewed THEN p.revised_score ELSE s.revised_score END)::real AS revised_score
      FROM submissions s LEFT JOIN per_submission p ON p.submission_id = s.id;
