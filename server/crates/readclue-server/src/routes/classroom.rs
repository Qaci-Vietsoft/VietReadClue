//! Học sinh vào lớp, giáo viên tạo lớp, giao bài, xem bảng điểm, xoá học sinh, đổi mã lớp.
//!
//! Mọi đường giáo viên đi qua [`owned`]: phiên tài khoản hợp lệ (`current_teacher`, không có thì
//! 401, máy chủ chưa bật đăng nhập thì 503) và lớp thuộc giáo viên đó (`owned_class`, lớp của
//! người khác trả 404 như lớp không tồn tại). Khoá giáo viên cũ chỉ còn dùng để nhận lớp.

use std::net::SocketAddr;

use axum::extract::ConnectInfo;
use axum::http::StatusCode;

use super::*;
use crate::auth::{current_teacher, owned_class, ClassRow, Teacher};
use crate::limits::{client_ip, too_many};

// ---------- Học sinh trong lớp ----------

#[derive(Deserialize)]
pub(super) struct JoinIn {
    code: String,
    nickname: String,
    parent_consent: bool,
}

pub(super) async fn join_class(
    State(state): State<AppState>,
    peer: Option<ConnectInfo<SocketAddr>>,
    headers: HeaderMap,
    Json(j): Json<JoinIn>,
) -> ApiResult<Value> {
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
    let (class_id, class_name) = class_by_code(&state, &client_ip(&headers, peer.map(|c| c.0)), &j.code).await?;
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

const NO_CLASS: &str = "Không có lớp nào mang mã này.";

/// Lớp mang mã `code` (không phân biệt hoa thường). Mã không có được đếm theo IP; quá 30 lần
/// trượt mỗi phút thì IP đó bị chặn tra mã và vào lớp tới hết phút (chống dò tên lớp).
pub(super) async fn class_by_code(state: &AppState, ip: &str, code: &str) -> Result<(Uuid, String), ApiError> {
    let limiter = &state.limits.class_code;
    if limiter.exhausted(ip) {
        return Err(too_many());
    }
    let class: Option<(Uuid, String)> =
        sqlx::query_as("SELECT id, name FROM classes WHERE code = $1").bind(code.trim().to_uppercase()).fetch_optional(&state.pool).await?;
    class.ok_or_else(|| {
        limiter.record(ip);
        ApiError::not_found(NO_CLASS)
    })
}

#[derive(Deserialize)]
pub(super) struct LookupQuery {
    code: String,
}

/// Trang vào lớp bằng link tra mã để hiện tên lớp. Chỉ trả tên: không giáo viên, không học sinh.
pub(super) async fn lookup_class(
    State(state): State<AppState>,
    peer: Option<ConnectInfo<SocketAddr>>,
    headers: HeaderMap,
    Query(q): Query<LookupQuery>,
) -> ApiResult<Value> {
    let (_, name) = class_by_code(&state, &client_ip(&headers, peer.map(|c| c.0)), &q.code).await?;
    Ok(Json(json!({ "name": name })))
}

pub(super) async fn me(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Value> {
    let token = headers.get("x-member-token").and_then(|v| v.to_str().ok()).ok_or_else(ApiError::unauthorized)?;
    let m = member_by_token(&state, token).await?;
    let class_name: String = sqlx::query_scalar("SELECT name FROM classes WHERE id = $1").bind(m.class_id).fetch_one(&state.pool).await?;
    let rows: Vec<(Uuid, Uuid, String, String, i16, Option<DateTime<Utc>>, Option<f32>, Option<Uuid>, Option<f64>)> = sqlx::query_as(
        "SELECT a.id, p.id, coalesce(e.title, p.title), p.genre, p.level, a.due_at,
                (SELECT max(ss.score) FROM submissions s JOIN effective_submission_scores ss ON ss.submission_id = s.id
                 WHERE s.assignment_id = a.id AND s.member_id = $2),
                a.exam_id, t.total_points::float8
         FROM assignments a JOIN passages p ON p.id = a.passage_id
         LEFT JOIN exams e ON e.id = a.exam_id LEFT JOIN exam_templates t ON t.id = e.template_id
         WHERE a.class_id = $1 ORDER BY a.created_at DESC",
    )
    .bind(m.class_id)
    .bind(m.id)
    .fetch_all(&state.pool)
    .await?;
    let mut assignments: Vec<Value> = rows
        .into_iter()
        .map(|(id, pid, title, genre, level, due, best, exam, thang)| {
            json!({ "id": id, "passage_id": pid, "title": title, "genre": genre, "level": level, "due_at": due, "best_score": best, "exam_id": exam, "thang": thang })
        })
        .collect();
    let stored = state.consent.may_store(&state.pool, m.id).await?;
    let due: Option<DateTime<Utc>> = if stored { None } else { Some(sqlx::query_scalar("SELECT consent_due_at FROM class_members WHERE id = $1").bind(m.id).fetch_one(&state.pool).await?) };
    let pilot = super::pilot::pilot_student(&state, m.id).await?.map(|p| super::pilot::split_assignments(&p, &mut assignments));
    Ok(Json(json!({
        "nickname": m.nickname, "class_name": class_name, "assignments": assignments,
        // Chưa có phiếu của phụ huynh: bài vẫn được chấm nhưng chưa lưu.
        "cho_xac_nhan": !stored, "han_xac_nhan": due, "pilot": pilot,
    })))
}

// ---------- Giáo viên ----------

/// Giáo viên đang đăng nhập và lớp `class_id` của giáo viên đó.
pub(super) async fn owned(state: &AppState, headers: &HeaderMap, class_id: Uuid) -> Result<(Teacher, ClassRow), ApiError> {
    let teacher = current_teacher(state, headers).await?;
    let class = owned_class(state, &teacher, class_id).await?;
    Ok((teacher, class))
}

#[derive(Deserialize)]
pub(super) struct ClassIn {
    name: String,
}

/// Danh sách lớp của giáo viên đang đăng nhập: tên, mã, sĩ số, số bài giao. Không có lớp của
/// giáo viên khác, cũng không có lớp cũ còn mở bằng khoá (chưa được nhận về tài khoản).
/// Quản trị thấy mọi lớp đã có chủ; `mine` cho biết lớp nào của chính mình.
pub(super) async fn list_owned_classes(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Value> {
    let teacher = current_teacher(&state, &headers).await?;
    let rows: Vec<(Uuid, String, String, i64, i64, bool)> = sqlx::query_as(
        "SELECT c.id, c.name, c.code,
                (SELECT count(*) FROM class_members m WHERE m.class_id = c.id),
                (SELECT count(*) FROM assignments a WHERE a.class_id = c.id),
                c.teacher_id = $1
         FROM classes c WHERE c.teacher_id = $1 OR ($2 AND c.teacher_id IS NOT NULL)
         ORDER BY c.teacher_id = $1 DESC, c.created_at, c.name",
    )
    .bind(teacher.id)
    .bind(teacher.is_admin)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!(rows
        .into_iter()
        .map(|(id, name, code, members, assignments, mine)| json!({"id": id, "name": name, "code": code, "member_count": members, "assignment_count": assignments, "mine": mine}))
        .collect::<Vec<_>>())))
}

/// Tạo lớp thuộc tài khoản giáo viên đang đăng nhập; lớp này không có khoá giáo viên.
pub(super) async fn create_owned_class(State(state): State<AppState>, headers: HeaderMap, Json(c): Json<ClassIn>) -> ApiResult<Value> {
    let teacher = current_teacher(&state, &headers).await?;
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

#[derive(Deserialize)]
pub(super) struct ClaimIn {
    teacher_key: String,
}

const CLAIM_REFUSED: &str = "Khoá không đúng hoặc lớp đã được nhận.";

/// Nhận lớp tạo bằng khoá giáo viên cũ về tài khoản (design D6): một câu lệnh nguyên tử gắn chủ
/// và xoá khoá, nên hai giáo viên nhận cùng lúc chỉ một người thắng và khoá hết hiệu lực ngay.
/// Khoá sai hay lớp đã có chủ trả cùng một lời báo. Tối đa 10 lần thử mỗi phút mỗi giáo viên.
pub(super) async fn claim_class(State(state): State<AppState>, headers: HeaderMap, Json(c): Json<ClaimIn>) -> ApiResult<Value> {
    let teacher = current_teacher(&state, &headers).await?;
    if !state.limits.claim.allow(&teacher.id.to_string()) {
        return Err(too_many());
    }
    let claimed: Option<(Uuid, String, String)> = sqlx::query_as(
        "UPDATE classes SET teacher_id = $1, teacher_key_hash = NULL
         WHERE teacher_key_hash = $2 AND teacher_id IS NULL RETURNING id, name, code",
    )
    .bind(teacher.id)
    .bind(hash_token(&c.teacher_key))
    .fetch_optional(&state.pool)
    .await?;
    let (id, name, code) = claimed.ok_or_else(|| ApiError::bad(CLAIM_REFUSED))?;
    Ok(Json(json!({ "id": id, "name": name, "code": code })))
}

/// Đường theo khoá giáo viên cũ đã bỏ. Không có phiên thì 401 (503 nếu chưa bật đăng nhập), có
/// phiên thì 404: khoá cũ không bao giờ mở được lớp nữa.
pub(super) async fn retired_teacher_route(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Value> {
    current_teacher(&state, &headers).await?;
    Err(ApiError::not_found("Trang giáo viên đã đổi sang tài khoản, tải lại trang."))
}

/// Chi tiết lớp: học sinh (kèm số bài đã nộp, để hộp xác nhận xoá nêu được) và bài giao.
pub(super) async fn class_detail(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>) -> ApiResult<Value> {
    let (_, class) = owned(&state, &headers, id).await?;
    let members: Vec<(Uuid, String, DateTime<Utc>, i64, DateTime<Utc>, Option<DateTime<Utc>>, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT m.id, m.nickname, m.joined_at, (SELECT count(*) FROM submissions s WHERE s.member_id = m.id),
                m.consent_due_at, r.confirmed_at, r.form_kind, r.report_channel
         FROM class_members m LEFT JOIN consent_records r ON r.member_id = m.id WHERE m.class_id = $1 ORDER BY m.nickname",
    )
    .bind(class.id)
    .fetch_all(&state.pool)
    .await?;
    // `review_minutes`: phút từ bài nộp đầu tiên đến lúc giáo viên bấm "Duyệt xong" (chỉ số E1).
    let assignments: Vec<(Uuid, Uuid, String, String, i16, Option<DateTime<Utc>>, i64, Option<DateTime<Utc>>, Option<i64>, Option<Uuid>)> = sqlx::query_as(
        "SELECT a.id, p.id, coalesce(e.title, p.title), p.genre, p.level, a.due_at,
                (SELECT count(DISTINCT s.member_id) FROM submissions s WHERE s.assignment_id = a.id),
                a.reviewed_at,
                (SELECT round(extract(epoch FROM a.reviewed_at - min(s.created_at)) / 60)::bigint FROM submissions s WHERE s.assignment_id = a.id),
                a.exam_id
         FROM assignments a JOIN passages p ON p.id = a.passage_id LEFT JOIN exams e ON e.id = a.exam_id WHERE a.class_id = $1 ORDER BY a.created_at DESC",
    )
    .bind(class.id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!({
        "id": class.id, "name": class.name, "code": class.code,
        "members": members.into_iter().map(|(id, n, j, s, due, at, form, channel)| json!({
            "id": id, "nickname": n, "joined_at": j, "submission_count": s, "confirmed_at": at, "consent_due_at": due, "form_kind": form, "report_channel": channel,
        })).collect::<Vec<_>>(),
        "assignments": assignments.into_iter().map(|(id, pid, t, g, l, d, n, r, m, x)| json!({"id": id, "passage_id": pid, "title": t, "genre": g, "level": l, "due_at": d, "submitted": n, "reviewed_at": r, "review_minutes": m, "exam_id": x})).collect::<Vec<_>>(),
        "dong_y": super::consent::class_consent(&state, class.id).await?,
        "pilot": super::pilot::class_pilot(&state, class.id).await?,
    })))
}

/// Đổi mã lớp (design D7): mã, link và QR cũ hết hiệu lực ngay; thẻ học sinh không đổi nên học
/// sinh đã vào lớp không bị ảnh hưởng.
pub(super) async fn rotate_code(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>) -> ApiResult<Value> {
    let (_, class) = owned(&state, &headers, id).await?;
    for _ in 0..5 {
        let code = new_class_code();
        match sqlx::query("UPDATE classes SET code = $1 WHERE id = $2").bind(&code).bind(class.id).execute(&state.pool).await {
            Ok(_) => return Ok(Json(json!({ "code": code }))),
            Err(sqlx::Error::Database(e)) if e.is_unique_violation() => continue,
            Err(e) => return Err(e.into()),
        }
    }
    Err(ApiError(StatusCode::SERVICE_UNAVAILABLE, "Không tạo được mã lớp mới, thử lại.".into()))
}

#[derive(Deserialize)]
pub(super) struct AssignIn {
    passage_id: Uuid,
    due_at: Option<DateTime<Utc>>,
}

pub(super) async fn create_assignment(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>, Json(a): Json<AssignIn>) -> ApiResult<Value> {
    let (teacher, class) = owned(&state, &headers, id).await?;
    let class_id = class.id;
    // Văn bản của đề thi thử không giao như bài luyện (giao đề qua lớp là việc riêng của đề).
    let p = load_practice_passage(&state, a.passage_id).await?;
    if let Some(owner) = p.owner_teacher_id {
        if owner != teacher.id {
            return Err(ApiError::not_found("Không tìm thấy văn bản."));
        }
        if practice_questions(&state, p.id).await?.is_empty() {
            return Err(ApiError::bad("Văn bản này chưa có câu nào được duyệt. Thầy cô duyệt ít nhất một câu rồi giao."));
        }
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO assignments (class_id, passage_id, due_at) VALUES ($1,$2,$3)
         ON CONFLICT (class_id, passage_id) DO UPDATE SET due_at = EXCLUDED.due_at RETURNING id",
    )
    .bind(class_id)
    .bind(a.passage_id)
    .bind(a.due_at)
    .fetch_one(&state.pool)
    .await?;
    if p.owner_teacher_id.is_some() {
        sqlx::query("UPDATE passages SET first_assigned_at = now() WHERE id = $1 AND first_assigned_at IS NULL").bind(p.id).execute(&state.pool).await?;
    }
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
pub(super) struct AssignExamIn {
    exam_id: Uuid,
    due_at: Option<DateTime<Utc>>,
}

/// Giao một đề thi thử cho lớp. Bài giao trỏ vào văn bản đầu của đề (văn bản này không bao giờ
/// được giao như bài luyện), nên giao lại cùng đề chỉ đổi hạn nộp.
pub(super) async fn assign_exam(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>, Json(a): Json<AssignExamIn>) -> ApiResult<Value> {
    let class_id = owned(&state, &headers, id).await?.1.id;
    let exam = super::exam::playable_exam(&state, a.exam_id).await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO assignments (class_id, passage_id, exam_id, due_at)
         SELECT $1, ep.passage_id, ep.exam_id, $3 FROM exam_passages ep WHERE ep.exam_id = $2 ORDER BY ep.slot LIMIT 1
         ON CONFLICT (class_id, passage_id) DO UPDATE SET due_at = EXCLUDED.due_at RETURNING id",
    )
    .bind(class_id)
    .bind(exam.id())
    .bind(a.due_at)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(json!({ "id": id })))
}
