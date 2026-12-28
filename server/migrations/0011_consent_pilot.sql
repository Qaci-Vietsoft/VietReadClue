-- Đồng ý của phụ huynh, xoá dữ liệu và số liệu thử nghiệm (T29, change prepare-pilot, design mục 3).
-- Mọi bảng trỏ tới học sinh, lớp, giáo viên đều ON DELETE CASCADE, trừ `events` (cố ý không khoá
-- ngoại): mọi đường xoá học sinh phải đi qua `consent::erase_member` để xoá cả sự kiện.

CREATE TABLE consent_records (
    member_id      uuid PRIMARY KEY REFERENCES class_members(id) ON DELETE CASCADE,
    confirmed_by   uuid REFERENCES teachers(id) ON DELETE SET NULL,
    confirmed_at   timestamptz NOT NULL DEFAULT now(),
    form_kind      text NOT NULL CHECK (form_kind IN ('giay', 'bieu_mau')),
    report_channel text NOT NULL CHECK (report_channel IN ('zalo', 'email', 'giay', 'khong')),
    policy_version text NOT NULL
);

-- Hạn xác nhận phiếu. Học sinh đã có trong lớp trước migration này cũng có đủ 7 ngày kể từ bây giờ.
ALTER TABLE class_members ADD COLUMN consent_due_at timestamptz NOT NULL DEFAULT now() + interval '7 days';

CREATE TABLE deletion_requests (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    class_id   uuid NOT NULL REFERENCES classes(id) ON DELETE CASCADE,
    nickname   text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (class_id, nickname)
);

-- Nhật ký xoá: không có biệt danh.
CREATE TABLE deletion_log (
    id       bigserial PRIMARY KEY,
    class_id uuid,
    kind     text NOT NULL CHECK (kind IN ('rut_dong_y', 'xoa_hs', 'het_han_cho', 'xoa_gv')),
    at       timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE pilot_classes (
    class_id      uuid PRIMARY KEY REFERENCES classes(id) ON DELETE CASCADE,
    day1          date NOT NULL,
    exam_a        uuid NOT NULL REFERENCES exams(id),
    exam_b        uuid NOT NULL REFERENCES exams(id),
    grouped_at    timestamptz,
    price_open_at timestamptz,
    ended_at      timestamptz,
    -- Số liệu chốt lúc kết thúc, sau khi bảng nối đã xoá.
    final_stats   jsonb,
    CHECK (exam_a <> exam_b)
);

-- Bảng nối học sinh với mã giả, xoá khi kết thúc thử nghiệm.
CREATE TABLE pilot_members (
    member_id  uuid PRIMARY KEY REFERENCES class_members(id) ON DELETE CASCADE,
    pseudo_id  uuid NOT NULL UNIQUE DEFAULT gen_random_uuid(),
    exam_order text NOT NULL CHECK (exam_order IN ('AB', 'BA')),
    nhom       text CHECK (nhom IN ('gv_giao', 'tu_chon')),
    late       boolean NOT NULL DEFAULT false
);

CREATE TABLE pilot_teachers (
    teacher_id   uuid PRIMARY KEY REFERENCES teachers(id) ON DELETE CASCADE,
    pseudo_id    uuid NOT NULL UNIQUE DEFAULT gen_random_uuid(),
    -- Mốc tuần 0 (phút), giáo viên tự nhập.
    prep_min        integer CHECK (prep_min >= 0),
    grading_min     integer CHECK (grading_min >= 0),
    class_size      integer CHECK (class_size >= 0),
    essay_questions integer CHECK (essay_questions >= 0)
);

CREATE TABLE events (
    id        bigserial PRIMARY KEY,
    pseudo_id uuid NOT NULL,
    nhom      text,
    kind      text NOT NULL CHECK (kind IN ('nop_de_truoc', 'nop_de_sau', 'nop_bai_luyen', 'nop_de_thu', 'xem_goi_y', 'sua_bai')),
    ref_id    uuid,
    at        timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX events_kind_at ON events (kind, at);
CREATE INDEX events_pseudo ON events (pseudo_id);

CREATE TABLE teacher_time_adjust (
    assignment_id uuid PRIMARY KEY REFERENCES assignments(id) ON DELETE CASCADE,
    wait_min      integer NOT NULL DEFAULT 0 CHECK (wait_min >= 0),
    outside_min   integer NOT NULL DEFAULT 0 CHECK (outside_min >= 0)
);

CREATE TABLE price_offers (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    member_id     uuid NOT NULL UNIQUE REFERENCES class_members(id) ON DELETE CASCADE,
    code_hash     text NOT NULL UNIQUE,
    class_id      uuid NOT NULL REFERENCES classes(id) ON DELETE CASCADE,
    sent_at       timestamptz,
    send_failed   boolean NOT NULL DEFAULT false,
    views         integer NOT NULL DEFAULT 0,
    response      text CHECK (response IN ('chap_nhan', 'tu_choi')),
    responded_at  timestamptz,
    late          boolean NOT NULL DEFAULT false,
    preordered_at timestamptz
);
