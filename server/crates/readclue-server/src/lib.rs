//! Máy chủ ReadClue: kho ngữ liệu, chấm bài, lớp học.
//!
//! Học sinh tự luyện không cần tài khoản: máy chủ chỉ phát văn bản và chấm, tiến độ nằm trên
//! máy học sinh. Khi học sinh vào lớp bằng mã (có xác nhận phụ huynh đồng ý), bài làm được ghi
//! lại để giáo viên xem.

pub mod auth;
pub mod content;
pub mod grading;
pub mod text;

mod error;
mod google_keys;
mod routes;

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use llm_gateway::{Gateway, LocalModelProvider};
use sqlx::PgPool;
use tokio::sync::Semaphore;

pub use error::ApiError;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    /// `None` khi chưa cấu hình mô hình: chấm trả lời ngắn chỉ theo từ khoá rubric.
    pub gateway: Option<Arc<Gateway>>,
    /// Giới hạn số lời gọi mô hình cùng lúc, để chấm bài ẩn danh không làm quá tải máy mô hình.
    pub model_slots: Arc<Semaphore>,
    /// Đăng nhập giáo viên; `None` khi chưa cấu hình: mọi đường cần phiên giáo viên trả 503.
    pub auth: Option<Arc<auth::TeacherAuth>>,
}

impl AppState {
    pub fn new(pool: PgPool, gateway: Option<Arc<Gateway>>) -> Self {
        Self { pool, gateway, model_slots: Arc::new(Semaphore::new(4)), auth: None }
    }

    /// Bật đăng nhập giáo viên (xem [`auth::auth_from_env`]).
    pub fn with_auth(mut self, auth: Option<Arc<auth::TeacherAuth>>) -> Self {
        self.auth = auth;
        self
    }
}

/// Dựng gateway mô hình từ biến môi trường `READCLUE_LLM_URL`, `READCLUE_LLM_MODEL`,
/// `READCLUE_LLM_API_KEY`. Thiếu địa chỉ thì không dùng mô hình.
pub fn gateway_from_env() -> anyhow::Result<Option<Arc<Gateway>>> {
    let url = std::env::var("READCLUE_LLM_URL").unwrap_or_default();
    if url.trim().is_empty() {
        return Ok(None);
    }
    let model = std::env::var("READCLUE_LLM_MODEL").unwrap_or_else(|_| "gemma-3-4b-it".into());
    let mut provider = LocalModelProvider::new(&url, &model).map_err(|e| anyhow::anyhow!("{e}"))?;
    if let Ok(key) = std::env::var("READCLUE_LLM_API_KEY") {
        provider = provider.with_api_key(&key);
    }
    Ok(Some(Arc::new(Gateway::new(Arc::new(provider), Duration::from_secs(60)))))
}

pub fn router(state: AppState) -> Router {
    routes::routes().with_state(state)
}
