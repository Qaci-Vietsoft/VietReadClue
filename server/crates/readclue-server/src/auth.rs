//! Đăng nhập giáo viên bằng Google (Firebase Auth) và phiên riêng của máy chủ ReadClue.
//!
//! Trình duyệt đăng nhập Google qua Firebase, gửi ID token tới `POST /api/auth/login`. Máy chủ
//! kiểm chữ ký RS256 bằng khoá công khai của Google ([`crate::google_keys`]), kiểm đúng dự án
//! (`aud`, `iss`), hạn dùng, email đã xác minh và cách đăng nhập là Google, rồi cấp mã phiên
//! 30 ngày. Máy chủ chỉ lưu băm SHA-256 của mã phiên. Các yêu cầu sau gửi
//! `Authorization: Bearer <mã phiên>`; ID token của Google không bao giờ dùng làm phiên.
//!
//! Học sinh không có tài khoản: không đường nào của học sinh đi qua mô-đun này.
//!
//! Giao diện chung cho các change phía giáo viên (T27-2, T32, T33): [`current_teacher`] lấy
//! giáo viên đang đăng nhập, [`owned_class`] kiểm lớp thuộc giáo viên đó.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::async_trait;
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::Json;
use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use uuid::Uuid;

pub use crate::google_keys::GoogleSigningKeys;
use crate::{ApiError, AppState};

/// Phiên giáo viên sống 30 ngày kể từ lúc đăng nhập.
const SESSION_DAYS: i32 = 30;

const NOT_CONFIGURED: &str = "Máy chủ chưa bật đăng nhập giáo viên.";

// ---------- Cấu hình ----------

/// Kiểu đăng nhập máy chủ dùng, chọn từ cấu hình lúc khởi động.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthMode {
    /// Đăng nhập Google thật qua dự án Firebase này.
    Firebase { project_id: String },
    /// Đăng nhập phát triển theo tên, không kiểm Google. Chỉ bật khi người vận hành yêu cầu rõ.
    Dev,
}

impl AuthMode {
    /// Có dự án Firebase thì chỉ đăng nhập Google; đăng nhập phát triển chỉ dùng khi không có
    /// Firebase và được bật rõ ràng; không có gì thì tắt chức năng giáo viên (`None`).
    pub fn choose(firebase_project: Option<&str>, dev_auth: bool) -> Option<Self> {
        match firebase_project.map(str::trim).filter(|p| !p.is_empty()) {
            Some(project) => Some(Self::Firebase { project_id: project.to_string() }),
            None if dev_auth => Some(Self::Dev),
            None => None,
        }
    }

    /// Đọc `READCLUE_FIREBASE_PROJECT_ID` và `READCLUE_DEV_AUTH=1`.
    pub fn from_env() -> Option<Self> {
        let project = std::env::var("READCLUE_FIREBASE_PROJECT_ID").ok();
        let dev = std::env::var("READCLUE_DEV_AUTH").is_ok_and(|v| v.trim() == "1");
        let mode = Self::choose(project.as_deref(), dev);
        if dev && matches!(mode, Some(Self::Firebase { .. })) {
            tracing::warn!("đã đặt READCLUE_FIREBASE_PROJECT_ID: bỏ qua READCLUE_DEV_AUTH, chỉ nhận đăng nhập Google");
        }
        mode
    }
}

/// Dựng bộ đăng nhập giáo viên từ biến môi trường; `None` khi chưa cấu hình.
pub fn auth_from_env() -> Option<Arc<TeacherAuth>> {
    let auth = match AuthMode::from_env()? {
        AuthMode::Firebase { project_id } => {
            tracing::info!(%project_id, "đăng nhập giáo viên bằng Google (Firebase)");
            TeacherAuth::Firebase(FirebaseVerifier::new(project_id, Arc::new(GoogleSigningKeys::new())))
        }
        AuthMode::Dev => {
            tracing::warn!("READCLUE_DEV_AUTH=1: đăng nhập giáo viên theo tên, KHÔNG kiểm Google — chỉ dùng trên máy phát triển");
            TeacherAuth::Dev
        }
    };
    Some(Arc::new(auth))
}

/// Bộ đăng nhập giáo viên đang bật.
pub enum TeacherAuth {
    Firebase(FirebaseVerifier),
    Dev,
}

