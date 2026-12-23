-- Chấm trả lời ngắn theo từng ý rubric (T23, change add-rubric-item-grading, design D10).
--
-- Chỉ thêm cột cho phép NULL và một bảng đếm, không đổi dữ liệu cũ.
ALTER TABLE questions ADD COLUMN choice_explanations jsonb;
ALTER TABLE submission_answers ADD COLUMN items jsonb;   -- D1, chỉ câu trả lời ngắn
CREATE TABLE llm_usage (day date PRIMARY KEY, calls integer NOT NULL DEFAULT 0);
