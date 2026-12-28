-- Điểm hiệu lực cả bài, cùng cách tính với 0007 nhưng mỗi bài chỉ đọc các câu của chính bài đó.
-- Bản 0007 gộp điểm của mọi bài trong kho rồi mới nối với bài cần xem: khi Postgres ước lượng sai số
-- dòng, phép gộp bị lặp lại cho từng bài và bảng điểm một lớp 25 em mất tới 31 giây.
CREATE OR REPLACE VIEW effective_submission_scores AS
    SELECT s.id AS submission_id,
           (CASE WHEN p.first_reviewed THEN p.first_score ELSE s.score END)::real AS score,
           (CASE WHEN s.revised_score IS NULL THEN NULL WHEN p.any_reviewed THEN p.revised_score ELSE s.revised_score END)::real AS revised_score
      FROM submissions s
      LEFT JOIN LATERAL (
        SELECT bool_or(f.reviewed) AS first_reviewed,
               bool_or(f.reviewed OR coalesce(r.reviewed, false)) AS any_reviewed,
               sum(w.points * f.score) / nullif(sum(w.points), 0) AS first_score,
               sum(w.points * coalesce(r.score, f.score)) / nullif(sum(w.points), 0) AS revised_score
          FROM effective_answer_scores f
          LEFT JOIN effective_answer_scores r
                 ON r.submission_id = s.id AND r.question_id = f.question_id AND r.attempt = 2
          CROSS JOIN LATERAL (SELECT question_points(f.question_id) AS points) w
         WHERE f.submission_id = s.id AND f.attempt = 1
           -- Chưa có câu nào giáo viên sửa thì dùng điểm đã lưu lúc nộp, khỏi cộng lại.
           AND EXISTS (SELECT 1 FROM answer_reviews x WHERE x.submission_id = s.id)
      ) p ON true;
