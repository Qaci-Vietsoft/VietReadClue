//! Ba thẻ "ai cần chú ý" đầu bảng điểm giáo viên (design D4 của `add-class-grading-review`):
//! ô kỹ năng × thể loại yếu nhất của lớp, học sinh chưa nộp bài giao, học sinh tụt điểm.
//! Tính thẳng bằng SQL trên dữ liệu bài nộp, không có bảng tổng hợp, nên luôn khớp với bảng điểm.

use super::*;

/// Nguồn điểm từng câu cho bảng điểm và thẻ: điểm lần đầu (0–1), đã thay bằng điểm giáo viên sửa.
pub(super) const ANSWER_SCORES: &str = "SELECT submission_id, question_id, skill, score FROM effective_answer_scores WHERE attempt = 1";

/// Nguồn điểm cả bài nộp lần đầu (0–1), đã tính phần giáo viên sửa.
pub(super) const SUBMISSION_SCORES: &str = "SELECT submission_id, score FROM effective_submission_scores";

/// Bài giao `a` không phải đề trước/sau của lớp đang thử nghiệm (mỗi em làm đề đó vào ngày khác nhau).
const NOT_PILOT_EXAM: &str = "NOT EXISTS (SELECT 1 FROM pilot_classes pc WHERE pc.class_id = a.class_id AND pc.ended_at IS NULL AND a.exam_id IN (pc.exam_a, pc.exam_b))";

/// Ô yếu nhất chỉ xét ô có ít nhất chừng này câu…
pub(super) const MIN_CELL_QUESTIONS: i64 = 5;
/// …đến từ ít nhất chừng này học sinh, để một em làm sai vài câu không thành "cả lớp yếu".
pub(super) const MIN_CELL_STUDENTS: i64 = 3;
/// Tụt điểm: so trung bình của chừng này bài giao gần nhất…
pub(super) const DECLINE_RECENT: usize = 2;
/// …với trung bình các bài giao trước đó, cần ít nhất chừng này bài trước để so.
pub(super) const DECLINE_MIN_EARLIER: usize = 2;
/// Mức tụt tối thiểu (20 điểm phần trăm).
pub(super) const DECLINE_DROP: f64 = 0.20;

/// Kiểm bài giao thuộc lớp; bài giao của lớp khác trả không tìm thấy.
pub(super) async fn class_assignment(state: &AppState, class_id: Uuid, id: Uuid) -> Result<Uuid, ApiError> {
    sqlx::query_scalar("SELECT id FROM assignments WHERE id = $1 AND class_id = $2")
        .bind(id)
        .bind(class_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("Không tìm thấy bài giao trong lớp này."))
}

/// Ba thẻ, tính trên mọi bài nộp của lớp hoặc chỉ bài nộp cho `assignment` khi đang lọc.
pub(super) async fn cards(state: &AppState, class_id: Uuid, assignment: Option<Uuid>) -> Result<Value, ApiError> {
    Ok(json!({
        "weakest": weakest(state, class_id, assignment).await?,
        "unsubmitted": unsubmitted(state, class_id, assignment).await?,
        "declining": declining(state, class_id, assignment).await?,
    }))
}

async fn weakest(state: &AppState, class_id: Uuid, assignment: Option<Uuid>) -> Result<Value, ApiError> {
    let row: Option<(String, String, f64, i64, i64)> = sqlx::query_as(&format!(
        "WITH answer_scores AS ({ANSWER_SCORES})
         SELECT sa.skill, p.genre, avg(sa.score)::float8, count(*), count(DISTINCT s.member_id)
         FROM submissions s
         JOIN class_members m ON m.id = s.member_id
         JOIN answer_scores sa ON sa.submission_id = s.id
         JOIN questions q ON q.id = sa.question_id
         JOIN passages p ON p.id = q.passage_id
         WHERE m.class_id = $1 AND ($2::uuid IS NULL OR s.assignment_id = $2)
         GROUP BY sa.skill, p.genre
         HAVING count(*) >= $3 AND count(DISTINCT s.member_id) >= $4
         ORDER BY avg(sa.score), count(*) DESC, sa.skill, p.genre
         LIMIT 1"
    ))
    .bind(class_id)
    .bind(assignment)
    .bind(MIN_CELL_QUESTIONS)
    .bind(MIN_CELL_STUDENTS)
    .fetch_optional(&state.pool)
    .await?;
    let cell = row.map(|(skill, genre, avg, n, students)| json!({ "skill": skill, "genre": genre, "avg": avg, "n": n, "students": students }));
    Ok(json!({ "cell": cell, "min_questions": MIN_CELL_QUESTIONS, "min_students": MIN_CELL_STUDENTS }))
}

