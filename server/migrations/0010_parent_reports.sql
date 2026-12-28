-- Báo cáo tuần cho phụ huynh (T30, change add-parent-report, design mục 4). Chỉ lưu bản giáo viên đã
-- kiểm (chốt nội dung); bản nháp tính lại mỗi lần mở. Xoá học sinh thì xoá theo.
CREATE TABLE parent_reports (
    id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    member_id       uuid NOT NULL REFERENCES class_members(id) ON DELETE CASCADE,
    -- Thứ Hai của tuần, giờ Việt Nam.
    week_start      date NOT NULL,
    version         smallint NOT NULL,
    content         jsonb NOT NULL,
    -- Băm số liệu nguồn lúc kiểm, để báo khi số liệu đổi sau đó.
    source_hash     text NOT NULL,
    next_passage_id uuid REFERENCES passages(id) ON DELETE SET NULL,
    reviewed_by     uuid REFERENCES teachers(id) ON DELETE SET NULL,
    reviewed_at     timestamptz NOT NULL DEFAULT now(),
    sent_channel    text CHECK (sent_channel IN ('zalo', 'email', 'giay')),
    sent_at         timestamptz,
    UNIQUE (member_id, week_start, version),
    CHECK ((sent_channel IS NULL) = (sent_at IS NULL))
);
