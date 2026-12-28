//! Phiếu đồng ý của phụ huynh, yêu cầu xoá dữ liệu và xoá tài khoản giáo viên (T29, T14; change
//! `prepare-pilot`). Quy tắc lưu và hàm xoá chung nằm ở [`crate::consent`].

use std::net::SocketAddr;

use axum::extract::ConnectInfo;

use super::classroom::{class_by_code, owned};
use super::*;
use crate::auth::current_teacher;
use crate::consent::erase_member;
use crate::limits::{client_ip, too_many};

/// Trang chính sách đọc phiên bản đang có hiệu lực; chưa duyệt thì `null`.
pub(super) async fn policy(State(state): State<AppState>) -> Json<Value> {
    let p = state.consent.policy.as_ref();
    Json(json!({ "version": p.map(|p| &p.version), "approved_on": p.map(|p| p.approved_on) }))
}

#[derive(Deserialize)]
pub(super) struct ConsentIn {
    form_kind: String,
    report_channel: String,
}

/// Giáo viên xác nhận đã có phiếu của phụ huynh. Bấm lại thì đổi hình thức phiếu và kênh.
pub(super) async fn confirm(State(state): State<AppState>, headers: HeaderMap, Path((class, member)): Path<(Uuid, Uuid)>, Json(c): Json<ConsentIn>) -> ApiResult<Value> {
    let (teacher, class) = owned(&state, &headers, class).await?;
    let policy = state
        .consent
        .policy
        .as_ref()
        .ok_or_else(|| ApiError(StatusCode::FORBIDDEN, "Chưa bật xác nhận phiếu: chính sách quyền riêng tư chưa được duyệt.".into()))?;
    if !["giay", "bieu_mau"].contains(&c.form_kind.as_str()) || !["zalo", "email", "giay", "khong"].contains(&c.report_channel.as_str()) {
        return Err(ApiError::bad("Chọn hình thức phiếu và kênh nhận báo cáo."));
    }
    let mut tx = state.pool.begin().await?;
    let at: Option<DateTime<Utc>> = sqlx::query_scalar(
        "INSERT INTO consent_records (member_id, confirmed_by, form_kind, report_channel, policy_version)
         SELECT id, $3, $4, $5, $6 FROM class_members WHERE id = $1 AND class_id = $2
         ON CONFLICT (member_id) DO UPDATE SET confirmed_by = EXCLUDED.confirmed_by, confirmed_at = now(), form_kind = EXCLUDED.form_kind,
            report_channel = EXCLUDED.report_channel, policy_version = EXCLUDED.policy_version
         RETURNING confirmed_at",
    )
    .bind(member)
    .bind(class.id)
    .bind(teacher.id)
    .bind(&c.form_kind)
    .bind(&c.report_channel)
    .bind(&policy.version)
    .fetch_optional(&mut *tx)
    .await?;
    let at = at.ok_or_else(|| ApiError::not_found("Không tìm thấy học sinh trong lớp."))?;
    crate::pilot::join_late(&mut tx, class.id, member).await?;
    tx.commit().await?;
    Ok(Json(json!({ "confirmed_at": at, "form_kind": c.form_kind, "report_channel": c.report_channel, "policy_version": policy.version })))
}

#[derive(Deserialize)]
pub(super) struct DeletionIn {
    code: String,
    nickname: String,
}

/// Phụ huynh yêu cầu xoá từ trang chính sách. Không xoá gì: giáo viên xác minh rồi mới xoá. Trả
/// cùng một lời dù biệt danh có hay không, để không dò được tên học sinh.
pub(super) async fn request_deletion(
    State(state): State<AppState>,
    peer: Option<ConnectInfo<SocketAddr>>,
    headers: HeaderMap,
    Json(d): Json<DeletionIn>,
) -> ApiResult<Value> {
    let ip = client_ip(&headers, peer.map(|c| c.0));
    if !state.limits.deletion.allow(&ip) {
        return Err(too_many());
    }
    let (class, _) = class_by_code(&state, &ip, &d.code).await?;
    sqlx::query("INSERT INTO deletion_requests (class_id, nickname) SELECT class_id, nickname FROM class_members WHERE class_id = $1 AND lower(nickname) = lower($2) ON CONFLICT DO NOTHING")
        .bind(class)
        .bind(d.nickname.trim())
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "ok": true })))
}

/// Bỏ một yêu cầu xoá sau khi giáo viên xác minh không phải của phụ huynh.
pub(super) async fn dismiss_request(State(state): State<AppState>, headers: HeaderMap, Path((class, id)): Path<(Uuid, Uuid)>) -> ApiResult<Value> {
    let class = owned(&state, &headers, class).await?.1;
    sqlx::query("DELETE FROM deletion_requests WHERE id = $1 AND class_id = $2").bind(id).bind(class.id).execute(&state.pool).await?;
    Ok(Json(json!({ "ok": true })))
}

