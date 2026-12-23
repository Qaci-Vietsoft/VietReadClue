//! Luyện tập ẩn danh, chấm bài, xếp mức.

use std::net::SocketAddr;

use axum::extract::ConnectInfo;

use super::*;
use crate::model_budget::{self, Sender};

#[derive(Deserialize)]
pub(super) struct PassageFilter {
    genre: Option<String>,
    grade: Option<i16>,
}

pub(super) async fn list_passages(State(state): State<AppState>, Query(f): Query<PassageFilter>) -> ApiResult<Vec<PassageSummary>> {
    let rows: Vec<(Uuid, String, String, Option<String>, String, i16, i16, String, i64)> = sqlx::query_as(&format!(
        "SELECT p.id, p.slug, p.title, p.author, p.genre, p.grade, p.level, p.license,
                count(q.id) FILTER (WHERE q.status = 'approved' AND q.exam_id IS NULL)
         FROM passages p LEFT JOIN questions q ON q.passage_id = p.id
         WHERE ($1::text IS NULL OR p.genre = $1) AND ($2::smallint IS NULL OR p.grade = $2) AND {NOT_EXAM_PASSAGE}
         GROUP BY p.id ORDER BY p.level, p.grade, p.title",
    ))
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

pub(super) async fn get_passage(State(state): State<AppState>, Path(id): Path<Uuid>) -> ApiResult<Value> {
    let p = load_practice_passage(&state, id).await?;
    let questions = approved_questions(&state, id).await?;
    let mut out = passage_json(&p);
    out["questions"] = questions.iter().map(QuestionRow::public).collect();
    Ok(Json(out))
}

#[derive(Deserialize)]
pub(super) struct AnswerIn {
    question_id: Uuid,
    choice: Option<i32>,
    text: Option<String>,
    /// Cách gửi cũ: số câu tô cả câu. Vẫn nhận, gộp với các cụm bên dưới.
    #[serde(default)]
    evidence: Vec<usize>,
    /// Cụm tô theo cụm từ (design D5). Máy chủ quy từng cụm về câu trước khi kiểm căn cứ.
    #[serde(default)]
    highlights: Vec<SpanAnchor>,
}

#[derive(Deserialize)]
pub(super) struct GradeIn {
    answers: Vec<AnswerIn>,
    assignment_id: Option<Uuid>,
}

#[derive(Serialize, Clone)]
pub(super) struct GradedAnswer {
    question_id: Uuid,
    kind: String,
    skill: String,
    score: f32,
    correct: bool,
    /// Lời nhận xét và gợi mở (không chứa đáp án mẫu cho câu trả lời ngắn).
    feedback: Vec<String>,
    evidence_ok: Option<bool>,
    /// Câu căn cứ máy chủ đã hiểu: hợp của `evidence` cũ và các câu quy từ cụm tô.
    evidence: Vec<usize>,
    /// Các cụm tô đã quy về câu (mỗi cụm trọn trong một câu, trích dẫn lấy lại từ văn bản).
    /// Cụm có trích dẫn không có trong bài bị bỏ khỏi danh sách này.
    highlights: Vec<SpanAnchor>,
    expected_evidence: Vec<usize>,
    explanation: Option<String>,
    /// Đáp án đúng của câu trắc nghiệm, chỉ trả về sau khi đã nộp.
    correct_index: Option<i32>,
    /// Giữ cho web cũ; với câu trả lời ngắn luôn bằng `cham_y.cach_cham`.
    graded_by: &'static str,
    /// Kết quả theo từng ý (design D1), chỉ có ở câu trả lời ngắn. Không chứa nội dung ý, từ
    /// khoá hay trọng số.
    cham_y: Option<ChamY>,
}

const MAX_ANSWER_CHARS: usize = 2_000;
/// Tối đa số cụm tô cho một câu hỏi và độ dài một trích dẫn (design D5).
const MAX_HIGHLIGHTS: usize = 10;
const MAX_QUOTE_CHARS: usize = 300;

/// Kiểm giới hạn cụm tô, rồi quy cụm về câu. Trả về (câu căn cứ đã gộp, cụm đã chuẩn hoá).
fn resolve_evidence(sentences: &[Sentence], a: &AnswerIn) -> Result<(Vec<usize>, Vec<SpanAnchor>), ApiError> {
    if a.highlights.len() > MAX_HIGHLIGHTS {
        return Err(ApiError::bad("Mỗi câu hỏi chỉ tô tối đa 10 cụm."));
    }
    if a.highlights.iter().any(|h| !(1..=MAX_QUOTE_CHARS).contains(&h.quote.chars().count())) {
        return Err(ApiError::bad("Mỗi cụm tô dài từ 1 đến 300 ký tự."));
    }
    let spans: Vec<SpanAnchor> = a.highlights.iter().flat_map(|h| text::resolve_span(sentences, h)).collect();
    let mut evidence: Vec<usize> = a.evidence.iter().copied().chain(spans.iter().map(|s| s.i)).collect();
    evidence.sort_unstable();
    evidence.dedup();
    Ok((evidence, spans))
}

/// Thời hạn riêng cho một lời chấm bằng mô hình (design D5), ngắn hơn thời hạn chung của gateway
/// để học sinh không phải chờ lâu.
const GRADE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);

