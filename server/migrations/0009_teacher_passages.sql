-- Văn bản riêng của giáo viên (T32, change add-teacher-import, design D7, D8).
--
-- `owner_teacher_id` rỗng = kho chung. Văn bản riêng luôn mang giấy phép 'teacher-use' và chỉ chủ
-- cùng lớp được giao xem được (`passage_access`).
ALTER TABLE passages
    ADD COLUMN owner_teacher_id uuid REFERENCES teachers(id) ON DELETE RESTRICT,
    -- Lúc giáo viên dán/chọn tệp và lúc giao lần đầu: đo phút soạn (chỉ số E1).
    ADD COLUMN pasted_at timestamptz,
    ADD COLUMN first_assigned_at timestamptz,
    DROP CONSTRAINT passages_license_check,
    ADD CONSTRAINT passages_license_check
        CHECK (license IN ('public-domain', 'original', 'permission', 'educational-quote', 'unverified', 'teacher-use')),
    ADD CONSTRAINT passages_owner_license CHECK ((license = 'teacher-use') = (owner_teacher_id IS NOT NULL));
CREATE INDEX passages_owner ON passages (owner_teacher_id) WHERE owner_teacher_id IS NOT NULL;

-- Câu AI soạn bị sửa nội dung trước khi duyệt (đo tỉ lệ duyệt nguyên / sửa rồi duyệt).
ALTER TABLE questions ADD COLUMN edited_before_review boolean NOT NULL DEFAULT false;

-- Xoá văn bản riêng chưa có bài nộp thì xoá luôn bài giao.
ALTER TABLE assignments
    DROP CONSTRAINT assignments_passage_id_fkey,
    ADD CONSTRAINT assignments_passage_id_fkey FOREIGN KEY (passage_id) REFERENCES passages(id) ON DELETE CASCADE;
