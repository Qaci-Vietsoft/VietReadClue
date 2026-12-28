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
    let rows: Vec<(Uuid, String, String, Option<String>, String, i16, i16, String, Vec<String>)> = sqlx::query_as(&format!(
        "SELECT p.id, p.slug, p.title, p.author, p.genre, p.grade, p.level, p.license,
                coalesce(array_agg(q.kind || ':' || q.skill ORDER BY q.position) FILTER (WHERE q.status = 'approved' AND q.exam_id IS NULL), '{{}}')
         FROM passages p LEFT JOIN questions q ON q.passage_id = p.id
         WHERE ($1::text IS NULL OR p.genre = $1) AND ($2::smallint IS NULL OR p.grade = $2) AND {NOT_EXAM_PASSAGE} AND {PUBLIC_PASSAGE}
         GROUP BY p.id ORDER BY p.level, p.grade, p.title",
    ))
    .bind(&f.genre)
    .bind(f.grade)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .filter(|r| !r.8.is_empty())
            .map(|(id, slug, title, author, genre, grade, level, license, questions)| {
                let shapes: Vec<(&str, &str)> = questions.iter().filter_map(|q| q.split_once(':')).collect();
                let question_count = practice_order(&shapes, state.ai_grading).len() as i64;
                PassageSummary { id, slug, title, author, genre, grade, level, license, question_count }
            })
            .collect(),
    ))
}

/// Câu nào của một văn bản được đưa cho học sinh luyện, theo thứ tự hiện (change `add-exam-style`).
///
/// Văn bản "đã chuyển sang tự luận" là văn bản có cả trắc nghiệm lẫn câu tự luận **nhận biết** đã
/// duyệt. Với văn bản ấy:
/// - AI chấm bật: chỉ câu tự luận, xếp nhận biết → thông hiểu → vận dụng như đề thật;
/// - AI chấm tắt: như trước khi chuyển (trắc nghiệm, một câu tự luận thông hiểu, một câu vận dụng),
///   vì chấm từ khoá không đủ tin cho cả bài tự luận.
///
/// Văn bản khác giữ nguyên mọi câu. `shapes` là (loại, mức) theo `position`; trả về chỉ số câu.
fn practice_order(shapes: &[(&str, &str)], ai_grading: bool) -> Vec<usize> {
    let all = 0..shapes.len();
    if !(shapes.contains(&("short", "nhan_biet")) && shapes.iter().any(|s| s.0 == "mcq")) {
        return all.collect();
    }
    if ai_grading {
        let rank = |i: &usize| ["nhan_biet", "thong_hieu", "van_dung"].iter().position(|m| *m == shapes[*i].1);
        let mut out: Vec<usize> = all.filter(|&i| shapes[i].0 == "short").collect();
        out.sort_by_key(rank);
        return out;
    }
    all.filter(|&i| {
        let (kind, skill) = shapes[i];
        kind == "mcq" || (skill != "nhan_biet" && !shapes[..i].contains(&("short", skill)))
    })
    .collect()
}

pub(super) async fn get_passage(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>) -> ApiResult<Value> {
    let p = load_practice_passage(&state, id).await?;
    passage_access(&state, &headers, &p).await?;
    let questions = approved_questions(&state, id).await?;
    let mut out = passage_json(&p);
    let shapes: Vec<(&str, &str)> = questions.iter().map(|q| (q.kind.as_str(), q.skill.as_str())).collect();
    out["questions"] = practice_order(&shapes, state.ai_grading).into_iter().map(|i| questions[i].public()).collect();
    Ok(Json(out))
}

#[derive(Deserialize, Default)]
pub(super) struct AnswerIn {
    pub(super) question_id: Uuid,
    pub(super) choice: Option<i32>,
    pub(super) text: Option<String>,
    /// Cách gửi cũ: số câu tô cả câu. Vẫn nhận, gộp với các cụm bên dưới.
    #[serde(default)]
    pub(super) evidence: Vec<usize>,
    /// Cụm tô theo cụm từ (design D5). Máy chủ quy từng cụm về câu trước khi kiểm căn cứ.
    #[serde(default)]
    pub(super) highlights: Vec<SpanAnchor>,
}

#[derive(Deserialize)]
pub(super) struct GradeIn {
    answers: Vec<AnswerIn>,
    assignment_id: Option<Uuid>,
}

