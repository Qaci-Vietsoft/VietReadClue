//! Đường API của lớp thử nghiệm (T29, change `prepare-pilot`): sự kiện ẩn danh, thống kê bằng khoá
//! vận hành, mốc thời gian của giáo viên và trang đặt trước.

use super::classroom::owned;
use super::*;
use crate::auth::current_teacher;
use crate::limits::too_many;
use crate::pilot;

/// Điều kiện SQL "đề `x` là đề trước/sau của một lớp đang thử nghiệm" (ẩn khỏi danh sách đề chung).
pub(super) async fn hidden_exams(state: &AppState) -> Result<Vec<Uuid>, ApiError> {
    Ok(sqlx::query_scalar("SELECT unnest(ARRAY[exam_a, exam_b]) FROM pilot_classes WHERE ended_at IS NULL").fetch_all(&state.pool).await?)
}

#[derive(FromRow)]
pub(super) struct PilotStudent {
    pub nhom: Option<String>,
    day1: chrono::NaiveDate,
    /// Đề trước, đề sau theo thứ tự của em.
    first: Uuid,
    second: Uuid,
}

impl PilotStudent {
    pub fn owns(&self, exam: Uuid) -> bool {
        exam == self.first || exam == self.second
    }

    /// Ngày mở của một đề thử nghiệm: đề trước từ ngày 1, đề sau từ ngày 14.
    fn opens(&self, exam: Uuid) -> chrono::NaiveDate {
        self.day1 + chrono::Duration::days(if exam == self.second { pilot::POST_DAY } else { 0 })
    }

    /// Loại sự kiện khi nộp lần đầu đề này.
    pub fn kind(&self, exam: Uuid) -> &'static str {
        match exam {
            e if e == self.first => "nop_de_truoc",
            e if e == self.second => "nop_de_sau",
            _ => "nop_de_thu",
        }
    }

    /// Chặn làm đề trước ngày mở.
    pub fn check_open(&self, exam: Uuid) -> Result<(), ApiError> {
        let day = self.opens(exam);
        if self.owns(exam) && pilot::today() < day {
            return Err(ApiError(StatusCode::FORBIDDEN, format!("Đề này mở từ ngày {}.", day.format("%d/%m"))));
        }
        Ok(())
    }
}

/// Học sinh này đang ở lớp thử nghiệm chưa kết thúc.
pub(super) async fn pilot_student(state: &AppState, member: Uuid) -> Result<Option<PilotStudent>, ApiError> {
    Ok(sqlx::query_as(
        "SELECT pm.nhom, pc.day1, CASE pm.exam_order WHEN 'AB' THEN pc.exam_a ELSE pc.exam_b END AS first, CASE pm.exam_order WHEN 'AB' THEN pc.exam_b ELSE pc.exam_a END AS second
         FROM pilot_members pm JOIN class_members m ON m.id = pm.member_id JOIN pilot_classes pc ON pc.class_id = m.class_id
         WHERE pm.member_id = $1 AND pc.ended_at IS NULL",
    )
    .bind(member)
    .fetch_optional(&state.pool)
    .await?)
}

/// Phần thử nghiệm trong `/api/me`: tách hai đề khỏi danh sách bài giao; nhóm tự chọn không nhận bài.
pub(super) fn split_assignments(p: &PilotStudent, assignments: &mut Vec<Value>) -> Value {
    let part = |exam: Uuid| {
        let a = assignments.iter().find(|a| a["exam_id"] == json!(exam))?;
        Some(json!({ "assignment": a, "mo_ngay": p.opens(exam), "dang_mo": pilot::today() >= p.opens(exam) }))
    };
    let (first, second) = (part(p.first), part(p.second));
    assignments.retain(|a| p.nhom.as_deref() != Some("tu_chon") && ![json!(p.first), json!(p.second)].contains(&a["exam_id"]));
    json!({ "nhom": p.nhom, "de_truoc": first, "de_sau": second })
}

