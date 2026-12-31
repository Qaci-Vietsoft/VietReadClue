-- Học sinh báo "cô nói chưa đúng" ở phần hỏi cô ảo. Chỉ có khi em tự bấm báo; không ghi ai báo.
-- Câu hỏi và lời trả lời đã được che thông tin cá nhân trước khi lưu.
CREATE TABLE tutor_reports (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    passage_id uuid NOT NULL REFERENCES passages(id) ON DELETE CASCADE,
    hoi        text NOT NULL,
    loi        text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    done_at    timestamptz
);
CREATE INDEX tutor_reports_open ON tutor_reports (created_at) WHERE done_at IS NULL;