#[derive(Serialize, Clone)]
pub(super) struct GradedAnswer {
    pub(super) question_id: Uuid,
    pub(super) kind: String,
    pub(super) skill: String,
    pub(super) score: f32,
    pub(super) correct: bool,
    /// Trạng thái trong vòng sửa: `chot` | `cho_sua` | `da_sua` | `bo_sua` (design D3).
    pub(super) trang_thai: TrangThai,
    /// Lời nhận xét và gợi mở (không chứa đáp án mẫu cho câu trả lời ngắn).
    pub(super) feedback: Vec<String>,
    pub(super) evidence_ok: Option<bool>,
    /// Câu căn cứ máy chủ đã hiểu: hợp của `evidence` cũ và các câu quy từ cụm tô.
    pub(super) evidence: Vec<usize>,
    /// Các cụm tô đã quy về câu (mỗi cụm trọn trong một câu, trích dẫn lấy lại từ văn bản).
    /// Cụm có trích dẫn không có trong bài bị bỏ khỏi danh sách này.
    pub(super) highlights: Vec<SpanAnchor>,
    /// Câu căn cứ đúng. Rỗng khi câu đang chờ sửa.
    pub(super) expected_evidence: Vec<usize>,
    /// Giải thích chung. `null` khi câu đang chờ sửa, hoặc câu trả lời ngắn chưa đạt 0,6 ở cả
    /// hai lần.
    pub(super) explanation: Option<String>,
    /// Đáp án đúng của câu trắc nghiệm. `null` khi câu đang chờ sửa.
    pub(super) correct_index: Option<i32>,
    /// Giữ cho web cũ; với câu trả lời ngắn luôn bằng `cham_y.cach_cham`.
    pub(super) graded_by: &'static str,
    /// Chỉ trắc nghiệm: giải thích của phương án học sinh đã chọn khi chọn sai (design D9).
    /// Vẫn hiện khi câu đang chờ sửa: chỉ nói vì sao lựa chọn của em chưa đúng, không lộ đáp án.
    pub(super) choice_explanation: Option<String>,
    /// Kết quả theo từng ý (design D1), chỉ có ở câu trả lời ngắn. Không chứa nội dung ý, từ
    /// khoá hay trọng số.
    pub(super) cham_y: Option<ChamY>,
    /// Kết quả từng ý dạng lưu cho bài giao (có nội dung ý, `rubric_sha`). Không bao giờ trả cho
    /// học sinh.
    #[serde(skip)]
    pub(super) items: Option<Value>,
}

impl GradedAnswer {
    /// Đặt trạng thái, bỏ các phần chưa được hiện (design D3) và thêm góp ý hợp với trạng thái.
    /// `first` là điểm lần đầu; `revised` là điểm lần sửa (chỉ khi đang chấm lần sửa).
    pub(super) fn finish(&mut self, t: TrangThai, first: f32, revised: Option<f32>) {
        let kind = revision::Kind::from_db(&self.kind);
        let show = revision::disclosure(kind, t, first, revised);
        self.trang_thai = t;
        if !show.correct_index {
            self.correct_index = None;
        }
        if !show.explanation {
            self.explanation = None;
        }
        let has_expected = !self.expected_evidence.is_empty();
        if !show.expected_evidence {
            self.expected_evidence.clear();
        }
        if kind == revision::Kind::Mcq && !self.correct {
            self.feedback.push(if t == TrangThai::ChoSua {
                "Chưa đúng. Em đọc lại văn bản rồi sửa một lần, hoặc bỏ sửa để xem đáp án.".into()
            } else {
                "Chưa đúng. Đọc lại câu được tô vàng trong văn bản rồi thử nghĩ vì sao đáp án đúng lại hợp hơn.".into()
            });
        }
        match self.evidence_ok {
            Some(true) => self.feedback.push("Em đã tô đúng câu căn cứ.".into()),
            Some(false) if !show.expected_evidence => self.feedback.push("Câu em tô chưa chứa thông tin cần tìm.".into()),
            Some(false) => self.feedback.push("Câu em tô chưa chứa thông tin cần tìm. Xem câu được tô vàng.".into()),
            None if has_expected => self.feedback.push("Lần sau hãy tô câu trong văn bản làm căn cứ cho câu trả lời.".into()),
            None => {}
        }
    }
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

/// Kiểm đầu vào chung của các đường chấm: câu hỏi thuộc văn bản, không gửi trùng câu, bài làm
/// không quá dài. Trả về câu hỏi theo đúng thứ tự `answers`.
pub(super) fn match_answers<'q>(questions: &'q [QuestionRow], answers: &[AnswerIn]) -> Result<Vec<&'q QuestionRow>, ApiError> {
    let mut seen = std::collections::HashSet::new();
    answers
        .iter()
        .map(|a| {
            let q = questions.iter().find(|q| q.id == a.question_id).ok_or_else(|| ApiError::bad("Câu hỏi không thuộc văn bản này."))?;
            if !seen.insert(a.question_id) {
                return Err(ApiError::bad("Mỗi câu hỏi chỉ gửi một lần."));
            }
            if a.text.as_ref().is_some_and(|t| t.chars().count() > MAX_ANSWER_CHARS) {
                return Err(ApiError::bad("Câu trả lời quá dài."));
            }
            Ok(q)
        })
        .collect()
}

