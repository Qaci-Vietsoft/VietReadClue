//! Văn bản riêng của giáo viên (T32, change `add-teacher-import`): dán văn bản, AI soạn 5 câu nháp,
//! giáo viên sửa, duyệt rồi giao cho lớp mình. Văn bản riêng không bao giờ vào kho chung; văn bản
//! của giáo viên khác trả 404 như không tồn tại.

use super::*;
use crate::auth::{current_teacher, Teacher};
use crate::model_budget::ModelCallError;

const MIN_BODY: usize = 50;
const MAX_BODY: usize = 6_000;

/// Văn bản `id` nếu thuộc giáo viên đang đăng nhập.
async fn mine(state: &AppState, headers: &HeaderMap, id: Uuid) -> Result<(Teacher, PassageRow), ApiError> {
    let teacher = current_teacher(state, headers).await?;
    let p = load_passage(state, id).await?;
    if p.owner_teacher_id != Some(teacher.id) {
        return Err(ApiError::not_found("Không tìm thấy văn bản."));
    }
    Ok((teacher, p))
}

/// Nhãn người duyệt ghi vào câu hỏi.
fn reviewer(teacher: &Teacher) -> String {
    format!("teacher:{}", teacher.id)
}

/// Mã lý do không soạn được, giao diện đổi ra lời báo.
fn draft_error(error: &ModelCallError) -> &'static str {
    match error {
        ModelCallError::NotConfigured | ModelCallError::Disabled => "no_model",
        ModelCallError::DailyCap => "cap_reached",
        ModelCallError::TooFast | ModelCallError::Busy | ModelCallError::Model(_) => "model_failed",
    }
}

#[derive(Deserialize)]
pub(super) struct ImportIn {
    title: String,
    genre: String,
    grade: i16,
    #[serde(default)]
    author: Option<String>,
    #[serde(default)]
    source: Option<String>,
    body: String,
    /// Lúc giáo viên dán chữ hoặc chọn tệp (đo phút soạn); ngoài 24 giờ thì bỏ.
    #[serde(default)]
    pasted_at: Option<DateTime<Utc>>,
    /// Giáo viên xác nhận được dùng văn bản này trong lớp mình.
    #[serde(default)]
    confirm_rights: bool,
}

/// Lưu văn bản rồi nhờ AI soạn nháp ngay. Soạn lỗi thì văn bản vẫn còn, `draft_error` nói lý do.
pub(super) async fn import_passage(State(state): State<AppState>, headers: HeaderMap, Json(input): Json<ImportIn>) -> ApiResult<Value> {
    let teacher = current_teacher(&state, &headers).await?;
    if !input.confirm_rights {
        return Err(ApiError::bad("Thầy cô cần xác nhận được dùng văn bản này trong lớp mình."));
    }
    let title = input.title.trim();
    if title.is_empty() || title.chars().count() > 200 {
        return Err(ApiError::bad("Tên văn bản cần từ 1 đến 200 ký tự."));
    }
    let body = input.body.replace("\r\n", "\n");
    let body = body.trim();
    if !(MIN_BODY..=MAX_BODY).contains(&body.chars().count()) {
        return Err(ApiError::bad("Văn bản cần từ 50 đến 6.000 ký tự."));
    }
    if !["tho", "truyen", "nghi_luan", "thong_tin"].contains(&input.genre.as_str()) {
        return Err(ApiError::bad("Thể loại không hợp lệ."));
    }
    if !(6..=9).contains(&input.grade) {
        return Err(ApiError::bad("Lớp cần từ 6 đến 9."));
    }
    let short = |v: Option<String>| v.map(|t| t.trim().chars().take(300).collect::<String>()).filter(|t| !t.is_empty());
    let now = Utc::now();
    let pasted_at = input.pasted_at.filter(|t| *t >= now - chrono::Duration::hours(24) && *t <= now + chrono::Duration::minutes(1));
    let f = text::features(body, input.genre == "tho");
    let slug = format!("gv-{}", hex::encode(rand::thread_rng().gen::<[u8; 8]>()));
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO passages (slug, title, author, source, license, genre, grade, level, body, features, owner_teacher_id, pasted_at)
         VALUES ($1,$2,$3,$4,'teacher-use',$5,$6,$7,$8,$9,$10,$11) RETURNING id",
    )
    .bind(slug)
    .bind(title)
    .bind(short(input.author))
    .bind(short(input.source))
    .bind(&input.genre)
    .bind(input.grade)
    .bind(f.level as i16)
    .bind(body)
    .bind(serde_json::to_value(&f)?)
    .bind(teacher.id)
    .bind(pasted_at)
    .fetch_one(&state.pool)
    .await?;
    let p = load_passage(&state, id).await?;
    Ok(Json(draft_outcome(&state, &p).await?))
}