/// Tình trạng thử nghiệm của lớp cho giáo viên, kèm mốc tuần 0 của giáo viên đó.
pub(super) async fn class_pilot(state: &AppState, class: Uuid) -> Result<Value, ApiError> {
    let row: Option<(chrono::NaiveDate, bool, bool, Option<i32>, Option<i32>, Option<i32>, Option<i32>)> = sqlx::query_as(
        "SELECT pc.day1, pc.grouped_at IS NOT NULL, pc.price_open_at IS NOT NULL, t.prep_min, t.grading_min, t.class_size, t.essay_questions
         FROM pilot_classes pc JOIN classes c ON c.id = pc.class_id LEFT JOIN pilot_teachers t ON t.teacher_id = c.teacher_id
         WHERE pc.class_id = $1 AND pc.ended_at IS NULL",
    )
    .bind(class)
    .fetch_optional(&state.pool)
    .await?;
    Ok(row.map_or(Value::Null, |(day1, grouped, price, prep, grading, size, essays)| {
        json!({ "day1": day1, "da_chia_nhom": grouped, "mo_gia": price, "moc": { "prep_min": prep, "grading_min": grading, "class_size": size, "essay_questions": essays } })
    }))
}

#[derive(Deserialize)]
pub(super) struct EventIn {
    kind: String,
}

/// Học sinh lớp thử nghiệm tự luyện hoặc ôn câu sai trên máy: chỉ ghi loại sự kiện. Giờ lấy ở máy chủ.
pub(super) async fn event(State(state): State<AppState>, headers: HeaderMap, Json(e): Json<EventIn>) -> ApiResult<Value> {
    let m = request_member(&state, &headers).await?.ok_or_else(ApiError::unauthorized)?;
    if e.kind != "nop_bai_luyen" {
        return Err(ApiError::bad("Loại sự kiện không hợp lệ."));
    }
    if !state.limits.events.allow(&m.id.to_string()) {
        return Err(too_many());
    }
    crate::consent::record_event(&state.pool, m.id, &e.kind, None).await;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub(super) struct StatsQuery {
    class: Option<String>,
}

/// Số liệu thử nghiệm: chỉ mở bằng `READCLUE_PILOT_KEY`. Không trả biệt danh.
pub(super) async fn stats(State(state): State<AppState>, headers: HeaderMap, Query(q): Query<StatsQuery>) -> ApiResult<Value> {
    let expected = state.pilot_key.as_deref().ok_or_else(|| ApiError(StatusCode::FORBIDDEN, "Máy chủ chưa bật trang thống kê (READCLUE_PILOT_KEY).".into()))?;
    let given = headers.get("x-pilot-key").and_then(|v| v.to_str().ok()).unwrap_or_default();
    if hash_token(given) != hash_token(expected) {
        return Err(ApiError::unauthorized());
    }
    let classes: Vec<(Uuid, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT pc.class_id, pc.ended_at FROM pilot_classes pc JOIN classes c ON c.id = pc.class_id WHERE $1::text IS NULL OR c.code = upper(trim($1)) ORDER BY pc.day1, c.code",
    )
    .bind(&q.class)
    .fetch_all(&state.pool)
    .await?;
    let mut conn = state.pool.acquire().await?;
    let mut out = Vec::new();
    for (id, ended) in classes {
        let mut s = pilot::class_stats(&mut conn, id).await.map_err(|error| {
            tracing::error!(%error, "tính số liệu thử nghiệm");
            ApiError(StatusCode::INTERNAL_SERVER_ERROR, "Không tính được số liệu.".into())
        })?;
        s["ket_thuc"] = json!(ended);
        out.push(s);
    }
    let saved: Vec<f64> = out.iter().filter_map(|s| s["e1"]["tiet_kiem"].as_f64()).collect();
    Ok(Json(json!({ "lop": out, "tiet_kiem_trung_vi": pilot::median(saved) })))
}

#[derive(Deserialize)]
pub(super) struct BaselineIn {
    prep_min: i32,
    grading_min: i32,
    class_size: i32,
    essay_questions: i32,
}

/// Mốc tuần 0 của giáo viên lớp thử nghiệm (phút soạn và giao, phút chấm và trả bài).
pub(super) async fn baseline(State(state): State<AppState>, headers: HeaderMap, Json(b): Json<BaselineIn>) -> ApiResult<Value> {
    let teacher = current_teacher(&state, &headers).await?;
    if [b.prep_min, b.grading_min, b.class_size, b.essay_questions].iter().any(|v| !(0..=10_000).contains(v)) {
        return Err(ApiError::bad("Số phút, sĩ số và số câu cần từ 0 trở lên."));
    }
    let done = sqlx::query("UPDATE pilot_teachers SET prep_min = $2, grading_min = $3, class_size = $4, essay_questions = $5 WHERE teacher_id = $1")
        .bind(teacher.id)
        .bind(b.prep_min)
        .bind(b.grading_min)
        .bind(b.class_size)
        .bind(b.essay_questions)
        .execute(&state.pool)
        .await?;
    if done.rows_affected() == 0 {
        return Err(ApiError::not_found("Thầy cô chưa có lớp thử nghiệm."));
    }
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub(super) struct AdjustIn {
    wait_min: i32,
    outside_min: i32,
}

/// Điều chỉnh phút chấm của một bài giao: trừ thời gian chờ, cộng việc làm ngoài ứng dụng.
pub(super) async fn time_adjust(State(state): State<AppState>, headers: HeaderMap, Path((class, id)): Path<(Uuid, Uuid)>, Json(a): Json<AdjustIn>) -> ApiResult<Value> {
    let class = owned(&state, &headers, class).await?.1;
    super::attention::class_assignment(&state, class.id, id).await?;
    if [a.wait_min, a.outside_min].iter().any(|v| !(0..=100_000).contains(v)) {
        return Err(ApiError::bad("Số phút cần từ 0 trở lên."));
    }
    sqlx::query("INSERT INTO teacher_time_adjust (assignment_id, wait_min, outside_min) VALUES ($1,$2,$3) ON CONFLICT (assignment_id) DO UPDATE SET wait_min = $2, outside_min = $3")
        .bind(id)
        .bind(a.wait_min)
        .bind(a.outside_min)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "ok": true })))
}

