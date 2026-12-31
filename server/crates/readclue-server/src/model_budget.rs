//! Trần chi phí gọi mô hình (change `add-rubric-item-grading`, design D7).
//!
//! Mọi lời gọi mô hình của máy chủ đi qua [`call`]. Thứ tự kiểm: công tắc AI (chỉ đường học
//! sinh) → giới hạn người gửi (chỉ đường học sinh) → số lời gọi đồng thời → trần ngày → gọi.
//! Bộ nhớ tạm của đường chấm (`grade_cache`) nằm trước hàm này, nên lấy lại kết quả cũ không tốn
//! lượt.
//!
//! - **Trần ngày** đếm trong bảng `llm_usage` (dùng chung cho mọi bản chạy của máy chủ), ngày
//!   tính theo giờ Việt Nam (UTC+7 cố định). Chỉ lưu ngày và số đếm.
//! - **Giới hạn người gửi** là cửa sổ trượt 60 giây trong bộ nhớ. Học sinh trong lớp tính theo
//!   thẻ (băm), người tự luyện theo IP. IP chỉ nằm trong bộ nhớ, không ghi nhật ký hay cơ sở dữ liệu.
//! - Lỗi trả về phân biệt được ([`ModelCallError`]): đường chấm đổi thành lý do dự phòng, đường
//!   không có dự phòng (soạn nháp) đổi thành HTTP có mã (`het_tran_ngay`, `qua_nhanh`, `loi_mo_hinh`).

use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::net::{IpAddr, SocketAddr};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::http::{HeaderMap, StatusCode};
use chrono::{DateTime, NaiveDate, Utc};
use llm_gateway::{Completion, GatewayError, Task};
use pii_shield::ShieldSession;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use tokio::sync::Semaphore;

use crate::grading::Fallback;
use crate::{ApiError, AppState};

/// Cửa sổ của giới hạn người gửi.
const WINDOW: Duration = Duration::from_secs(60);

/// Cấu hình trần chi phí.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetConfig {
    /// Số lời gọi mô hình tối đa mỗi ngày (giờ Việt Nam), mọi việc cộng lại. `0` = không gọi.
    pub daily_cap: u32,
    /// Số lời gọi mỗi phút cho một người gửi (chỉ đường học sinh). `0` = không gọi.
    pub per_min: u32,
    /// Số lời gọi cùng lúc tối đa; hết chỗ thì đường chấm về từ khoá ngay.
    pub concurrency: usize,
    /// Khoá cổng web (`READCLUE_PROXY_SECRET`): chỉ khi header `x-readclue-proxy` khớp khoá này
    /// mới tin IP người dùng trong `x-readclue-client-ip`.
    pub proxy_secret: Option<String>,
}

impl Default for BudgetConfig {
    fn default() -> Self {
        Self { daily_cap: 1_000, per_min: 20, concurrency: 4, proxy_secret: None }
    }
}

impl BudgetConfig {
    /// Đọc `READCLUE_LLM_DAILY_CAP`, `READCLUE_LLM_PER_MIN`, `READCLUE_LLM_CONCURRENCY`,
    /// `READCLUE_PROXY_SECRET`. Thiếu hoặc sai thì dùng mặc định.
    pub fn from_env() -> Self {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Self {
        let d = Self::default();
        let num = |name: &str| get(name).and_then(|v| v.trim().replace(['.', '_'], "").parse::<u64>().ok());
        Self {
            daily_cap: num("READCLUE_LLM_DAILY_CAP").map_or(d.daily_cap, |v| v.min(u32::MAX as u64) as u32),
            per_min: num("READCLUE_LLM_PER_MIN").map_or(d.per_min, |v| v.min(u32::MAX as u64) as u32),
            concurrency: num("READCLUE_LLM_CONCURRENCY").filter(|v| *v > 0).map_or(d.concurrency, |v| v.min(64) as usize),
            proxy_secret: get("READCLUE_PROXY_SECRET").map(|v| v.trim().to_string()).filter(|v| !v.is_empty()),
        }
    }
}

/// Ai gửi lời gọi, để tính giới hạn mỗi phút.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sender {
    /// Học sinh trong lớp: băm thẻ học sinh (không phải thẻ gốc).
    Member(String),
    /// Người tự luyện: địa chỉ IP (chỉ nằm trong bộ nhớ). `None` khi không biết địa chỉ.
    Ip(Option<IpAddr>),
}