async fn draft_outcome(state: &AppState, p: &PassageRow) -> Result<Value, ApiError> {
    Ok(match draft_for(state, p).await? {
        Ok(n) => json!({ "passage_id": p.id, "drafted": n, "draft_error": null }),
        Err(error) => {
            tracing::info!(%error, "không soạn được câu nháp cho văn bản của giáo viên");
            json!({ "passage_id": p.id, "drafted": 0, "draft_error": draft_error(&error) })
        }
    })
}

/// Soạn lại (thêm câu nháp mới, giữ câu đã có).
pub(super) async fn draft_mine(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>) -> ApiResult<Value> {
    let (_, p) = mine(&state, &headers, id).await?;
    Ok(Json(draft_outcome(&state, &p).await?))
}

/// "Văn bản của tôi": số câu theo trạng thái, lớp đã giao, phút từ lúc dán đến lần giao đầu.
pub(super) async fn my_passages(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Vec<Value>> {
    let teacher = current_teacher(&state, &headers).await?;
    let rows: Vec<(Uuid, String, Option<String>, String, i16, i16, DateTime<Utc>, i64, i64, Vec<String>, Option<i64>, i64)> = sqlx::query_as(
        "SELECT p.id, p.title, p.author, p.genre, p.grade, p.level, p.created_at,
                (SELECT count(*) FROM questions q WHERE q.passage_id = p.id AND q.status = 'draft' AND q.kind = 'short'),
                (SELECT count(*) FROM questions q WHERE q.passage_id = p.id AND q.status = 'approved' AND q.kind = 'short'),
                coalesce((SELECT array_agg(c.name ORDER BY a.created_at) FROM assignments a JOIN classes c ON c.id = a.class_id WHERE a.passage_id = p.id), '{}'),
                round(extract(epoch FROM p.first_assigned_at - p.pasted_at) / 60)::bigint,
                (SELECT count(*) FROM submissions s WHERE s.passage_id = p.id)
         FROM passages p WHERE p.owner_teacher_id = $1 ORDER BY p.created_at DESC",
    )
    .bind(teacher.id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|(id, title, author, genre, grade, level, at, draft, approved, classes, minutes, submissions)| {
                json!({ "id": id, "title": title, "author": author, "genre": genre, "grade": grade, "level": level, "created_at": at,
                        "draft": draft, "approved": approved, "classes": classes, "prep_minutes": minutes, "submissions": submissions })
            })
            .collect(),
    ))
}

/// Văn bản (câu đã tách) và mọi câu hỏi của nó cho màn sửa, duyệt.
pub(super) async fn my_questions(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>) -> ApiResult<Value> {
    let (_, p) = mine(&state, &headers, id).await?;
    let rows = sqlx::query_as::<_, QuestionRow>(&format!("SELECT {QUESTION_COLS} FROM questions WHERE passage_id = $1 ORDER BY position"))
        .bind(id)
        .fetch_all(&state.pool)
        .await?;
    Ok(Json(json!({ "passage": passage_json(&p), "questions": editor_questions(&state, rows).await? })))
}

