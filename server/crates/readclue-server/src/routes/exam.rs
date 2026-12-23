//! Đề thi thử Đọc hiểu vào 10. Hiện có danh sách đề đang mở; xem đề, nộp bài và chấm theo thang
//! của đề thêm ở đây (T31-4).

use super::*;

use crate::exam::{self as mock, ExamTemplate, PlacedQuestion, TemplateRow, TEMPLATE_COLS};

/// Một đề trong kho cùng mẫu của nó và lý do chưa mở (rỗng = đang mở).
pub(super) struct ExamState {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub template: ExamTemplate,
    pub problems: Vec<mock::Problem>,
}

impl ExamState {
    fn summary(&self) -> Value {
        let t = &self.template;
        json!({
            "id": self.id, "slug": self.slug, "ten": self.title,
            "mau": {
                "code": t.code, "ten": t.ten, "tinh": t.tinh, "nam_thi": t.nam_thi, "nam_hoc": t.nam_hoc,
                "thoi_gian_phut": t.thoi_gian_phut, "tong": mock::from_hundredths(t.total()),
                "so_cau": t.cau.len(), "so_van_ban": t.van_ban.len(), "phan_viet": t.phan_viet,
            },
        })
    }
}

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
    let exams: Vec<(Uuid, String, String, Uuid)> =
        sqlx::query_as("SELECT id, slug, title, template_id FROM exams WHERE ($1::uuid IS NULL OR id = $1) ORDER BY created_at, slug")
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
        .filter_map(|(id, slug, title, template_id)| {
            let template = templates.get(&template_id)?.clone();
            let exam_slots: Vec<i16> = slots.iter().filter(|s| s.0 == id).map(|s| s.1).collect();
            let placed: Vec<PlacedQuestion> = questions
                .iter()
                .filter(|q| q.0 == id)
                .map(|(_, part, slot, skill, kind)| PlacedQuestion { exam_part: *part, van_ban: *slot, skill: skill.clone(), kind: kind.clone(), approved: true })
                .collect();
            let problems = mock::open_problems(&template, &exam_slots, &placed);
            Some(ExamState { id, slug, title, template, problems })
        })
        .collect())
}

/// Danh sách đề thi thử đang mở cho học sinh: chỉ đề đủ câu đã duyệt đúng cấu trúc của mẫu.
pub(super) async fn list_exams(State(state): State<AppState>) -> ApiResult<Vec<Value>> {
    let exams = load_exams(&state, None).await?;
    Ok(Json(exams.iter().filter(|e| e.problems.is_empty()).map(ExamState::summary).collect()))
}
