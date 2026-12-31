//! Máy chủ ReadClue: kho ngữ liệu, chấm bài, lớp học.
//!
//! Học sinh tự luyện không cần tài khoản: máy chủ chỉ phát văn bản và chấm, tiến độ nằm trên
//! máy học sinh. Khi học sinh vào lớp bằng mã (có xác nhận phụ huynh đồng ý), bài làm được ghi
//! lại để giáo viên xem.

// Hàng đọc bằng `sqlx::query_as` là tuple nhiều cột; đặt tên kiểu cho từng truy vấn không rõ hơn.
#![allow(clippy::type_complexity)]

pub mod attempt;
pub mod auth;
pub mod chua_bai;
pub mod consent;
pub mod content;
pub mod eval;
pub mod coverage;
pub mod demo;
pub mod drafting;
pub mod export;
pub mod exam;
pub mod exam_bank;
pub mod exam_style;
pub mod gate;
pub mod giai_soan;
pub mod giai_thich;
pub mod grade_cache;
pub mod grading;
pub mod limits;
pub mod model_budget;
pub mod pilot;
pub mod probe;
pub mod report;
pub mod revision;
pub mod text;
pub mod voice;

mod error;
mod google_keys;
mod routes;

use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use axum::Router;
use llm_gateway::{Gateway, LocalModelProvider, Vendor};
use sqlx::PgPool;

pub use error::ApiError;
pub use grade_cache::GradeCache;
pub use model_budget::{BudgetConfig, ModelBudget};
pub use routes::{clip_key, lines_to_record, Tutor};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    /// `None` khi chưa cấu hình mô hình: chấm trả lời ngắn chỉ theo từ khoá rubric.
    pub gateway: Option<Arc<Gateway>>,
    /// Trần chi phí gọi mô hình: số lời gọi cùng lúc, giới hạn mỗi phút theo người gửi, trần
    /// ngày (design D7). Mọi lời gọi đi qua [`model_budget::call`].
    pub budget: Arc<ModelBudget>,
    /// Kết quả chấm bằng mô hình lưu tạm trong bộ nhớ (design D6).
    pub grade_cache: Arc<GradeCache>,
    /// Công tắc AI chấm cho học sinh (`READCLUE_AI_GRADING=on`, design D8). Tắt thì trả lời ngắn
    /// chỉ chấm theo từ khoá dù đã cấu hình mô hình; soạn nháp của người duyệt không phụ thuộc.
    pub ai_grading: bool,
    /// Đăng nhập giáo viên; `None` khi chưa cấu hình: mọi đường cần phiên giáo viên trả 503.
    pub auth: Option<Arc<auth::TeacherAuth>>,
    /// Chế độ dữ liệu giả lập (`READCLUE_DEMO_MODE`, T28): chặn vào lớp, health báo `demo=true`.
    pub demo: bool,
    /// Mã phiên bản đang chạy (`READCLUE_VERSION`), health trả về.
    pub version: Arc<str>,
    /// Khoá cổng web (`READCLUE_PROXY_SECRET`); `None` thì không kiểm (xem [`gate`]).
    pub proxy_secret: Option<gate::ProxySecret>,
    /// Giới hạn số lần thử (nhận lớp bằng khoá, tra mã lớp), đếm trong bộ nhớ.
    pub limits: Arc<limits::Limits>,
    /// Khoá ký mã lần làm (T26). Mặc định ngẫu nhiên; máy chủ thật đọc `READCLUE_ATTEMPT_SECRET`.
    pub attempt_key: Arc<attempt::AttemptKey>,
    /// Câu đã dùng quyền sửa trong lần làm tự luyện (chỉ trong bộ nhớ).
    pub spent: Arc<attempt::SpentQuestions>,
    /// Chế độ xem trước kho đề (`READCLUE_EXAM_BANK_PREVIEW=1`, T38): bật thì đường học sinh trả cả
    /// văn bản chưa rõ quyền sử dụng. Chỉ dùng ở máy thử nghiệm nội bộ; bản trên mạng để tắt.
    pub exam_bank_preview: bool,
    /// Cổng đồng ý của phụ huynh (T29). Mặc định tắt; máy chủ thật đọc [`consent::Consent::from_env`].
    pub consent: Arc<consent::Consent>,
    /// Khoá xem số liệu thử nghiệm (`READCLUE_PILOT_KEY`); `None` thì trang thống kê tắt.
    pub pilot_key: Option<Arc<str>>,
    /// Hỏi cô 1-1 (`READCLUE_TUTOR=on`) và máy đọc, máy nghe. Mặc định tắt.
    pub tutor: Arc<Tutor>,
}