impl Sender {
    fn key(&self) -> String {
        match self {
            Sender::Member(hash) => format!("member:{hash}"),
            Sender::Ip(Some(ip)) => format!("ip:{ip}"),
            Sender::Ip(None) => "ip:?".into(),
        }
    }
}

/// Đường gọi mô hình.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Caller {
    /// Học sinh (chấm, gợi ý): cần công tắc AI chấm và chịu giới hạn người gửi.
    Student(Sender),
    /// Học sinh hỏi cô ảo: có công tắc riêng (`READCLUE_TUTOR`, kiểm ở đường gọi), cùng giới hạn người gửi.
    Tutor(Sender),
    /// Người duyệt, giáo viên (soạn nháp): không phụ thuộc công tắc, không giới hạn theo người gửi.
    Staff,
}

/// Lỗi của một lời gọi qua [`call`].
#[derive(Debug)]
pub enum ModelCallError {
    /// AI chấm cho học sinh đang tắt (`READCLUE_AI_GRADING`).
    Disabled,
    /// Chưa cấu hình mô hình.
    NotConfigured,
    /// Đã chạm trần ngày.
    DailyCap,
    /// Người gửi vượt giới hạn mỗi phút.
    TooFast,
    /// Hết chỗ gọi đồng thời, hoặc dịch vụ mô hình tạm quá tải (429, 503).
    Busy,
    /// Mô hình lỗi hoặc quá giờ.
    Model(GatewayError),
}

impl fmt::Display for ModelCallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Disabled => write!(f, "AI chấm đang tắt"),
            Self::NotConfigured => write!(f, "chưa cấu hình mô hình"),
            Self::DailyCap => write!(f, "đã hết trần lời gọi mô hình hôm nay"),
            Self::TooFast => write!(f, "người gửi vượt giới hạn mỗi phút"),
            Self::Busy => write!(f, "mô hình đang bận"),
            // Không chép lời của nhà cung cấp (có thể chứa khoá hay địa chỉ nội bộ, T28).
            Self::Model(error) => write!(f, "{}", crate::error::model_error_kind(error)),
        }
    }
}

impl ModelCallError {
    /// Mô hình trả lời nhưng sai định dạng: cũng là `loi_mo_hinh` (spec "Phân biệt hết lượt gọi
    /// với lỗi mô hình").
    pub fn bad_format() -> Self {
        Self::Model(GatewayError::Provider(llm_gateway::ProviderError::Failed("mô hình trả sai định dạng".into())))
    }

    /// Lý do dự phòng cho đường chấm (D7). `Disabled`/`NotConfigured` không xảy ra ở đường chấm
    /// (đã kiểm trước), nếu có thì coi là mô hình lỗi.
    pub fn fallback(&self) -> Fallback {
        match self {
            Self::DailyCap => Fallback::DailyCap,
            Self::TooFast => Fallback::TooFast,
            Self::Busy => Fallback::Busy,
            Self::Disabled | Self::NotConfigured | Self::Model(_) => Fallback::ModelError,
        }
    }

