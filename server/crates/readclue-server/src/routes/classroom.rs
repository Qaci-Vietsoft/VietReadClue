//! Học sinh vào lớp, giáo viên tạo lớp, giao bài, xem bảng điểm.

use super::*;

// ---------- Học sinh trong lớp ----------

#[derive(Deserialize)]
pub(super) struct JoinIn {
    code: String,
    nickname: String,
    parent_consent: bool,
}

pub(super) async fn join_class(State(state): State<AppState>, Json(j): Json<JoinIn>) -> ApiResult<Value> {
    if !j.parent_consent {
        return Err(ApiError::bad("Cần phụ huynh đồng ý trước khi vào lớp (Luật Bảo vệ dữ liệu cá nhân 2025)."));
    }
    let nickname = j.nickname.trim();
    if nickname.is_empty() || nickname.chars().count() > 30 {
        return Err(ApiError::bad("Biệt danh cần từ 1 đến 30 ký tự."));
    }
    if nickname.chars().filter(|c| c.is_ascii_digit()).count() >= 6 {
        return Err(ApiError::bad("Biệt danh không nên chứa số điện thoại hay số giấy tờ."));
    }
    let class: Option<(Uuid, String)> = sqlx::query_as("SELECT id, name FROM classes WHERE code = $1")
        .bind(j.code.trim().to_uppercase())
        .fetch_optional(&state.pool)
        .await?;
    let (class_id, class_name) = class.ok_or_else(|| ApiError::not_found("Không có lớp nào mang mã này."))?;
    let token = new_token();
    let inserted = sqlx::query("INSERT INTO class_members (class_id, nickname, token_hash, parent_consent_at) VALUES ($1,$2,$3, now()) ON CONFLICT (class_id, nickname) DO NOTHING")
        .bind(class_id)
        .bind(nickname)
        .bind(hash_token(&token))
        .execute(&state.pool)
        .await?;
    if inserted.rows_affected() == 0 {
        return Err(ApiError::bad("Biệt danh này đã có người dùng trong lớp, chọn biệt danh khác."));
    }
    Ok(Json(json!({ "member_token": token, "class_name": class_name, "nickname": nickname })))
}

pub(super) async fn me(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Value> {
    let token = headers.get("x-member-token").and_then(|v| v.to_str().ok()).ok_or_else(ApiError::unauthorized)?;
    let m = member_by_token(&state, token).await?;
    let class_name: String = sqlx::query_scalar("SELECT name FROM classes WHERE id = $1").bind(m.class_id).fetch_one(&state.pool).await?;
    let rows: Vec<(Uuid, Uuid, String, String, i16, Option<DateTime<Utc>>, Option<f32>)> = sqlx::query_as(
        "SELECT a.id, p.id, p.title, p.genre, p.level, a.due_at,
                (SELECT max(s.score) FROM submissions s WHERE s.assignment_id = a.id AND s.member_id = $2)
         FROM assignments a JOIN passages p ON p.id = a.passage_id
         WHERE a.class_id = $1 ORDER BY a.created_at DESC",
    )
    .bind(m.class_id)
    .bind(m.id)
    .fetch_all(&state.pool)
    .await?;
    let assignments: Vec<Value> = rows
        .into_iter()
        .map(|(id, pid, title, genre, level, due, best)| json!({ "id": id, "passage_id": pid, "title": title, "genre": genre, "level": level, "due_at": due, "best_score": best }))
        .collect();
    Ok(Json(json!({ "nickname": m.nickname, "class_name": class_name, "assignments": assignments })))
}

// ---------- Giáo viên ----------

#[derive(Deserialize)]
pub(super) struct ClassIn {
    name: String,
}

pub(super) async fn create_class(State(state): State<AppState>, Json(c): Json<ClassIn>) -> ApiResult<Value> {
    let name = c.name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err(ApiError::bad("Tên lớp cần từ 1 đến 80 ký tự."));
    }
    let key = new_token();
    for _ in 0..5 {
        let code = new_class_code();
        let row: Option<Uuid> = sqlx::query_scalar("INSERT INTO classes (name, code, teacher_key_hash) VALUES ($1,$2,$3) ON CONFLICT (code) DO NOTHING RETURNING id")
            .bind(name)
            .bind(&code)
            .bind(hash_token(&key))
            .fetch_optional(&state.pool)
            .await?;
        if let Some(id) = row {
            return Ok(Json(json!({ "id": id, "name": name, "code": code, "teacher_key": key })));
        }
    }
    Err(ApiError::bad("Không tạo được mã lớp, thử lại."))
}

