//! Cổng vào API khi chạy trên mạng (T28, change `deploy-demo`, design mục 3 và 5).
//!
//! - **Khoá cổng web.** Khi đặt `READCLUE_PROXY_SECRET`, mọi `/api/*` trừ `/api/health` phải có
//!   header `x-readclue-proxy` đúng khoá đó (hàm Cloudflare Pages `deploy/pages/functions/api`
//!   thêm vào), không thì 403. Nhờ vậy không ai gọi thẳng địa chỉ máy chủ để vượt giới hạn theo IP.
//!   Chỉ khi khoá hợp lệ, địa chỉ trình duyệt trong `x-readclue-client-ip` mới được tin và đưa vào
//!   phần mở rộng của yêu cầu dưới dạng [`ClientIp`] (giới hạn theo IP của T23 đọc từ đây; không
//!   có thì dùng địa chỉ kết nối). Chưa đặt biến (máy cá nhân): không kiểm gì, như cũ.
//! - **Chế độ dữ liệu giả lập** (`READCLUE_DEMO_MODE=true`): học sinh không vào lớp được bằng mã
//!   hay liên kết (403 "Đây là bản trình diễn"), nên không có bản ghi `class_members` nào của người
//!   thật lọt vào cơ sở dữ liệu demo.

use std::net::IpAddr;

use axum::extract::{Request, State};
use axum::http::{Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use sha2::{Digest, Sha256};

use crate::{ApiError, AppState};

/// Header hàm Pages gắn khoá cổng web.
pub const PROXY_HEADER: &str = "x-readclue-proxy";
/// Header hàm Pages gắn địa chỉ trình duyệt (lấy từ `CF-Connecting-IP`).
pub const CLIENT_IP_HEADER: &str = "x-readclue-client-ip";

/// Đường vào lớp bị chặn ở chế độ dữ liệu giả lập (so theo tiền tố, chỉ phương thức POST). Đường
/// vào lớp bằng liên kết (T27) đặt dưới `/api/join/...` là tự bị chặn; đặt chỗ khác thì thêm vào đây.
pub const DEMO_BLOCKED_PREFIXES: &[&str] = &["/api/join"];

/// Lời báo khi học sinh vào lớp trên bản demo.
pub const DEMO_JOIN_MESSAGE: &str = "Đây là bản trình diễn với dữ liệu giả lập: không vào lớp được. Em vẫn tự luyện đọc bình thường.";

/// Địa chỉ trình duyệt do cổng web chuyển tiếp, chỉ có khi khoá cổng hợp lệ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClientIp(pub IpAddr);

/// Khoá cổng web đã băm (không giữ nguyên văn khoá trong bộ nhớ trạng thái, không bao giờ in ra).
#[derive(Clone)]
pub struct ProxySecret(String);

impl ProxySecret {
    /// Khoá rỗng hoặc toàn khoảng trắng coi như chưa đặt.
    pub fn new(secret: &str) -> Option<Self> {
        let secret = secret.trim();
        (!secret.is_empty()).then(|| Self(digest(secret)))
    }

    fn matches(&self, given: &str) -> bool {
        // So băm để thời gian so sánh không phụ thuộc nội dung khoá.
        digest(given.trim()) == self.0
    }
}

impl std::fmt::Debug for ProxySecret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ProxySecret(***)")
    }
}

fn digest(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}

/// Đọc `READCLUE_PROXY_SECRET`; chưa đặt hoặc rỗng thì `None` (không kiểm cổng).
pub fn proxy_secret_from_env() -> Option<ProxySecret> {
    std::env::var("READCLUE_PROXY_SECRET").ok().and_then(|s| ProxySecret::new(&s))
}

/// Đọc `READCLUE_DEMO_MODE`: `true`, `1`, `on` hoặc `yes` mới bật.
pub fn demo_mode_from_env() -> bool {
    std::env::var("READCLUE_DEMO_MODE").is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "true" | "1" | "on" | "yes"))
}

/// Mã phiên bản đang chạy: `READCLUE_VERSION` (ảnh Docker đặt sẵn mã commit), không có thì
/// `dev-<phiên bản gói>`.
pub fn version_from_env() -> String {
    std::env::var("READCLUE_VERSION")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| format!("dev-{}", env!("CARGO_PKG_VERSION")))
}

