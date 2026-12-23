-- Chấm trả lời ngắn theo từng ý rubric và giải thích phương án sai (T23, change
-- add-rubric-item-grading, design D10).
--
-- Chỉ thêm cột cho phép NULL và một bảng mới, không đổi dữ liệu cũ. Số hiệu 0002 được giữ chỗ
-- cho change này nên có thể chạy sau 0003/0005 trên kho đã có dữ liệu.

-- Giải thích từng phương án của câu trắc nghiệm: mảng cùng độ dài `choices`, mỗi phần tử là
-- chuỗi hoặc null (vị trí đáp án bị bỏ qua). Không bao giờ gửi cho học sinh trước khi nộp.
ALTER TABLE questions ADD COLUMN choice_explanations jsonb;

-- Phán định từng ý của câu trả lời ngắn (design D1), chỉ có ở bài làm của học sinh trong lớp.
-- Bài làm cũ để NULL ("chưa có chấm từng ý"). Bị xoá theo khi xoá học sinh (ON DELETE CASCADE
-- sẵn có từ class_members → submissions → submission_answers).
ALTER TABLE submission_answers ADD COLUMN IF NOT EXISTS items jsonb;

-- Đếm lời gọi mô hình theo ngày (giờ Việt Nam) cho trần chi phí. Không tham chiếu học sinh hay
-- bài làm.
CREATE TABLE llm_usage (
    day   date PRIMARY KEY,
    calls integer NOT NULL DEFAULT 0
);
