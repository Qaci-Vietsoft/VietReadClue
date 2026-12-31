//! Bảng điểm lớp, chi tiết bài làm, và phần giáo viên kiểm bài (T33, change
//! `add-class-grading-review`): sửa phán định từng ý, "đã kiểm", "duyệt xong", xuất CSV, độ khớp AI.
//!
//! Điểm luôn đọc qua hai view `effective_answer_scores` và `effective_submission_scores` (điểm
//! giáo viên sửa thay điểm AI). Phán định gốc của AI không bao giờ bị ghi đè.

use axum::http::header;
use axum::response::{IntoResponse, Response};

use super::classroom::owned;
use super::*;

#[derive(Deserialize)]
pub(super) struct GradebookQuery {
    /// Chỉ tính bài nộp cho bài giao này; bỏ trống thì tính mọi bài nộp của lớp.
    assignment: Option<Uuid>,
}

/// Bảng điểm lớp: điểm trung bình mỗi học sinh theo ô kỹ năng × thể loại, danh sách bài làm
/// và ba thẻ "ai cần chú ý"; lọc được theo một bài giao (`?assignment=`).
pub(super) async fn gradebook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(q): Query<GradebookQuery>,
) -> ApiResult<Value> {
    use super::attention::{ANSWER_SCORES, SUBMISSION_SCORES};
    let class_id = owned(&state, &headers, id).await?.1.id;
    let assignment = match q.assignment {
        Some(a) => Some(super::attention::class_assignment(&state, class_id, a).await?),
        None => None,
    };
    let cells: Vec<(Uuid, String, String, String, f64, i64)> = sqlx::query_as(&format!(
        "WITH answer_scores AS ({ANSWER_SCORES})
         SELECT m.id, m.nickname, sa.skill, p.genre, avg(sa.score)::float8, count(*)
         FROM class_members m
         JOIN submissions s ON s.member_id = m.id
         JOIN answer_scores sa ON sa.submission_id = s.id
         JOIN questions q ON q.id = sa.question_id
         JOIN passages p ON p.id = q.passage_id
         WHERE m.class_id = $1 AND ($2::uuid IS NULL OR s.assignment_id = $2)
         GROUP BY m.id, m.nickname, sa.skill, p.genre"
    ))
    .bind(class_id)
    .bind(assignment)
    .fetch_all(&state.pool)
    .await?;
    let mut members: BTreeMap<String, (Uuid, BTreeMap<String, Value>)> = BTreeMap::new();
    for (id, nick, skill, genre, avg, n) in cells {
        members
            .entry(nick)
            .or_insert_with(|| (id, BTreeMap::new()))
            .1
            .insert(format!("{skill}|{genre}"), json!({ "avg": avg, "n": n }));
    }
    let submissions: Vec<(Uuid, String, String, f32, DateTime<Utc>, bool)> = sqlx::query_as(&format!(
        "WITH submission_scores AS ({SUBMISSION_SCORES})
         SELECT s.id, m.nickname, coalesce(e.title, p.title), ss.score, s.created_at, s.reviewed_at IS NOT NULL
         FROM submissions s JOIN submission_scores ss ON ss.submission_id = s.id
         JOIN class_members m ON m.id = s.member_id JOIN passages p ON p.id = s.passage_id
         LEFT JOIN exams e ON e.id = s.exam_id
         WHERE m.class_id = $1 AND ($2::uuid IS NULL OR s.assignment_id = $2)
         ORDER BY s.created_at DESC LIMIT 200"
    ))
    .bind(class_id)
    .bind(assignment)
    .fetch_all(&state.pool)
    .await?;
    let attention = super::attention::cards(&state, class_id, assignment).await?;
    Ok(Json(json!({
        "assignment": assignment,
        "members": members.into_iter().map(|(nick, (id, cells))| json!({"id": id, "nickname": nick, "cells": cells})).collect::<Vec<_>>(),
        "submissions": submissions.into_iter().map(|(id, n, t, s, c, r)| json!({"id": id, "nickname": n, "title": t, "score": s, "created_at": c, "reviewed": r})).collect::<Vec<_>>(),
        "attention": attention,
    })))
}

