//! Sửa một lần và bỏ sửa sau lần nộp đầu (change `add-revise-loop`, design D1–D4).
//!
//! Cả hai đường cần mã lần làm `lan_lam` mà `grade` trả về. Mã thiếu, sai chữ ký, hết hạn, khác
//! văn bản, hoặc câu không ở trạng thái chờ sửa thì bị từ chối trước khi chấm, nên không lộ đáp án.
//! Câu đã sửa hoặc đã bỏ sửa thì trả 409.

use std::net::SocketAddr;

use axum::response::Response;

use super::*;

use crate::attempt::Attempt;
use crate::exam::{self as mock, ExamTemplate, PartGrade};

/// Nơi một lần làm diễn ra: một văn bản của bài luyện, hoặc cả đề thi thử.
pub(super) struct Scope {
    /// Mã gắn trong mã lần làm: id văn bản, hoặc id đề.
    pub id: Uuid,
    pub passages: Vec<PassageRow>,
    pub questions: Vec<QuestionRow>,
    /// Mẫu đề và (số câu, id câu) để quy đổi điểm sau sửa theo thang của đề.
    pub exam: Option<(ExamTemplate, Vec<(i16, Uuid)>)>,
}

impl Scope {
    async fn passage(state: &AppState, headers: &HeaderMap, id: Uuid) -> Result<Self, ApiError> {
        let p = load_passage(state, id).await?;
        passage_access(state, headers, &p).await?;
        Ok(Self { id, passages: vec![p], questions: approved_questions(state, id).await?, exam: None })
    }

    fn passage_of(&self, q: &QuestionRow) -> Result<&PassageRow, ApiError> {
        self.passages.iter().find(|p| p.id == q.passage_id).ok_or_else(|| ApiError::not_found("Không tìm thấy văn bản."))
    }

    /// Phần trả về chung của sửa và bỏ sửa: điểm lần đầu, điểm sau sửa và mã lần làm mới.
    fn outcome(&self, state: &AppState, attempt: &Attempt, results: Vec<Value>) -> Value {
        let sum = summary(attempt, &self.questions);
        let mut out = json!({
            "results": results,
            "score_lan_dau": sum.score_lan_dau,
            "score_sau_sua": sum.score_sau_sua,
            "lan_lam": attempt::encode(&state.attempt_key, attempt),
        });
        if let Some((template, parts)) = &self.exam {
            let grade = |revised: bool| {
                let graded: Vec<PartGrade> = parts
                    .iter()
                    .filter_map(|(so, id)| attempt.question(*id).map(|q| PartGrade { so: *so, ty_le: if revised { q.r.unwrap_or(q.d) } else { q.d } as f64 }))
                    .collect();
                mock::score(template, &graded)
            };
            let (first, revised) = (grade(false), grade(true));
            out["thang"] = json!(mock::from_hundredths(first.thang));
            out["tong_lan_dau"] = json!(mock::from_hundredths(first.tong));
            out["tong_sau_sua"] = json!(mock::from_hundredths(revised.tong));
            out["cau"] = revised.cau.iter().map(|c| json!({ "so": c.so, "diem_sau_sua": mock::from_hundredths(c.dat) })).collect();
        }
        out
    }
}

#[derive(Deserialize)]
pub(super) struct ReviseIn {
    #[serde(default)]
    lan_lam: Option<String>,
    #[serde(default)]
    answers: Vec<AnswerIn>,
}

#[derive(Deserialize)]
pub(super) struct RevealIn {
    #[serde(default)]
    lan_lam: Option<String>,
    #[serde(default)]
    question_ids: Vec<Uuid>,
}

/// Kiểm mã lần làm (design D1, D2): có mã, đúng chữ ký, còn hạn, đúng văn bản. Mã của học sinh
/// trong lớp (`s` khác rỗng) phải đi cùng mã truy cập của đúng học sinh đó. Sai thì 400.
pub(super) async fn open_attempt(state: &AppState, token: Option<&str>, p: Uuid, member: Option<&Member>) -> Result<Attempt, ApiError> {
    let token = token
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .ok_or_else(|| ApiError::bad("Thiếu mã lần làm. Em hãy nộp bài lần đầu trước."))?;
    let attempt = attempt::verify(&state.attempt_key, token, p).map_err(|e| ApiError::bad(e.message()))?;
    if let Some(sid) = attempt.s {
        let member = member.ok_or_else(|| ApiError::bad("Bài này là bài nộp trong lớp: cần gửi kèm mã truy cập của em."))?;
        let owned: Option<i32> = sqlx::query_scalar("SELECT 1 FROM submissions WHERE id = $1 AND member_id = $2")
            .bind(sid)
            .bind(member.id)
            .fetch_optional(&state.pool)
            .await?;
        if owned.is_none() {
            return Err(ApiError::bad("Mã lần làm không thuộc học sinh này."));
        }
    }
    Ok(attempt)
}

