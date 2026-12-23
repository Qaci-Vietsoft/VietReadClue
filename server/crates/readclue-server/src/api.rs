//! Các đường API. Ba nhóm: luyện tập (ẩn danh), học sinh trong lớp, giáo viên.

use std::collections::BTreeMap;

use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use llm_gateway::Task;
use pii_shield::ShieldSession;
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use uuid::Uuid;

use crate::grading::{self, RubricPoint, PASS};
use crate::text::{split_sentences, Anchor, Sentence};
use crate::{ApiError, AppState};

type ApiResult<T> = Result<Json<T>, ApiError>;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/passages", get(list_passages))
        .route("/api/passages/:id", get(get_passage))
        .route("/api/passages/:id/grade", post(grade))
        .route("/api/placement/items", get(placement_items))
        .route("/api/questions/:id/check", post(check_choice))
        .route("/api/join", post(join_class))
        .route("/api/me", get(me))
        .route("/api/classes", post(create_class))
        .route("/api/teacher/class", get(teacher_class))
        .route("/api/teacher/assignments", post(create_assignment))
        .route("/api/teacher/gradebook", get(gradebook))
        .route("/api/teacher/submissions/:id", get(submission_detail))
        .route("/api/review/questions", get(review_questions))
        .route("/api/review/questions/:id", patch(update_question))
        .route("/api/review/passages/:id/draft-questions", post(draft_questions))
}

// ---------- Kiểu dữ liệu ----------

#[derive(Debug, FromRow)]
struct PassageRow {
    id: Uuid,
    slug: String,
    title: String,
    author: Option<String>,
    source: Option<String>,
    license: String,
    genre: String,
    grade: i16,
    level: i16,
    body: String,
}

impl PassageRow {
    fn sentences(&self) -> Vec<Sentence> {
        split_sentences(&self.body, self.genre == "tho")
    }
}

const PASSAGE_COLS: &str = "id, slug, title, author, source, license, genre, grade, level, body";

#[derive(Debug, FromRow, Clone)]
struct QuestionRow {
    id: Uuid,
    passage_id: Uuid,
    position: i32,
    kind: String,
    skill: String,
    prompt: String,
    choices: Option<Value>,
    answer_index: Option<i32>,
    rubric: Option<Value>,
    evidence: Value,
    explanation: Option<String>,
    status: String,
    origin: String,
}

const QUESTION_COLS: &str = "id, passage_id, position, kind, skill, prompt, choices, answer_index, rubric, evidence, explanation, status, origin";

impl QuestionRow {
    fn rubric(&self) -> Vec<RubricPoint> {
        self.rubric.clone().and_then(|r| serde_json::from_value(r).ok()).unwrap_or_default()
    }
    /// Số thứ tự câu căn cứ, đã neo lại theo trích dẫn với văn bản hiện tại.
    fn evidence_indices(&self, sentences: &[Sentence]) -> Vec<usize> {
        let anchors: Vec<Anchor> = serde_json::from_value(self.evidence.clone()).unwrap_or_default();
        anchors.iter().filter_map(|a| crate::text::reanchor(sentences, a)).collect()
    }
    /// Dạng gửi cho học sinh: không có đáp án, rubric hay căn cứ.
    fn public(&self) -> Value {
        json!({ "id": self.id, "kind": self.kind, "skill": self.skill, "prompt": self.prompt, "choices": self.choices })
    }
}

#[derive(Serialize)]
struct PassageSummary {
    id: Uuid,
    slug: String,
    title: String,
    author: Option<String>,
    genre: String,
    grade: i16,
    level: i16,
    license: String,
    question_count: i64,
}

// ---------- Luyện tập ----------

async fn health(State(state): State<AppState>) -> Json<Value> {
    Json(json!({ "ok": true, "model": state.gateway.is_some() }))
}

#[derive(Deserialize)]
struct PassageFilter {
    genre: Option<String>,
    grade: Option<i16>,
}