    /// Lỗi HTTP cho đường không có dự phòng (D7). Lời báo không chứa văn bản đã gửi hay chi tiết
    /// của dịch vụ mô hình.
    pub fn into_api_error(self) -> ApiError {
        match self {
            Self::DailyCap => ApiError::coded(
                StatusCode::TOO_MANY_REQUESTS,
                "het_tran_ngay",
                "Hôm nay đã hết lượt gọi mô hình. Thử lại vào ngày mai.",
            ),
            Self::TooFast => ApiError::coded(StatusCode::TOO_MANY_REQUESTS, "qua_nhanh", "Gửi quá nhanh. Đợi một phút rồi thử lại."),
            Self::Busy => ApiError::coded(StatusCode::SERVICE_UNAVAILABLE, "ban", "Mô hình đang quá tải. Thử lại sau ít phút."),
            Self::Model(_) => ApiError::coded(
                StatusCode::BAD_GATEWAY,
                "loi_mo_hinh",
                "Mô hình gặp lỗi hoặc không trả lời kịp. Thử lại sau.",
            ),
            Self::NotConfigured => ApiError::unavailable("Máy chủ chưa cấu hình mô hình ngôn ngữ."),
            Self::Disabled => ApiError::unavailable("AI chấm đang tắt."),
        }
    }
}

/// Trần chi phí của một máy chủ: cấu hình, chỗ gọi đồng thời và cửa sổ theo người gửi.
pub struct ModelBudget {
    cfg: BudgetConfig,
    slots: Semaphore,
    windows: Mutex<Windows>,
}

struct Windows {
    map: HashMap<String, VecDeque<Instant>>,
    swept: Option<Instant>,
}

impl ModelBudget {
    pub fn new(cfg: BudgetConfig) -> Self {
        let slots = Semaphore::new(cfg.concurrency.max(1));
        Self { cfg, slots, windows: Mutex::new(Windows { map: HashMap::new(), swept: None }) }
    }

    pub fn config(&self) -> &BudgetConfig {
        &self.cfg
    }

    /// Cửa sổ trượt 60 giây: còn chỗ thì ghi nhận lời gọi và trả `true`. Mục cũ được dọn mỗi phút.
    pub fn allow(&self, sender: &Sender, now: Instant) -> bool {
        let mut w = self.windows.lock().unwrap_or_else(|e| e.into_inner());
        let expired = |q: &mut VecDeque<Instant>| {
            while q.front().is_some_and(|t| now.saturating_duration_since(*t) >= WINDOW) {
                q.pop_front();
            }
        };
        if w.swept.is_none_or(|t| now.saturating_duration_since(t) >= WINDOW) {
            w.map.retain(|_, q| {
                expired(q);
                !q.is_empty()
            });
            w.swept = Some(now);
        }
        let q = w.map.entry(sender.key()).or_default();
        expired(q);
        if q.len() >= self.cfg.per_min as usize {
            return false;
        }
        q.push_back(now);
        true
    }

    /// Số người gửi đang được theo dõi (để kiểm việc dọn mục cũ).
    pub fn tracked_senders(&self) -> usize {
        self.windows.lock().unwrap_or_else(|e| e.into_inner()).map.len()
    }
}

/// Ngày theo giờ Việt Nam (UTC+7, không có giờ mùa hè).
pub fn vn_day(now: DateTime<Utc>) -> NaiveDate {
    (now + chrono::Duration::hours(7)).date_naive()
}

/// Lấy một lượt của trần ngày: tăng bộ đếm của ngày nếu còn dưới trần. `false` = đã hết trần.
/// Một câu lệnh nguyên tử nên nhiều bản chạy cùng lúc không vượt trần.
pub async fn take_daily(pool: &PgPool, cap: u32, day: NaiveDate) -> Result<bool, sqlx::Error> {
    if cap == 0 {
        return Ok(false);
    }
    let row: Option<i32> = sqlx::query_scalar(
        "INSERT INTO llm_usage (day, calls) VALUES ($1, 1)
         ON CONFLICT (day) DO UPDATE SET calls = llm_usage.calls + 1 WHERE llm_usage.calls < $2
         RETURNING calls",
    )
    .bind(day)
    .bind(i64::from(cap).min(i32::MAX as i64) as i32)
    .fetch_optional(pool)
    .await?;
    Ok(row.is_some())
}