impl AppState {
    /// AI chấm mặc định tắt; bật bằng [`AppState::with_ai_grading`]. Trần chi phí theo mặc định
    /// của [`BudgetConfig`] (không đọc biến môi trường); đổi bằng [`AppState::with_budget`].
    pub fn new(pool: PgPool, gateway: Option<Arc<Gateway>>) -> Self {
        Self {
            pool,
            gateway,
            budget: Arc::new(ModelBudget::new(BudgetConfig::default())),
            grade_cache: Arc::new(GradeCache::new("")),
            ai_grading: false,
            auth: None,
            demo: false,
            version: Arc::from(format!("dev-{}", env!("CARGO_PKG_VERSION"))),
            proxy_secret: None,
            limits: Arc::default(),
            attempt_key: Arc::new(attempt::AttemptKey::random()),
            spent: Arc::default(),
            exam_bank_preview: false,
            consent: Arc::default(),
            pilot_key: None,
            tutor: Arc::default(),
        }
    }

    /// Đặt cổng đồng ý của phụ huynh (xem [`consent::Consent`]).
    pub fn with_consent(mut self, consent: consent::Consent) -> Self {
        self.consent = Arc::new(consent);
        self
    }

    /// Bật trang số liệu thử nghiệm; khoá ngắn hơn 12 ký tự coi như không đặt.
    pub fn with_pilot_key(mut self, key: Option<String>) -> Self {
        self.pilot_key = key.map(|k| k.trim().to_string()).filter(|k| k.len() >= 12).map(Arc::from);
        self
    }

    pub fn with_tutor(mut self, tutor: Tutor) -> Self {
        self.tutor = Arc::new(tutor);
        self
    }

    /// Bật xem trước kho đề (xem [`exam_bank_preview_from_env`]).
    pub fn with_exam_bank_preview(mut self, on: bool) -> Self {
        self.exam_bank_preview = on;
        self
    }

    /// Bật chế độ dữ liệu giả lập (xem [`gate::demo_mode_from_env`]).
    pub fn with_demo(mut self, on: bool) -> Self {
        self.demo = on;
        self
    }

    pub fn with_version(mut self, version: impl Into<Arc<str>>) -> Self {
        self.version = version.into();
        self
    }

    /// Bật khoá cổng web (xem [`gate::proxy_secret_from_env`]).
    pub fn with_proxy_secret(mut self, secret: Option<gate::ProxySecret>) -> Self {
        self.proxy_secret = secret;
        self
    }

    /// Dùng khoá ký mã lần làm cho trước (xem [`attempt::AttemptKey::from_env`]).
    pub fn with_attempt_key(mut self, key: attempt::AttemptKey) -> Self {
        self.attempt_key = Arc::new(key);
        self
    }

    pub fn with_budget(mut self, cfg: BudgetConfig) -> Self {
        self.budget = Arc::new(ModelBudget::new(cfg));
        self
    }

    /// Tên mô hình đang chạy, đưa vào khoá bộ nhớ tạm để đổi mô hình thì chấm lại.
    pub fn with_model_name(mut self, model: &str) -> Self {
        self.grade_cache = Arc::new(GradeCache::new(model));
        self
    }

    /// Bật đăng nhập giáo viên (xem [`auth::auth_from_env`]).
    pub fn with_auth(mut self, auth: Option<Arc<auth::TeacherAuth>>) -> Self {
        self.auth = auth;
        self
    }

    pub fn with_ai_grading(mut self, on: bool) -> Self {
        self.ai_grading = on;
        self
    }
}

/// Đọc công tắc `READCLUE_EXAM_BANK_PREVIEW`: chỉ `1` (hoặc `on`, `true`) mới bật xem trước văn
/// bản chưa rõ quyền ở đường học sinh.
pub fn exam_bank_preview_from_env() -> bool {
    std::env::var("READCLUE_EXAM_BANK_PREVIEW").is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true"))
}