pub(super) async fn grade(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    connect: Option<ConnectInfo<SocketAddr>>,
    headers: HeaderMap,
    Json(input): Json<GradeIn>,
) -> ApiResult<Value> {
    let p = load_passage(&state, id).await?;
    let sentences = p.sentences();
    let questions = approved_questions(&state, id).await?;
    let token = headers.get("x-member-token").and_then(|v| v.to_str().ok());
    let member = match token {
        Some(token) => Some(member_by_token(&state, token).await?),
        None => None,
    };
    // Giới hạn mỗi phút (D7): học sinh trong lớp theo thẻ (băm), người tự luyện theo IP.
    let sender = match token {
        Some(token) if member.is_some() => Sender::Member(hash_token(token)[..16].to_string()),
        _ => Sender::Ip(model_budget::client_ip(&headers, connect.map(|c| c.0), state.budget.config().proxy_secret.as_deref())),
    };

    let mut results = Vec::new();
    for a in &input.answers {
        let Some(q) = questions.iter().find(|q| q.id == a.question_id) else {
            return Err(ApiError::bad("Câu hỏi không thuộc văn bản này."));
        };
        if a.text.as_ref().is_some_and(|t| t.chars().count() > MAX_ANSWER_CHARS) {
            return Err(ApiError::bad("Câu trả lời quá dài."));
        }
        let (evidence, highlights) = resolve_evidence(&sentences, a)?;
        let expected = q.evidence_indices(&sentences);
        let evidence_ok = grading::evidence_ok(&evidence, &expected);
        let mut r = GradedAnswer {
            question_id: q.id,
            kind: q.kind.clone(),
            skill: q.skill.clone(),
            score: 0.0,
            correct: false,
            feedback: Vec::new(),
            evidence_ok,
            evidence,
            highlights,
            expected_evidence: expected,
            explanation: q.explanation.clone(),
            correct_index: None,
            graded_by: "rule",
            cham_y: None,
        };
        if q.kind == "mcq" {
            r.correct = a.choice.is_some() && a.choice == q.answer_index;
            r.score = if r.correct { 1.0 } else { 0.0 };
            r.correct_index = q.answer_index;
            if !r.correct {
                r.feedback.push("Chưa đúng. Đọc lại câu được tô vàng trong văn bản rồi thử nghĩ vì sao đáp án đúng lại hợp hơn.".into());
            }
        } else {
            grade_short(&state, &sender, &p, q, a.text.as_deref().unwrap_or(""), &mut r).await;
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

pub(super) async fn grade_short(state: &AppState, sender: &Sender, p: &PassageRow, q: &QuestionRow, text: &str, r: &mut GradedAnswer) {
    let rubric = q.rubric();
    // Câu trống, AI chấm tắt hoặc chưa cấu hình mô hình: chấm từ khoá, không ghi lý do dự phòng.
    let use_model = state.ai_grading && state.gateway.is_some() && !text.trim().is_empty();
    let grade = if use_model {
        match model_grade(state, sender, p, q, &rubric, text).await {
            Ok(grade) => grade,
            Err(reason) => ItemGrade { du_phong: Some(reason), ..grading::rule_items(text, &rubric) },
        }
    } else {
        grading::rule_items(text, &rubric)
    };

    r.score = grade.diem;
    r.correct = grade.diem >= PASS;
    r.graded_by = grade.cach_cham.label();
    if !grade.nhan_xet.is_empty() {
        r.feedback.push(grade.nhan_xet.clone());
    }
    match grade.cach_cham {
        // Chấm từ khoá: mỗi gợi ý của ý thiếu (tối đa hai) là một dòng góp ý, như web cũ.
        grading::GradedBy::Rule => {
            let matched: Vec<bool> = grade.items.iter().map(|v| v.dat).collect();
            r.feedback.extend(grading::hints_for_missing(&rubric, &matched));
        }
        grading::GradedBy::Model => {
            if !grade.goi_y.is_empty() && grade.goi_y != grade.nhan_xet {
                r.feedback.push(grade.goi_y.clone());
            }
        }
    }
    r.cham_y = Some(grade.for_student(&rubric));
}

/// Chấm bằng mô hình theo từng ý (design D6, D7): bộ nhớ tạm → trần chi phí → gọi (hạn 20 giây)
/// → gộp với từ khoá. Lỗi trả về lý do để chấm từ khoá thay.
pub(super) async fn model_grade(state: &AppState, sender: &Sender, p: &PassageRow, q: &QuestionRow, rubric: &[RubricPoint], text: &str) -> Result<ItemGrade, Fallback> {
    let key = state.grade_cache.key(q.id, &q.prompt, rubric, text);
    if let Some(cached) = state.grade_cache.get(&key, std::time::Instant::now()) {
        return Ok(cached);
    }
    let prompt = grading::grade_prompt(&p.body, &q.prompt, rubric, text);
    let caller = model_budget::Caller::Student(sender.clone());
    let done = model_budget::call(state, &caller, Task::Grade, &prompt, Some(GRADE_TIMEOUT)).await.map_err(|error| {
        tracing::info!(%error, "chấm theo từ khoá thay cho mô hình");
        error.fallback()
    })?;
    // Văn bản đã khôi phục chỗ giữ, nên trích dẫn so được với bài làm gốc.
    let grade = grading::merge_model(text, rubric, &done.text).ok_or_else(|| {
        tracing::warn!("mô hình chấm trả sai định dạng hoặc sai số ý, chấm theo từ khoá");
        Fallback::ModelError
    })?;
    state.grade_cache.put(key, &grade, std::time::Instant::now());
    Ok(grade)
}

/// Đề xếp mức: mỗi văn bản một câu trắc nghiệm nhận biết/thông hiểu, xếp theo độ khó.
pub(super) async fn placement_items(State(state): State<AppState>) -> ApiResult<Vec<Value>> {
    let passages = sqlx::query_as::<_, PassageRow>(&format!("SELECT {PASSAGE_COLS} FROM passages p WHERE {NOT_EXAM_PASSAGE} ORDER BY level, grade"))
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
pub(super) struct ChoiceIn {
    choice: i32,
}

pub(super) async fn check_choice(State(state): State<AppState>, Path(id): Path<Uuid>, Json(c): Json<ChoiceIn>) -> ApiResult<Value> {
    let answer: Option<Option<i32>> = sqlx::query_scalar("SELECT answer_index FROM questions WHERE id = $1 AND status = 'approved' AND kind = 'mcq' AND exam_id IS NULL")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?;
    let answer = answer.flatten().ok_or_else(|| ApiError::not_found("Không tìm thấy câu hỏi."))?;
    Ok(Json(json!({ "correct": answer == c.choice })))
}

pub(super) async fn record_submission(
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
        // Lưu câu căn cứ đã quy từ cụm. Lưu bản thân các cụm (cột `highlights`) thuộc T26-2.
        .bind(json!(r.evidence))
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

