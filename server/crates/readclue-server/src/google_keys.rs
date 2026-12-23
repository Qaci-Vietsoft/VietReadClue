//! Tải khoá công khai Google dùng để kiểm chữ ký ID token của Firebase Auth (chép từ VietNotion).
//!
//! Đây là **ngoại lệ duy nhất** của bất biến "chỉ `llm-gateway` có đường ra mạng"
//! (`crates/llm-gateway/tests/no_bypass.rs`): tệp này là nơi duy nhất trong máy chủ được nhắc
//! tới khách HTTP, và chỉ gửi đúng một yêu cầu GET tới địa chỉ cố định [`GOOGLE_JWKS`], không
//! kèm thân, tham số hay dữ liệu người dùng nào. Bài kiểm đó đỏ nếu điều này thay đổi; đừng
//! thêm lời gọi mạng nào khác vào đây.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use axum::async_trait;
use jsonwebtoken::DecodingKey;
use tokio::sync::RwLock;

use crate::auth::SigningKeys;
use crate::ApiError;

/// Bộ khoá JWK công khai của Firebase Auth (Google xoay khoá vài ngày một lần).
pub const GOOGLE_JWKS: &str =
    "https://www.googleapis.com/service_accounts/v1/jwk/securetoken@system.gserviceaccount.com";

/// Khoá của Google cho Firebase Auth, tải theo nhu cầu và giữ trong bộ nhớ một giờ.
/// Gặp `kid` lạ thì tải lại ngay, nhưng tối đa một lần mỗi phút.
pub struct GoogleSigningKeys {
    http: reqwest::Client,
    cache: RwLock<(Option<Instant>, HashMap<String, DecodingKey>)>,
}

impl GoogleSigningKeys {
    pub fn new() -> Self {
        Self {
            http: reqwest::Client::builder().timeout(Duration::from_secs(10)).build().expect("dựng được khách HTTP"),
            cache: RwLock::new((None, HashMap::new())),
        }
    }

    async fn refresh(&self) -> Result<(), ApiError> {
        // Không tải được khoá là lỗi tạm của máy chủ (503), không phải lỗi của giáo viên (401).
        let unavailable = |_| ApiError::unavailable("Chưa kiểm được đăng nhập Google lúc này, thử lại sau ít phút.");
        let set: jsonwebtoken::jwk::JwkSet = self
            .http
            .get(GOOGLE_JWKS)
            .send()
            .await
            .and_then(|response| response.error_for_status())
            .map_err(unavailable)?
            .json()
            .await
            .map_err(unavailable)?;
        let keys = set
            .keys
            .iter()
            .filter_map(|jwk| {
                let kid = jwk.common.key_id.clone()?;
                DecodingKey::from_jwk(jwk).ok().map(|key| (kid, key))
            })
            .collect();
        *self.cache.write().await = (Some(Instant::now()), keys);
        Ok(())
    }
}

impl Default for GoogleSigningKeys {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SigningKeys for GoogleSigningKeys {
    async fn key(&self, kid: &str) -> Result<DecodingKey, ApiError> {
        {
            let (fetched, keys) = &*self.cache.read().await;
            let fresh = fetched.is_some_and(|at| at.elapsed() < Duration::from_secs(3600));
            let recent = fetched.is_some_and(|at| at.elapsed() < Duration::from_secs(60));
            match keys.get(kid) {
                Some(key) if fresh => return Ok(key.clone()),
                None if recent => return Err(ApiError::unauthorized()),
                _ => {}
            }
        }
        self.refresh().await?;
        self.cache.read().await.1.get(kid).cloned().ok_or_else(ApiError::unauthorized)
    }
}