impl TeacherAuth {
    /// Tên kiểu đăng nhập cho `/api/health`, để trang web biết hiện nút nào.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Firebase(_) => "google",
            Self::Dev => "dev",
        }
    }
}

// ---------- Kiểm ID token của Google ----------

/// Nguồn khoá công khai dùng để kiểm chữ ký ID token của Firebase, tra theo `kid`.
/// Bản thật là [`GoogleSigningKeys`]; test dùng bản giả với khoá RSA tự ký.
#[async_trait]
pub trait SigningKeys: Send + Sync {
    async fn key(&self, kid: &str) -> Result<DecodingKey, ApiError>;
}

/// Kiểm ID token Firebase của một dự án.
pub struct FirebaseVerifier {
    project_id: String,
    keys: Arc<dyn SigningKeys>,
}

/// Định danh Google đã kiểm. Chỉ giữ những gì ReadClue lưu: không ảnh đại diện, không gì khác.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleIdentity {
    pub sub: String,
    pub email: String,
    pub name: Option<String>,
}

#[derive(Deserialize)]
struct FirebaseClaims {
    sub: String,
    iat: i64,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    email_verified: bool,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    firebase: FirebaseInfo,
}

#[derive(Deserialize, Default)]
struct FirebaseInfo {
    #[serde(default)]
    sign_in_provider: String,
}

impl FirebaseVerifier {
    pub fn new(project_id: impl Into<String>, keys: Arc<dyn SigningKeys>) -> Self {
        Self { project_id: project_id.into(), keys }
    }

    /// Trả định danh nếu ID token hợp lệ: chữ ký RS256 bằng khoá Google, đúng dự án và nhà phát
    /// hành, còn hạn, email đã xác minh, đăng nhập bằng Google. Mọi sai lệch là 401.
    pub async fn verify(&self, id_token: &str) -> Result<GoogleIdentity, ApiError> {
        let id_token = id_token.trim();
        let header = decode_header(id_token).map_err(|_| ApiError::unauthorized())?;
        if header.alg != Algorithm::RS256 {
            return Err(ApiError::unauthorized());
        }
        let kid = header.kid.ok_or_else(ApiError::unauthorized)?;
        let key = self.keys.key(&kid).await?;
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_audience(&[&self.project_id]);
        validation.set_issuer(&[format!("https://securetoken.google.com/{}", self.project_id)]);
        validation.set_required_spec_claims(&["exp", "iat", "aud", "iss", "sub"]);
        let claims = decode::<FirebaseClaims>(id_token, &key, &validation).map_err(|_| ApiError::unauthorized())?.claims;

        // Token cấp "trong tương lai" (lệch giờ quá một phút) cũng không nhận.
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
        if claims.iat > now + 60 {
            return Err(ApiError::unauthorized());
        }
        if claims.sub.is_empty() || claims.sub.len() > 128 || !claims.email_verified {
            return Err(ApiError::unauthorized());
        }
        // Chỉ giáo viên đăng nhập bằng Google; email/mật khẩu hay ẩn danh của Firebase thì không.
        if claims.firebase.sign_in_provider != "google.com" {
            return Err(ApiError::unauthorized());
        }
        let email = claims
            .email
            .map(|e| e.trim().to_lowercase())
            .filter(|e| e.contains('@') && e.len() <= 256)
            .ok_or_else(ApiError::unauthorized)?;
        let name = claims.name.map(|n| n.trim().chars().take(100).collect::<String>()).filter(|n| !n.is_empty());
        Ok(GoogleIdentity { sub: claims.sub, email, name })
    }
}

// ---------- Phiên ----------

fn hash_session(token: &str) -> String {
    hex::encode(Sha256::digest(token.trim().as_bytes()))
}

fn new_session_token() -> String {
    let bytes: [u8; 24] = rand::thread_rng().gen();
    hex::encode(bytes)
}

fn provider(state: &AppState) -> Result<&TeacherAuth, ApiError> {
    state.auth.as_deref().ok_or_else(|| ApiError::unavailable(NOT_CONFIGURED))
}

fn bearer(headers: &HeaderMap) -> Result<&str, ApiError> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .ok_or_else(ApiError::unauthorized)
}

