//! Máy đọc và máy nghe tự chạy (`giong/may-giong.py`: VieNeu-TTS đọc, Whisper chép lời).
//!
//! Chỉ nối tới máy của mình: địa chỉ phải là `localhost`, địa chỉ mạng riêng hoặc tên nội bộ không có dấu chấm. Lời và
//! tiếng của học sinh vì vậy không rời hệ thống; `llm-gateway/tests/no_bypass.rs` canh điều này.

use std::net::IpAddr;
use std::time::Duration;

use anyhow::{bail, Context};
use reqwest::Client;
use serde_json::{json, Value};

/// Tiếng gửi lên để chép: PCM 16 bit, 16 kHz, một kênh, tối đa 30 giây.
pub const MAX_PCM: usize = 16_000 * 2 * 30;

pub struct Voice {
    http: Client,
    base: String,
}

/// Địa chỉ có nằm trong hệ thống của mình không.
fn is_own_host(host: &str) -> bool {
    match host.trim_matches(['[', ']']).parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) => ip.is_loopback() || ip.is_private(),
        Ok(IpAddr::V6(ip)) => ip.is_loopback(),
        Err(_) => host == "localhost" || (!host.is_empty() && !host.contains('.')),
    }
}

impl Voice {
    pub fn new(url: &str) -> anyhow::Result<Self> {
        let parsed = reqwest::Url::parse(url).context("READCLUE_VOICE_URL không phải địa chỉ hợp lệ")?;
        if !parsed.host_str().is_some_and(is_own_host) {
            bail!("READCLUE_VOICE_URL phải là máy trong mạng riêng, để tiếng và lời của học sinh không ra ngoài");
        }
        let http = Client::builder().timeout(Duration::from_secs(30)).redirect(reqwest::redirect::Policy::none()).no_proxy().build()?;
        Ok(Self { http, base: url.trim_end_matches('/').to_string() })
    }

    /// Bỏ trống `READCLUE_VOICE_URL` thì không có tiếng cho lời trả lời, chỉ có chữ.
    pub fn from_env() -> anyhow::Result<Option<Self>> {
        match std::env::var("READCLUE_VOICE_URL").map(|v| v.trim().to_string()) {
            Ok(url) if !url.is_empty() => Self::new(&url).map(Some),
            _ => Ok(None),
        }
    }

    /// Đọc `loi` bằng giọng `giong`, trả về MP3.
    pub async fn speak(&self, giong: &str, loi: &str) -> anyhow::Result<Vec<u8>> {
        let r = self.http.post(format!("{}/doc", self.base)).json(&json!({ "giong": giong, "loi": loi })).send().await?.error_for_status()?;
        Ok(r.bytes().await?.to_vec())
    }

    /// Chép tiếng thành chữ. `bai`: chữ trong bài đang đọc, để máy nghe đúng từ cổ, từ láy. Máy nghe không giữ lại tiếng.
    pub async fn listen(&self, pcm: Vec<u8>, bai: &str) -> anyhow::Result<String> {
        let r: Value = self.http.post(format!("{}/nghe", self.base)).query(&[("bai", bai)]).body(pcm).send().await?.error_for_status()?.json().await?;
        Ok(r["chu"].as_str().unwrap_or_default().trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chi_noi_toi_may_trong_mang_rieng() {
        for ok in ["http://127.0.0.1:8099", "http://localhost:8099/", "http://10.0.0.4", "http://may-giong:80", "http://[::1]:8099"] {
            assert!(Voice::new(ok).is_ok(), "{ok}");
        }
        for no in ["https://api.vieneu.io/api/v1", "http://8.8.8.8", "http://localhost.vidu.vn", "http://user@vidu.vn", "khong-phai-dia-chi"] {
            assert!(Voice::new(no).is_err(), "{no}");
        }
    }
}