async fn unsubmitted(state: &AppState, class_id: Uuid, assignment: Option<Uuid>) -> Result<Value, ApiError> {
    // Bài giao đang lọc, hoặc bài giao mới nhất của lớp.
    let target: Option<(Uuid, String, Option<DateTime<Utc>>, bool)> = sqlx::query_as(&format!(
        "SELECT a.id, coalesce(e.title, p.title), a.due_at, coalesce(a.due_at < now(), false)
         FROM assignments a JOIN passages p ON p.id = a.passage_id LEFT JOIN exams e ON e.id = a.exam_id
         WHERE a.class_id = $1 AND (a.id = $2 OR ($2::uuid IS NULL AND {NOT_PILOT_EXAM}))
         ORDER BY a.created_at DESC LIMIT 1"
    ))
    .bind(class_id)
    .bind(assignment)
    .fetch_optional(&state.pool)
    .await?;
    let Some((target_id, title, due_at, overdue)) = target else { return Ok(Value::Null) };

    // Mọi cặp (học sinh, bài giao chưa nộp) của lớp, để mỗi tên mở được danh sách bài em còn nợ.
    let missing: Vec<(Uuid, String, Uuid, String, Option<DateTime<Utc>>, bool)> = sqlx::query_as(&format!(
        "SELECT m.id, m.nickname, a.id, coalesce(e.title, p.title), a.due_at, coalesce(a.due_at < now(), false)
         FROM class_members m
         JOIN assignments a ON a.class_id = m.class_id
         JOIN passages p ON p.id = a.passage_id
         LEFT JOIN exams e ON e.id = a.exam_id
         WHERE m.class_id = $1 AND {NOT_PILOT_EXAM}
           AND NOT EXISTS (SELECT 1 FROM pilot_members pm WHERE pm.member_id = m.id AND pm.nhom = 'tu_chon')
           AND NOT EXISTS (SELECT 1 FROM submissions s WHERE s.member_id = m.id AND s.assignment_id = a.id)
         ORDER BY m.nickname, m.id, a.created_at DESC"
    ))
    .bind(class_id)
    .fetch_all(&state.pool)
    .await?;
    let mut students: Vec<(Uuid, String, Vec<Value>, bool)> = Vec::new();
    for (mid, nickname, aid, atitle, adue, aover) in missing {
        if students.last().map(|s| s.0) != Some(mid) {
            students.push((mid, nickname, Vec::new(), false));
        }
        let s = students.last_mut().expect("vừa thêm");
        s.3 |= aid == target_id;
        s.2.push(json!({ "id": aid, "title": atitle, "due_at": adue, "overdue": aover }));
    }
    let students: Vec<Value> = students
        .into_iter()
        .filter(|s| s.3)
        .map(|(id, nickname, missing, _)| json!({ "id": id, "nickname": nickname, "missing": missing }))
        .collect();
    Ok(json!({
        "assignment": { "id": target_id, "title": title, "due_at": due_at, "overdue": overdue },
        "students": students,
    }))
}