/// Giáo viên đang đăng nhập.
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Teacher {
    pub id: Uuid,
    pub email: String,
    pub display_name: Option<String>,
    /// Quản trị: email nằm trong `READCLUE_ADMIN_EMAILS`. Không lưu trong cơ sở dữ liệu, tính lại
    /// mỗi lần đọc phiên, nên bỏ email khỏi biến môi trường là mất quyền ngay.
    #[sqlx(skip)]
    pub is_admin: bool,
}

impl Teacher {
    fn with_role(mut self) -> Self {
        self.is_admin = is_admin_email(&self.email);
        self
    }
}

/// Email quản trị lấy từ `READCLUE_ADMIN_EMAILS` (cách nhau bằng dấu phẩy, không phân biệt hoa
/// thường). Đặt ở cấu hình máy chủ, không ghi vào mã nguồn. Đăng nhập Google chỉ nhận email đã
/// xác minh, nên chỉ chủ hộp thư mới có quyền này.
pub fn is_admin_email(email: &str) -> bool {
    admin_listed(&std::env::var("READCLUE_ADMIN_EMAILS").unwrap_or_default(), email)
}

fn admin_listed(list: &str, email: &str) -> bool {
    let email = email.trim().to_lowercase();
    !email.is_empty() && list.split(',').any(|e| e.trim().to_lowercase() == email)
}

/// Lấy giáo viên từ `Authorization: Bearer <mã phiên>`. Chưa cấu hình đăng nhập → 503;
/// thiếu, sai hoặc hết hạn phiên → 401.
pub async fn current_teacher(state: &AppState, headers: &HeaderMap) -> Result<Teacher, ApiError> {
    provider(state)?;
    let token = bearer(headers)?;
    sqlx::query_as::<_, Teacher>(
        "SELECT t.id, t.email, t.display_name FROM teacher_sessions s JOIN teachers t ON t.id = s.teacher_id
         WHERE s.token_hash = $1 AND s.expires_at > now()",
    )
    .bind(hash_session(token))
    .fetch_optional(&state.pool)
    .await?
    .map(Teacher::with_role)
    .ok_or_else(ApiError::unauthorized)
}

/// Lớp thuộc giáo viên.
#[derive(Debug, Clone, FromRow)]
pub struct ClassRow {
    pub id: Uuid,
    pub name: String,
    pub code: String,
}

/// Lớp `class_id` nếu thuộc giáo viên (quản trị mở được mọi lớp); lớp của người khác hay không
/// tồn tại đều trả 404 như nhau, để không lộ lớp nào có thật.
pub async fn owned_class(state: &AppState, teacher: &Teacher, class_id: Uuid) -> Result<ClassRow, ApiError> {
    sqlx::query_as::<_, ClassRow>("SELECT id, name, code FROM classes WHERE id = $1 AND ($3 OR teacher_id = $2)")
        .bind(class_id)
        .bind(teacher.id)
        .bind(teacher.is_admin)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("Không tìm thấy lớp."))
}

/// Tạo giáo viên nếu chưa có (cập nhật email, tên nếu đã có) rồi mở phiên mới, trả mã phiên.
async fn start_session(state: &AppState, identity: &GoogleIdentity) -> Result<(String, Teacher), ApiError> {
    let mut tx = state.pool.begin().await?;
    // Dọn phiên hết hạn ngay lúc đăng nhập, khỏi cần tác vụ nền.
    sqlx::query("DELETE FROM teacher_sessions WHERE expires_at < now()").execute(&mut *tx).await?;
    // Bản trình diễn: người trình bày đăng nhập bằng đúng email thì nhận giáo viên mẫu.
    if state.demo {
        sqlx::query("UPDATE teachers SET google_sub = $1 WHERE id = $2 AND google_sub = $3 AND lower(email) = lower($4) AND NOT EXISTS (SELECT 1 FROM teachers WHERE google_sub = $1)")
            .bind(&identity.sub)
            .bind(crate::demo::TEACHER)
            .bind(crate::demo::TEACHER_SUB)
            .bind(&identity.email)
            .execute(&mut *tx)
            .await?;
    }
    let teacher = sqlx::query_as::<_, Teacher>(
        "INSERT INTO teachers (google_sub, email, display_name) VALUES ($1, $2, $3)
         ON CONFLICT (google_sub) DO UPDATE SET email = EXCLUDED.email, display_name = EXCLUDED.display_name
         RETURNING id, email, display_name",
    )
    .bind(&identity.sub)
    .bind(&identity.email)
    .bind(&identity.name)
    .fetch_one(&mut *tx)
    .await?
    .with_role();
    let token = new_session_token();
    sqlx::query("INSERT INTO teacher_sessions (token_hash, teacher_id, expires_at) VALUES ($1, $2, now() + make_interval(days => $3))")
        .bind(hash_session(&token))
        .bind(teacher.id)
        .bind(SESSION_DAYS)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok((token, teacher))
}