/// Đọc công tắc `READCLUE_AI_GRADING`: chỉ `on` mới bật AI chấm cho học sinh.
pub fn ai_grading_from_env() -> bool {
    std::env::var("READCLUE_AI_GRADING").is_ok_and(|v| v.trim().eq_ignore_ascii_case("on"))
}

/// Cấu hình mô hình đọc từ biến môi trường.
#[derive(Debug, Clone, PartialEq)]
pub struct LlmConfig {
    pub vendor: Vendor,
    pub base: String,
    pub model: String,
    pub key: Option<String>,
}

/// Đọc cấu hình mô hình. `READCLUE_LLM_MODE`:
/// - `local`: mô hình tự chạy ở `READCLUE_LLM_URL`; khoá không bắt buộc.
/// - `provider`: dịch vụ của hãng `READCLUE_LLM_PROVIDER`, cần tên mô hình và khoá. Hãng có địa chỉ cố
///   định thì `READCLUE_LLM_URL` bị bỏ qua, để khoá của hãng này không đi tới địa chỉ cũ của hãng khác.
/// - Bỏ trống: như trước khi có chế độ. Có địa chỉ và khoá là dịch vụ chuẩn OpenAI, chỉ có địa chỉ là
///   mô hình tự chạy, thiếu địa chỉ là không dùng mô hình.
///
/// Đặt chế độ mà thiếu phần bắt buộc thì báo lỗi, không lặng lẽ chạy bằng cấu hình khác.
pub fn llm_config(env: impl Fn(&str) -> Option<String>) -> anyhow::Result<Option<LlmConfig>> {
    let get = |name: &str| env(name).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
    let need = |name: &str| get(name).with_context(|| format!("thiếu {name} cho chế độ mô hình đang chọn (xem server/.env.example)"));
    let (url, model, key) = (get("READCLUE_LLM_URL"), get("READCLUE_LLM_MODEL"), get("READCLUE_LLM_API_KEY"));
    let default_model = || "gemma-3-4b-it".to_string();
    let config = match get("READCLUE_LLM_MODE").map(|m| m.to_lowercase()).as_deref() {
        None => {
            let Some(base) = url else { return Ok(None) };
            let vendor = if key.is_some() { Vendor::Other } else { Vendor::Local };
            LlmConfig { vendor, base, model: model.unwrap_or_else(default_model), key }
        }
        Some("local") => {
            let base = need("READCLUE_LLM_URL")?;
            let base = base.trim_end_matches('/').trim_end_matches("/v1").to_string();
            LlmConfig { vendor: Vendor::Local, base, model: need("READCLUE_LLM_MODEL")?, key }
        }
        Some("provider") => {
            let name = need("READCLUE_LLM_PROVIDER")?;
            let vendor = Vendor::parse(&name).with_context(|| format!("READCLUE_LLM_PROVIDER={name} không có; chọn qwen, claude, gpt, gemini, grok, deepseek hoặc khac"))?;
            let base = match vendor.fixed_base() {
                Some(base) => base.to_string(),
                None => need("READCLUE_LLM_URL")?,
            };
            LlmConfig { vendor, base, model: need("READCLUE_LLM_MODEL")?, key: Some(need("READCLUE_LLM_API_KEY")?) }
        }
        Some(other) => anyhow::bail!("READCLUE_LLM_MODE={other} không có; chọn local hoặc provider"),
    };
    Ok(Some(config))
}

/// Dựng gateway mô hình từ biến môi trường (xem [`llm_config`]). Chưa cấu hình thì không dùng mô hình.
pub fn gateway_from_env() -> anyhow::Result<Option<Arc<Gateway>>> {
    gateway_from_env_with_timeout(Duration::from_secs(60))
}