#[derive(Deserialize)]
pub(super) struct NewQuestionIn {
    /// Bỏ trống là tự luận. Câu trắc nghiệm mới bị từ chối.
    #[serde(default = "essay")]
    kind: String,
    skill: String,
    #[serde(flatten)]
    content: QuestionPatch,
}

fn essay() -> String {
    "short".into()
}

/// Thêm câu giáo viên tự soạn, qua cùng luật kiểm với câu AI soạn.
pub(super) async fn add_question(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>, Json(input): Json<NewQuestionIn>) -> ApiResult<Value> {
    let (teacher, p) = mine(&state, &headers, id).await?;
    if input.kind == "mcq" {
        return Err(ApiError::bad(NO_MCQ));
    }
    if input.kind != "short" || !["nhan_biet", "thong_hieu", "van_dung"].contains(&input.skill.as_str()) {
        return Err(ApiError::bad("Loại câu hoặc mức không hợp lệ."));
    }
    let blank = QuestionRow {
        id: Uuid::nil(),
        passage_id: id,
        position: 0,
        kind: input.kind,
        skill: input.skill,
        prompt: String::new(),
        choices: None,
        answer_index: None,
        rubric: None,
        evidence: json!([]),
        explanation: None,
        status: "draft".into(),
        origin: "teacher".into(),
        choice_explanations: None,
        question_type: None,
        answer_source: None,
        exam_part: None,
    };
    let v = validate_patch(&blank, input.content, &p.sentences())?;
    if v.prompt.trim().is_empty() {
        return Err(ApiError::bad("Câu hỏi còn trống."));
    }
    if v.rubric.is_none() {
        return Err(ApiError::bad("Câu trả lời ngắn cần ít nhất một ý trong rubric."));
    }
    let qid: Uuid = sqlx::query_scalar(
        "INSERT INTO questions (passage_id, position, kind, skill, prompt, choices, answer_index, rubric, evidence, explanation, status, origin, choice_explanations, reviewed_by, reviewed_at)
         VALUES ($1, (SELECT coalesce(max(position) + 1, 0) FROM questions WHERE passage_id = $1), $2,$3,$4,$5,$6,$7,$8,$9,$10,'teacher',$11,$12, now()) RETURNING id",
    )
    .bind(id)
    .bind(&blank.kind)
    .bind(&blank.skill)
    .bind(v.prompt.trim())
    .bind(v.choices)
    .bind(v.answer_index)
    .bind(v.rubric)
    .bind(v.evidence)
    .bind(v.explanation)
    .bind(v.status)
    .bind(v.choice_explanations)
    .bind(reviewer(&teacher))
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(json!({ "id": qid })))
}

pub(super) async fn update_mine(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>, Json(patch): Json<QuestionPatch>) -> ApiResult<Value> {
    let teacher = current_teacher(&state, &headers).await?;
    let (q, p) = question_with_passage(&state, id).await?;
    if p.owner_teacher_id != Some(teacher.id) {
        return Err(ApiError::not_found("Không tìm thấy câu hỏi."));
    }
    apply_patch(&state, &q, &p, patch, &reviewer(&teacher)).await?;
    Ok(Json(json!({ "ok": true })))
}

/// Xoá văn bản chưa có bài nộp nào (câu hỏi và bài giao xoá theo).
pub(super) async fn delete_passage(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>) -> ApiResult<Value> {
    let (teacher, _) = mine(&state, &headers, id).await?;
    let done = sqlx::query("DELETE FROM passages WHERE id = $1 AND owner_teacher_id = $2 AND NOT EXISTS (SELECT 1 FROM submissions WHERE passage_id = $1)")
        .bind(id)
        .bind(teacher.id)
        .execute(&state.pool)
        .await?;
    if done.rows_affected() == 0 {
        return Err(ApiError::bad("Đã có học sinh nộp bài với văn bản này nên không xoá được."));
    }
    Ok(Json(json!({ "ok": true })))
}
