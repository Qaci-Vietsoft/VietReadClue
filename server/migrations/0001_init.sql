-- Kho ngữ liệu, câu hỏi, lớp học và bài làm của ReadClue (P0).
--
-- Học sinh tự luyện không có bảng ở đây: tiến độ của họ nằm trên máy (localStorage).
-- Máy chủ chỉ lưu bài làm khi học sinh vào lớp bằng mã, có xác nhận phụ huynh đồng ý.

CREATE TABLE passages (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    slug        text NOT NULL UNIQUE,
    title       text NOT NULL,
    author      text,
    source      text,
    -- 'public-domain' (hết bảo hộ), 'original' (nhóm tự viết), 'permission' (được phép dùng)
    license     text NOT NULL CHECK (license IN ('public-domain', 'original', 'permission')),
    license_note text,
    genre       text NOT NULL CHECK (genre IN ('tho', 'truyen', 'nghi_luan', 'thong_tin')),
    grade       smallint NOT NULL CHECK (grade BETWEEN 6 AND 9),
    level       smallint NOT NULL CHECK (level BETWEEN 1 AND 10),
    body        text NOT NULL,
    features    jsonb NOT NULL DEFAULT '{}',
    created_at  timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE questions (
    id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    passage_id   uuid NOT NULL REFERENCES passages(id) ON DELETE CASCADE,
    position     integer NOT NULL,
    kind         text NOT NULL CHECK (kind IN ('mcq', 'short')),
    skill        text NOT NULL CHECK (skill IN ('nhan_biet', 'thong_hieu', 'van_dung')),
    prompt       text NOT NULL,
    choices      jsonb,
    answer_index integer,
    -- [{y, tu_khoa: [..], goi_y, trong_so}]
    rubric       jsonb,
    -- Số thứ tự các câu căn cứ trong văn bản, kèm trích dẫn để neo lại khi văn bản đổi.
    evidence     jsonb NOT NULL DEFAULT '[]',
    explanation  text,
    status       text NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'approved', 'rejected')),
    origin       text NOT NULL CHECK (origin IN ('seed', 'ai', 'teacher')),
    reviewed_by  text,
    reviewed_at  timestamptz,
    created_at   timestamptz NOT NULL DEFAULT now(),
    CHECK (kind <> 'mcq' OR (choices IS NOT NULL AND answer_index IS NOT NULL)),
    CHECK (kind <> 'short' OR rubric IS NOT NULL)
);
CREATE INDEX questions_passage ON questions (passage_id, position);
CREATE INDEX questions_status ON questions (status);

CREATE TABLE classes (
    id               uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name             text NOT NULL,
    code             text NOT NULL UNIQUE,
    teacher_key_hash text NOT NULL UNIQUE,
    created_at       timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE class_members (
    id                uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    class_id          uuid NOT NULL REFERENCES classes(id) ON DELETE CASCADE,
    -- Chỉ biệt danh, không họ tên đầy đủ, không ngày sinh: thu thập ít nhất có thể.
    nickname          text NOT NULL,
    token_hash        text NOT NULL UNIQUE,
    parent_consent_at timestamptz NOT NULL,
    joined_at         timestamptz NOT NULL DEFAULT now(),
    UNIQUE (class_id, nickname)
);

CREATE TABLE assignments (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    class_id    uuid NOT NULL REFERENCES classes(id) ON DELETE CASCADE,
    passage_id  uuid NOT NULL REFERENCES passages(id),
    due_at      timestamptz,
    created_at  timestamptz NOT NULL DEFAULT now(),
    UNIQUE (class_id, passage_id)
);

CREATE TABLE submissions (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    member_id      uuid NOT NULL REFERENCES class_members(id) ON DELETE CASCADE,
    assignment_id  uuid REFERENCES assignments(id) ON DELETE SET NULL,
    passage_id     uuid NOT NULL REFERENCES passages(id),
    score          real NOT NULL,
    created_at     timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE submission_answers (
    submission_id uuid NOT NULL REFERENCES submissions(id) ON DELETE CASCADE,
    question_id   uuid NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
    skill         text NOT NULL,
    choice        integer,
    text          text,
    evidence      jsonb NOT NULL DEFAULT '[]',
    score         real NOT NULL,
    evidence_ok   boolean,
    feedback      text,
    graded_by     text NOT NULL,
    PRIMARY KEY (submission_id, question_id)
);