fn already_final() -> ApiError {
    ApiError::conflict("Câu này đã sửa hoặc đã xem đáp án. Mỗi câu chỉ sửa một lần.")
}

/// Câu phải có trong lần làm và đang chờ sửa. Câu chốt ngay thì 400; đã sửa hoặc bỏ sửa thì 409.
fn pending(attempt: &Attempt, id: Uuid) -> Result<&QuestionState, ApiError> {
    let q = attempt.question(id).ok_or_else(|| ApiError::bad("Câu hỏi không có trong lần làm này."))?;
    match q.t {
        TrangThai::ChoSua => Ok(q),
        TrangThai::Chot => Err(ApiError::bad("Câu này đã đúng ngay lần đầu, không cần sửa.")),
        TrangThai::DaSua | TrangThai::BoSua => Err(already_final()),
    }
}

fn kind_of(questions: &[QuestionRow], id: Uuid) -> revision::Kind {
    questions.iter().find(|q| q.id == id).map_or(revision::Kind::Short, |q| revision::Kind::from_db(&q.kind))
}

/// Điểm cả bài lần đầu và sau sửa theo trạng thái trong mã.
fn summary(attempt: &Attempt, questions: &[QuestionRow]) -> revision::Summary {
    let outcomes: Vec<revision::Outcome> = attempt
        .q
        .iter()
        .map(|q| revision::Outcome { kind: kind_of(questions, q.id), t: q.t, first: q.d, revised: q.r })
        .collect();
    revision::finalize(&outcomes)
}

/// Giữ quyền sửa của các câu `ids` trong lúc `work` chạy; `work` lỗi thì trả lại quyền.
async fn with_claim<T>(state: &AppState, attempt: &Attempt, ids: &[Uuid], work: impl std::future::Future<Output = Result<T, ApiError>>) -> Result<T, ApiError> {
    if !state.spent.claim(attempt, ids, chrono::Utc::now().timestamp()) {
        return Err(already_final());
    }
    let out = work.await;
    if out.is_err() {
        state.spent.release(attempt, ids);
    }
    out
}

/// Nộp lần sửa cho các câu chờ sửa. Điểm lần đầu không đổi; lần sửa có đủ đáp án theo design D3.
pub(super) async fn revise(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    connect: Option<axum::extract::ConnectInfo<std::net::SocketAddr>>,
    headers: HeaderMap,
    Json(input): Json<ReviseIn>,
) -> ApiResult<Value> {
    revise_in(&state, Scope::passage(&state, &headers, id).await?, connect.map(|c| c.0), &headers, input).await
}

/// Phần chung của sửa bài luyện và chữa đề thi thử.
pub(super) async fn revise_in(state: &AppState, scope: Scope, peer: Option<SocketAddr>, headers: &HeaderMap, input: ReviseIn) -> ApiResult<Value> {
    let member = request_member(state, headers).await?;
    let sender = request_sender(state, headers, member.is_some(), peer);
    let mut attempt = open_attempt(state, input.lan_lam.as_deref(), scope.id, member.as_ref()).await?;
    if input.answers.is_empty() {
        return Err(ApiError::bad("Chưa có câu nào để sửa."));
    }
    let matched = match_answers(&scope.questions, &input.answers)?;
    for a in &input.answers {
        pending(&attempt, a.question_id)?;
    }
    let ids: Vec<Uuid> = input.answers.iter().map(|a| a.question_id).collect();

    let graded = with_claim(state, &attempt, &ids, async {
        let mut graded = Vec::new();
        for (a, q) in input.answers.iter().zip(&matched) {
            let p = scope.passage_of(q)?;
            let mut r = grade_answer(state, &sender, p, &p.sentences(), q, a).await?;
            r.finish(TrangThai::DaSua, p);
            if !revision::is_full(r.score) {
                let st = QuestionState { t: TrangThai::DaSua, r: Some(r.score), ..pending(&attempt, q.id)?.clone() };
                (r.giai, r.loi_co) = explain::first_of(state, &attempt, p, q, &st).await?;
            }
            graded.push((a, r));
        }
        if let Some(sid) = attempt.s {
            let mut tx = state.pool.begin().await?;
            for (a, r) in &graded {
                let outcome = revision::RevisionOutcome {
                    choice: a.choice,
                    text: a.text.clone(),
                    evidence: r.evidence.clone(),
                    highlights: r.highlights.clone(),
                    score: r.score,
                    evidence_ok: r.evidence_ok,
                    items: r.items.clone(),
                    feedback: r.feedback.join("\n"),
                    graded_by: r.graded_by.to_string(),
                };
                if !revision::save_revision(&mut tx, sid, r.question_id, &outcome).await? {
                    return Err(already_final());
                }
            }
            revision::refresh_revised_score(&mut tx, sid).await?;
            tx.commit().await?;
        }
        Ok(graded)
    })
    .await?;
    if let Some(m) = &member {
        crate::consent::record_event(&state.pool, m.id, "sua_bai", Some(scope.id)).await;
    }

    let mut results = Vec::new();
    for (_, r) in graded {
        let st = attempt.question_mut(r.question_id).expect("đã kiểm câu có trong lần làm");
        let first = st.d;
        st.t = TrangThai::DaSua;
        st.r = Some(r.score);
        let kind = revision::Kind::from_db(&r.kind);
        results.push(json!({
            "question_id": r.question_id,
            "lan_dau": { "score": first, "correct": revision::is_correct(kind, first) },
            "lan_sua": r,
        }));
    }
    Ok(Json(scope.outcome(state, &attempt, results)))
}