// ---------- Đặt trước ----------

const NO_OFFER: &str = "Liên kết không đúng hoặc đã hết hiệu lực.";

/// Phụ huynh mở liên kết: tăng lượt xem, trả lựa chọn đã ghi. Không có dữ liệu học sinh nào.
pub(super) async fn preorder_view(State(state): State<AppState>, Path(code): Path<String>) -> ApiResult<Value> {
    let row: Option<(Option<String>, bool)> = sqlx::query_as("UPDATE price_offers SET views = views + 1 WHERE code_hash = $1 RETURNING response, preordered_at IS NOT NULL")
        .bind(hash_token(&code))
        .fetch_optional(&state.pool)
        .await?;
    let (response, preordered) = row.ok_or_else(|| ApiError::not_found(NO_OFFER))?;
    Ok(Json(json!({ "gia": 79_000, "response": response, "preordered": preordered })))
}

#[derive(Deserialize)]
pub(super) struct PreorderIn {
    /// `chap_nhan` | `tu_choi` | `dat_truoc`
    chon: String,
}

/// Ghi lựa chọn cuối trong 72 giờ từ lúc gửi. Phản hồi đầu tiên sau hạn được ghi là muộn; phản hồi
/// muộn không đè lên lựa chọn đã có trong hạn.
pub(super) async fn preorder_answer(State(state): State<AppState>, Path(code): Path<String>, Json(b): Json<PreorderIn>) -> ApiResult<Value> {
    let hash = hash_token(&code);
    let sql = match b.chon.as_str() {
        "chap_nhan" | "tu_choi" => {
            "UPDATE price_offers SET response = $2, responded_at = now(), late = coalesce(now() > sent_at + interval '72 hours', false),
                preordered_at = CASE WHEN $2 = 'chap_nhan' THEN preordered_at END
             WHERE code_hash = $1 AND (response IS NULL OR late OR sent_at IS NULL OR now() <= sent_at + interval '72 hours')"
        }
        "dat_truoc" => "UPDATE price_offers SET preordered_at = coalesce(preordered_at, now()) WHERE code_hash = $1 AND response = 'chap_nhan' AND $2 <> ''",
        _ => return Err(ApiError::bad("Lựa chọn không hợp lệ.")),
    };
    sqlx::query(sql).bind(&hash).bind(&b.chon).execute(&state.pool).await?;
    let row: Option<(Option<String>, bool)> = sqlx::query_as("SELECT response, preordered_at IS NOT NULL FROM price_offers WHERE code_hash = $1").bind(&hash).fetch_optional(&state.pool).await?;
    let (response, preordered) = row.ok_or_else(|| ApiError::not_found(NO_OFFER))?;
    Ok(Json(json!({ "gia": 79_000, "response": response, "preordered": preordered })))
}