/// Phần đồng ý trong chi tiết lớp: số đã xác nhận và các yêu cầu xoá đang chờ.
pub(super) async fn class_consent(state: &AppState, class: Uuid) -> Result<Value, ApiError> {
    let (confirmed, total): (i64, i64) = sqlx::query_as("SELECT count(r.member_id), count(*) FROM class_members m LEFT JOIN consent_records r ON r.member_id = m.id WHERE m.class_id = $1")
        .bind(class)
        .fetch_one(&state.pool)
        .await?;
    let requests: Vec<(Uuid, String, DateTime<Utc>, Option<Uuid>)> = sqlx::query_as(
        "SELECT r.id, r.nickname, r.created_at, m.id FROM deletion_requests r LEFT JOIN class_members m ON m.class_id = r.class_id AND m.nickname = r.nickname
         WHERE r.class_id = $1 ORDER BY r.created_at",
    )
    .bind(class)
    .fetch_all(&state.pool)
    .await?;
    Ok(json!({
        "bat_buoc": state.consent.enforce, "chinh_sach": state.consent.policy.as_ref().map(|p| &p.version), "da_xac_nhan": confirmed, "tong": total,
        "yeu_cau_xoa": requests.into_iter().map(|(id, n, at, m)| json!({ "id": id, "nickname": n, "created_at": at, "member_id": m })).collect::<Vec<_>>(),
    }))
}

async fn footprint(state: &AppState, teacher: Uuid) -> Result<(i64, i64), ApiError> {
    Ok(sqlx::query_as("SELECT count(DISTINCT c.id), count(m.id) FROM classes c LEFT JOIN class_members m ON m.class_id = c.id WHERE c.teacher_id = $1")
        .bind(teacher)
        .fetch_one(&state.pool)
        .await?)
}

/// Xem trước khi xoá tài khoản: số lớp và số học sinh sẽ bị xoá.
pub(super) async fn account_footprint(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Value> {
    let teacher = current_teacher(&state, &headers).await?;
    let (classes, students) = footprint(&state, teacher.id).await?;
    Ok(Json(json!({ "so_lop": classes, "so_hoc_sinh": students })))
}

#[derive(Deserialize)]
pub(super) struct DeleteAccountIn {
    so_lop: i64,
    so_hoc_sinh: i64,
}

/// Xoá tài khoản cùng mọi lớp, học sinh, bài làm và văn bản riêng. Con số giáo viên đã xem phải còn
/// đúng, để không xoá nhiều hơn điều đã xác nhận.
pub(super) async fn delete_account(State(state): State<AppState>, headers: HeaderMap, Json(d): Json<DeleteAccountIn>) -> ApiResult<Value> {
    let teacher = current_teacher(&state, &headers).await?;
    if footprint(&state, teacher.id).await? != (d.so_lop, d.so_hoc_sinh) {
        return Err(ApiError::conflict("Số lớp hoặc số học sinh vừa thay đổi. Thầy cô xem lại rồi xác nhận."));
    }
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "DELETE FROM events WHERE pseudo_id IN (SELECT pm.pseudo_id FROM pilot_members pm JOIN class_members m ON m.id = pm.member_id JOIN classes c ON c.id = m.class_id WHERE c.teacher_id = $1)",
    )
    .bind(teacher.id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO deletion_log (class_id, kind) SELECT id, 'xoa_gv' FROM classes WHERE teacher_id = $1").bind(teacher.id).execute(&mut *tx).await?;
    // Thứ tự theo khoá ngoại: lớp (kéo theo học sinh, bài làm), văn bản riêng, rồi tài khoản.
    for sql in ["DELETE FROM classes WHERE teacher_id = $1", "DELETE FROM passages WHERE owner_teacher_id = $1", "DELETE FROM teachers WHERE id = $1"] {
        sqlx::query(sql).bind(teacher.id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub(super) struct DeleteMemberQuery {
    #[serde(default)]
    rut_dong_y: bool,
}

/// Xoá học sinh khỏi lớp, hoặc rút đồng ý và xoá (`?rut_dong_y=true`): cùng một phép xoá, chỉ khác
/// loại ghi trong nhật ký. Trả số bài làm đã xoá.
pub(super) async fn delete_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, member)): Path<(Uuid, Uuid)>,
    Query(q): Query<DeleteMemberQuery>,
) -> ApiResult<Value> {
    let class = owned(&state, &headers, id).await?.1;
    let mut tx = state.pool.begin().await?;
    let found: Option<(String, i64)> = sqlx::query_as("SELECT nickname, (SELECT count(*) FROM submissions s WHERE s.member_id = m.id) FROM class_members m WHERE id = $1 AND class_id = $2")
        .bind(member)
        .bind(class.id)
        .fetch_optional(&mut *tx)
        .await?;
    let (nickname, submissions) = found.ok_or_else(|| ApiError::not_found("Không tìm thấy học sinh trong lớp."))?;
    erase_member(&mut tx, class.id, member, if q.rut_dong_y { "rut_dong_y" } else { "xoa_hs" }).await?;
    tx.commit().await?;
    Ok(Json(json!({ "nickname": nickname, "deleted_submissions": submissions })))
}
