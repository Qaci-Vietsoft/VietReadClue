-- Kho lời giải dùng chung của mỗi câu hỏi. Học sinh bấm "Chưa hiểu" thì nghe lời khác. Lời soạn sẵn nạp bằng `seed` và chờ
-- giáo viên duyệt; lời AI sinh lúc học (tắt mặc định) vào kho ngay và ở lại cho mọi học sinh sau. Không ghi ai nghe, ai bấm: chỉ có số đếm.
CREATE TABLE explanation_variants (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    question_id uuid NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
    -- 0, 1: hai lời gốc ghép từ đáp án đã duyệt, dựng lại lúc cần nên `loi` để trống, hàng chỉ giữ số đếm. Từ 2: soạn sẵn hoặc AI sinh.
    so          smallint NOT NULL,
    loi         jsonb,
    -- Băm của đáp án và lời giải lúc sinh hoặc lúc duyệt: giáo viên sửa đáp án thì lời cũ tự thôi dùng.
    theo        text,
    -- Khoá của lời soạn sẵn trong tệp, để nạp lại không đè lên bản đã duyệt. NULL: lời gốc hoặc AI sinh.
    ma          text,
    hien        integer NOT NULL DEFAULT 0,
    chua_hieu   integer NOT NULL DEFAULT 0,
    -- Học sinh chỉ nghe lời 'dung'.
    trang_thai  text NOT NULL DEFAULT 'dung' CHECK (trang_thai IN ('cho_duyet', 'dung', 'an')),
    nguoi_duyet text,
    duyet_luc   timestamptz,
    created_at  timestamptz NOT NULL DEFAULT now(),
    UNIQUE (question_id, so),
    UNIQUE (question_id, ma),
    CHECK ((so < 2) = (loi IS NULL)),
    CHECK (chua_hieu <= hien)
);

-- Tiếng cô đọc các lời soạn sẵn và lời giải trong kho, để mỗi lời chỉ phải đọc một lần. Không có lời của học sinh.
CREATE TABLE voice_clips (
    khoa       text PRIMARY KEY,
    mp3        bytea NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);
