use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

/// Lỗi trả về cho trình duyệt: mã HTTP, một câu tiếng Việt người dùng đọc được và, khi giao diện
/// cần phân biệt lý do, một mã máy đọc (`code`, ví dụ `het_tran_ngay`). Thân lỗi là
/// `{"error": "…"}` hoặc `{"error": "…", "code": "…"}`.
#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub message: String,
    pub code: Option<&'static str>,
}

/// Dựng lỗi không có mã, giữ cách viết cũ `ApiError(status, message)` cho các đường đang dùng
/// (struct có trường tên nên tên `ApiError` ở vùng giá trị còn trống cho hàm này).
#[allow(non_snake_case)]
pub fn ApiError(status: StatusCode, message: String) -> ApiError {
    ApiError { status, message, code: None }
}

impl ApiError {
    pub fn bad(msg: impl Into<String>) -> Self {
        ApiError(StatusCode::BAD_REQUEST, msg.into())
    }
    pub fn not_found(msg: impl Into<String>) -> Self {
        ApiError(StatusCode::NOT_FOUND, msg.into())
    }
    pub fn unauthorized() -> Self {
        ApiError(StatusCode::UNAUTHORIZED, "Mã truy cập không đúng hoặc đã hết hiệu lực.".into())
    }
    /// Chức năng chưa bật hoặc dịch vụ phụ thuộc tạm không dùng được (503).
    pub fn unavailable(msg: impl Into<String>) -> Self {
        ApiError(StatusCode::SERVICE_UNAVAILABLE, msg.into())
    }
    /// Lỗi có mã máy đọc để giao diện báo đúng lý do (design D7).
    pub fn coded(status: StatusCode, code: &'static str, msg: impl Into<String>) -> Self {
        ApiError { status, message: msg.into(), code: Some(code) }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = match self.code {
            Some(code) => json!({ "error": self.message, "code": code }),
            None => json!({ "error": self.message }),
        };
        (self.status, Json(body)).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        tracing::error!(%error, "lỗi cơ sở dữ liệu");
        ApiError(StatusCode::INTERNAL_SERVER_ERROR, "Máy chủ gặp lỗi, thử lại sau.".into())
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(error: serde_json::Error) -> Self {
        tracing::error!(%error, "lỗi dữ liệu JSON");
        ApiError(StatusCode::INTERNAL_SERVER_ERROR, "Dữ liệu trên máy chủ bị hỏng.".into())
    }
}