// ---------- Giáo viên đăng nhập bằng tài khoản ----------

/// Danh sách lớp của giáo viên đang đăng nhập: tên, mã, sĩ số, số bài giao. Không có lớp của
/// giáo viên khác, cũng không có lớp cũ còn mở bằng khoá (chưa được nhận về tài khoản).
pub(super) async fn list_owned_classes(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Value> {
    let teacher = crate::auth::current_teacher(&state, &headers).await?;
    let rows: Vec<(Uuid, String, String, i64, i64)> = sqlx::query_as(
        "SELECT c.id, c.name, c.code,
                (SELECT count(*) FROM class_members m WHERE m.class_id = c.id),
                (SELECT count(*) FROM assignments a WHERE a.class_id = c.id)
         FROM classes c WHERE c.teacher_id = $1 ORDER BY c.created_at",
    )
    .bind(teacher.id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!(rows
        .into_iter()
        .map(|(id, name, code, members, assignments)| json!({"id": id, "name": name, "code": code, "member_count": members, "assignment_count": assignments}))
        .collect::<Vec<_>>())))
}

/// Tạo lớp thuộc tài khoản giáo viên đang đăng nhập; lớp này không có khoá giáo viên.
pub(super) async fn create_owned_class(State(state): State<AppState>, headers: HeaderMap, Json(c): Json<ClassIn>) -> ApiResult<Value> {
    let teacher = crate::auth::current_teacher(&state, &headers).await?;
    let name = c.name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err(ApiError::bad("Tên lớp cần từ 1 đến 80 ký tự."));
    }
    for _ in 0..5 {
        let code = new_class_code();
        let row: Option<Uuid> = sqlx::query_scalar("INSERT INTO classes (name, code, teacher_id) VALUES ($1,$2,$3) ON CONFLICT (code) DO NOTHING RETURNING id")
            .bind(name)
            .bind(&code)
            .bind(teacher.id)
            .fetch_optional(&state.pool)
            .await?;
        if let Some(id) = row {
            return Ok(Json(json!({ "id": id, "name": name, "code": code })));
        }
    }
    Err(ApiError::bad("Không tạo được mã lớp, thử lại."))
}

// ---------- Giáo viên mở lớp bằng khoá cũ (T27-2 chuyển sang tài khoản) ----------

pub(super) async fn teacher_class(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Value> {
    let class_id = teacher_class_id(&state, &headers).await?;
    let (name, code): (String, String) = sqlx::query_as("SELECT name, code FROM classes WHERE id = $1").bind(class_id).fetch_one(&state.pool).await?;
    let members: Vec<(Uuid, String, DateTime<Utc>)> = sqlx::query_as("SELECT id, nickname, joined_at FROM class_members WHERE class_id = $1 ORDER BY nickname")
        .bind(class_id)
        .fetch_all(&state.pool)
        .await?;
    let assignments: Vec<(Uuid, Uuid, String, String, i16, Option<DateTime<Utc>>, i64)> = sqlx::query_as(
        "SELECT a.id, p.id, p.title, p.genre, p.level, a.due_at,
                (SELECT count(DISTINCT s.member_id) FROM submissions s WHERE s.assignment_id = a.id)
         FROM assignments a JOIN passages p ON p.id = a.passage_id WHERE a.class_id = $1 ORDER BY a.created_at DESC",
    )
    .bind(class_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!({
        "id": class_id, "name": name, "code": code,
        "members": members.into_iter().map(|(id, n, j)| json!({"id": id, "nickname": n, "joined_at": j})).collect::<Vec<_>>(),
        "assignments": assignments.into_iter().map(|(id, pid, t, g, l, d, n)| json!({"id": id, "passage_id": pid, "title": t, "genre": g, "level": l, "due_at": d, "submitted": n})).collect::<Vec<_>>(),
    })))
}

#[derive(Deserialize)]
pub(super) struct AssignIn {
    passage_id: Uuid,
    due_at: Option<DateTime<Utc>>,
}

pub(super) async fn create_assignment(State(state): State<AppState>, headers: HeaderMap, Json(a): Json<AssignIn>) -> ApiResult<Value> {
    let class_id = teacher_class_id(&state, &headers).await?;
    // Văn bản của đề thi thử không giao như bài luyện (giao đề qua lớp là việc riêng của đề).
    load_practice_passage(&state, a.passage_id).await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO assignments (class_id, passage_id, due_at) VALUES ($1,$2,$3)
         ON CONFLICT (class_id, passage_id) DO UPDATE SET due_at = EXCLUDED.due_at RETURNING id",
    )
    .bind(class_id)
    .bind(a.passage_id)
    .bind(a.due_at)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