/// Bỏ sửa để xem đáp án. Câu không có điểm lần sửa; điểm lần đầu không đổi.
pub(super) async fn reveal(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    Json(input): Json<RevealIn>,
) -> ApiResult<Value> {
    reveal_in(&state, Scope::passage(&state, &headers, id).await?, &headers, input).await
}

/// Phần chung của bỏ sửa ở bài luyện và đề thi thử.
pub(super) async fn reveal_in(state: &AppState, scope: Scope, headers: &HeaderMap, input: RevealIn) -> ApiResult<Value> {
    let member = request_member(state, headers).await?;
    let mut attempt = open_attempt(state, input.lan_lam.as_deref(), scope.id, member.as_ref()).await?;
    if input.question_ids.is_empty() {
        return Err(ApiError::bad("Chưa chọn câu nào để xem đáp án."));
    }
    let mut seen = std::collections::HashSet::new();
    if !input.question_ids.iter().all(|q| seen.insert(*q)) {
        return Err(ApiError::bad("Mỗi câu hỏi chỉ gửi một lần."));
    }
    for q in &input.question_ids {
        pending(&attempt, *q)?;
    }
    let picked: Vec<&QuestionRow> = input
        .question_ids
        .iter()
        .map(|qid| scope.questions.iter().find(|q| q.id == *qid).ok_or_else(|| ApiError::bad("Câu hỏi không thuộc văn bản này.")))
        .collect::<Result<_, _>>()?;

    with_claim(state, &attempt, &input.question_ids, async {
        if let Some(sid) = attempt.s {
            let mut tx = state.pool.begin().await?;
            for qid in &input.question_ids {
                if !revision::save_skip(&mut tx, sid, *qid).await? {
                    return Err(already_final());
                }
            }
            revision::refresh_revised_score(&mut tx, sid).await?;
            tx.commit().await?;
        }
        Ok(())
    })
    .await?;

    let mut results = Vec::new();
    for q in picked {
        let p = scope.passage_of(q)?;
        let sentences = p.sentences();
        let st = attempt.question_mut(q.id).expect("đã kiểm câu có trong lần làm");
        st.t = TrangThai::BoSua;
        let kind = revision::Kind::from_db(&q.kind);
        let show = revision::disclosure(kind, TrangThai::BoSua);
        let full = (kind == revision::Kind::Short).then(|| full_items(q, st));
        let st = st.clone();
        let (giai, loi_co) = explain::first_of(state, &attempt, p, q, &st).await?;
        results.push(json!({
            "question_id": q.id,
            "trang_thai": TrangThai::BoSua,
            "loi_co": loi_co,
            "giai": giai,
            "correct_index": if show.correct_index { q.answer_index } else { None },
            "explanation": if show.explanation { q.explanation.clone() } else { None },
            "dap_an": answer_points(q),
            "expected_evidence": if show.expected_evidence { q.evidence_indices(&sentences) } else { Vec::new() },
            "cham_y_day_du": full,
        }));
    }
    Ok(Json(scope.outcome(state, &attempt, results)))
}

