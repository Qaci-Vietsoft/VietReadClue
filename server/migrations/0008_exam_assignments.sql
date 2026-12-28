-- Giao đề thi thử qua lớp (T31, change add-mock-exam nhóm 4.3 và 7): mỗi học sinh chỉ có một bài
-- làm lần đầu cho một bài giao là đề. Làm lại không ghi thêm, nên điểm lần đầu không bị thay.
CREATE UNIQUE INDEX submissions_exam_once ON submissions (member_id, assignment_id) WHERE exam_id IS NOT NULL;