async fn list_passages(State(state): State<AppState>, Query(f): Query<PassageFilter>) -> ApiResult<Vec<PassageSummary>> {
    let rows: Vec<(Uuid, String, String, Option<String>, String, i16, i16, String, i64)> = sqlx::query_as(
        "SELECT p.id, p.slug, p.title, p.author, p.genre, p.grade, p.level, p.license,
                count(q.id) FILTER (WHERE q.status = 'approved')
         FROM passages p LEFT JOIN questions q ON q.passage_id = p.id
         WHERE ($1::text IS NULL OR p.genre = $1) AND ($2::smallint IS NULL OR p.grade = $2)
         GROUP BY p.id ORDER BY p.level, p.grade, p.title",
    )
    .bind(&f.genre)
    .bind(f.grade)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .filter(|r| r.8 > 0)
            .map(|(id, slug, title, author, genre, grade, level, license, question_count)| PassageSummary {
                id, slug, title, author, genre, grade, level, license, question_count,
            })
            .collect(),
    ))
}

async fn load_passage(state: &AppState, id: Uuid) -> Result<PassageRow, ApiError> {
    sqlx::query_as::<_, PassageRow>(&format!("SELECT {PASSAGE_COLS} FROM passages WHERE id = $1"))
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("Không tìm thấy văn bản."))
}

async fn approved_questions(state: &AppState, passage: Uuid) -> Result<Vec<QuestionRow>, ApiError> {
    Ok(sqlx::query_as::<_, QuestionRow>(&format!(
        "SELECT {QUESTION_COLS} FROM questions WHERE passage_id = $1 AND status = 'approved' ORDER BY position"
    ))
    .bind(passage)
    .fetch_all(&state.pool)
    .await?)
}

fn passage_json(p: &PassageRow) -> Value {
    json!({
        "id": p.id, "slug": p.slug, "title": p.title, "author": p.author, "source": p.source,
        "license": p.license, "genre": p.genre, "grade": p.grade, "level": p.level,
        "sentences": p.sentences(),
    })
}

async fn get_passage(State(state): State<AppState>, Path(id): Path<Uuid>) -> ApiResult<Value> {
    let p = load_passage(&state, id).await?;
    let questions = approved_questions(&state, id).await?;
    let mut out = passage_json(&p);
    out["questions"] = questions.iter().map(QuestionRow::public).collect();
    Ok(Json(out))
}

#[derive(Deserialize)]
struct AnswerIn {
    question_id: Uuid,
    choice: Option<i32>,
    text: Option<String>,
    #[serde(default)]
    evidence: Vec<usize>,
}

#[derive(Deserialize)]
struct GradeIn {
    answers: Vec<AnswerIn>,
    assignment_id: Option<Uuid>,
}

#[derive(Serialize, Clone)]
struct GradedAnswer {
    question_id: Uuid,
    kind: String,
    skill: String,
    score: f32,
    correct: bool,
    /// Lời nhận xét và gợi mở (không chứa đáp án mẫu cho câu trả lời ngắn).
    feedback: Vec<String>,
    evidence_ok: Option<bool>,
    expected_evidence: Vec<usize>,
    explanation: Option<String>,
    /// Đáp án đúng của câu trắc nghiệm, chỉ trả về sau khi đã nộp.
    correct_index: Option<i32>,
    graded_by: &'static str,
}

const MAX_ANSWER_CHARS: usize = 2_000;

async fn grade(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    Json(input): Json<GradeIn>,
) -> ApiResult<Value> {
    let p = load_passage(&state, id).await?;
    let sentences = p.sentences();
    let questions = approved_questions(&state, id).await?;
    let member = match headers.get("x-member-token").and_then(|v| v.to_str().ok()) {
        Some(token) => Some(member_by_token(&state, token).await?),
        None => None,
    };

    let mut results = Vec::new();
    for a in &input.answers {
        let Some(q) = questions.iter().find(|q| q.id == a.question_id) else {
            return Err(ApiError::bad("Câu hỏi không thuộc văn bản này."));
        };
        if a.text.as_ref().is_some_and(|t| t.chars().count() > MAX_ANSWER_CHARS) {
            return Err(ApiError::bad("Câu trả lời quá dài."));
        }
        let expected = q.evidence_indices(&sentences);
        let evidence_ok = grading::evidence_ok(&a.evidence, &expected);
        let mut r = GradedAnswer {
            question_id: q.id,
            kind: q.kind.clone(),
            skill: q.skill.clone(),
            score: 0.0,
            correct: false,
            feedback: Vec::new(),
            evidence_ok,
            expected_evidence: expected,
            explanation: q.explanation.clone(),
            correct_index: None,
            graded_by: "rule",
        };
        if q.kind == "mcq" {
            r.correct = a.choice.is_some() && a.choice == q.answer_index;
            r.score = if r.correct { 1.0 } else { 0.0 };
            r.correct_index = q.answer_index;
            if !r.correct {
                r.feedback.push("Chưa đúng. Đọc lại câu được tô vàng trong văn bản rồi thử nghĩ vì sao đáp án đúng lại hợp hơn.".into());
            }
        } else {
            grade_short(&state, &p, q, a.text.as_deref().unwrap_or(""), &mut r).await;
        }
        match evidence_ok {
            Some(true) => r.feedback.push("Em đã tô đúng câu căn cứ.".into()),
            Some(false) => r.feedback.push("Câu em tô chưa chứa thông tin cần tìm. Xem câu được tô vàng.".into()),
            None if !r.expected_evidence.is_empty() => r.feedback.push("Lần sau hãy tô câu trong văn bản làm căn cứ cho câu trả lời.".into()),
            None => {}
        }
        results.push(r);
    }
    let total = if results.is_empty() { 0.0 } else { results.iter().map(|r| r.score).sum::<f32>() / results.len() as f32 };

    if let Some(member) = member {
        record_submission(&state, &member, &p, input.assignment_id, &input.answers, &results, total).await?;
    }
    Ok(Json(json!({ "score": total, "results": results })))
}

