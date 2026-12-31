//! Gợi ý ba bậc cho câu chờ sửa (change `add-revise-loop`, design D7, spec `practice/hints`).
//!
//! `POST /api/questions/:id/hint` với `{lan_lam, level, draft?}`:
//! - bậc 1: đoạn (khổ) chứa câu căn cứ đầu tiên, không có số câu;
//! - bậc 2 (chỉ trả lời ngắn): một câu hỏi gợi mở nhắm vào ý còn thiếu. Mô hình soạn khi dùng được,
//!   câu mô hình lộ từ khoá ý thiếu, thiếu dấu hỏi hoặc quá dài thì thay bằng gợi ý soạn sẵn;
//! - bậc 3: số các câu căn cứ, để giao diện tô kiểu gợi ý.
//!
//! Không bậc nào trả đáp án, giải thích hay nội dung ý rubric. Bản nháp không được lưu hay ghi
//! nhật ký. Bài giao chỉ ghi bậc cao nhất đã xem (`submission_answers.hint_level`).

use super::*;

use crate::model_budget::{self, Caller, Sender};

/// Độ dài tối đa (ký tự) của câu gợi mở mô hình soạn.
const MAX_HINT_CHARS: usize = 200;
/// Độ dài tối đa (ký tự) của bản nháp gửi kèm.
const MAX_DRAFT_CHARS: usize = 2000;
const HINT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(8);
const GENERIC_HINT: &str = "Em thử thêm một dẫn chứng từ văn bản.";

#[derive(Deserialize)]
pub(super) struct HintIn {
    #[serde(default)]
    lan_lam: Option<String>,
    level: u8,
    #[serde(default)]
    draft: Option<String>,
}

/// Câu của đề đang được giao cho lớp mà em chưa nộp lần đầu thì không có gợi ý (T31): 403, kiểm
/// trước mã lần làm nên đúng cả khi yêu cầu không kèm mã.
async fn precheck(state: &AppState, exam: Option<Uuid>, member: Option<&Member>) -> Result<(), ApiError> {
    let (Some(exam), Some(m)) = (exam, member) else { return Ok(()) };
    // Em đang chờ xác nhận phiếu không bao giờ có bài nộp được lưu; mã lần làm đủ chặn gợi ý sớm.
    if !state.consent.may_store(&state.pool, m.id).await? {
        return Ok(());
    }
    let waiting: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM assignments a WHERE a.class_id = $1 AND a.exam_id = $2
            AND NOT EXISTS (SELECT 1 FROM submissions s WHERE s.assignment_id = a.id AND s.member_id = $3))",
    )
    .bind(m.class_id)
    .bind(exam)
    .bind(m.id)
    .fetch_one(&state.pool)
    .await?;
    if waiting {
        return Err(ApiError(StatusCode::FORBIDDEN, "Em nộp đề lần đầu rồi mới xem được gợi ý.".into()));
    }
    Ok(())
}

pub(super) async fn load_question(state: &AppState, id: Uuid) -> Result<QuestionRow, ApiError> {
    sqlx::query_as::<_, QuestionRow>(&format!("SELECT {QUESTION_COLS} FROM questions WHERE id = $1 AND status = 'approved'"))
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("Không tìm thấy câu hỏi."))
}

