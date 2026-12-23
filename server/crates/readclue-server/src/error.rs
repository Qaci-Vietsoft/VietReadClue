use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

/// Lỗi trả về cho trình duyệt: mã HTTP và một câu tiếng Việt người dùng đọc được.
#[derive(Debug)]
pub struct ApiError(pub StatusCode, pub String);

impl ApiError {
    pub fn bad(msg: impl Into<String>) -> Self {
        Self(StatusCode::BAD_REQUEST, msg.into())
    }
    pub fn not_found(msg: impl Into<String>) -> Self {
        Self(StatusCode::NOT_FOUND, msg.into())
    }
    pub fn unauthorized() -> Self {
        Self(StatusCode::UNAUTHORIZED, "Mã truy cập không đúng hoặc đã hết hiệu lực.".into())
    }
    /// Yêu cầu xung đột với trạng thái hiện có, ví dụ sửa một câu lần thứ hai (409).
    pub fn conflict(msg: impl Into<String>) -> Self {
        Self(StatusCode::CONFLICT, msg.into())
    }
    /// Chức năng chưa bật hoặc dịch vụ phụ thuộc tạm không dùng được (503).
    pub fn unavailable(msg: impl Into<String>) -> Self {
        Self(StatusCode::SERVICE_UNAVAILABLE, msg.into())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        tracing::error!(%error, "lỗi cơ sở dữ liệu");
        Self(StatusCode::INTERNAL_SERVER_ERROR, "Máy chủ gặp lỗi, thử lại sau.".into())
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(error: serde_json::Error) -> Self {
        tracing::error!(%error, "lỗi dữ liệu JSON");
        Self(StatusCode::INTERNAL_SERVER_ERROR, "Dữ liệu trên máy chủ bị hỏng.".into())
    }
}

/// Lời báo chung khi mô hình ngôn ngữ lỗi, trả cho người dùng.
pub const MODEL_ERROR_PUBLIC: &str = "Mô hình ngôn ngữ tạm không trả lời được, thử lại sau.";

/// Loại lỗi mô hình để ghi nhật ký, **không bao giờ** chép nguyên văn lời của nhà cung cấp: lời đó
/// có thể chứa khoá, địa chỉ hay tên máy nội bộ (T28, scenario "Mô hình từ chối khoá").
pub fn model_error_kind(error: &llm_gateway::GatewayError) -> &'static str {
    use llm_gateway::{GatewayError, ProviderError};
    match error {
        GatewayError::Shield(_) => "lớp che định danh từ chối, không gửi gì ra ngoài",
        GatewayError::Timeout(_) => "mô hình quá thời gian chờ",
        GatewayError::Provider(ProviderError::NotConfigured) => "chưa cấu hình nhà cung cấp mô hình",
        GatewayError::Provider(ProviderError::Failed(_)) => "nhà cung cấp mô hình báo lỗi",
    }
}

/// Ghi nhật ký một lỗi mô hình bằng lời báo chung (xem [`model_error_kind`]).
pub fn log_model_error(context: &str, error: &llm_gateway::GatewayError) {
    tracing::warn!(loai = model_error_kind(error), "{context}");
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use async_trait::async_trait;
    use llm_gateway::{Gateway, ModelProvider, ModelReply, ProviderError, SealedPrompt, Task};
    use pii_shield::ShieldSession;

    use super::*;

    const KEY: &str = "AIzaSyTEST-khoa-mo-hinh-khong-duoc-lo-0001";

    /// Nhà cung cấp giả trả lỗi có chép nguyên khoá, như một số dịch vụ làm khi từ chối khoá.
    struct RejectsKey;

    #[async_trait]
    impl ModelProvider for RejectsKey {
        async fn complete(&self, _prompt: SealedPrompt) -> Result<ModelReply, ProviderError> {
            Err(ProviderError::Failed(format!("401 Unauthorized: API key {KEY} not valid")))
        }
    }

    #[derive(Clone, Default)]
    struct Captured(Arc<Mutex<Vec<u8>>>);

    impl Write for Captured {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// Scenario "Mô hình từ chối khoá": lời báo và bản ghi nhật ký không chứa khoá.
    #[tokio::test]
    async fn mo_hinh_tu_choi_khoa_khong_lo_khoa() {
        let gateway = Gateway::new(Arc::new(RejectsKey), Duration::from_secs(5));
        let error = gateway.send(&mut ShieldSession::new(), Task::Grade, "Câu trả lời của em").await.unwrap_err();
        assert!(error.to_string().contains(KEY), "nhà cung cấp giả phải chép khoá vào lỗi");

        let logs = Captured::default();
        let writer = logs.clone();
        let subscriber = tracing_subscriber::fmt().with_writer(move || writer.clone()).with_ansi(false).finish();
        tracing::subscriber::with_default(subscriber, || log_model_error("mô hình chấm lỗi, chấm theo từ khoá", &error));
        let logged = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
        assert!(logged.contains("mô hình chấm lỗi"), "phải có bản ghi nhật ký: {logged}");
        assert!(!logged.contains(KEY) && !logged.contains("AIza"), "nhật ký lộ khoá: {logged}");
        assert!(!model_error_kind(&error).contains(KEY));
        assert!(!MODEL_ERROR_PUBLIC.contains(KEY));
    }
}