/// Đầu bài làm trong màn chi tiết của giáo viên.
#[derive(FromRow)]
struct SubmissionHead {
    passage_id: Uuid,
    nickname: String,
    score: f32,
    revised_score: Option<f32>,
    reviewed_at: Option<DateTime<Utc>>,
    exam_title: Option<String>,
    thang: Option<f64>,
    elapsed_seconds: Option<i32>,
    timed_out: bool,
}

#[derive(FromRow)]
struct AnswerDetail {
    id: Uuid,
    passage_id: Uuid,
    kind: String,
    skill: String,
    prompt: String,
    expected: Value,
    points: f64,
    choice: Option<i32>,
    text: Option<String>,
    evidence: Value,
    highlights: Value,
    score: f32,
    evidence_ok: Option<bool>,
    feedback: Option<String>,
    graded_by: String,
    /// Lần sửa hoặc bỏ sửa (T26), `null` khi câu chưa qua vòng sửa.
    lan_sua: Option<Value>,
}

/// Chi tiết một bài làm. `passages` là các văn bản của bài (đề thi có thể có hai), mỗi câu mang
/// `passage_id` để tô căn cứ đúng văn bản; `exam` chỉ có khi bài làm là đề thi thử.
pub(super) async fn submission_detail(State(state): State<AppState>, headers: HeaderMap, Path((class, id)): Path<(Uuid, Uuid)>) -> ApiResult<Value> {
    let class_id = owned(&state, &headers, class).await?.1.id;
    let head: SubmissionHead = sqlx::query_as(
        "SELECT s.passage_id, m.nickname, ss.score, ss.revised_score, s.reviewed_at, e.title AS exam_title, t.total_points::float8 AS thang,
                s.elapsed_seconds, s.timed_out
         FROM submissions s JOIN class_members m ON m.id = s.member_id JOIN effective_submission_scores ss ON ss.submission_id = s.id
         LEFT JOIN exams e ON e.id = s.exam_id LEFT JOIN exam_templates t ON t.id = e.template_id
         WHERE s.id = $1 AND m.class_id = $2",
    )
    .bind(id)
    .bind(class_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::not_found("Không tìm thấy bài làm."))?;
    let rows: Vec<AnswerDetail> = sqlx::query_as(
        "SELECT q.id, q.passage_id, q.kind, q.skill, q.prompt, q.evidence AS expected, question_points(q.id) AS points,
                sa.choice, sa.text, sa.evidence, sa.highlights, e1.score, sa.evidence_ok, sa.feedback, sa.graded_by,
                CASE WHEN sa.revised_at IS NOT NULL OR sa.revision_skipped_at IS NOT NULL THEN jsonb_build_object(
                    'choice', sa.revised_choice, 'text', sa.revised_text, 'evidence', sa.revised_evidence,
                    'highlights', sa.revised_highlights, 'score', e2.score, 'evidence_ok', sa.revised_evidence_ok,
                    'feedback', sa.revised_feedback, 'graded_by', sa.revised_graded_by,
                    'revised_at', sa.revised_at, 'skipped_at', sa.revision_skipped_at) END AS lan_sua
         FROM submission_answers sa JOIN questions q ON q.id = sa.question_id
         JOIN effective_answer_scores e1 ON e1.submission_id = sa.submission_id AND e1.question_id = sa.question_id AND e1.attempt = 1
         LEFT JOIN effective_answer_scores e2 ON e2.submission_id = sa.submission_id AND e2.question_id = sa.question_id AND e2.attempt = 2
         WHERE sa.submission_id = $1
         ORDER BY q.exam_part, CASE WHEN q.exam_id IS NULL THEN array_position(ARRAY['nhan_biet','thong_hieu','van_dung'], q.skill) END, q.position",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;
    let p = load_passage(&state, head.passage_id).await?;
    let mut out = passage_json(&p);
    let mut passages: Vec<PassageRow> = vec![p];
    let mut items = reviewed_items(&state, id).await?;
    let mut answers = Vec::new();
    for mut a in rows {
        if !passages.iter().any(|p| p.id == a.passage_id) {
            passages.push(load_passage(&state, a.passage_id).await?);
        }
        let sentences = passages.iter().find(|p| p.id == a.passage_id).map(PassageRow::sentences).unwrap_or_default();
        let anchors: Vec<Anchor> = serde_json::from_value(a.expected).unwrap_or_default();
        let expected: Vec<usize> = anchors.iter().filter_map(|x| crate::text::reanchor(&sentences, x)).collect();
        if let Some(v) = a.lan_sua.as_mut() {
            v["y"] = json!(items.remove(&(a.id, 2)).unwrap_or_default());
        }
        answers.push(json!({
            "question_id": a.id, "passage_id": a.passage_id, "kind": a.kind, "skill": a.skill, "prompt": a.prompt, "choice": a.choice, "text": a.text,
            "evidence": a.evidence, "highlights": a.highlights, "expected_evidence": expected, "score": a.score, "evidence_ok": a.evidence_ok,
            "feedback": a.feedback, "graded_by": a.graded_by, "y": items.remove(&(a.id, 1)).unwrap_or_default(), "lan_sua": a.lan_sua,
            "diem_toi_da": head.thang.map(|_| a.points),
        }));
    }
    out["passages"] = passages.iter().map(passage_json).collect();
    out["nickname"] = json!(head.nickname);
    out["score"] = json!(head.score);
    out["revised_score"] = json!(head.revised_score);
    out["reviewed_at"] = json!(head.reviewed_at);
    out["exam"] = head.thang.map_or(Value::Null, |thang| json!({ "ten": head.exam_title, "thang": thang, "elapsed_seconds": head.elapsed_seconds, "timed_out": head.timed_out }));
    out["answers"] = json!(answers);
    Ok(Json(out))
}

// ---------- Kiểm và sửa từng ý ----------

/// Một ý trong kết quả chấm đã lưu (`grading::ItemGrade::snapshot`).
#[derive(Debug, Clone, Deserialize)]
struct SnapItem {
    i: i32,
    y: String,
    trong_so: f32,
    dat: bool,
    #[serde(default)]
    trich: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Snapshot {
    y: Vec<SnapItem>,
    cach_cham: String,
}

/// Mọi ý của bài làm theo (câu, lần làm), kèm phán định của giáo viên nếu đã kiểm. Bài chấm trước
/// khi có chấm từng ý thì không có hàng nào.
async fn reviewed_items(state: &AppState, submission: Uuid) -> Result<BTreeMap<(Uuid, i16), Vec<Value>>, ApiError> {
    let snaps: Vec<(Uuid, i16, Value)> = sqlx::query_as("SELECT question_id, attempt, items FROM answer_attempts WHERE submission_id = $1 AND items IS NOT NULL")
        .bind(submission)
        .fetch_all(&state.pool)
        .await?;
    let reviews: Vec<(Uuid, i16, i32, bool)> = sqlx::query_as("SELECT question_id, attempt, item_index, teacher_dat FROM answer_item_reviews WHERE submission_id = $1")
        .bind(submission)
        .fetch_all(&state.pool)
        .await?;
    let mut out = BTreeMap::new();
    for (q, attempt, items) in snaps {
        let Ok(snap) = serde_json::from_value::<Snapshot>(items) else { continue };
        let y = snap
            .y
            .iter()
            .map(|v| {
                let teacher = reviews.iter().find(|r| r.0 == q && r.1 == attempt && r.2 == v.i).map(|r| r.3);
                json!({ "i": v.i, "y": v.y, "trong_so": v.trong_so, "dat": v.dat, "trich": v.trich, "cach_cham": snap.cach_cham, "teacher_dat": teacher })
            })
            .collect();
        out.insert((q, attempt), y);
    }
    Ok(out)
}

/// Điểm câu theo phán định của giáo viên: tổng trọng số ý đạt chia tổng trọng số. Ý đếm số lượng
/// ("nêu ba hình ảnh") có thể được một phần điểm dù chưa đạt; phần đó giữ lại khi còn ý mà cả AI
/// và giáo viên đều cho là chưa đạt, nên không đổi ý nào thì điểm đúng bằng điểm AI.
fn teacher_score(items: &[SnapItem], ai_score: f32, verdict: impl Fn(&SnapItem) -> bool) -> f32 {
    let total: f32 = items.iter().map(|v| v.trong_so).fold(0.0, |a, w| a + w);
    if total <= 0.0 || items.iter().all(|v| verdict(v) == v.dat) {
        return ai_score;
    }
    let share = |ok: &dyn Fn(&SnapItem) -> bool| items.iter().filter(|v| ok(v)).map(|v| v.trong_so).fold(0.0, |a, w| a + w) / total;
    let partial = if items.iter().any(|v| !v.dat && !verdict(v)) { (ai_score - share(&|v| v.dat)).max(0.0) } else { 0.0 };
    (share(&|v| verdict(v)) + partial).clamp(0.0, 1.0)
}

/// Ghi phán định các ý của một câu ở một lần làm rồi tính lại điểm câu. `change = Some((ý, đạt))`
/// chỉ ghi ý đó; `None` ghi mọi ý chưa kiểm là đồng ý với AI. Trả điểm câu, hoặc `None` khi câu
/// không có ý để kiểm (trắc nghiệm) hay ý không tồn tại.
pub(crate) async fn save_items(tx: &mut sqlx::PgConnection, submission: Uuid, question: Uuid, attempt: i16, teacher: Uuid, change: Option<(i32, bool)>) -> Result<Option<f32>, ApiError> {
    let row: Option<(f32, Option<Value>)> = sqlx::query_as("SELECT score, items FROM answer_attempts WHERE submission_id = $1 AND question_id = $2 AND attempt = $3")
        .bind(submission)
        .bind(question)
        .bind(attempt)
        .fetch_optional(&mut *tx)
        .await?;
    let Some((ai_score, Some(items))) = row else { return Ok(None) };
    let Ok(snap) = serde_json::from_value::<Snapshot>(items) else { return Ok(None) };
    if snap.y.is_empty() || change.is_some_and(|(i, _)| !snap.y.iter().any(|v| v.i == i)) {
        return Ok(None);
    }
    for v in &snap.y {
        let dat = match change {
            Some((i, dat)) if i == v.i => dat,
            Some(_) => continue,
            None => v.dat,
        };
        sqlx::query(
            "INSERT INTO answer_item_reviews (submission_id, question_id, attempt, item_index, item_text, weight, ai_dat, teacher_dat, cach_cham, reviewed_by)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)
             ON CONFLICT (submission_id, question_id, attempt, item_index) DO UPDATE
                SET teacher_dat = EXCLUDED.teacher_dat, reviewed_by = EXCLUDED.reviewed_by, reviewed_at = now() WHERE $11",
        )
        .bind(submission)
        .bind(question)
        .bind(attempt)
        .bind(v.i)
        .bind(&v.y)
        .bind(v.trong_so)
        .bind(v.dat)
        .bind(dat)
        .bind(&snap.cach_cham)
        .bind(teacher)
        // Bấm "đã kiểm" không đè lên ý giáo viên đã sửa trước đó.
        .bind(change.is_some())
        .execute(&mut *tx)
        .await?;
    }
    let verdicts: Vec<(i32, bool)> = sqlx::query_as("SELECT item_index, teacher_dat FROM answer_item_reviews WHERE submission_id = $1 AND question_id = $2 AND attempt = $3")
        .bind(submission)
        .bind(question)
        .bind(attempt)
        .fetch_all(&mut *tx)
        .await?;
    let score = teacher_score(&snap.y, ai_score, |v| verdicts.iter().find(|t| t.0 == v.i).map_or(v.dat, |t| t.1));
    sqlx::query(
        "INSERT INTO answer_reviews (submission_id, question_id, attempt, ai_score, teacher_score, reviewed_by) VALUES ($1,$2,$3,$4,$5,$6)
         ON CONFLICT (submission_id, question_id, attempt) DO UPDATE SET teacher_score = EXCLUDED.teacher_score, reviewed_by = EXCLUDED.reviewed_by, reviewed_at = now()",
    )
    .bind(submission)
    .bind(question)
    .bind(attempt)
    .bind(ai_score)
    .bind(score)
    .bind(teacher)
    .execute(&mut *tx)
    .await?;
    Ok(Some(score))
}

/// Khoá hàng bài làm (để hai lần sửa cùng lúc không tính điểm trên dữ liệu cũ) và kiểm bài thuộc lớp.
async fn lock_submission(tx: &mut sqlx::PgConnection, class_id: Uuid, id: Uuid) -> Result<(), ApiError> {
    let found: Option<Uuid> = sqlx::query_scalar("SELECT s.id FROM submissions s JOIN class_members m ON m.id = s.member_id WHERE s.id = $1 AND m.class_id = $2 FOR UPDATE OF s")
        .bind(id)
        .bind(class_id)
        .fetch_optional(&mut *tx)
        .await?;
    found.map(|_| ()).ok_or_else(|| ApiError::not_found("Không tìm thấy bài làm."))
}

#[derive(Deserialize)]
pub(super) struct ItemReviewIn {
    question_id: Uuid,
    attempt: i16,
    item_index: i32,
    dat: bool,
}

/// Đổi phán định một ý; trả điểm câu và điểm bài mới.
pub(super) async fn review_item(State(state): State<AppState>, headers: HeaderMap, Path((class, id)): Path<(Uuid, Uuid)>, Json(r): Json<ItemReviewIn>) -> ApiResult<Value> {
    let (teacher, class) = owned(&state, &headers, class).await?;
    let mut tx = state.pool.begin().await?;
    lock_submission(&mut tx, class.id, id).await?;
    let answer = save_items(&mut tx, id, r.question_id, r.attempt, teacher.id, Some((r.item_index, r.dat)))
        .await?
        .ok_or_else(|| ApiError::bad("Câu này không có ý đó để kiểm."))?;
    let (score, revised): (f32, Option<f32>) =
        sqlx::query_as("SELECT score, revised_score FROM effective_submission_scores WHERE submission_id = $1").bind(id).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(json!({ "answer_score": answer, "score": score, "revised_score": revised })))
}

/// "Đã kiểm": ý nào giáo viên chưa đổi thì ghi là đồng ý với AI, rồi đặt mốc kiểm cho bài.
pub(super) async fn mark_reviewed(State(state): State<AppState>, headers: HeaderMap, Path((class, id)): Path<(Uuid, Uuid)>) -> ApiResult<Value> {
    let (teacher, class) = owned(&state, &headers, class).await?;
    let mut tx = state.pool.begin().await?;
    lock_submission(&mut tx, class.id, id).await?;
    let answers: Vec<(Uuid, i16)> =
        sqlx::query_as("SELECT question_id, attempt FROM answer_attempts WHERE submission_id = $1 AND items IS NOT NULL").bind(id).fetch_all(&mut *tx).await?;
    for (q, attempt) in answers {
        save_items(&mut tx, id, q, attempt, teacher.id, None).await?;
    }
    let at: DateTime<Utc> = sqlx::query_scalar("UPDATE submissions SET reviewed_at = now(), reviewed_by = $2 WHERE id = $1 RETURNING reviewed_at")
        .bind(id)
        .bind(teacher.id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(json!({ "reviewed_at": at })))
}

/// "Duyệt xong" một bài giao: trả số phút từ bài nộp đầu tiên (chỉ số E1).
pub(super) async fn assignment_done(State(state): State<AppState>, headers: HeaderMap, Path((class, id)): Path<(Uuid, Uuid)>) -> ApiResult<Value> {
    let (teacher, class) = owned(&state, &headers, class).await?;
    super::attention::class_assignment(&state, class.id, id).await?;
    let row: Option<(DateTime<Utc>, i64)> = sqlx::query_as(
        "UPDATE assignments a SET reviewed_at = now(), reviewed_by = $2
           FROM (SELECT min(created_at) AS first_at FROM submissions WHERE assignment_id = $1) f
          WHERE a.id = $1 AND f.first_at IS NOT NULL
         RETURNING a.reviewed_at, round(extract(epoch FROM a.reviewed_at - f.first_at) / 60)::bigint",
    )
    .bind(id)
    .bind(teacher.id)
    .fetch_optional(&state.pool)
    .await?;
    let (at, minutes) = row.ok_or_else(|| ApiError::bad("Chưa có học sinh nào nộp bài này."))?;
    Ok(Json(json!({ "reviewed_at": at, "review_minutes": minutes })))
}

/// Độ khớp AI với thầy cô (chỉ số E2): số ý đã kiểm, số ý phải sửa và độ phủ, tách chấm từ khoá
/// (`rule`) với mô hình (`model`), theo lớp và theo câu.
pub(super) async fn ai_agreement(State(state): State<AppState>, headers: HeaderMap, Path(class): Path<Uuid>) -> ApiResult<Value> {
    let class_id = owned(&state, &headers, class).await?.1.id;
    let rows: Vec<(Uuid, String, String, String, i64, i64)> = sqlx::query_as(
        "SELECT r.question_id, q.prompt, p.title, r.cach_cham, count(*), count(*) FILTER (WHERE r.teacher_dat <> r.ai_dat)
         FROM answer_item_reviews r
         JOIN submissions s ON s.id = r.submission_id JOIN class_members m ON m.id = s.member_id
         JOIN questions q ON q.id = r.question_id JOIN passages p ON p.id = q.passage_id
         WHERE m.class_id = $1 GROUP BY 1, 2, 3, 4
         ORDER BY (count(*) FILTER (WHERE r.teacher_dat <> r.ai_dat))::float8 / count(*) DESC, count(*) DESC, r.question_id",
    )
    .bind(class_id)
    .fetch_all(&state.pool)
    .await?;
    let total: i64 = sqlx::query_scalar(
        "SELECT coalesce(sum(jsonb_array_length(a.items -> 'y')), 0)::bigint FROM answer_attempts a
         JOIN submissions s ON s.id = a.submission_id JOIN class_members m ON m.id = s.member_id
         WHERE m.class_id = $1 AND a.items IS NOT NULL",
    )
    .bind(class_id)
    .fetch_one(&state.pool)
    .await?;
    let sum = |how: &str| {
        let (n, edited) = rows.iter().filter(|r| r.3 == how).fold((0, 0), |(n, e), r| (n + r.4, e + r.5));
        json!({ "checked": n, "edited": edited })
    };
    let checked: i64 = rows.iter().map(|r| r.4).sum();
    Ok(Json(json!({
        "model": sum("model"), "rule": sum("rule"), "checked": checked, "total": total,
        "questions": rows.iter().map(|(id, prompt, title, how, n, e)| json!({"question_id": id, "prompt": prompt, "title": title, "cach_cham": how, "checked": n, "edited": e})).collect::<Vec<_>>(),
    })))
}

// ---------- CSV ----------

/// Một ô CSV: luôn trong ngoặc kép, chặn công thức bảng tính (ô bắt đầu bằng `=`, `+`, `-`, `@`, tab, CR).
fn csv_cell(text: &str) -> String {
    let guard = if text.starts_with(['=', '+', '-', '@', '\t', '\r']) { "'" } else { "" };
    format!("\"{guard}{}\"", text.replace('"', "\"\""))
}

fn percent(score: Option<f64>) -> String {
    score.map(|s| format!("{}", (s * 100.0).round() as i64)).unwrap_or_default()
}

const CSV_HEAD: &str = "biet_danh,bai,ngay_nop,diem_lan_dau,diem_lan_sua,da_kiem,nhan_biet,thong_hieu,van_dung";

/// Bảng điểm dạng CSV cho Excel/Google Sheets: chỉ biệt danh và điểm (0–100), mỗi bài nộp một dòng.
pub(super) async fn export_csv(State(state): State<AppState>, headers: HeaderMap, Path(class): Path<Uuid>, Query(q): Query<GradebookQuery>) -> Result<Response, ApiError> {
    let class = owned(&state, &headers, class).await?.1;
    let assignment = match q.assignment {
        Some(a) => Some(super::attention::class_assignment(&state, class.id, a).await?),
        None => None,
    };
    let rows: Vec<(String, String, String, f64, Option<f64>, bool, Option<f64>, Option<f64>, Option<f64>)> = sqlx::query_as(
        "SELECT m.nickname, coalesce(e.title, p.title), to_char(s.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM-DD HH24:MI'),
                ss.score::float8, ss.revised_score::float8, s.reviewed_at IS NOT NULL, k.nb, k.th, k.vd
         FROM submissions s JOIN class_members m ON m.id = s.member_id JOIN passages p ON p.id = s.passage_id
         LEFT JOIN exams e ON e.id = s.exam_id
         JOIN effective_submission_scores ss ON ss.submission_id = s.id
         LEFT JOIN LATERAL (SELECT (avg(x.score) FILTER (WHERE x.skill = 'nhan_biet'))::float8 AS nb,
                                   (avg(x.score) FILTER (WHERE x.skill = 'thong_hieu'))::float8 AS th,
                                   (avg(x.score) FILTER (WHERE x.skill = 'van_dung'))::float8 AS vd
                              FROM effective_answer_scores x WHERE x.submission_id = s.id AND x.attempt = 1) k ON true
         WHERE m.class_id = $1 AND ($2::uuid IS NULL OR s.assignment_id = $2)
         ORDER BY m.nickname, s.created_at",
    )
    .bind(class.id)
    .bind(assignment)
    .fetch_all(&state.pool)
    .await?;
    // BOM để Excel đọc đúng tiếng Việt.
    let mut out = format!("\u{feff}{}\r\n", CSV_HEAD.split(',').map(csv_cell).collect::<Vec<_>>().join(","));
    for (nick, title, at, first, revised, reviewed, nb, th, vd) in rows {
        let cells = [nick, title, at, percent(Some(first)), percent(revised), if reviewed { "có" } else { "chưa" }.to_string(), percent(nb), percent(th), percent(vd)];
        out.push_str(&cells.iter().map(|c| csv_cell(c)).collect::<Vec<_>>().join(","));
        out.push_str("\r\n");
    }
    let today = (Utc::now() + chrono::Duration::hours(7)).format("%Y-%m-%d");
    let name = format!("attachment; filename=\"readclue-{}-{today}.csv\"", class.code);
    Ok(([(header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()), (header::CONTENT_DISPOSITION, name), (header::CACHE_CONTROL, "no-store".to_string())], out).into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(i: i32, trong_so: f32, dat: bool) -> SnapItem {
        SnapItem { i, y: String::new(), trong_so, dat, trich: String::new() }
    }

    #[test]
    fn o_csv_chan_cong_thuc_va_thoat_ngoac_kep() {
        for (raw, cell) in [("=Mèo", "\"'=Mèo\""), ("+1", "\"'+1\""), ("-2", "\"'-2\""), ("@x", "\"'@x\""), ("\tx", "\"'\tx\""), ("Bông \"xù\", 9A", "\"Bông \"\"xù\"\", 9A\"")] {
            assert_eq!(csv_cell(raw), cell);
        }
    }

    #[test]
    fn diem_theo_phan_dinh_giao_vien() {
        let items = [item(0, 1.0, true), item(1, 1.0, false)];
        assert_eq!(teacher_score(&items, 0.5, |_| true), 1.0);
        assert_eq!(teacher_score(&items, 0.5, |v| v.dat), 0.5, "không đổi ý nào thì giữ điểm AI");
        assert_eq!(teacher_score(&items, 0.5, |_| false), 0.0);
        // Ý 2 đếm số lượng, AI cho 0,25 dù chưa đạt: đổi ý 1 thì phần điểm đó còn, đổi ý 2 thì thành trọn ý.
        assert_eq!(teacher_score(&items, 0.75, |_| false), 0.25);
        assert_eq!(teacher_score(&items, 0.75, |_| true), 1.0);
    }
}
