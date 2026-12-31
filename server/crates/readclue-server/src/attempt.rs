//! Mã lần làm có chữ ký (change `add-revise-loop`, design D1).
//!
//! Lần nộp đầu trả mã `base64url(payload).base64url(HMAC-SHA256(khoá, payload))`. Payload ghi
//! văn bản (hoặc đề), bài nộp của học sinh trong lớp, hạn 24 giờ và trạng thái, điểm lần đầu của
//! từng câu. Sửa, bỏ sửa và gợi ý đều cần mã này, nên đáp án không lộ trước khi nộp mà máy chủ
//! không phải lưu gì cho học sinh tự luyện.
//!
//! "Mỗi câu sửa một lần": bài giao do cơ sở dữ liệu chặn (`revision::save_revision`). Với tự
//! luyện, [`SpentQuestions`] nhớ trong bộ nhớ (không ghi đĩa) cặp (mã lần làm, câu) đã sửa hoặc
//! bỏ sửa cho tới khi mã hết hạn, để gửi lại mã cũ cũng bị từ chối.

use std::collections::HashMap;
use std::sync::Mutex;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use hmac::{Hmac, Mac};
use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use uuid::Uuid;

use crate::revision::TrangThai;

type HmacSha256 = Hmac<Sha256>;

/// Phiên bản payload.
pub const VERSION: u8 = 1;
/// Hạn của mã: 24 giờ kể từ lần nộp đầu (sửa, bỏ sửa không gia hạn).
pub const VALID_FOR_SECS: i64 = 24 * 60 * 60;
/// Độ dài tối thiểu của `READCLUE_ATTEMPT_SECRET`.
pub const MIN_SECRET_BYTES: usize = 32;

/// Trạng thái một câu trong mã lần làm.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuestionState {
    pub id: Uuid,
    pub t: TrangThai,
    /// Điểm lần đầu (khoá).
    pub d: f32,
    /// Phán định từng ý lần đầu (chỉ câu trả lời ngắn), để gợi ý nhắm đúng ý còn thiếu.
    pub y: Option<Vec<bool>>,
    /// Điểm lần sửa, chỉ có khi `t = da_sua`. Giúp tính điểm sau sửa của cả bài khi học sinh
    /// sửa từng câu bằng nhiều yêu cầu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r: Option<f32>,
}

/// Nội dung đã kiểm của một mã lần làm.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attempt {
    pub v: u8,
    /// Văn bản (bài luyện) hoặc đề (T31).
    pub p: Uuid,
    /// Bài nộp của học sinh trong lớp; `None` khi tự luyện.
    pub s: Option<Uuid>,
    pub iat: i64,
    pub exp: i64,
    /// Mã ngẫu nhiên của lần làm, dùng cho [`SpentQuestions`].
    pub jti: String,
    pub q: Vec<QuestionState>,
}

impl Attempt {
    pub fn question(&self, id: Uuid) -> Option<&QuestionState> {
        self.q.iter().find(|q| q.id == id)
    }

    pub fn question_mut(&mut self, id: Uuid) -> Option<&mut QuestionState> {
        self.q.iter_mut().find(|q| q.id == id)
    }
}

/// Lý do mã bị từ chối. Mọi lý do đều trả 400 và không trả đáp án.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttemptError {
    Malformed,
    BadSignature,
    Expired,
    WrongPassage,
}

impl AttemptError {
    pub fn message(self) -> &'static str {
        match self {
            AttemptError::Expired => "Lượt sửa này đã hết hạn sau 24 giờ. Em làm lại bài để được sửa tiếp nhé.",
            AttemptError::WrongPassage => "Lượt sửa này không thuộc bài em đang mở. Em làm lại bài để được sửa tiếp nhé.",
            AttemptError::Malformed | AttemptError::BadSignature => "Lượt sửa này không còn dùng được. Em làm lại bài để được sửa tiếp nhé.",
        }
    }
}

/// Khoá ký mã lần làm. Không in ra nhật ký.
pub struct AttemptKey(Vec<u8>);

impl std::fmt::Debug for AttemptKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AttemptKey(..)")
    }
}

