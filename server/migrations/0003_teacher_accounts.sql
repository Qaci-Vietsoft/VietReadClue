-- Tài khoản giáo viên (đăng nhập Google) và phiên của máy chủ ReadClue (T27).
--
-- Giáo viên là người lớn nên được định danh bằng `sub` của Google (ổn định khi đổi email).
-- Chỉ lưu tối thiểu: mã định danh, email để hiển thị, tên hiển thị. Không lưu ảnh đại diện.
-- Học sinh vẫn không có tài khoản.

CREATE TABLE teachers (
    id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    google_sub   text NOT NULL UNIQUE,
    email        text NOT NULL,
    display_name text,
    created_at   timestamptz NOT NULL DEFAULT now()
);

-- Chỉ lưu băm SHA-256 của mã phiên; mã thật chỉ nằm trên máy giáo viên.
CREATE TABLE teacher_sessions (
    token_hash text PRIMARY KEY,
    teacher_id uuid NOT NULL REFERENCES teachers(id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL
);
CREATE INDEX teacher_sessions_teacher ON teacher_sessions (teacher_id);

-- Lớp thuộc một giáo viên. Lớp cũ giữ khoá giáo viên (teacher_id rỗng) cho tới khi được nhận
-- về tài khoản; lớp mới tạo bằng tài khoản không có khoá. Mỗi lớp phải có ít nhất một cách mở.
ALTER TABLE classes ADD COLUMN teacher_id uuid REFERENCES teachers(id) ON DELETE RESTRICT;
ALTER TABLE classes ALTER COLUMN teacher_key_hash DROP NOT NULL;
ALTER TABLE classes ADD CONSTRAINT classes_owner CHECK (teacher_id IS NOT NULL OR teacher_key_hash IS NOT NULL);
CREATE INDEX classes_teacher ON classes (teacher_id);
