//! Máy chủ ReadClue: kho ngữ liệu, chấm bài, lớp học.
//!
//! Học sinh tự luyện không cần tài khoản: máy chủ chỉ phát văn bản và chấm, tiến độ nằm trên
//! máy học sinh. Khi học sinh vào lớp bằng mã (có xác nhận phụ huynh đồng ý), bài làm được ghi
//! lại để giáo viên xem.

// Hàng đọc bằng `sqlx::query_as` thành bộ nhiều cột là cách viết chung của các đường API.
#![allow(clippy::type_complexity)]

pub mod auth;
pub mod content;
pub mod eval;
pub mod coverage;
pub mod drafting;
pub mod export;
pub mod exam;
pub mod grade_cache;
pub mod grading;
pub mod model_budget;
pub mod text;

mod error;
mod google_keys;
mod routes;

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use llm_gateway::{Gateway, LocalModelProvider};
use sqlx::PgPool;

pub use error::ApiError;
pub use grade_cache::GradeCache;
pub use model_budget::{BudgetConfig, ModelBudget};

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
        }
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

/// Đọc công tắc `READCLUE_AI_GRADING`: chỉ `on` mới bật AI chấm cho học sinh.
pub fn ai_grading_from_env() -> bool {
    std::env::var("READCLUE_AI_GRADING").is_ok_and(|v| v.trim().eq_ignore_ascii_case("on"))
}

/// Dựng gateway mô hình từ biến môi trường `READCLUE_LLM_URL`, `READCLUE_LLM_MODEL`,
/// `READCLUE_LLM_API_KEY`. Thiếu địa chỉ thì không dùng mô hình.
pub fn gateway_from_env() -> anyhow::Result<Option<Arc<Gateway>>> {
    gateway_from_env_with_timeout(Duration::from_secs(60))
}

/// Như [`gateway_from_env`] với thời gian chờ riêng (soạn 5 câu dài hơn chấm một câu).
pub fn gateway_from_env_with_timeout(timeout: Duration) -> anyhow::Result<Option<Arc<Gateway>>> {
    let url = std::env::var("READCLUE_LLM_URL").unwrap_or_default();
    if url.trim().is_empty() {
        return Ok(None);
    }
    let model = std::env::var("READCLUE_LLM_MODEL").unwrap_or_else(|_| "gemma-3-4b-it".into());
    let mut provider = LocalModelProvider::new(&url, &model).map_err(|e| anyhow::anyhow!("{e}"))?;
    if let Ok(key) = std::env::var("READCLUE_LLM_API_KEY") {
        provider = provider.with_api_key(&key);
    }
    Ok(Some(Arc::new(Gateway::new(Arc::new(provider), timeout))))
}

pub fn router(state: AppState) -> Router {
    routes::routes().with_state(state)
}