impl AttemptKey {
    /// Khoá từ chuỗi bí mật, ít nhất [`MIN_SECRET_BYTES`] byte.
    pub fn new(secret: &[u8]) -> Result<Self, String> {
        if secret.len() < MIN_SECRET_BYTES {
            return Err(format!("READCLUE_ATTEMPT_SECRET cần ít nhất {MIN_SECRET_BYTES} byte"));
        }
        Ok(Self(secret.to_vec()))
    }

    /// Khoá ngẫu nhiên: khởi động lại máy chủ thì mọi mã đang dùng mất hiệu lực.
    pub fn random() -> Self {
        let bytes: [u8; 32] = rand::thread_rng().gen();
        Self(bytes.to_vec())
    }

    /// Đọc `READCLUE_ATTEMPT_SECRET`. Chưa đặt thì sinh khoá ngẫu nhiên và ghi cảnh báo. Đặt mà
    /// quá ngắn thì báo lỗi, để không chạy với khoá yếu.
    pub fn from_env() -> anyhow::Result<Self> {
        let secret = std::env::var("READCLUE_ATTEMPT_SECRET").unwrap_or_default();
        let secret = secret.trim();
        if secret.is_empty() {
            tracing::warn!("chưa đặt READCLUE_ATTEMPT_SECRET: dùng khoá ngẫu nhiên, khởi động lại thì học sinh mất quyền sửa bài đang làm dở");
            return Ok(Self::random());
        }
        Self::new(secret.as_bytes()).map_err(|e| anyhow::anyhow!(e))
    }

    /// Chuỗi 128 bit suy từ khoá và `label`: đoán không được nếu không có khoá, và dựng lại được mà
    /// không phải lưu.
    pub fn derive(&self, label: &str) -> String {
        let mut mac = self.mac();
        mac.update(label.as_bytes());
        hex::encode(&mac.finalize().into_bytes()[..16])
    }

    fn mac(&self) -> HmacSha256 {
        HmacSha256::new_from_slice(&self.0).expect("HMAC nhận khoá mọi độ dài")
    }
}

/// Phát mã cho lần nộp đầu, hạn 24 giờ kể từ bây giờ.
pub fn issue(key: &AttemptKey, p: Uuid, s: Option<Uuid>, q: &[QuestionState]) -> String {
    let now = chrono::Utc::now().timestamp();
    let jti = URL_SAFE_NO_PAD.encode(rand::thread_rng().gen::<[u8; 12]>());
    encode(key, &Attempt { v: VERSION, p, s, iat: now, exp: now + VALID_FOR_SECS, jti, q: q.to_vec() })
}

/// Ký lại một lần làm (sau khi sửa hoặc bỏ sửa đổi trạng thái câu). Giữ nguyên hạn và `jti`.
pub fn encode(key: &AttemptKey, attempt: &Attempt) -> String {
    let payload = serde_json::to_vec(attempt).expect("Attempt luôn ghi được thành JSON");
    let mut mac = key.mac();
    mac.update(&payload);
    let sig = mac.finalize().into_bytes();
    format!("{}.{}", URL_SAFE_NO_PAD.encode(&payload), URL_SAFE_NO_PAD.encode(sig))
}

/// Kiểm mã cho văn bản (hoặc đề) `p` ở thời điểm hiện tại.
pub fn verify(key: &AttemptKey, token: &str, p: Uuid) -> Result<Attempt, AttemptError> {
    verify_at(key, token, p, chrono::Utc::now().timestamp())
}

