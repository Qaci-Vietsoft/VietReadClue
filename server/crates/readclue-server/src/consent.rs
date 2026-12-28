//! Đồng ý của phụ huynh và xoá dữ liệu học sinh (T29, T14; change `prepare-pilot`).
//!
//! Trên bản thật, học sinh vào lớp ở trạng thái chờ: máy chủ vẫn chấm nhưng không lưu gì cho tới khi
//! giáo viên xác nhận đã có phiếu của phụ huynh. Xác nhận chỉ bật khi người vận hành đặt phiên bản
//! chính sách đã duyệt (`READCLUE_POLICY_VERSION`, `READCLUE_POLICY_APPROVED_ON`).

use chrono::NaiveDate;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

/// Chính sách quyền riêng tư đã được duyệt.
#[derive(Debug, Clone, PartialEq)]
pub struct Policy {
    pub version: String,
    pub approved_on: NaiveDate,
}

#[derive(Debug, Clone, Default)]
pub struct Consent {
    /// Bật cổng đồng ý. Máy chủ thật luôn bật, trừ chế độ dữ liệu giả lập (không có học sinh thật).
    pub enforce: bool,
    pub policy: Option<Policy>,
}

impl Consent {
    /// Đọc biến môi trường. Thiếu một trong hai biến, hoặc ngày sai dạng, thì coi như chưa duyệt.
    pub fn from_env(demo: bool) -> Self {
        let var = |k: &str| std::env::var(k).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        Self { enforce: !demo, policy: parse_policy(var("READCLUE_POLICY_VERSION"), var("READCLUE_POLICY_APPROVED_ON")) }
    }

    /// Được lưu bài của học sinh này không.
    pub async fn may_store(&self, pool: &PgPool, member: Uuid) -> Result<bool, sqlx::Error> {
        if !self.enforce {
            return Ok(true);
        }
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM consent_records WHERE member_id = $1)").bind(member).fetch_one(pool).await
    }
}

fn parse_policy(version: Option<String>, approved_on: Option<String>) -> Option<Policy> {
    Some(Policy { version: version?, approved_on: approved_on?.parse().ok()? })
}

/// Xoá một học sinh cùng mọi dữ liệu: sự kiện theo mã giả (không có khoá ngoại), rồi hàng thành viên
/// (cascade bài làm, báo cáo, hồ sơ đồng ý, bảng nối, lời mời giá). Nhật ký không ghi biệt danh.
/// Trả `false` khi học sinh không thuộc lớp.
pub async fn erase_member(tx: &mut PgConnection, class_id: Uuid, member: Uuid, kind: &str) -> Result<bool, sqlx::Error> {
    sqlx::query("DELETE FROM events WHERE pseudo_id IN (SELECT pm.pseudo_id FROM pilot_members pm JOIN class_members m ON m.id = pm.member_id WHERE m.id = $1 AND m.class_id = $2)")
        .bind(member)
        .bind(class_id)
        .execute(&mut *tx)
        .await?;
    // Yêu cầu xoá của phụ huynh cho em này coi như đã xử lý.
    sqlx::query("DELETE FROM deletion_requests r USING class_members m WHERE m.id = $1 AND m.class_id = $2 AND r.class_id = $2 AND r.nickname = m.nickname")
        .bind(member)
        .bind(class_id)
        .execute(&mut *tx)
        .await?;
    let done = sqlx::query("DELETE FROM class_members WHERE id = $1 AND class_id = $2").bind(member).bind(class_id).execute(&mut *tx).await?;
    if done.rows_affected() == 0 {
        return Ok(false);
    }
    sqlx::query("INSERT INTO deletion_log (class_id, kind) VALUES ($1, $2)").bind(class_id).bind(kind).execute(&mut *tx).await?;
    Ok(true)
}

/// Xoá học sinh chờ xác nhận quá hạn 7 ngày. Chỉ chạy khi chính sách đã duyệt được ít nhất 7 ngày
/// (trước đó giáo viên chưa có đủ thời gian xác nhận), và không bao giờ tự xoá em đã có bài lưu:
/// lớp có từ trước khi bật cổng này do giáo viên quyết định.
pub async fn purge_expired(pool: &PgPool, consent: &Consent) -> Result<usize, sqlx::Error> {
    let Some(policy) = consent.policy.as_ref().filter(|_| consent.enforce) else { return Ok(0) };
    let expired: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT m.id, m.class_id FROM class_members m
         WHERE m.consent_due_at < now() AND $1::date + 7 <= current_date
           AND NOT EXISTS (SELECT 1 FROM consent_records c WHERE c.member_id = m.id)
           AND NOT EXISTS (SELECT 1 FROM submissions s WHERE s.member_id = m.id)",
    )
    .bind(policy.approved_on)
    .fetch_all(pool)
    .await?;
    for (member, class) in &expired {
        let mut tx = pool.begin().await?;
        erase_member(&mut tx, *class, *member, "het_han_cho").await?;
        tx.commit().await?;
    }
    Ok(expired.len())
}

/// Ghi một sự kiện ẩn danh; học sinh ngoài lớp thử nghiệm (không có mã giả) thì không ghi gì. Lỗi ghi
/// chỉ vào nhật ký: số liệu đo không được làm hỏng bài nộp của học sinh.
pub async fn record_event(pool: &PgPool, member: Uuid, kind: &str, ref_id: Option<Uuid>) {
    let done = sqlx::query("INSERT INTO events (pseudo_id, nhom, kind, ref_id) SELECT pseudo_id, nhom, $2, $3 FROM pilot_members WHERE member_id = $1")
        .bind(member)
        .bind(kind)
        .bind(ref_id)
        .execute(pool)
        .await;
    if let Err(error) = done {
        tracing::warn!(%error, kind, "không ghi được sự kiện thử nghiệm");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chinh_sach_can_du_phien_ban_va_ngay_duyet() {
        let s = |v: &str| Some(v.to_string());
        assert!(parse_policy(s("2027-01-v1"), s("2027-01-05")).is_some());
        assert_eq!(parse_policy(s("2027-01-v1"), None), None);
        assert_eq!(parse_policy(None, s("2027-01-05")), None);
        assert_eq!(parse_policy(s("v1"), s("05/01/2027")), None);
    }
}