/// Chấm một câu, trả kết quả đầy đủ (chưa bỏ phần nào, chưa có góp ý theo trạng thái). Người
/// gọi phải gọi [`GradedAnswer::finish`] trước khi trả cho học sinh.
pub(super) async fn grade_answer(state: &AppState, sender: &Sender, p: &PassageRow, sentences: &[Sentence], q: &QuestionRow, a: &AnswerIn) -> Result<GradedAnswer, ApiError> {
    let (evidence, highlights) = resolve_evidence(sentences, a)?;
    let expected = q.evidence_indices(sentences);
    let evidence_ok = grading::evidence_ok(&evidence, &expected);
    let mut r = GradedAnswer {
        question_id: q.id,
        kind: q.kind.clone(),
        skill: q.skill.clone(),
        score: 0.0,
        correct: false,
        trang_thai: TrangThai::Chot,
        feedback: Vec::new(),
        evidence_ok,
        evidence,
        highlights,
        expected_evidence: expected,
        explanation: q.explanation.clone(),
        correct_index: None,
        graded_by: "rule",
        choice_explanation: None,
        cham_y: None,
        items: None,
    };
    if q.kind == "mcq" {
        r.correct = a.choice.is_some() && a.choice == q.answer_index;
        r.score = if r.correct { 1.0 } else { 0.0 };
        r.correct_index = q.answer_index;
        if !r.correct {
            r.choice_explanation = q.choice_explanation(a.choice);
        }
    } else {
        grade_short(state, sender, p, q, a.text.as_deref().unwrap_or(""), &mut r).await;
    }
    Ok(r)
}

/// Ai đang gửi bài, để giới hạn số lời gọi mô hình mỗi phút (T23 design D7): học sinh trong lớp
/// theo thẻ (băm), người tự luyện theo IP (chỉ tin header IP của cổng web khi khoá đúng).
pub(super) fn request_sender(state: &AppState, headers: &HeaderMap, in_class: bool, peer: Option<SocketAddr>) -> Sender {
    match headers.get("x-member-token").and_then(|v| v.to_str().ok()) {
        Some(token) if in_class => Sender::Member(hash_token(token)[..16].to_string()),
        _ => Sender::Ip(model_budget::client_ip(headers, peer, state.budget.config().proxy_secret.as_deref())),
    }
}

/// Học sinh trong lớp (header `x-member-token`), nếu có.
pub(super) async fn request_member(state: &AppState, headers: &HeaderMap) -> Result<Option<Member>, ApiError> {
    match headers.get("x-member-token").and_then(|v| v.to_str().ok()) {
        Some(token) => Ok(Some(member_by_token(state, token).await?)),
        None => Ok(None),
    }
}

