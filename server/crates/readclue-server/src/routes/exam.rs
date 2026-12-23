//! Đề thi thử Đọc hiểu vào 10 và đề thật của kho đề (T31, T38): danh sách đề đang mở, xem đề,
//! nộp bài và chấm theo thang của đề.
//!
//! Cổng quyền sử dụng (T38, design mục 2): đề có văn bản quyền `unverified` không làm được ở
//! đường học sinh (danh sách bỏ qua, xem/nộp trả 404) trừ khi máy chủ bật xem trước
//! (`READCLUE_EXAM_BANK_PREVIEW=1`).

use super::*;

use crate::exam::{self as mock, ExamTemplate, PartGrade, PlacedQuestion, TemplateRow, TEMPLATE_COLS};

/// Dòng `exams` kèm thông tin nguồn (T38) và cờ có văn bản chưa rõ quyền.
#[derive(Debug, FromRow, Clone)]
pub(super) struct ExamRow {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub template_id: Uuid,
    pub exam_kind: String,
    pub exam_source: String,
    pub exam_year: Option<i16>,
    pub region: Option<String>,
    pub issuer: Option<String>,
    pub source_url: Option<String>,
    pub cross_check_url: Option<String>,
    pub verification: Option<String>,
    pub answer_source: String,
    pub answer_note: Option<String>,
    pub writing_note: Option<String>,
    pub unverified: bool,
}

/// Một đề trong kho cùng mẫu của nó và lý do chưa mở (rỗng = đang mở).
pub(super) struct ExamState {
    pub row: ExamRow,
    pub template: ExamTemplate,
    pub problems: Vec<mock::Problem>,
}

impl ExamState {
    pub fn id(&self) -> Uuid {
        self.row.id
    }

    /// Đề thật của kho đề (có đường dẫn gốc); đề T31 thì không.
    pub fn is_bank(&self) -> bool {
        self.row.source_url.is_some()
    }

    /// Học sinh làm được: đủ câu đã duyệt và không có văn bản chưa rõ quyền (trừ xem trước).
    pub fn playable(&self, preview: bool) -> bool {
        self.problems.is_empty() && (preview || !self.row.unverified)
    }

    pub fn nam(&self) -> i16 {
        self.row.exam_year.unwrap_or(self.template.nam_thi)
    }

    pub fn dia_phuong(&self) -> String {
        self.row.region.clone().unwrap_or_else(|| self.template.tinh.clone())
    }

    /// Tên nguồn đáp án: ghi chú của tệp, hoặc đơn vị ra đề khi là hướng dẫn chấm chính thức.
    pub fn dap_an_nguon(&self) -> Option<String> {
        self.row.answer_note.clone().or_else(|| (self.row.answer_source == "chinh_thuc").then(|| self.row.issuer.clone()).flatten())
    }

    /// Khối nguồn của đề thật; `null` với đề T31.
    pub fn nguon(&self) -> Value {
        if !self.is_bank() {
            return Value::Null;
        }
        let r = &self.row;
        json!({
            "ma": r.slug, "ky_thi": r.exam_kind, "loai": r.exam_source, "nam": self.nam(), "dia_phuong": self.dia_phuong(),
            "don_vi": r.issuer, "nguon_url": r.source_url, "doi_chieu_url": r.cross_check_url, "xac_minh": r.verification,
            "dap_an_loai": r.answer_source, "dap_an_nguon": self.dap_an_nguon(), "phan_viet": r.writing_note,
        })
    }

    fn summary(&self) -> Value {
        let t = &self.template;
        json!({
            "id": self.row.id, "slug": self.row.slug, "ten": self.row.title,
            "mau": {
                "code": t.code, "ten": t.ten, "tinh": t.tinh, "nam_thi": t.nam_thi, "nam_hoc": t.nam_hoc,
                "thoi_gian_phut": t.thoi_gian_phut, "tong": mock::from_hundredths(t.total()),
                "so_cau": t.cau.len(), "so_van_ban": t.van_ban.len(), "phan_viet": t.phan_viet,
            },
            "nguon": self.nguon(),
        })
    }