/// Địa chỉ IP người gửi (D7). Chỉ tin `x-readclue-client-ip` khi máy chủ có khoá cổng web và
/// header `x-readclue-proxy` khớp khoá (so băm). Mọi trường hợp khác lấy địa chỉ kết nối.
pub fn client_ip(headers: &HeaderMap, connect: Option<SocketAddr>, proxy_secret: Option<&str>) -> Option<IpAddr> {
    let trusted = proxy_secret.filter(|s| !s.is_empty()).is_some_and(|secret| {
        headers
            .get("x-readclue-proxy")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|given| Sha256::digest(given.trim().as_bytes()) == Sha256::digest(secret.as_bytes()))
    });
    let forwarded = trusted
        .then(|| headers.get("x-readclue-client-ip")?.to_str().ok()?.trim().parse::<IpAddr>().ok())
        .flatten();
    forwarded.or(connect.map(|addr| addr.ip()))
}

/// Gọi mô hình qua gateway sau khi qua mọi lớp kiểm của trần chi phí. `timeout` là thời hạn riêng
/// của lời gọi (chấm: 20 giây), ngoài thời hạn chung của gateway.
pub async fn call(state: &AppState, caller: &Caller, task: Task, prompt: &str, timeout: Option<Duration>) -> Result<Completion, ModelCallError> {
    let gateway = state.gateway.as_ref().ok_or(ModelCallError::NotConfigured)?;
    let budget = &state.budget;
    if let Caller::Student(sender) | Caller::Tutor(sender) = caller {
        if !state.ai_grading && matches!(caller, Caller::Student(_)) {
            return Err(ModelCallError::Disabled);
        }
        if !budget.allow(sender, Instant::now()) {
            return Err(ModelCallError::TooFast);
        }
    }
    let _slot = budget.slots.try_acquire().map_err(|_| ModelCallError::Busy)?;
    match take_daily(&state.pool, budget.cfg.daily_cap, vn_day(Utc::now())).await {
        Ok(true) => {}
        Ok(false) => return Err(ModelCallError::DailyCap),
        Err(error) => {
            // Không đếm được thì không gọi: thà chấm từ khoá còn hơn vượt trần chi phí.
            tracing::error!(%error, "không đếm được lượt gọi mô hình, coi như hết trần");
            return Err(ModelCallError::DailyCap);
        }
    }
    let started = Instant::now();
    let mut session = ShieldSession::new();
    let sent = gateway.send(&mut session, task.clone(), prompt);
    let result = match timeout {
        Some(limit) => tokio::time::timeout(limit, sent).await.unwrap_or(Err(GatewayError::Timeout(limit))),
        None => sent.await,
    };
    let ms = started.elapsed().as_millis() as u64;
    match result {
        Ok(done) => {
            // Chỉ ghi các chỗ giữ định danh đã rời hệ thống, không ghi văn bản (để thử tay kiểm che).
            tracing::debug!(task = task.label(), ms, placeholders = ?placeholders(&done.prompt_sent), "đã gọi mô hình");
            Ok(done)
        }
        Err(error) if error.is_temporary() => {
            tracing::warn!(task = task.label(), ms, loai = crate::error::model_error_kind(&error), "dịch vụ mô hình tạm quá tải");
            Err(ModelCallError::Busy)
        }
        Err(error) => {
            tracing::warn!(task = task.label(), ms, loai = crate::error::model_error_kind(&error), "mô hình lỗi");
            Err(ModelCallError::Model(error))
        }
    }
}

