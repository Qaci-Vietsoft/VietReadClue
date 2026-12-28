//! Giới hạn số lần thử trong bộ nhớ (T27-2, design D6/D7 của `add-teacher-accounts`).
//!
//! - Nhận lớp bằng khoá cũ: 10 lần/phút mỗi giáo viên, để không dò khoá được.
//! - Tra mã lớp (`lookup`) và vào lớp (`join`): 30 lần **trượt** (mã không có) mỗi phút mỗi IP.
//!   Chỉ đếm lần trượt vì cả lớp 40 em thường dùng chung một IP Wi-Fi của trường và vào lớp
//!   cùng lúc; lần đúng mã không giúp dò tên lớp nên không cần chặn.
//!
//! Cửa sổ cố định 60 giây, đủ cho một máy chủ. Khởi động lại thì bộ đếm về 0.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::http::{HeaderMap, StatusCode};
use sha2::{Digest, Sha256};

use crate::ApiError;

/// Số khoá tối đa giữ trong bộ nhớ trước khi dọn các cửa sổ đã hết.
const PRUNE_AT: usize = 10_000;

/// Đếm số lần theo khoá trong từng cửa sổ thời gian.
pub struct RateLimiter {
    limit: u32,
    window: Duration,
    hits: Mutex<HashMap<String, (Instant, u32)>>,
}

impl RateLimiter {
    pub fn new(limit: u32, window: Duration) -> Self {
        Self { limit, window, hits: Mutex::new(HashMap::new()) }
    }

    fn with_entry<R>(&self, key: &str, f: impl FnOnce(&mut (Instant, u32)) -> R) -> R {
        let now = Instant::now();
        let mut hits = self.hits.lock().unwrap_or_else(|e| e.into_inner());
        if hits.len() >= PRUNE_AT {
            hits.retain(|_, (start, _)| now.duration_since(*start) < self.window);
        }
        let entry = hits.entry(key.to_string()).or_insert((now, 0));
        if now.duration_since(entry.0) >= self.window {
            *entry = (now, 0);
        }
        f(entry)
    }

    /// Khoá này đã dùng hết số lần trong cửa sổ hiện tại chưa (không tính thêm lần nào).
    pub fn exhausted(&self, key: &str) -> bool {
        self.with_entry(key, |(_, n)| *n >= self.limit)
    }

    /// Ghi thêm một lần cho khoá.
    pub fn record(&self, key: &str) {
        self.with_entry(key, |(_, n)| *n = n.saturating_add(1));
    }

    /// Ghi một lần rồi trả `true` nếu vẫn trong giới hạn.
    pub fn allow(&self, key: &str) -> bool {
        self.with_entry(key, |(_, n)| {
            *n = n.saturating_add(1);
            *n <= self.limit
        })
    }
}

/// Các bộ giới hạn của máy chủ, dùng chung giữa các yêu cầu.
pub struct Limits {
    /// Nhận lớp bằng khoá cũ, theo giáo viên.
    pub claim: RateLimiter,
    /// Tra mã lớp và vào lớp bằng mã không có, theo IP.
    pub class_code: RateLimiter,
    /// Yêu cầu xoá dữ liệu từ trang chính sách, theo IP.
    pub deletion: RateLimiter,
    /// Sự kiện tự luyện của học sinh lớp thử nghiệm, theo học sinh.
    pub events: RateLimiter,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            claim: RateLimiter::new(10, Duration::from_secs(60)),
            class_code: RateLimiter::new(30, Duration::from_secs(60)),
            deletion: RateLimiter::new(10, Duration::from_secs(60)),
            events: RateLimiter::new(60, Duration::from_secs(3600)),
        }
    }
}

pub fn too_many() -> ApiError {
    ApiError(StatusCode::TOO_MANY_REQUESTS, "Thử quá nhiều lần, đợi một phút rồi thử lại.".into())
}

/// Địa chỉ người gửi để đếm giới hạn. Chỉ tin `x-readclue-client-ip` khi máy chủ đặt
/// `READCLUE_PROXY_SECRET` và header `x-readclue-proxy` khớp (cổng web của bản triển khai, xem
/// design `deploy-demo` mục 3); mọi trường hợp khác dùng địa chỉ kết nối. Không ghi IP ra nhật ký.
pub fn client_ip(headers: &HeaderMap, peer: Option<SocketAddr>) -> String {
    let secret = std::env::var("READCLUE_PROXY_SECRET").unwrap_or_default();
    if !secret.trim().is_empty() {
        let given = headers.get("x-readclue-proxy").and_then(|v| v.to_str().ok()).unwrap_or_default();
        // So băm để thời gian so sánh không phụ thuộc nội dung khoá.
        if Sha256::digest(given.trim().as_bytes()) == Sha256::digest(secret.trim().as_bytes()) {
            let forwarded = headers.get("x-readclue-client-ip").and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse::<std::net::IpAddr>().ok());
            if let Some(ip) = forwarded {
                return ip.to_string();
            }
        }
    }
    peer.map(|p| p.ip().to_string()).unwrap_or_else(|| "khong-ro".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allow_dem_ca_lan_dung() {
        let l = RateLimiter::new(2, Duration::from_secs(60));
        assert!(l.allow("a"));
        assert!(l.allow("a"));
        assert!(!l.allow("a"));
        assert!(l.allow("b"), "khoá khác đếm riêng");
    }

    #[test]
    fn chi_ghi_lan_truot_thi_lan_dung_khong_ton_luot() {
        let l = RateLimiter::new(2, Duration::from_secs(60));
        assert!(!l.exhausted("ip"));
        l.record("ip");
        l.record("ip");
        assert!(l.exhausted("ip"));
    }

    #[test]
    fn het_cua_so_thi_dem_lai() {
        let l = RateLimiter::new(1, Duration::from_millis(20));
        assert!(l.allow("a"));
        assert!(!l.allow("a"));
        std::thread::sleep(Duration::from_millis(30));
        assert!(l.allow("a"));
    }

    #[test]
    fn khong_co_khoa_proxy_thi_bo_qua_header_ip() {
        let mut h = HeaderMap::new();
        h.insert("x-readclue-client-ip", "1.2.3.4".parse().unwrap());
        let peer: SocketAddr = "10.0.0.9:5000".parse().unwrap();
        // Test không đặt READCLUE_PROXY_SECRET: header IP do người gửi tự điền bị bỏ qua.
        if std::env::var("READCLUE_PROXY_SECRET").is_err() {
            assert_eq!(client_ip(&h, Some(peer)), "10.0.0.9");
        }
        assert_eq!(client_ip(&HeaderMap::new(), None), "khong-ro");
    }
}