pub(super) struct GradebookQuery {
    /// Chỉ tính bài nộp cho bài giao này; bỏ trống thì tính mọi bài nộp của lớp.
    assignment: Option<Uuid>,
}

/// Bảng điểm lớp: điểm trung bình mỗi học sinh theo ô kỹ năng × thể loại, danh sách bài làm
/// và ba thẻ "ai cần chú ý"; lọc được theo một bài giao (`?assignment=`).
pub(super) async fn gradebook(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<GradebookQuery>) -> ApiResult<Value> {
    use super::attention::{ANSWER_SCORES, SUBMISSION_SCORES};
    let class_id = teacher_class_id(&state, &headers).await?;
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
         JOIN passages p ON p.id = s.passage_id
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
    let submissions: Vec<(Uuid, String, String, f32, DateTime<Utc>)> = sqlx::query_as(&format!(
        "WITH submission_scores AS ({SUBMISSION_SCORES})
         SELECT s.id, m.nickname, p.title, ss.score, s.created_at
         FROM submissions s JOIN submission_scores ss ON ss.submission_id = s.id
         JOIN class_members m ON m.id = s.member_id JOIN passages p ON p.id = s.passage_id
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
        "submissions": submissions.into_iter().map(|(id, n, t, s, c)| json!({"id": id, "nickname": n, "title": t, "score": s, "created_at": c})).collect::<Vec<_>>(),
        "attention": attention,
    })))
}

pub(super) async fn submission_detail(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>) -> ApiResult<Value> {
    let class_id = teacher_class_id(&state, &headers).await?;
    let head: Option<(Uuid, String, f32, Option<f32>)> = sqlx::query_as(
        "SELECT s.passage_id, m.nickname, s.score, s.revised_score FROM submissions s JOIN class_members m ON m.id = s.member_id WHERE s.id = $1 AND m.class_id = $2",
    )
    .bind(id)
    .bind(class_id)
    .fetch_optional(&state.pool)
    .await?;
    let (passage_id, nickname, score, revised_score) = head.ok_or_else(|| ApiError::not_found("Không tìm thấy bài làm."))?;
    let p = load_passage(&state, passage_id).await?;
    let sentences = p.sentences();
    // `lan_sua`: lần sửa hoặc bỏ sửa (T26), `null` khi câu chưa qua vòng sửa.
    let rows: Vec<(Uuid, String, String, String, Option<i32>, Option<String>, Value, f32, Option<bool>, Option<String>, String, Value, Value, Option<Value>)> = sqlx::query_as(
        "SELECT q.id, q.kind, q.skill, q.prompt, sa.choice, sa.text, sa.evidence, sa.score, sa.evidence_ok, sa.feedback, sa.graded_by, q.evidence,
                sa.highlights,
                CASE WHEN sa.revised_at IS NOT NULL OR sa.revision_skipped_at IS NOT NULL THEN jsonb_build_object(
                    'choice', sa.revised_choice, 'text', sa.revised_text, 'evidence', sa.revised_evidence,
                    'highlights', sa.revised_highlights, 'score', sa.revised_score, 'evidence_ok', sa.revised_evidence_ok,
                    'feedback', sa.revised_feedback, 'graded_by', sa.revised_graded_by,
                    'revised_at', sa.revised_at, 'skipped_at', sa.revision_skipped_at) END
         FROM submission_answers sa JOIN questions q ON q.id = sa.question_id
         WHERE sa.submission_id = $1 ORDER BY q.position",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;
    let answers: Vec<Value> = rows
        .into_iter()
        .map(|(qid, kind, skill, prompt, choice, text, evidence, s, ok, feedback, by, expected, highlights, lan_sua)| {
            let anchors: Vec<Anchor> = serde_json::from_value(expected).unwrap_or_default();
            let expected: Vec<usize> = anchors.iter().filter_map(|a| crate::text::reanchor(&sentences, a)).collect();
            json!({"question_id": qid, "kind": kind, "skill": skill, "prompt": prompt, "choice": choice, "text": text,
                   "evidence": evidence, "highlights": highlights, "expected_evidence": expected, "score": s, "evidence_ok": ok,
                   "feedback": feedback, "graded_by": by, "lan_sua": lan_sua})
        })
        .collect();
    let mut out = passage_json(&p);
    out["nickname"] = json!(nickname);
    out["score"] = json!(score);
    out["revised_score"] = json!(revised_score);
    out["answers"] = json!(answers);
    Ok(Json(out))
}