/// Các chỗ giữ định danh (`[SDT_1]`, `[HO_TEN_2]`…) có trong văn bản đã che.
pub fn placeholders(masked: &str) -> Vec<&str> {
    let mut out: Vec<&str> = masked
        .match_indices('[')
        .filter_map(|(at, _)| {
            let rest = &masked[at..];
            let end = rest.find(']')?;
            let inner = &rest[1..end];
            let (kind, n) = inner.rsplit_once('_')?;
            let ok = !kind.is_empty()
                && kind.chars().all(|c| c.is_ascii_uppercase() || c == '_')
                && !n.is_empty()
                && n.chars().all(|c| c.is_ascii_digit());
            ok.then_some(&rest[..=end])
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn budget(per_min: u32) -> ModelBudget {
        ModelBudget::new(BudgetConfig { per_min, ..BudgetConfig::default() })
    }

    #[test]
    fn cua_so_truot_60_giay() {
        let b = budget(20);
        let ip = Sender::Ip(Some("203.0.113.7".parse().unwrap()));
        let t0 = Instant::now();
        for n in 0..20 {
            assert!(b.allow(&ip, t0 + Duration::from_secs(n)), "lời gọi thứ {}", n + 1);
        }
        assert!(!b.allow(&ip, t0 + Duration::from_secs(30)), "lời gọi thứ 21 trong cùng phút");
        // Lời gọi đầu (t0) ra khỏi cửa sổ sau 60 giây: có lại đúng một chỗ.
        assert!(b.allow(&ip, t0 + Duration::from_secs(60)));
        assert!(!b.allow(&ip, t0 + Duration::from_secs(60)));
        // Đợi trọn một phút sau lời gọi cuối thì lại gọi được.
        assert!(b.allow(&ip, t0 + Duration::from_secs(121)));
    }

    #[test]
    fn moi_the_hoc_sinh_mot_gioi_han() {
        let b = budget(1);
        let t = Instant::now();
        assert!(b.allow(&Sender::Member("a".into()), t));
        assert!(b.allow(&Sender::Member("b".into()), t), "thẻ khác không chung giới hạn");
        assert!(!b.allow(&Sender::Member("a".into()), t));
        assert!(b.allow(&Sender::Ip(Some("10.0.0.1".parse().unwrap())), t));
        assert!(!b.allow(&Sender::Ip(Some("10.0.0.1".parse().unwrap())), t));
        assert!(!budget(0).allow(&Sender::Ip(None), t), "0 = không gọi");
    }

    #[test]
    fn don_muc_cu_moi_phut() {
        let b = budget(5);
        let t0 = Instant::now();
        for n in 0..50u8 {
            assert!(b.allow(&Sender::Ip(Some(IpAddr::from([10, 0, 0, n]))), t0));
        }
        assert_eq!(b.tracked_senders(), 50);
        b.allow(&Sender::Member("x".into()), t0 + Duration::from_secs(61));
        assert_eq!(b.tracked_senders(), 1, "IP cũ không nằm lại trong bộ nhớ");
    }

    #[test]
    fn doi_ngay_theo_gio_viet_nam() {
        let ngay = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        // 16:59 UTC = 23:59 giờ Việt Nam; 17:00 UTC = 0:00 hôm sau.
        assert_eq!(vn_day(Utc.with_ymd_and_hms(2026, 12, 23, 16, 59, 59).unwrap()), ngay(2026, 12, 23));
        assert_eq!(vn_day(Utc.with_ymd_and_hms(2026, 12, 23, 17, 0, 0).unwrap()), ngay(2026, 12, 24));
        assert_eq!(vn_day(Utc.with_ymd_and_hms(2026, 12, 31, 18, 0, 0).unwrap()), ngay(2027, 1, 1));
        assert_eq!(vn_day(Utc.with_ymd_and_hms(2026, 6, 1, 0, 0, 0).unwrap()), ngay(2026, 6, 1), "không có giờ mùa hè");
    }

    fn headers(pairs: &[(&'static str, &str)]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for (k, v) in pairs {
            h.insert(*k, v.parse().unwrap());
        }
        h
    }

    #[test]
    fn client_ip_chi_tin_header_khi_khoa_cong_dung() {
        let conn: SocketAddr = "198.51.100.9:5555".parse().unwrap();
        let real: IpAddr = "198.51.100.9".parse().unwrap();
        let forwarded: IpAddr = "203.0.113.50".parse().unwrap();
        let good = headers(&[("x-readclue-proxy", "khoa-cong-web-dai"), ("x-readclue-client-ip", "203.0.113.50")]);
        assert_eq!(client_ip(&good, Some(conn), Some("khoa-cong-web-dai")), Some(forwarded), "khoá đúng thì lấy header");
        let wrong = headers(&[("x-readclue-proxy", "doan-bua"), ("x-readclue-client-ip", "203.0.113.50")]);
        assert_eq!(client_ip(&wrong, Some(conn), Some("khoa-cong-web-dai")), Some(real), "khoá sai thì lấy địa chỉ kết nối");
        let missing = headers(&[("x-readclue-client-ip", "203.0.113.50")]);
        assert_eq!(client_ip(&missing, Some(conn), Some("khoa-cong-web-dai")), Some(real), "thiếu khoá");
        assert_eq!(client_ip(&good, Some(conn), None), Some(real), "không đặt biến thì bỏ qua header");
        assert_eq!(client_ip(&good, Some(conn), Some("")), Some(real));
        let junk = headers(&[("x-readclue-proxy", "khoa-cong-web-dai"), ("x-readclue-client-ip", "khong-phai-ip")]);
        assert_eq!(client_ip(&junk, Some(conn), Some("khoa-cong-web-dai")), Some(real), "header IP hỏng");
        assert_eq!(client_ip(&HeaderMap::new(), None, None), None);
    }

    #[test]
    fn doc_cau_hinh_tu_bien_moi_truong() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            BudgetConfig::from_lookup(move |name| pairs.iter().find(|(k, _)| *k == name).map(|(_, v)| v.to_string()))
        };
        assert_eq!(env(&[]), BudgetConfig::default());
        let c = env(&[("READCLUE_LLM_DAILY_CAP", "1.000"), ("READCLUE_LLM_PER_MIN", "5"), ("READCLUE_LLM_CONCURRENCY", "2"), ("READCLUE_PROXY_SECRET", " k ")]);
        assert_eq!(c, BudgetConfig { daily_cap: 1000, per_min: 5, concurrency: 2, proxy_secret: Some("k".into()) });
        assert_eq!(env(&[("READCLUE_LLM_DAILY_CAP", "0")]).daily_cap, 0, "0 = không gọi");
        assert_eq!(env(&[("READCLUE_LLM_DAILY_CAP", "nhiều"), ("READCLUE_LLM_CONCURRENCY", "0")]), BudgetConfig::default());
    }

    #[test]
    fn loi_doi_thanh_ma_phan_biet() {
        let api = |e: ModelCallError| {
            let e = e.into_api_error();
            (e.status.as_u16(), e.code)
        };
        assert_eq!(api(ModelCallError::DailyCap), (429, Some("het_tran_ngay")));
        assert_eq!(api(ModelCallError::TooFast), (429, Some("qua_nhanh")));
        assert_eq!(api(ModelCallError::Model(GatewayError::Timeout(Duration::from_secs(1)))), (502, Some("loi_mo_hinh")));
        assert_eq!(api(ModelCallError::NotConfigured), (503, None));
        assert_eq!(ModelCallError::DailyCap.fallback(), Fallback::DailyCap);
        assert_eq!(ModelCallError::TooFast.fallback(), Fallback::TooFast);
        assert_eq!(ModelCallError::Busy.fallback(), Fallback::Busy);
        assert_eq!(ModelCallError::Model(GatewayError::Timeout(Duration::from_secs(1))).fallback(), Fallback::ModelError);
    }

    #[test]
    fn liet_ke_cho_giu_dinh_danh() {
        assert_eq!(placeholders("Em [HO_TEN_1], sđt [SDT_1] và [SDT_1]; [CCCD_2]. [không] [A_] [1]"), ["[CCCD_2]", "[HO_TEN_1]", "[SDT_1]"]);
        assert!(placeholders("không có gì").is_empty());
    }
}