async fn grade_short(state: &AppState, p: &PassageRow, q: &QuestionRow, text: &str, r: &mut GradedAnswer) {
    let rubric = q.rubric();
    if text.trim().is_empty() {
        r.feedback.push("Em chưa viết câu trả lời.".into());
        r.feedback.extend(grading::hints_for_missing(&rubric, &vec![false; rubric.len()]));
        return;
    }
    let rule = grading::rule_grade(text, &rubric);
    r.score = rule.score;
    let hints = grading::hints_for_missing(&rubric, &rule.matched);

    if let Some(model) = model_grade(state, p, q, &rubric, text).await {
        r.graded_by = "model";
        // Mô hình nhận được diễn đạt khác; từ khoá không bao giờ kéo điểm xuống dưới mức đã khớp.
        r.score = model.diem.max(rule.score);
        if !model.nhan_xet.is_empty() {
            r.feedback.push(model.nhan_xet);
        }
        if r.score < 1.0 && !model.goi_y.is_empty() {
            r.feedback.push(model.goi_y);
        }
    } else if r.score >= 1.0 {
        r.feedback.push("Em đã nêu đủ các ý chính.".into());
    } else {
        r.feedback.extend(hints);
    }
    r.correct = r.score >= PASS;
}

async fn model_grade(state: &AppState, p: &PassageRow, q: &QuestionRow, rubric: &[RubricPoint], text: &str) -> Option<grading::ModelGrade> {
    let gateway = state.gateway.as_ref()?;
    let _slot = state.model_slots.try_acquire().ok()?; // máy mô hình bận: chấm theo từ khoá
    let prompt = grading::grade_prompt(&p.body, &q.prompt, rubric, text);
    let mut session = ShieldSession::new();
    match gateway.send(&mut session, Task::Grade, &prompt).await {
        Ok(done) => grading::parse_model_grade(&done.text),
        Err(error) => {
            tracing::warn!(%error, "mô hình chấm lỗi, dùng điểm theo từ khoá");
            None
        }
    }
}

/// Đề xếp mức: mỗi văn bản một câu trắc nghiệm nhận biết/thông hiểu, xếp theo độ khó.
async fn placement_items(State(state): State<AppState>) -> ApiResult<Vec<Value>> {
    let passages = sqlx::query_as::<_, PassageRow>(&format!("SELECT {PASSAGE_COLS} FROM passages ORDER BY level, grade"))
        .fetch_all(&state.pool)
        .await?;
    let mut items = Vec::new();
    for p in passages {
        let qs = approved_questions(&state, p.id).await?;
        if let Some(q) = qs.iter().find(|q| q.kind == "mcq" && q.skill != "van_dung") {
            let mut item = passage_json(&p);
            item["question"] = q.public();
            items.push(item);
        }
    }
    Ok(Json(items))
}

#[derive(Deserialize)]
struct ChoiceIn {
    choice: i32,
}

