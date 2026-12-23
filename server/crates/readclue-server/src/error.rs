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