    /// Hướng dẫn chấm có nhãn của một câu (chỉ trả sau khi chấm).
    pub fn guide(&self, q: &QuestionRow) -> Value {
        let loai = q.answer_source.clone().unwrap_or_else(|| self.row.answer_source.clone());
        let nguon = if loai == self.row.answer_source { self.dap_an_nguon() } else { None };
        let mut y: Vec<String> = q.rubric().into_iter().map(|p| p.y).collect();
        if y.is_empty() {
            y.extend(q.explanation.clone());
        }
        json!({ "loai": loai, "nguon": nguon, "y": y })
    }
}

const EXAM_COLS: &str = "e.id, e.slug, e.title, e.template_id, e.exam_kind, e.exam_source, e.exam_year, e.region, e.issuer, e.source_url,
    e.cross_check_url, e.verification, e.answer_source, e.answer_note, e.writing_note,
    EXISTS (SELECT 1 FROM exam_passages ep JOIN passages p ON p.id = ep.passage_id WHERE ep.exam_id = e.id AND p.license = 'unverified') AS unverified";

/// Đọc mọi đề (hoặc một đề) và tính trạng thái mở theo câu đã duyệt hiện có trong kho.
pub(super) async fn load_exams(state: &AppState, only: Option<Uuid>) -> Result<Vec<ExamState>, ApiError> {
    let templates: Vec<TemplateRow> = sqlx::query_as(&format!("SELECT {TEMPLATE_COLS} FROM exam_templates")).fetch_all(&state.pool).await?;
    let templates: BTreeMap<Uuid, ExamTemplate> = templates
        .into_iter()
        .map(mock::template_from_row)
        .collect::<anyhow::Result<_>>()
        .map_err(|error| {
            tracing::error!(%error, "mẫu đề hỏng");
            ApiError(axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Dữ liệu trên máy chủ bị hỏng.".into())
        })?;
    let exams: Vec<ExamRow> = sqlx::query_as(&format!("SELECT {EXAM_COLS} FROM exams e WHERE ($1::uuid IS NULL OR e.id = $1) ORDER BY e.created_at, e.slug"))
        .bind(only)
        .fetch_all(&state.pool)
        .await?;
    let slots: Vec<(Uuid, i16)> = sqlx::query_as("SELECT exam_id, slot FROM exam_passages WHERE ($1::uuid IS NULL OR exam_id = $1)")
        .bind(only)
        .fetch_all(&state.pool)
        .await?;
    // Chỉ câu đã duyệt quyết định đề mở; văn bản của câu đổi ra số văn bản (slot) trong đề.
    let questions: Vec<(Uuid, i16, Option<i16>, String, String)> = sqlx::query_as(
        "SELECT q.exam_id, q.exam_part, ep.slot, q.skill, q.kind
         FROM questions q LEFT JOIN exam_passages ep ON ep.passage_id = q.passage_id AND ep.exam_id = q.exam_id
         WHERE q.exam_id IS NOT NULL AND q.status = 'approved' AND ($1::uuid IS NULL OR q.exam_id = $1)",
    )
    .bind(only)
    .fetch_all(&state.pool)
    .await?;

    Ok(exams
        .into_iter()
        .filter_map(|row| {
            let template = templates.get(&row.template_id)?.clone();
            let exam_slots: Vec<i16> = slots.iter().filter(|s| s.0 == row.id).map(|s| s.1).collect();
            let placed: Vec<PlacedQuestion> = questions
                .iter()
                .filter(|q| q.0 == row.id)
                .map(|(_, part, slot, skill, kind)| PlacedQuestion { exam_part: *part, van_ban: *slot, skill: skill.clone(), kind: kind.clone(), approved: true })
                .collect();
            let problems = mock::open_problems(&template, &exam_slots, &placed);
            Some(ExamState { row, template, problems })
        })
        .collect())
}

/// Đề học sinh làm được; không có, chưa mở hoặc chưa rõ quyền (khi không xem trước) thì 404.
pub(super) async fn playable_exam(state: &AppState, id: Uuid) -> Result<ExamState, ApiError> {
    load_exams(state, Some(id))
        .await?
        .into_iter()
        .find(|e| e.playable(state.exam_bank_preview))
        .ok_or_else(|| ApiError::not_found("Không tìm thấy đề."))
}

/// Văn bản (theo số văn bản) và câu đã duyệt (theo số câu trong mẫu) của một đề.
pub(super) async fn exam_content(state: &AppState, exam: Uuid) -> Result<(Vec<(i16, PassageRow)>, Vec<(i16, QuestionRow)>), ApiError> {
    let slots: Vec<(i16, Uuid)> = sqlx::query_as("SELECT slot, passage_id FROM exam_passages WHERE exam_id = $1 ORDER BY slot").bind(exam).fetch_all(&state.pool).await?;
    let mut passages = Vec::new();
    for (slot, pid) in slots {
        passages.push((slot, load_passage(state, pid).await?));
    }
    let parts: Vec<(Uuid, i16)> = sqlx::query_as("SELECT id, exam_part FROM questions WHERE exam_id = $1 AND status = 'approved'").bind(exam).fetch_all(&state.pool).await?;
    let rows = sqlx::query_as::<_, QuestionRow>(&format!("SELECT {QUESTION_COLS} FROM questions WHERE exam_id = $1 AND status = 'approved' ORDER BY exam_part"))
        .bind(exam)
        .fetch_all(&state.pool)
        .await?;
    let questions = rows.into_iter().filter_map(|q| parts.iter().find(|p| p.0 == q.id).map(|p| (p.1, q))).collect();
    Ok((passages, questions))
}

/// Danh sách đề đang mở cho học sinh: chỉ đề đủ câu đã duyệt đúng cấu trúc của mẫu, bỏ đề có văn
/// bản chưa rõ quyền (trừ xem trước).
pub(super) async fn list_exams(State(state): State<AppState>) -> ApiResult<Vec<Value>> {
    let exams = load_exams(&state, None).await?;
    Ok(Json(exams.iter().filter(|e| e.playable(state.exam_bank_preview)).map(ExamState::summary).collect()))
}

/// Xem đề: mẫu, văn bản (câu đã tách) và câu công khai (không rubric, đáp án, căn cứ).
pub(super) async fn get_exam(State(state): State<AppState>, Path(id): Path<Uuid>) -> ApiResult<Value> {
    let e = playable_exam(&state, id).await?;
    let (passages, questions) = exam_content(&state, id).await?;
    let mut out = e.summary();
    out["van_ban"] = passages.iter().map(|(so, p)| json!({ "so": so, "passage": passage_json(p) })).collect();
    out["cau"] = e
        .template
        .cau
        .iter()
        .filter_map(|part| {
            let (_, q) = questions.iter().find(|(so, _)| *so == part.so)?;
            Some(json!({
                "so": part.so, "van_ban": part.van_ban, "question_id": q.id, "kind": q.kind, "muc": part.muc,
                "diem": part.diem, "prompt": q.prompt, "choices": q.choices, "dang": q.question_type,
            }))
        })
        .collect();
    Ok(Json(out))
}

#[derive(Deserialize)]
pub(super) struct ExamSubmitIn {
    answers: Vec<AnswerIn>,
    /// Thời gian làm do máy học sinh báo; không gửi (làm không giờ) thì 0.
    #[serde(default)]
    elapsed_seconds: Option<i64>,
    #[serde(default)]
    timed_out: bool,
    /// Bài giao đề qua lớp (T31 nhóm 4.3/7) chưa có: nhận nhưng chưa ghi.
    #[serde(default)]
    #[allow(dead_code)]
    assignment_id: Option<Uuid>,
}

/// Nộp đề: chấm từng câu bằng hàm chấm của T23, quy đổi theo thang của mẫu (`exam::score`).
/// Không ghi gì lên máy chủ (tự luyện). Lần đầu không trả giải thích, đáp án hay căn cứ đúng; đề
/// thật kèm `huong_dan` có nhãn (điểm đã khoá ngay khi nộp).
pub(super) async fn submit_exam(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    connect: Option<axum::extract::ConnectInfo<std::net::SocketAddr>>,
    headers: HeaderMap,
    Json(input): Json<ExamSubmitIn>,
) -> ApiResult<Value> {
    let e = playable_exam(&state, id).await?;
    // Chưa ghi bài làm đề qua lớp: mọi lần nộp tính trần lượt gọi mô hình theo người gửi tự luyện.
    let sender = request_sender(&state, &headers, false, connect.map(|c| c.0));
    let (passages, questions) = exam_content(&state, id).await?;
    let rows: Vec<QuestionRow> = questions.iter().map(|(_, q)| q.clone()).collect();
    match_answers(&rows, &input.answers)?;

    let mut graded = Vec::new();
    let mut extra: BTreeMap<i16, (Uuid, Option<bool>, Option<ChamY>, Vec<String>)> = BTreeMap::new();
    let mut huong_dan = Vec::new();
    for part in &e.template.cau {
        let Some((_, q)) = questions.iter().find(|(so, _)| *so == part.so) else { continue };
        let Some((_, p)) = passages.iter().find(|(so, _)| *so == part.van_ban) else { continue };
        let (ty_le, evidence_ok, cham_y, feedback) = match input.answers.iter().find(|a| a.question_id == q.id) {
            Some(a) => {
                let r = grade_answer(&state, &sender, p, &p.sentences(), q, a).await?;
                (r.score, r.evidence_ok, r.cham_y, r.feedback)
            }
            None => (0.0, None, None, Vec::new()),
        };
        graded.push(PartGrade { so: part.so, ty_le: ty_le as f64 });
        extra.insert(part.so, (q.id, evidence_ok, cham_y, feedback));
        if e.is_bank() {
            let mut g = e.guide(q);
            g["question_id"] = json!(q.id);
            g["so"] = json!(part.so);
            huong_dan.push(g);
        }
    }
    let s = mock::score(&e.template, &graded);
    let limit = i64::from(e.template.thoi_gian_phut) * 60 + 120;
    let raw = input.elapsed_seconds.unwrap_or(0);
    let cau: Vec<Value> = s
        .cau
        .iter()
        .filter_map(|c| {
            let (qid, evidence_ok, cham_y, feedback) = extra.get(&c.so)?;
            Some(json!({
                "so": c.so, "question_id": qid, "muc": c.muc, "diem_toi_da": mock::from_hundredths(c.toi_da),
                "diem": mock::from_hundredths(c.dat), "evidence_ok": evidence_ok, "cham_y": cham_y, "feedback": feedback,
            }))
        })
        .collect();
    let mut out = json!({
        "lan": "dau",
        "tong": mock::from_hundredths(s.tong),
        "thang": mock::from_hundredths(s.thang),
        "theo_muc": s.theo_muc.iter().map(|l| json!({ "muc": l.muc, "diem": mock::from_hundredths(l.dat), "toi_da": mock::from_hundredths(l.toi_da) })).collect::<Vec<_>>(),
        "cau": cau,
        "elapsed_seconds": raw.clamp(0, limit),
        "timed_out": input.timed_out || raw > limit,
        "submission_id": Value::Null,
    });
    if e.is_bank() {
        out["huong_dan"] = json!(huong_dan);
    }
    Ok(Json(out))
}