async fn check_choice(State(state): State<AppState>, Path(id): Path<Uuid>, Json(c): Json<ChoiceIn>) -> ApiResult<Value> {
    let answer: Option<Option<i32>> = sqlx::query_scalar("SELECT answer_index FROM questions WHERE id = $1 AND status = 'approved' AND kind = 'mcq'")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?;
    let answer = answer.flatten().ok_or_else(|| ApiError::not_found("Không tìm thấy câu hỏi."))?;
    Ok(Json(json!({ "correct": answer == c.choice })))
}

// ---------- Lớp học: mã truy cập ----------

fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.trim().as_bytes()))
}

fn new_token() -> String {
    let bytes: [u8; 24] = rand::thread_rng().gen();
    hex::encode(bytes)
}

/// Mã lớp 6 ký tự, bỏ các ký tự dễ nhầm (0/O, 1/I/L).
fn new_class_code() -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    (0..6).map(|_| ALPHABET[rng.gen_range(0..ALPHABET.len())] as char).collect()
}

#[derive(FromRow)]
struct Member {
    id: Uuid,
    class_id: Uuid,
    nickname: String,
}

async fn member_by_token(state: &AppState, token: &str) -> Result<Member, ApiError> {
    sqlx::query_as::<_, Member>("SELECT id, class_id, nickname FROM class_members WHERE token_hash = $1")
        .bind(hash_token(token))
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(ApiError::unauthorized)
}

async fn teacher_class_id(state: &AppState, headers: &HeaderMap) -> Result<Uuid, ApiError> {
    let key = headers.get("x-teacher-key").and_then(|v| v.to_str().ok()).ok_or_else(ApiError::unauthorized)?;
    sqlx::query_scalar("SELECT id FROM classes WHERE teacher_key_hash = $1")
        .bind(hash_token(key))
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(ApiError::unauthorized)
}

/// Quyền duyệt kho câu hỏi dùng chung: tách khỏi khoá lớp, vì ai cũng tự tạo được lớp.
/// Khoá đặt bằng `READCLUE_REVIEWER_KEY`; chưa đặt thì không ai duyệt được.
fn require_reviewer(headers: &HeaderMap) -> Result<String, ApiError> {
    let expected = std::env::var("READCLUE_REVIEWER_KEY").unwrap_or_default();
    let given = headers.get("x-reviewer-key").and_then(|v| v.to_str().ok()).unwrap_or_default();
    if expected.trim().len() < 12 {
        return Err(ApiError(axum::http::StatusCode::FORBIDDEN, "Máy chủ chưa bật quyền duyệt câu hỏi (READCLUE_REVIEWER_KEY).".into()));
    }
    // So sánh băm để thời gian so sánh không phụ thuộc nội dung khoá.
    if hash_token(given) != hash_token(&expected) {
        return Err(ApiError::unauthorized());
    }
    Ok(format!("reviewer:{}", &hash_token(given)[..8]))
}