async fn declining(state: &AppState, class_id: Uuid, assignment: Option<Uuid>) -> Result<Value, ApiError> {
    // Mỗi học sinh, mỗi bài giao: bài nộp đầu tiên của em (làm lại không xoá được lần tụt), xếp theo lúc nộp.
    let rows: Vec<(Uuid, String, f64)> = sqlx::query_as(&format!(
        "WITH submission_scores AS ({SUBMISSION_SCORES}),
         firsts AS (
           SELECT DISTINCT ON (s.member_id, s.assignment_id) s.member_id, s.created_at, ss.score
           FROM submissions s
           JOIN class_members m ON m.id = s.member_id
           JOIN submission_scores ss ON ss.submission_id = s.id
           WHERE m.class_id = $1 AND s.assignment_id IS NOT NULL AND ($2::uuid IS NULL OR s.assignment_id = $2)
           ORDER BY s.member_id, s.assignment_id, s.created_at
         )
         SELECT f.member_id, m.nickname, f.score::float8
         FROM firsts f JOIN class_members m ON m.id = f.member_id
         ORDER BY m.nickname, f.member_id, f.created_at"
    ))
    .bind(class_id)
    .bind(assignment)
    .fetch_all(&state.pool)
    .await?;
    let mut per_member: Vec<(Uuid, String, Vec<f64>)> = Vec::new();
    for (mid, nickname, score) in rows {
        if per_member.last().map(|m| m.0) != Some(mid) {
            per_member.push((mid, nickname, Vec::new()));
        }
        per_member.last_mut().expect("vừa thêm").2.push(score);
    }
    let mut students: Vec<(f64, Value)> = per_member
        .into_iter()
        .filter_map(|(id, nickname, scores)| {
            let (before, recent) = decline(&scores)?;
            let drop = before - recent;
            Some((drop, json!({ "id": id, "nickname": nickname, "before": before, "recent": recent, "drop": drop, "assignments": scores.len() })))
        })
        .collect();
    students.sort_by(|a, b| b.0.total_cmp(&a.0));
    Ok(json!({
        "students": students.into_iter().map(|(_, v)| v).collect::<Vec<_>>(),
        "min_assignments": DECLINE_RECENT + DECLINE_MIN_EARLIER,
        "min_drop": DECLINE_DROP,
    }))
}

/// Điểm bài giao theo thứ tự nộp → `(trung bình các bài trước, trung bình bài gần nhất)` nếu em tụt
/// từ `DECLINE_DROP` trở lên; chưa đủ bài để so hoặc không tụt thì `None`.
fn decline(scores: &[f64]) -> Option<(f64, f64)> {
    if scores.len() < DECLINE_RECENT + DECLINE_MIN_EARLIER {
        return None;
    }
    let (earlier, recent) = scores.split_at(scores.len() - DECLINE_RECENT);
    let mean = |xs: &[f64]| xs.iter().sum::<f64>() / xs.len() as f64;
    let (before, now) = (mean(earlier), mean(recent));
    // Điểm lưu dạng `real`: chừa sai số làm tròn để 80% → 60% vẫn tính là tụt 20 điểm.
    (before - now >= DECLINE_DROP - 1e-6).then_some((before, now))
}

#[cfg(test)]
mod tests {
    use super::decline;

    #[test]
    fn tut_25_diem_sau_3_bai_on_dinh() {
        let (before, now) = decline(&[0.8, 0.8, 0.8, 0.55, 0.55]).unwrap();
        assert!((before - 0.8).abs() < 1e-9 && (now - 0.55).abs() < 1e-9);
    }

    #[test]
    fn ba_bai_giao_chua_du_de_so() {
        assert_eq!(decline(&[0.9, 0.3, 0.3]), None);
    }

    #[test]
    fn tut_vua_dung_20_diem_van_tinh() {
        assert!(decline(&[0.8f32 as f64, 0.8f32 as f64, 0.6f32 as f64, 0.6f32 as f64]).is_some());
    }

    #[test]
    fn tut_it_hon_nguong_khong_tinh() {
        assert_eq!(decline(&[0.8, 0.8, 0.65, 0.65]), None);
        assert_eq!(decline(&[0.5, 0.5, 0.9, 0.9]), None);
    }
}