/// Lớp giữa đặt trước mọi đường API: kiểm khoá cổng web rồi chặn vào lớp ở chế độ giả lập.
pub async fn gate(State(state): State<AppState>, mut req: Request, next: Next) -> Response {
    let path = req.uri().path();
    if let Some(secret) = &state.proxy_secret {
        if path.starts_with("/api/") && path != "/api/health" {
            let given = req.headers().get(PROXY_HEADER).and_then(|v| v.to_str().ok());
            if !given.is_some_and(|g| secret.matches(g)) {
                return ApiError(StatusCode::FORBIDDEN, "Chỉ nhận yêu cầu qua địa chỉ web của ReadClue.".into()).into_response();
            }
            let ip = req.headers().get(CLIENT_IP_HEADER).and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse::<IpAddr>().ok());
            if let Some(ip) = ip {
                req.extensions_mut().insert(ClientIp(ip));
            }
        }
    }
    let path = req.uri().path();
    if state.demo && req.method() == Method::POST && DEMO_BLOCKED_PREFIXES.iter().any(|p| path == *p || path.starts_with(&format!("{p}/"))) {
        return ApiError(StatusCode::FORBIDDEN, DEMO_JOIN_MESSAGE.into()).into_response();
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::routing::get;
    use axum::{Extension, Router};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    use super::*;

    /// Router thử: một đường trả địa chỉ trình duyệt mà lớp giữa đã đưa vào (hoặc "khong").
    fn echo_ip(secret: Option<&str>) -> Router {
        let pool = sqlx::postgres::PgPoolOptions::new().connect_lazy("postgres://x@127.0.0.1:1/x").unwrap();
        let state = AppState::new(pool, None).with_proxy_secret(secret.and_then(ProxySecret::new));
        Router::new()
            .route("/api/ip", get(|ip: Option<Extension<ClientIp>>| async move { ip.map_or("khong".to_string(), |Extension(ClientIp(ip))| ip.to_string()) }))
            .layer(axum::middleware::from_fn_with_state(state.clone(), gate))
            .with_state(state)
    }

    async fn ip_seen(app: Router, headers: &[(&str, &str)]) -> (StatusCode, String) {
        let mut req = axum::http::Request::builder().uri("/api/ip");
        for (k, v) in headers {
            req = req.header(*k, *v);
        }
        let res = app.oneshot(req.body(Body::empty()).unwrap()).await.unwrap();
        let status = res.status();
        (status, String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap())
    }

    #[tokio::test]
    async fn dia_chi_trinh_duyet_chi_tin_khi_khoa_hop_le() {
        let ok = [(PROXY_HEADER, "khoa-cong"), (CLIENT_IP_HEADER, "203.0.113.7")];
        assert_eq!(ip_seen(echo_ip(Some("khoa-cong")), &ok).await, (StatusCode::OK, "203.0.113.7".into()));
        let wrong = [(PROXY_HEADER, "khoa-khac"), (CLIENT_IP_HEADER, "203.0.113.7")];
        assert_eq!(ip_seen(echo_ip(Some("khoa-cong")), &wrong).await.0, StatusCode::FORBIDDEN);
        // Không đặt khoá: header địa chỉ do trình duyệt tự gửi không được tin.
        assert_eq!(ip_seen(echo_ip(None), &[(CLIENT_IP_HEADER, "203.0.113.7")]).await, (StatusCode::OK, "khong".into()));
        // Địa chỉ không hợp lệ thì bỏ qua.
        let junk = [(PROXY_HEADER, "khoa-cong"), (CLIENT_IP_HEADER, "khong-phai-ip")];
        assert_eq!(ip_seen(echo_ip(Some("khoa-cong")), &junk).await, (StatusCode::OK, "khong".into()));
    }

    #[test]
    fn khoa_rong_coi_nhu_chua_dat() {
        assert!(ProxySecret::new("").is_none());
        assert!(ProxySecret::new("   ").is_none());
        let s = ProxySecret::new(" bi-mat-cong-web ").unwrap();
        assert!(s.matches("bi-mat-cong-web"));
        assert!(!s.matches("bi-mat-khac"));
        assert!(!format!("{s:?}").contains("bi-mat"));
    }
}