/// Như [`verify`] với thời điểm cho trước (giây Unix). Thứ tự: định dạng → chữ ký (so sánh hằng
/// thời gian) → phiên bản → hạn → văn bản.
pub fn verify_at(key: &AttemptKey, token: &str, p: Uuid, now: i64) -> Result<Attempt, AttemptError> {
    let (payload, sig) = token.trim().split_once('.').ok_or(AttemptError::Malformed)?;
    let payload = URL_SAFE_NO_PAD.decode(payload).map_err(|_| AttemptError::Malformed)?;
    let sig = URL_SAFE_NO_PAD.decode(sig).map_err(|_| AttemptError::Malformed)?;
    let mut mac = key.mac();
    mac.update(&payload);
    mac.verify_slice(&sig).map_err(|_| AttemptError::BadSignature)?;
    let attempt: Attempt = serde_json::from_slice(&payload).map_err(|_| AttemptError::Malformed)?;
    if attempt.v != VERSION {
        return Err(AttemptError::Malformed);
    }
    if now >= attempt.exp {
        return Err(AttemptError::Expired);
    }
    if attempt.p != p {
        return Err(AttemptError::WrongPassage);
    }
    Ok(attempt)
}

// ---------- Câu đã dùng quyền sửa (tự luyện) ----------

/// Bắt đầu dọn mục hết hạn khi số mục vượt mức này.
const PRUNE_AT: usize = 10_000;
/// Trần số mục: vượt thì bỏ bớt mục cũ nhất (mã gần hết hạn), để không ai làm đầy bộ nhớ.
const MAX_ENTRIES: usize = 200_000;

/// Cặp (`jti`, câu) đã sửa hoặc bỏ sửa, nhớ tới khi mã hết hạn. Chỉ ở trong bộ nhớ, không có
/// nội dung bài làm hay định danh học sinh; khởi động lại thì mất (chấp nhận được, như design D1).
#[derive(Debug, Default)]
pub struct SpentQuestions {
    inner: Mutex<HashMap<(String, Uuid), i64>>,
}

impl SpentQuestions {
    /// Giữ quyền sửa của mọi câu `ids` cùng lúc. `false` khi có câu đã dùng quyền (không giữ câu
    /// nào). Gọi [`SpentQuestions::release`] nếu sau đó việc sửa thất bại.
    pub fn claim(&self, attempt: &Attempt, ids: &[Uuid], now: i64) -> bool {
        let mut map = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if ids.iter().any(|id| map.get(&(attempt.jti.clone(), *id)).is_some_and(|exp| *exp > now)) {
            return false;
        }
        if map.len() >= PRUNE_AT {
            map.retain(|_, exp| *exp > now);
        }
        if map.len() >= MAX_ENTRIES {
            let cutoff = now + VALID_FOR_SECS / 2;
            map.retain(|_, exp| *exp > cutoff);
        }
        for id in ids {
            map.insert((attempt.jti.clone(), *id), attempt.exp);
        }
        true
    }

    /// Câu `id` của lần làm này đã dùng quyền sửa (sửa hoặc bỏ sửa) chưa. Chỉ đọc, không giữ chỗ:
    /// đường gợi ý dùng để mã cũ không xin được gợi ý cho câu đã chốt.
    pub fn is_spent(&self, attempt: &Attempt, id: Uuid, now: i64) -> bool {
        let map = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        map.get(&(attempt.jti.clone(), id)).is_some_and(|exp| *exp > now)
    }