/// Như [`gateway_from_env`] với thời gian chờ riêng (soạn 5 câu dài hơn chấm một câu).
pub fn gateway_from_env_with_timeout(timeout: Duration) -> anyhow::Result<Option<Arc<Gateway>>> {
    let Some(config) = llm_config(|name| std::env::var(name).ok())? else { return Ok(None) };
    let mut provider = LocalModelProvider::new(config.vendor, &config.base, &config.model).map_err(|e| anyhow::anyhow!("{e}"))?;
    if let Some(key) = &config.key {
        provider = provider.with_api_key(key);
    }
    tracing::info!(noi_chay = config.vendor.name(), model = %config.model, "mô hình ngôn ngữ");
    Ok(Some(Arc::new(Gateway::new(Arc::new(provider), timeout))))
}

pub fn router(state: AppState) -> Router {
    routes::routes().layer(axum::middleware::from_fn_with_state(state.clone(), gate::gate)).with_state(state)
}

#[cfg(test)]
mod llm_config_tests {
    use super::*;

    fn doc(vars: &[(&str, &str)]) -> anyhow::Result<Option<LlmConfig>> {
        llm_config(|name| vars.iter().find(|(k, _)| name == format!("READCLUE_LLM_{k}")).map(|(_, v)| v.to_string()))
    }

    #[test]
    fn bo_trong_che_do_thi_nhu_truoc() {
        assert_eq!(doc(&[]).unwrap(), None);
        assert_eq!(doc(&[("MODE", ""), ("API_KEY", "k")]).unwrap(), None);
        let c = doc(&[("URL", "https://g/v1beta/openai"), ("MODEL", "gemini-3.1-flash-lite"), ("API_KEY", "k")]).unwrap().unwrap();
        assert_eq!((c.vendor, c.base.as_str()), (Vendor::Other, "https://g/v1beta/openai"));
        let c = doc(&[("URL", "http://may")]).unwrap().unwrap();
        assert_eq!((c.vendor, c.model.as_str(), c.key), (Vendor::Local, "gemma-3-4b-it", None));
    }

    #[test]
    fn hai_che_do() {
        let c = doc(&[("MODE", "local"), ("URL", "http://may:8000/v1/"), ("MODEL", "Qwen/Qwen3-8B-AWQ")]).unwrap().unwrap();
        assert_eq!((c.vendor, c.base.as_str(), c.key), (Vendor::Local, "http://may:8000", None));
        // Địa chỉ cũ của hãng khác còn sót lại: không gửi khoá Claude tới đó.
        let c = doc(&[("MODE", "Provider"), ("PROVIDER", "claude"), ("URL", "https://generativelanguage.googleapis.com"), ("MODEL", "m"), ("API_KEY", "k")]).unwrap().unwrap();
        assert_eq!((c.vendor, c.base.as_str()), (Vendor::Claude, "https://api.anthropic.com/v1"));
        let c = doc(&[("MODE", "provider"), ("PROVIDER", "khac"), ("URL", "https://x/v1"), ("MODEL", "m"), ("API_KEY", "k")]).unwrap().unwrap();
        assert_eq!((c.vendor, c.base.as_str()), (Vendor::Other, "https://x/v1"));
    }

    #[test]
    fn thieu_cau_hinh_thi_bao_ro() {
        for (vars, noi) in [
            (vec![("MODE", "local"), ("MODEL", "m")], "READCLUE_LLM_URL"),
            (vec![("MODE", "local"), ("URL", "http://may")], "READCLUE_LLM_MODEL"),
            (vec![("MODE", "provider"), ("MODEL", "m"), ("API_KEY", "k")], "READCLUE_LLM_PROVIDER"),
            (vec![("MODE", "provider"), ("PROVIDER", "gpt"), ("MODEL", "m")], "READCLUE_LLM_API_KEY"),
            (vec![("MODE", "provider"), ("PROVIDER", "gpt"), ("API_KEY", "k")], "READCLUE_LLM_MODEL"),
            (vec![("MODE", "provider"), ("PROVIDER", "khac"), ("MODEL", "m"), ("API_KEY", "k")], "READCLUE_LLM_URL"),
            (vec![("MODE", "provider"), ("PROVIDER", "lạ"), ("MODEL", "m"), ("API_KEY", "bi-mat")], "qwen, claude, gpt"),
            (vec![("MODE", "cloud")], "local hoặc provider"),
        ] {
            let loi = doc(&vars).unwrap_err().to_string();
            assert!(loi.contains(noi) && !loi.contains("bi-mat"), "{loi}");
        }
    }
}