/// Lần nộp đầu. Điểm lần đầu bị khoá trong mã lần làm `lan_lam`; câu chờ sửa không kèm đáp án,
/// giải thích hay câu căn cứ đúng (change `add-revise-loop`, design D2, D3).
pub(super) async fn grade(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    connect: Option<ConnectInfo<SocketAddr>>,
    headers: HeaderMap,
    Json(input): Json<GradeIn>,
) -> ApiResult<Value> {
    let p = load_passage(&state, id).await?;
    passage_access(&state, &headers, &p).await?;
    let sentences = p.sentences();
    let questions = approved_questions(&state, id).await?;
    let member = request_member(&state, &headers).await?;
    let sender = request_sender(&state, &headers, member.is_some(), connect.map(|c| c.0));

    let matched = match_answers(&questions, &input.answers)?;
    let mut results = Vec::new();
    for (a, q) in input.answers.iter().zip(matched) {
        let mut r = grade_answer(&state, &sender, &p, &sentences, q, a).await?;
        let first = r.score;
        r.finish(revision::initial_state(first), first, None);
        results.push(r);
    }
    let total = if results.is_empty() { 0.0 } else { results.iter().map(|r| r.score).sum::<f32>() / results.len() as f32 };

    let mut submission = None;
    let mut waiting = false;
    if let Some(member) = &member {
        if state.consent.may_store(&state.pool, member.id).await? {
            submission = Some(record_submission(&state, member, &p, input.assignment_id, &input.answers, &results, total).await?);
            crate::consent::record_event(&state.pool, member.id, "nop_bai_luyen", Some(p.id)).await;
        } else {
            waiting = true;
        }
    }
    let states: Vec<QuestionState> = results
        .iter()
        .map(|r| QuestionState {
            id: r.question_id,
            t: r.trang_thai,
            d: r.score,
            y: r.cham_y.as_ref().map(|c| c.y.iter().map(|v| v.dat).collect()),
            r: None,
        })
        .collect();
    let lan_lam = attempt::issue(&state.attempt_key, p.id, submission, &states);
    let mut out = json!({ "score": total, "results": results, "lan_lam": lan_lam });
    if waiting {
        out["stored"] = json!(false);
        out["reason"] = json!("cho_xac_nhan");
    }
    Ok(Json(out))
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
    r.items = Some(grade.snapshot(&rubric));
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
    let passages = sqlx::query_as::<_, PassageRow>(&format!("SELECT {PASSAGE_COLS} FROM passages p WHERE {NOT_EXAM_PASSAGE} AND {PUBLIC_PASSAGE} ORDER BY level, grade"))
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

pub(super) async fn check_choice(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>, Json(c): Json<ChoiceIn>) -> ApiResult<Value> {
    let row: Option<(Option<i32>, Uuid)> = sqlx::query_as("SELECT answer_index, passage_id FROM questions WHERE id = $1 AND status = 'approved' AND kind = 'mcq' AND exam_id IS NULL")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?;
    let not_found = || ApiError::not_found("Không tìm thấy câu hỏi.");
    let (answer, passage) = row.ok_or_else(not_found)?;
    passage_access(&state, &headers, &load_passage(&state, passage).await?).await.map_err(|_| not_found())?;
    let answer = answer.ok_or_else(not_found)?;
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
) -> Result<Uuid, ApiError> {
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
    insert_answers(&mut tx, sid, answers.iter().zip(results)).await?;
    tx.commit().await?;
    Ok(sid)
}

/// Ghi câu trả lời lần đầu của một bài nộp (bài luyện và đề thi thử dùng chung).
pub(super) async fn insert_answers<'a>(tx: &mut sqlx::PgConnection, sid: Uuid, answers: impl Iterator<Item = (&'a AnswerIn, &'a GradedAnswer)>) -> Result<(), ApiError> {
    for (a, r) in answers {
        sqlx::query(
            "INSERT INTO submission_answers (submission_id, question_id, skill, choice, text, evidence, highlights, score, evidence_ok, items, feedback, graded_by)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)",
        )
        .bind(sid)
        .bind(a.question_id)
        .bind(&r.skill)
        .bind(a.choice)
        .bind(&a.text)
        // Câu căn cứ đã quy từ cụm, và bản thân các cụm đã chuẩn hoá.
        .bind(json!(r.evidence))
        .bind(json!(r.highlights))
        .bind(r.score)
        .bind(r.evidence_ok)
        .bind(&r.items)
        .bind(r.feedback.join("\n"))
        .bind(r.graded_by)
        .execute(&mut *tx)
        .await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::practice_order;

    const CU: [(&str, &str); 5] = [("mcq", "nhan_biet"), ("mcq", "nhan_biet"), ("mcq", "thong_hieu"), ("short", "thong_hieu"), ("short", "van_dung")];

    #[test]
    fn van_ban_chua_chuyen_giu_nguyen_moi_cau() {
        for ai in [true, false] {
            assert_eq!(practice_order(&CU, ai), [0, 1, 2, 3, 4]);
            // Chỉ mới duyệt câu tự luận thông hiểu: chưa có câu nhận biết thay trắc nghiệm.
            let nua: Vec<_> = CU.into_iter().chain([("short", "thong_hieu")]).collect();
            assert_eq!(practice_order(&nua, ai).len(), 6);
        }
    }

    #[test]
    fn van_ban_da_chuyen_theo_ai_cham() {
        let moi: Vec<_> = CU.into_iter().chain([("short", "nhan_biet"), ("short", "nhan_biet"), ("short", "thong_hieu")]).collect();
        assert_eq!(practice_order(&moi, true), [5, 6, 3, 7, 4], "chỉ tự luận, nhận biết trước");
        assert_eq!(practice_order(&moi, false), [0, 1, 2, 3, 4], "AI chấm tắt: như trước khi chuyển");
    }
}