    /// Trả lại quyền sửa khi việc sửa không thành (lỗi máy chủ).
    pub fn release(&self, attempt: &Attempt, ids: &[Uuid]) {
        let mut map = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        for id in ids {
            map.remove(&(attempt.jti.clone(), *id));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> AttemptKey {
        AttemptKey::new(b"khoa-thu-nghiem-du-ba-muoi-hai-byte!").unwrap()
    }

    fn states(a: Uuid, b: Uuid) -> Vec<QuestionState> {
        vec![
            QuestionState { id: a, t: TrangThai::ChoSua, d: 0.5, y: Some(vec![true, false]), r: None },
            QuestionState { id: b, t: TrangThai::Chot, d: 1.0, y: None, r: None },
        ]
    }

    #[test]
    fn ma_dung_thi_qua() {
        let (p, s, a, b) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let token = issue(&key(), p, Some(s), &states(a, b));
        let attempt = verify(&key(), &token, p).unwrap();
        assert_eq!(attempt.s, Some(s));
        assert_eq!(attempt.q, states(a, b));
        assert_eq!(attempt.exp - attempt.iat, VALID_FOR_SECS);
        assert!(!token.contains('='), "base64url không đệm");
        // Ký lại giữ nguyên hạn và jti.
        let mut changed = attempt.clone();
        changed.question_mut(a).unwrap().t = TrangThai::DaSua;
        changed.question_mut(a).unwrap().r = Some(1.0);
        let again = verify(&key(), &encode(&key(), &changed), p).unwrap();
        assert_eq!(again.exp, attempt.exp);
        assert_eq!(again.jti, attempt.jti);
        assert_eq!(again.question(a).unwrap().r, Some(1.0));
    }

    // Scenario "Mã bị sửa": đổi một câu từ chốt sang chờ sửa thì chữ ký không khớp.
    #[test]
    fn doi_chot_thanh_cho_sua_thi_sai_chu_ky() {
        let (p, a, b) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let token = issue(&key(), p, None, &states(a, b));
        let (payload, sig) = token.split_once('.').unwrap();
        let json = String::from_utf8(URL_SAFE_NO_PAD.decode(payload).unwrap()).unwrap();
        assert!(json.contains("\"chot\""));
        let forged = json.replace("\"chot\"", "\"cho_sua\"");
        let forged = format!("{}.{sig}", URL_SAFE_NO_PAD.encode(forged));
        assert_eq!(verify(&key(), &forged, p), Err(AttemptError::BadSignature));
        // Đổi một ký tự bất kỳ của chữ ký cũng bị từ chối.
        let mut chars: Vec<char> = token.chars().collect();
        let last = chars.len() - 2;
        chars[last] = if chars[last] == 'A' { 'B' } else { 'A' };
        assert!(verify(&key(), &chars.into_iter().collect::<String>(), p).is_err());
        // Khoá khác thì chữ ký khác.
        let other = AttemptKey::new(&[7u8; 32]).unwrap();
        assert_eq!(verify(&other, &token, p), Err(AttemptError::BadSignature));
    }

    #[test]
    fn het_han_bi_tu_choi() {
        let (p, a, b) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let token = issue(&key(), p, None, &states(a, b));
        let now = chrono::Utc::now().timestamp();
        assert!(verify_at(&key(), &token, p, now + VALID_FOR_SECS - 60).is_ok());
        assert_eq!(verify_at(&key(), &token, p, now + VALID_FOR_SECS + 1), Err(AttemptError::Expired));
    }

    #[test]
    fn khac_van_ban_bi_tu_choi() {
        let (p, a, b) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let token = issue(&key(), p, None, &states(a, b));
        assert_eq!(verify(&key(), &token, Uuid::new_v4()), Err(AttemptError::WrongPassage));
    }

    #[test]
    fn ma_sai_dinh_dang_bi_tu_choi() {
        let p = Uuid::new_v4();
        for bad in ["", "abc", "a.b.c", "!!!.???"] {
            assert!(verify(&key(), bad, p).is_err(), "{bad}");
        }
        assert!(AttemptKey::new(b"ngan").is_err(), "khoá dưới 32 byte bị từ chối");
        assert_eq!(format!("{:?}", key()), "AttemptKey(..)", "không in khoá");
    }

    #[test]
    fn moi_cau_chi_dung_quyen_sua_mot_lan() {
        let (p, a, b) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let attempt = verify(&key(), &issue(&key(), p, None, &states(a, b)), p).unwrap();
        let spent = SpentQuestions::default();
        let now = attempt.iat;
        assert!(spent.claim(&attempt, &[a], now));
        assert!(!spent.claim(&attempt, &[a], now), "lần hai cùng mã bị từ chối");
        assert!(!spent.claim(&attempt, &[b, a], now), "một câu đã dùng thì cả yêu cầu bị từ chối");
        assert!(spent.claim(&attempt, &[b], now), "câu kia vẫn còn quyền");
        spent.release(&attempt, &[a]);
        assert!(spent.claim(&attempt, &[a], now), "trả lại quyền khi sửa không thành");
        // Lần làm khác (jti khác) không bị ảnh hưởng.
        let other = verify(&key(), &issue(&key(), p, None, &states(a, b)), p).unwrap();
        assert!(spent.claim(&other, &[a], now));
    }
}
