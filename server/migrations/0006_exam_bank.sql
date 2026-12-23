-- Kho đề thật có nguồn (T38, change add-exam-bank, design mục 1, 2, 5 và Migration Plan).
--
-- Một đề thật là một đề T31 (`exams`) có thêm thông tin nguồn. Chỉ thêm cột cho phép NULL hoặc
-- có mặc định, mở rộng hai ràng buộc CHECK và thêm bảng dạng câu hỏi; không xoá cột cũ. Quay lui:
-- bỏ các cột/bảng mới và đặt lại hai CHECK như 0001 (sau khi xoá văn bản/câu dùng giá trị mới).

ALTER TABLE exams
    -- Kỳ thi; đề T31 hiện có là đề thi thử vào 10.
    ADD COLUMN exam_kind text NOT NULL DEFAULT 'vao_10'
        CHECK (exam_kind IN ('vao_10', 'tot_nghiep_thpt', 'giua_ky', 'cuoi_ky', 'hsg', 'luyen_tap')),
    -- Loại đề; đề T31 hiện có mặc định 'tham_khao' (design, Migration Plan).
    ADD COLUMN exam_source text NOT NULL DEFAULT 'tham_khao'
        CHECK (exam_source IN ('chinh_thuc', 'minh_hoa', 'tham_khao', 'thi_thu', 'ai_tao')),
    ADD COLUMN exam_year smallint,
    -- Địa phương lúc thi (ví dụ "Bình Dương" năm 2025, trước sáp nhập).
    ADD COLUMN region text,
    -- Đơn vị ra đề: Sở GD&ĐT…, Bộ GD&ĐT, trường.
    ADD COLUMN issuer text,
    ADD COLUMN grade smallint CHECK (grade BETWEEN 6 AND 12),
    -- Đường dẫn gốc. Có giá trị = đề thật trong kho đề; đề T31 để NULL.
    ADD COLUMN source_url text,
    ADD COLUMN cross_check_url text,
    ADD COLUMN verification text CHECK (verification IN ('da_doi_chieu', 'mot_nguon')),
    -- Nhãn hướng dẫn chấm của đề. Barem đề T31 do AI soạn và giáo viên duyệt trước khi đề mở.
    ADD COLUMN answer_source text NOT NULL DEFAULT 'ai_soan_da_duyet'
        CHECK (answer_source IN ('chinh_thuc', 'tham_khao', 'ai_soan_da_duyet')),
    ADD COLUMN answer_url text,
    -- Tên nguồn đáp án (ví dụ "Đáp án gợi ý của …"), hiện cạnh nhãn "Đáp án tham khảo".
    ADD COLUMN answer_note text,
    -- Tóm tắt đề phần Viết của chính đề (ReadClue chưa chấm phần này).
    ADD COLUMN writing_note text,
    ADD COLUMN notes text;

-- Quyền sử dụng: thêm 'educational-quote' (trích dẫn để giảng dạy, chỉ khi người được giao xác
-- nhận, ghi tên và ngày vào license_note) và 'unverified' (chưa rõ, mặc định khi nạp đề thật).
ALTER TABLE passages
    DROP CONSTRAINT passages_license_check,
    ADD CONSTRAINT passages_license_check
        CHECK (license IN ('public-domain', 'original', 'permission', 'educational-quote', 'unverified')),
    ADD CONSTRAINT passages_educational_quote_note
        CHECK (license <> 'educational-quote' OR coalesce(btrim(license_note), '') <> ''),
    ADD COLUMN work_year smallint,
    ADD COLUMN topics text[] NOT NULL DEFAULT '{}';

-- Nguồn gốc câu: thêm 'exam' (câu của đề thật). Dạng câu hỏi theo bảng dùng chung; nhãn hướng
-- dẫn chấm của từng câu (một câu thiếu hướng dẫn có thể mang barem AI soạn khác nhãn của đề).
ALTER TABLE questions
    DROP CONSTRAINT questions_origin_check,
    ADD CONSTRAINT questions_origin_check CHECK (origin IN ('seed', 'ai', 'teacher', 'exam')),
    ADD COLUMN question_type text,
    ADD COLUMN answer_source text CHECK (answer_source IN ('chinh_thuc', 'tham_khao', 'ai_soan_da_duyet'));
CREATE INDEX questions_type ON questions (question_type) WHERE exam_id IS NOT NULL AND question_type IS NOT NULL;

-- Bảng dạng câu hỏi (`content/taxonomy/question-types.json`), `seed` ghi theo mã. Mã của
-- `questions.question_type` được `seed --check` kiểm với tệp, không ràng buộc khoá ngoại để
-- đổi tên/bỏ dạng không làm hỏng câu đã nạp.
CREATE TABLE question_types (
    code        text PRIMARY KEY,
    name        text NOT NULL,
    description text,
    -- Mức thường gặp và thể loại áp dụng (gợi ý cho người gắn dạng và Phase 2).
    levels      text[] NOT NULL DEFAULT '{}',
    genres      text[] NOT NULL DEFAULT '{}',
    position    integer NOT NULL DEFAULT 0
);
