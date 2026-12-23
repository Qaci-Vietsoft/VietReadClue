-- Đề thi thử Đọc hiểu vào 10 theo mẫu tỉnh và năm (T31, change add-mock-exam).
--
-- Mẫu đề là dữ liệu (`content/exams/templates/*.json`): thêm tỉnh là thêm một tệp, không đổi mã.
-- Một đề gồm mẫu, văn bản riêng (không dùng cho bài luyện) và câu hỏi trong `questions`
-- có `exam_id` + `exam_part` (số câu trong mẫu), nên dùng lại duyệt, neo căn cứ và chấm.
-- Chỉ thêm bảng và cột cho phép NULL/có mặc định: bài luyện hiện có không đổi.

CREATE TABLE exam_templates (
    id               uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    code             text NOT NULL UNIQUE,
    province         text NOT NULL,
    exam_year        smallint NOT NULL,
    school_year      text NOT NULL,
    title            text NOT NULL,
    duration_minutes integer NOT NULL CHECK (duration_minutes > 0),
    total_points     numeric(4,2) NOT NULL CHECK (total_points > 0),
    -- [{so, goi_y_the_loai}] và [{so, van_ban, muc, loai, diem}] đúng như tệp mẫu.
    texts            jsonb NOT NULL,
    parts            jsonb NOT NULL,
    writing_note     text,
    source           text,
    created_at       timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE exams (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    slug        text NOT NULL UNIQUE,
    template_id uuid NOT NULL REFERENCES exam_templates(id),
    title       text NOT NULL,
    created_at  timestamptz NOT NULL DEFAULT now()
);

-- Một văn bản thuộc tối đa một đề (UNIQUE passage_id); văn bản có ở đây bị ẩn khỏi bài luyện.
CREATE TABLE exam_passages (
    exam_id    uuid NOT NULL REFERENCES exams(id) ON DELETE CASCADE,
    slot       smallint NOT NULL,
    passage_id uuid NOT NULL UNIQUE REFERENCES passages(id),
    PRIMARY KEY (exam_id, slot)
);

ALTER TABLE questions
    ADD COLUMN exam_id uuid REFERENCES exams(id) ON DELETE CASCADE,
    ADD COLUMN exam_part smallint,
    ADD CONSTRAINT questions_exam_part CHECK ((exam_id IS NULL) = (exam_part IS NULL));
CREATE INDEX questions_exam ON questions (exam_id, exam_part) WHERE exam_id IS NOT NULL;

ALTER TABLE assignments ADD COLUMN exam_id uuid REFERENCES exams(id) ON DELETE CASCADE;

ALTER TABLE submissions
    ADD COLUMN exam_id uuid REFERENCES exams(id),
    ADD COLUMN elapsed_seconds integer,
    ADD COLUMN timed_out boolean NOT NULL DEFAULT false;