async fn record_submission(
    state: &AppState,
    member: &Member,
    p: &PassageRow,
    assignment_id: Option<Uuid>,
    answers: &[AnswerIn],
    results: &[GradedAnswer],
    total: f32,
) -> Result<(), ApiError> {
    // Bài giao phải thuộc đúng lớp của học sinh và đúng văn bản.
    let assignment_id = match assignment_id {
        Some(a) => sqlx::query_scalar::<_, Uuid>("SELECT id FROM assignments WHERE id = $1 AND class_id = $2 AND passage_id = $3")
            .bind(a)
            .bind(member.class_id)
            .bind(p.id)
            .fetch_optional(&state.pool)
            .await?,
        None => None,
    };
    let mut tx = state.pool.begin().await?;
    let sid: Uuid = sqlx::query_scalar("INSERT INTO submissions (member_id, assignment_id, passage_id, score) VALUES ($1,$2,$3,$4) RETURNING id")
        .bind(member.id)
        .bind(assignment_id)
        .bind(p.id)
        .bind(total)
        .fetch_one(&mut *tx)
        .await?;
    for (a, r) in answers.iter().zip(results) {
        sqlx::query(
            "INSERT INTO submission_answers (submission_id, question_id, skill, choice, text, evidence, score, evidence_ok, feedback, graded_by)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)",
        )
        .bind(sid)
        .bind(a.question_id)
        .bind(&r.skill)
        .bind(a.choice)
        .bind(&a.text)
        .bind(json!(a.evidence))
        .bind(r.score)
        .bind(r.evidence_ok)
        .bind(r.feedback.join("\n"))
        .bind(r.graded_by)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

// ---------- Học sinh trong lớp ----------

#[derive(Deserialize)]
struct JoinIn {
    code: String,
    nickname: String,
    parent_consent: bool,
}

async fn join_class(State(state): State<AppState>, Json(j): Json<JoinIn>) -> ApiResult<Value> {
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

async fn me(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Value> {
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
struct ClassIn {
    name: String,
}

async fn create_class(State(state): State<AppState>, Json(c): Json<ClassIn>) -> ApiResult<Value> {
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

async fn teacher_class(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Value> {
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
struct AssignIn {
    passage_id: Uuid,
    due_at: Option<DateTime<Utc>>,
}

async fn create_assignment(State(state): State<AppState>, headers: HeaderMap, Json(a): Json<AssignIn>) -> ApiResult<Value> {
    let class_id = teacher_class_id(&state, &headers).await?;
    load_passage(&state, a.passage_id).await?;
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

/// Bảng điểm lớp: điểm trung bình mỗi học sinh theo ô kỹ năng × thể loại.
async fn gradebook(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Value> {
    let class_id = teacher_class_id(&state, &headers).await?;
    let cells: Vec<(Uuid, String, String, String, f64, i64)> = sqlx::query_as(
        "SELECT m.id, m.nickname, sa.skill, p.genre, avg(sa.score)::float8, count(*)
         FROM class_members m
         JOIN submissions s ON s.member_id = m.id
         JOIN submission_answers sa ON sa.submission_id = s.id
         JOIN passages p ON p.id = s.passage_id
         WHERE m.class_id = $1
         GROUP BY m.id, m.nickname, sa.skill, p.genre",
    )
    .bind(class_id)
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
    let submissions: Vec<(Uuid, String, String, f32, DateTime<Utc>)> = sqlx::query_as(
        "SELECT s.id, m.nickname, p.title, s.score, s.created_at
         FROM submissions s JOIN class_members m ON m.id = s.member_id JOIN passages p ON p.id = s.passage_id
         WHERE m.class_id = $1 ORDER BY s.created_at DESC LIMIT 200",
    )
    .bind(class_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!({
        "members": members.into_iter().map(|(nick, (id, cells))| json!({"id": id, "nickname": nick, "cells": cells})).collect::<Vec<_>>(),
        "submissions": submissions.into_iter().map(|(id, n, t, s, c)| json!({"id": id, "nickname": n, "title": t, "score": s, "created_at": c})).collect::<Vec<_>>(),
    })))
}

async fn submission_detail(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>) -> ApiResult<Value> {
    let class_id = teacher_class_id(&state, &headers).await?;
    let head: Option<(Uuid, String, f32)> = sqlx::query_as(
        "SELECT s.passage_id, m.nickname, s.score FROM submissions s JOIN class_members m ON m.id = s.member_id WHERE s.id = $1 AND m.class_id = $2",
    )
    .bind(id)
    .bind(class_id)
    .fetch_optional(&state.pool)
    .await?;
    let (passage_id, nickname, score) = head.ok_or_else(|| ApiError::not_found("Không tìm thấy bài làm."))?;
    let p = load_passage(&state, passage_id).await?;
    let sentences = p.sentences();
    let rows: Vec<(Uuid, String, String, String, Option<i32>, Option<String>, Value, f32, Option<bool>, Option<String>, String, Value)> = sqlx::query_as(
        "SELECT q.id, q.kind, q.skill, q.prompt, sa.choice, sa.text, sa.evidence, sa.score, sa.evidence_ok, sa.feedback, sa.graded_by, q.evidence
         FROM submission_answers sa JOIN questions q ON q.id = sa.question_id
         WHERE sa.submission_id = $1 ORDER BY q.position",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;
    let answers: Vec<Value> = rows
        .into_iter()
        .map(|(qid, kind, skill, prompt, choice, text, evidence, s, ok, feedback, by, expected)| {
            let anchors: Vec<Anchor> = serde_json::from_value(expected).unwrap_or_default();
            let expected: Vec<usize> = anchors.iter().filter_map(|a| crate::text::reanchor(&sentences, a)).collect();
            json!({"question_id": qid, "kind": kind, "skill": skill, "prompt": prompt, "choice": choice, "text": text,
                   "evidence": evidence, "expected_evidence": expected, "score": s, "evidence_ok": ok, "feedback": feedback, "graded_by": by})
        })
        .collect();
    let mut out = passage_json(&p);
    out["nickname"] = json!(nickname);
    out["score"] = json!(score);
    out["answers"] = json!(answers);
    Ok(Json(out))
}

// ---------- Duyệt câu hỏi ----------

#[derive(Deserialize)]
struct ReviewFilter {
    status: Option<String>,
}

async fn review_questions(State(state): State<AppState>, headers: HeaderMap, Query(f): Query<ReviewFilter>) -> ApiResult<Vec<Value>> {
    require_reviewer(&headers)?;
    let status = f.status.unwrap_or_else(|| "draft".into());
    let rows = sqlx::query_as::<_, QuestionRow>(&format!(
        "SELECT {} FROM questions q JOIN passages p ON p.id = q.passage_id WHERE q.status = $1 ORDER BY p.level, p.title, q.position",
        QUESTION_COLS.split(", ").map(|c| format!("q.{c}")).collect::<Vec<_>>().join(", ")
    ))
    .bind(&status)
    .fetch_all(&state.pool)
    .await?;
    let mut cache: BTreeMap<Uuid, PassageRow> = BTreeMap::new();
    let mut out = Vec::new();
    for q in rows {
        if !cache.contains_key(&q.passage_id) {
            cache.insert(q.passage_id, load_passage(&state, q.passage_id).await?);
        }
        let p = &cache[&q.passage_id];
        let sentences = p.sentences();
        out.push(json!({
            "id": q.id, "passage_id": p.id, "passage_title": p.title, "position": q.position,
            "kind": q.kind, "skill": q.skill, "prompt": q.prompt, "choices": q.choices, "answer_index": q.answer_index,
            "rubric": q.rubric, "evidence": q.evidence_indices(&sentences), "explanation": q.explanation,
            "status": q.status, "origin": q.origin, "sentences": sentences,
        }));
    }
    Ok(Json(out))
}

#[derive(Deserialize)]
struct QuestionPatch {
    prompt: Option<String>,
    choices: Option<Vec<String>>,
    answer_index: Option<i32>,
    rubric: Option<Vec<RubricPoint>>,
    /// Số thứ tự câu căn cứ; máy chủ tự ghi kèm trích dẫn để neo lại.
    evidence: Option<Vec<usize>>,
    explanation: Option<String>,
    status: Option<String>,
}

async fn update_question(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>, Json(patch): Json<QuestionPatch>) -> ApiResult<Value> {
    let reviewer = require_reviewer(&headers)?;
    let q = sqlx::query_as::<_, QuestionRow>(&format!("SELECT {QUESTION_COLS} FROM questions WHERE id = $1"))
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("Không tìm thấy câu hỏi."))?;
    let p = load_passage(&state, q.passage_id).await?;
    let sentences = p.sentences();

    if let Some(s) = &patch.status {
        if !["draft", "approved", "rejected"].contains(&s.as_str()) {
            return Err(ApiError::bad("Trạng thái không hợp lệ."));
        }
    }
    let choices = patch.choices.map(|c| json!(c)).or(q.choices.clone());
    let answer_index = patch.answer_index.or(q.answer_index);
    if q.kind == "mcq" {
        let n = choices.as_ref().and_then(Value::as_array).map_or(0, Vec::len);
        if !answer_index.is_some_and(|i| i >= 0 && (i as usize) < n) || n < 2 {
            return Err(ApiError::bad("Câu trắc nghiệm cần ít nhất 2 lựa chọn và một đáp án hợp lệ."));
        }
    }
    let rubric = match patch.rubric {
        Some(r) if q.kind == "short" && (r.is_empty() || r.iter().any(|p| p.tu_khoa.is_empty())) => {
            return Err(ApiError::bad("Mỗi ý trong rubric cần ít nhất một từ khoá."));
        }
        Some(r) => Some(serde_json::to_value(r)?),
        None => q.rubric.clone(),
    };
    let evidence = match patch.evidence {
        Some(idx) => {
            let anchors: Option<Vec<Anchor>> = idx.iter().map(|&i| sentences.get(i).map(|s| Anchor { i, quote: s.text.clone() })).collect();
            serde_json::to_value(anchors.ok_or_else(|| ApiError::bad("Số câu căn cứ ngoài văn bản."))?)?
        }
        None => q.evidence.clone(),
    };
    sqlx::query(
        "UPDATE questions SET prompt = $2, choices = $3, answer_index = $4, rubric = $5, evidence = $6, explanation = $7,
           status = $8, reviewed_by = $9, reviewed_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(patch.prompt.unwrap_or(q.prompt))
    .bind(choices)
    .bind(answer_index)
    .bind(rubric)
    .bind(evidence)
    .bind(patch.explanation.or(q.explanation))
    .bind(patch.status.unwrap_or(q.status))
    .bind(reviewer)
    .execute(&state.pool)
    .await?;
    Ok(Json(json!({ "ok": true })))
}

/// Nhờ mô hình soạn nháp câu hỏi cho một văn bản. Kết quả luôn ở trạng thái nháp.
async fn draft_questions(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>) -> ApiResult<Value> {
    require_reviewer(&headers)?;
    let gateway = state
        .gateway
        .clone()
        .ok_or_else(|| ApiError(axum::http::StatusCode::SERVICE_UNAVAILABLE, "Máy chủ chưa cấu hình mô hình ngôn ngữ.".into()))?;
    let p = load_passage(&state, id).await?;
    let sentences = p.sentences();
    let numbered: Vec<String> = sentences.iter().enumerate().map(|(i, s)| format!("[{i}] {}", s.text)).collect();
    let mut session = ShieldSession::new();
    let done = gateway
        .send(&mut session, Task::DraftQuestions, &numbered.join("\n"))
        .await
        .map_err(|e| ApiError(axum::http::StatusCode::BAD_GATEWAY, e.to_string()))?;
    let drafts = parse_drafts(&done.text);
    let next: i32 = sqlx::query_scalar("SELECT coalesce(max(position) + 1, 0) FROM questions WHERE passage_id = $1")
        .bind(id)
        .fetch_one(&state.pool)
        .await?;
    let mut saved = 0;
    for (n, d) in drafts.into_iter().enumerate() {
        let anchors: Vec<Anchor> = d.evidence.iter().filter_map(|&i| sentences.get(i).map(|s| Anchor { i, quote: s.text.clone() })).collect();
        let ok = match d.kind.as_str() {
            "mcq" => d.choices.as_ref().is_some_and(|c| c.len() >= 2) && d.answer_index.is_some_and(|i| i >= 0 && (i as usize) < d.choices.as_ref().map_or(0, Vec::len)),
            "short" => d.rubric.as_ref().is_some_and(|r| !r.is_empty()),
            _ => false,
        } && ["nhan_biet", "thong_hieu", "van_dung"].contains(&d.skill.as_str());
        if !ok {
            continue;
        }
        let rubric = d.rubric.map(|r| {
            r.into_iter()
                .map(|p| RubricPoint { tu_khoa: if p.tu_khoa.is_empty() { vec![p.y.clone()] } else { p.tu_khoa }, ..p })
                .collect::<Vec<_>>()
        });
        sqlx::query(
            "INSERT INTO questions (passage_id, position, kind, skill, prompt, choices, answer_index, rubric, evidence, explanation, status, origin)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,'draft','ai')",
        )
        .bind(id)
        .bind(next + n as i32)
        .bind(&d.kind)
        .bind(&d.skill)
        .bind(&d.prompt)
        .bind(d.choices.map(|c| json!(c)))
        .bind(d.answer_index)
        .bind(rubric.map(serde_json::to_value).transpose()?)
        .bind(serde_json::to_value(anchors)?)
        .bind(&d.explanation)
        .execute(&state.pool)
        .await?;
        saved += 1;
    }
    Ok(Json(json!({ "drafted": saved })))
}

#[derive(Deserialize)]
struct Draft {
    kind: String,
    skill: String,
    prompt: String,
    choices: Option<Vec<String>>,
    answer_index: Option<i32>,
    rubric: Option<Vec<RubricPoint>>,
    #[serde(default)]
    evidence: Vec<usize>,
    explanation: Option<String>,
}

fn parse_drafts(reply: &str) -> Vec<Draft> {
    let (Some(start), Some(end)) = (reply.find('['), reply.rfind(']')) else {
        return Vec::new();
    };
    let Ok(items) = serde_json::from_str::<Vec<Value>>(&reply[start..=end]) else {
        return Vec::new();
    };
    items.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect()
}