pub(super) async fn hint(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    connect: Option<axum::extract::ConnectInfo<std::net::SocketAddr>>,
    headers: HeaderMap,
    Json(input): Json<HintIn>,
) -> ApiResult<Value> {
    // (1) câu hỏi, (2) móc chặn của T31, (3) mã lần làm, (4) câu đang chờ sửa, (5) theo bậc.
    let q = load_question(&state, id).await?;
    let member = request_member(&state, &headers).await?;
    let exam: Option<Uuid> = sqlx::query_scalar("SELECT exam_id FROM questions WHERE id = $1").bind(q.id).fetch_one(&state.pool).await?;
    precheck(&state, exam, member.as_ref()).await?;
    let attempt = open_attempt(&state, input.lan_lam.as_deref(), exam.unwrap_or(q.passage_id), member.as_ref()).await?;
    let st = attempt.question(q.id).ok_or_else(|| ApiError::bad("Câu hỏi không có trong lần làm này."))?;
    if state.spent.is_spent(&attempt, q.id, chrono::Utc::now().timestamp()) {
        return Err(ApiError::conflict("Câu này đã chốt, không còn gợi ý."));
    }
    match st.t {
        TrangThai::ChoSua => {}
        TrangThai::Chot => return Err(ApiError::bad("Câu này đã đúng ngay lần đầu, không cần gợi ý.")),
        TrangThai::DaSua | TrangThai::BoSua => return Err(ApiError::conflict("Câu này đã chốt, không còn gợi ý.")),
    }
    let p = load_passage(&state, q.passage_id).await?;
    // Văn bản riêng đã thôi giao cho lớp thì gợi ý cũng đóng, như đường chấm và đường sửa.
    passage_access(&state, &headers, &p).await?;
    let sentences = p.sentences();
    let evidence = q.evidence_indices(&sentences);

    let out = match input.level {
        1 => {
            let doan = evidence.first().and_then(|i| sentences.get(*i)).map(|s| s.para);
            let cau_hoi = if doan.is_none() { Some("Câu này không gắn với một đoạn riêng: em đọc lại cả bài nhé.".to_string()) } else { None };
            json!({ "level": 1, "doan": doan, "cau_hoi": cau_hoi, "can_cu": null, "cach_goi_y": "rule", "du_phong": null })
        }
        2 => {
            if q.kind == "mcq" {
                return Err(ApiError::bad("Câu trắc nghiệm không có gợi ý bậc 2."));
            }
            let draft = input.draft.as_deref().unwrap_or("").trim();
            if draft.chars().count() > MAX_DRAFT_CHARS {
                return Err(ApiError::bad("Bản nháp dài quá."));
            }
            let sender = request_sender(&state, &headers, member.is_some(), connect.map(|c| c.0));
            let (cau_hoi, cach, du_phong) = level_two(&state, &sender, &p, &q, st, draft).await;
            json!({ "level": 2, "doan": null, "cau_hoi": cau_hoi, "can_cu": null, "cach_goi_y": cach, "du_phong": du_phong })
        }
        3 => {
            if evidence.is_empty() {
                return Err(ApiError::not_found("Câu này không gắn căn cứ."));
            }
            json!({ "level": 3, "doan": null, "cau_hoi": null, "can_cu": evidence, "cach_goi_y": "rule", "du_phong": null })
        }
        _ => return Err(ApiError::bad("Bậc gợi ý phải là 1, 2 hoặc 3.")),
    };

    if let Some(sid) = attempt.s {
        sqlx::query("UPDATE submission_answers SET hint_level = GREATEST(hint_level, $3) WHERE submission_id = $1 AND question_id = $2")
            .bind(sid)
            .bind(q.id)
            .bind(i16::from(input.level))
            .execute(&state.pool)
            .await?;
    }
    if let Some(m) = &member {
        crate::consent::record_event(&state.pool, m.id, "xem_goi_y", Some(q.passage_id)).await;
    }
    Ok(Json(out))
}

/// Ý còn thiếu: ý chưa đạt ở lần đầu (`y` trong mã) mà bản nháp hiện tại vẫn chưa khớp từ khoá.
fn missing_points<'a>(rubric: &'a [RubricPoint], first: Option<&[bool]>, draft: &str) -> Vec<&'a RubricPoint> {
    let now = grading::rule_items(draft, rubric);
    rubric
        .iter()
        .enumerate()
        .filter(|(i, _)| {
            let first_missing = first.and_then(|y| y.get(*i)).is_none_or(|dat| !dat);
            let draft_has = now.items.get(*i).is_some_and(|v| v.dat);
            first_missing && !draft_has
        })
        .map(|(_, p)| p)
        .collect()
}

/// Câu mô hình soạn có dùng được không (spec "Không bậc nào đưa đáp án").
fn acceptable(text: &str, missing: &[&RubricPoint]) -> bool {
    let t = text.trim();
    !t.is_empty() && t.contains('?') && t.chars().count() <= MAX_HINT_CHARS && !grading::leaks_missing(t, missing)
}