/// Danh sách ý cho câu trả lời ngắn đã bỏ sửa: cùng hình dạng `cham_y` dành cho học sinh, có gợi
/// ý của mọi ý và phán định lần đầu (lấy từ mã), không có nội dung ý hay từ khoá. Máy chủ không giữ
/// bài làm lần đầu của người tự luyện, nên `trich` để trống và `cach_cham` là `null`.
fn full_items(q: &QuestionRow, st: &QuestionState) -> Value {
    let verdicts = st.y.clone().unwrap_or_default();
    let items: Vec<Value> = q
        .rubric()
        .iter()
        .enumerate()
        .map(|(i, point)| json!({ "i": i, "goi_y": point.goi_y, "dat": verdicts.get(i).copied().unwrap_or(false), "trich": "" }))
        .collect();
    json!({ "y": items, "diem": st.d, "nhan_xet": "", "goi_y": "", "cach_cham": null, "du_phong": null })
}

/// Các ý để đọc thành lời. Ý đếm số lượng ("Ghi đúng hai từ ngữ") là lời dặn người chấm: đã có lời giải thì bỏ.
fn spoken_points(q: &QuestionRow) -> Vec<String> {
    if q.kind == "mcq" {
        return Vec::new();
    }
    q.rubric().into_iter().filter(|p| p.so_can.is_none() || q.explanation.is_none()).map(|p| p.y).collect()
}

/// Lời cô cho câu ở trạng thái ghi trong mã lần làm. Cùng nội dung với `loi_co` của [`GradedAnswer`].
pub(super) fn settled_script(p: &PassageRow, q: &QuestionRow, st: &QuestionState) -> Vec<Loi> {
    let sentences = p.sentences();
    let points = if matches!(st.t, TrangThai::DaSua | TrangThai::BoSua) { spoken_points(q) } else { Vec::new() };
    chua_bai::script(st.t, revision::is_full(st.r.unwrap_or(st.d)), p.genre == "tho", &sentences, &q.evidence_indices(&sentences), &points, q.explanation.as_deref())
}

#[derive(Deserialize)]
pub(super) struct ReadIn {
    #[serde(default)]
    lan_lam: Option<String>,
    giong: String,
    /// Câu đã chốt: lời thứ mấy trong `loi_co`, tính từ 0.
    #[serde(default)]
    doan: Option<usize>,
    /// Lời giải nào trong kho (`explain`), và em đã nghe mấy cách trước đó.
    #[serde(default)]
    giai: i16,
    #[serde(default)]
    lan: usize,
    /// Câu còn chờ sửa: lời mở đầu hay gợi ý đang hiện trên màn, phải qua [`chua_bai::may_say`].
    #[serde(default)]
    loi: Option<String>,
}

/// Câu hỏi của một lần làm, sau khi kiểm mã lần làm và quyền xem bài.
pub(super) async fn settled_question(state: &AppState, headers: &HeaderMap, id: Uuid, token: Option<&str>) -> Result<(QuestionRow, PassageRow, Attempt, Option<Member>), ApiError> {
    let q = load_question(state, id).await?;
    let member = request_member(state, headers).await?;
    let exam: Option<Uuid> = sqlx::query_scalar("SELECT exam_id FROM questions WHERE id = $1").bind(q.id).fetch_one(&state.pool).await?;
    let attempt = open_attempt(state, token, exam.unwrap_or(q.passage_id), member.as_ref()).await?;
    attempt.question(q.id).ok_or_else(|| ApiError::bad("Câu hỏi không có trong lần làm này."))?;
    let p = load_passage(state, q.passage_id).await?;
    passage_access(state, headers, &p).await?;
    Ok((q, p, attempt, member))
}

/// Đọc thành tiếng một lời cô: lời giải của câu đã chốt theo số thứ tự, hoặc lời gợi ý của câu chờ sửa. Chữ gửi lên chỉ
/// được đọc khi trùng lời soạn sẵn trong kho, nên không đọc được chữ bất kỳ.
pub(super) async fn read_aloud(State(state): State<AppState>, Path(id): Path<Uuid>, headers: HeaderMap, Json(input): Json<ReadIn>) -> Result<Response, ApiError> {
    let voice = state.tutor.voice.as_ref().ok_or_else(|| ApiError::unavailable("Máy chủ chưa bật giọng nói."))?;
    let (q, p, attempt, _) = settled_question(&state, &headers, id, input.lan_lam.as_deref()).await?;
    let st = attempt.question(q.id).expect("đã kiểm câu có trong lần làm");
    let loi = match (input.doan, input.loi) {
        (Some(i), _) => explain::spoken(&state, &p, &q, st, input.giai, input.lan).await?.and_then(|s| s.into_iter().nth(i)).map(|l| l.loi),
        (None, Some(loi)) => chua_bai::may_say(&loi, &q.rubric().into_iter().map(|r| r.goi_y).collect::<Vec<_>>()).then_some(loi),
        _ => None,
    };
    let loi = loi.ok_or_else(|| ApiError::not_found("Không có lời này."))?;
    tutor::mp3_kept(&state, voice, &input.giong, &loi).await
}