/// Đăng nhập phát triển: định danh `dev:<tên>`, không kiểm gì với Google.
fn dev_identity(subject: &str) -> Result<GoogleIdentity, ApiError> {
    let name = subject.trim();
    if name.is_empty() || name.chars().count() > 100 {
        return Err(ApiError::bad("Tên đăng nhập thử cần từ 1 đến 100 ký tự."));
    }
    Ok(GoogleIdentity { sub: format!("dev:{name}"), email: name.to_lowercase(), name: Some(name.to_string()) })
}

// ---------- Đường API ----------

/// Đăng nhập Google gửi `{"id_token"}`; đăng nhập phát triển gửi `{"subject"}`.
#[derive(Deserialize)]
pub(crate) struct LoginIn {
    #[serde(default)]
    id_token: Option<String>,
    #[serde(default)]
    subject: Option<String>,
}

pub(crate) async fn login(State(state): State<AppState>, Json(input): Json<LoginIn>) -> Result<Json<Value>, ApiError> {
    let identity = match (provider(&state)?, input) {
        (TeacherAuth::Firebase(verifier), LoginIn { id_token: Some(token), .. }) => verifier.verify(&token).await?,
        // Đã bật Google thì đăng nhập phát triển (theo tên) luôn bị từ chối.
        (TeacherAuth::Firebase(_), _) => return Err(ApiError::unauthorized()),
        (TeacherAuth::Dev, LoginIn { subject: Some(subject), .. }) => dev_identity(&subject)?,
        (TeacherAuth::Dev, _) => return Err(ApiError::bad("Máy chủ đang dùng đăng nhập thử: gửi tên giáo viên.")),
    };
    let (token, teacher) = start_session(&state, &identity).await?;
    Ok(Json(json!({ "token": token, "teacher": teacher })))
}

pub(crate) async fn me(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<Teacher>, ApiError> {
    Ok(Json(current_teacher(&state, &headers).await?))
}

pub(crate) async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Result<StatusCode, ApiError> {
    provider(&state)?;
    let token = bearer(&headers)?;
    sqlx::query("DELETE FROM teacher_sessions WHERE token_hash = $1").bind(hash_session(token)).execute(&state.pool).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_quan_tri_khop_khong_phan_biet_hoa_thuong_va_khoang_trang() {
        let list = " a@x.vn, Quan.Tri@Truong.edu.vn ";
        assert!(admin_listed(list, "quan.tri@truong.edu.vn"));
        assert!(admin_listed(list, "A@X.VN"));
        assert!(!admin_listed(list, "b@x.vn"));
        assert!(!admin_listed(list, "x.vn"));
        assert!(!admin_listed("", ""));
        assert!(!admin_listed(" , ", ""));
    }

    #[test]
    fn khong_cau_hinh_gi_thi_tat_dang_nhap() {
        assert_eq!(AuthMode::choose(None, false), None);
        assert_eq!(AuthMode::choose(Some("  "), false), None, "chuỗi rỗng coi như chưa đặt");
    }

    #[test]
    fn chi_bat_dang_nhap_phat_trien_khi_yeu_cau_ro() {
        assert_eq!(AuthMode::choose(None, true), Some(AuthMode::Dev));
    }

    #[test]
    fn co_firebase_thi_chi_dang_nhap_google() {
        let google = Some(AuthMode::Firebase { project_id: "readclue-thu".into() });
        assert_eq!(AuthMode::choose(Some("readclue-thu"), false), google);
        assert_eq!(AuthMode::choose(Some(" readclue-thu "), true), google, "đặt cả hai thì bỏ đăng nhập phát triển");
    }
}