/// Lời nhắc bậc 2. `TỪ KHÔNG ĐƯỢC DÙNG` là từ khoá chấm của ý cần gợi mở (nội dung đề, không có dữ
/// liệu học sinh): mô hình hay chép lại chúng từ văn bản, và câu chứa chúng sẽ bị bộ lọc loại.
fn hint_prompt(question: &str, point: &RubricPoint, draft: &str, body: &str) -> String {
    format!(
        "CÂU HỎI: {question}\n\nÝ CẦN GỢI MỞ: {}\n\nTỪ KHÔNG ĐƯỢC DÙNG: {}\n\nBẢN NHÁP:\n{draft}\n\nVĂN BẢN:\n{body}",
        point.y,
        point.tu_khoa.join("; ")
    )
}

/// Bậc 2: (câu hỏi, cách tạo, lý do dự phòng).
async fn level_two(state: &AppState, sender: &Sender, p: &PassageRow, q: &QuestionRow, st: &QuestionState, draft: &str) -> (String, &'static str, Option<Fallback>) {
    let rubric = q.rubric();
    let missing = missing_points(&rubric, st.y.as_deref(), draft);
    let Some(first) = missing.first() else {
        return (GENERIC_HINT.to_string(), "rule", None);
    };
    let ready = if first.goi_y.trim().is_empty() { GENERIC_HINT.to_string() } else { first.goi_y.clone() };
    if draft.is_empty() {
        return (ready, "rule", None);
    }
    let prompt = hint_prompt(&q.prompt, first, draft, &p.body);
    match model_budget::call(state, &Caller::Student(sender.clone()), Task::Hint, &prompt, Some(HINT_TIMEOUT)).await {
        Ok(done) if acceptable(&done.text, &missing) => (done.text.trim().to_string(), "model", None),
        Ok(done) => {
            // Chỉ ghi lý do loại, không ghi câu mô hình trả (có thể nhắc lại bản nháp).
            let t = done.text.trim();
            tracing::info!(
                co_dau_hoi = t.contains('?'),
                so_ky_tu = t.chars().count(),
                lo_y = grading::leaks_missing(t, &missing),
                "gợi ý mô hình bị loại, dùng gợi ý soạn sẵn"
            );
            (ready, "rule", None)
        }
        // AI tắt hoặc chưa cấu hình: gợi ý soạn sẵn là đường bình thường, không phải dự phòng.
        Err(model_budget::ModelCallError::Disabled | model_budget::ModelCallError::NotConfigured) => (ready, "rule", None),
        Err(error) => (ready, "rule", Some(error.fallback())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(y: &str, k: &[&str], g: &str) -> RubricPoint {
        serde_json::from_value(json!({ "y": y, "tu_khoa": k, "goi_y": g })).unwrap()
    }

    #[test]
    fn y_thieu_la_y_lan_dau_chua_dat_va_ban_nhap_chua_co() {
        let r = vec![point("Âm thanh", &["âm thanh", "tiếng"], "g1"), point("Hy sinh", &["hy sinh"], "g2")];
        assert_eq!(missing_points(&r, Some(&[false, false]), "").len(), 2);
        assert_eq!(missing_points(&r, Some(&[true, false]), "").iter().map(|p| p.goi_y.as_str()).collect::<Vec<_>>(), ["g2"]);
        // Bản nháp đã thêm ý 1: chỉ còn ý 2.
        assert_eq!(missing_points(&r, Some(&[false, false]), "có tiếng chim").iter().map(|p| p.goi_y.as_str()).collect::<Vec<_>>(), ["g2"]);
    }

    #[test]
    fn cau_mo_hinh_lo_tu_khoa_thieu_dau_hoi_hoac_qua_dai_bi_loai() {
        let r = [point("Người mẹ hy sinh", &["hy sinh"], "g")];
        let missing: Vec<&RubricPoint> = r.iter().collect();
        assert!(!acceptable("Mẹ đã hy sinh điều gì cho em?", &missing));
        assert!(!acceptable("Me da hy sinh dieu gi cho em?", &missing));
        assert!(!acceptable("Em đọc lại đoạn hai.", &missing));
        assert!(!acceptable(&format!("{}?", "a ".repeat(120)), &missing));
        assert!(acceptable("Mẹ đã làm gì khi em ốm?", &missing));
    }
}
