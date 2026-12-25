//! Đăng nhập giáo viên bằng Google (T27-1, TC-040) với PostgreSQL thật.
//!
//! Không gọi Google: khoá công khai thay bằng [`FakeKeys`] đọc cặp khoá RSA tự ký trong
//! `tests/fixtures/` (khoá chỉ dùng cho test, không bảo vệ gì). `google-*.pem` đóng vai khoá của
//! Google; `other-*.pem` là khoá của kẻ giả mạo.

mod support;

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::async_trait;
use axum::http::StatusCode;
use jsonwebtoken::{encode, Algorithm, DecodingKey, EncodingKey, Header};
use readclue_server::auth::{owned_class, FirebaseVerifier, SigningKeys, TeacherAuth};
use readclue_server::{router, ApiError, AppState};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use support::{migrator, migrator_up_to, App, TestDb};

const PROJECT: &str = "readclue-thu";
const KID: &str = "k1";

const GOOGLE_PRIVATE: &[u8] = include_bytes!("fixtures/google-private.pem");
const GOOGLE_PUBLIC: &[u8] = include_bytes!("fixtures/google-public.pem");
const OTHER_PRIVATE: &[u8] = include_bytes!("fixtures/other-private.pem");

/// Bộ khoá "của Google" trong test: chỉ biết đúng một `kid`.
struct FakeKeys;

#[async_trait]
impl SigningKeys for FakeKeys {
    async fn key(&self, kid: &str) -> Result<DecodingKey, ApiError> {
        if kid == KID {
            Ok(DecodingKey::from_rsa_pem(GOOGLE_PUBLIC).unwrap())
        } else {
            Err(ApiError::unauthorized())
        }
    }
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64
}

/// Nội dung một ID token Firebase hợp lệ của giáo viên đăng nhập Google.
fn claims(sub: &str, email: &str) -> Value {
    json!({
        "iss": format!("https://securetoken.google.com/{PROJECT}"),
        "aud": PROJECT,
        "sub": sub,
        "iat": now() - 10,
        "exp": now() + 3600,
        "auth_time": now() - 10,
        "email": email,
        "email_verified": true,
        "name": "Cô Lan",
        "picture": "https://lh3.googleusercontent.com/anh-dai-dien",
        "firebase": { "sign_in_provider": "google.com", "identities": { "google.com": ["123"] } },
    })
}

fn sign_with(private: &[u8], kid: &str, claims: &Value) -> String {
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(kid.to_string());
    encode(&header, claims, &EncodingKey::from_rsa_pem(private).unwrap()).unwrap()
}

fn sign(claims: &Value) -> String {
    sign_with(GOOGLE_PRIVATE, KID, claims)
}

fn google_app(pool: PgPool) -> App {
    let verifier = FirebaseVerifier::new(PROJECT, Arc::new(FakeKeys));
    App(router(AppState::new(pool, None).with_auth(Some(Arc::new(TeacherAuth::Firebase(verifier))))))
}

fn dev_app(pool: PgPool) -> App {
    App(router(AppState::new(pool, None).with_auth(Some(Arc::new(TeacherAuth::Dev)))))
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    sqlx::query_scalar(&format!("SELECT count(*) FROM {table}")).fetch_one(pool).await.unwrap()
}

/// Vé bị từ chối: đăng nhập trả 401, không tạo tài khoản hay phiên nào, và dùng thẳng vé đó
/// gọi `/api/teacher/classes` cũng 401 (ID token của Google không bao giờ là phiên).
async fn assert_rejected(app: &App, pool: &PgPool, token: &str, why: &str) {
    let (status, _) = app.call("POST", "/api/auth/login", Some(json!({ "id_token": token })), &[]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "đăng nhập bằng vé {why} phải trả 401");
    let bearer = format!("Bearer {token}");
    let (status, _) = app.call("GET", "/api/teacher/classes", None, &[("authorization", &bearer)]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "gọi /api/teacher/classes bằng vé {why} phải trả 401");
    assert_eq!(count(pool, "teachers").await, 0, "vé {why} không được tạo tài khoản");
    assert_eq!(count(pool, "teacher_sessions").await, 0, "vé {why} không được tạo phiên");
}

#[tokio::test]
async fn dang_nhap_google_mo_phien_tai_lai_van_con_va_dang_xuat_thi_het() {
    let Some(db) = TestDb::new().await else { return };
    let app = google_app(db.pool.clone());

    let (status, out) = app.call("POST", "/api/auth/login", Some(json!({ "id_token": sign(&claims("uid-lan", " Lan.Nguyen@Example.com ")) })), &[]).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let token = out["token"].as_str().unwrap().to_string();
    assert_eq!(out["teacher"]["display_name"], "Cô Lan");
    let bearer = format!("Bearer {token}");
    let auth = [("authorization", bearer.as_str())];

    // "Tải lại trang": trình duyệt chỉ còn mã phiên, hỏi lại máy chủ vẫn ra đúng giáo viên.
    let (status, me) = app.call("GET", "/api/auth/me", None, &auth).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["email"], "lan.nguyen@example.com");
    assert_eq!(me["display_name"], "Cô Lan");
    let (status, classes) = app.call("GET", "/api/teacher/classes", None, &auth).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(classes, json!([]), "lần đầu đăng nhập thấy danh sách lớp trống");

    // Chỉ lưu băm của mã phiên và dữ liệu Google tối thiểu.
    let hashes: Vec<String> = sqlx::query_scalar("SELECT token_hash FROM teacher_sessions").fetch_all(&db.pool).await.unwrap();
    assert_eq!(hashes, vec![hex::encode(Sha256::digest(token.as_bytes()))]);
    let row: (String, String, Option<String>) = sqlx::query_as("SELECT google_sub, email, display_name FROM teachers").fetch_one(&db.pool).await.unwrap();
    assert_eq!(row, ("uid-lan".into(), "lan.nguyen@example.com".into(), Some("Cô Lan".into())));
    let days: f64 = sqlx::query_scalar("SELECT extract(epoch FROM expires_at - now())::float8 / 86400 FROM teacher_sessions").fetch_one(&db.pool).await.unwrap();
    assert!((29.9..=30.0).contains(&days), "phiên sống 30 ngày, được {days}");
    let all_columns: Vec<String> = sqlx::query_scalar("SELECT column_name::text FROM information_schema.columns WHERE table_name = 'teachers' ORDER BY column_name").fetch_all(&db.pool).await.unwrap();
    assert_eq!(all_columns, ["created_at", "display_name", "email", "google_sub", "id"], "không lưu ảnh đại diện hay dữ liệu Google khác");

    // Đăng nhập lại cùng tài khoản Google (đã đổi email): cùng giáo viên, phiên mới.
    let (_, again) = app.call("POST", "/api/auth/login", Some(json!({ "id_token": sign(&claims("uid-lan", "lan@truong.edu.vn")) })), &[]).await;
    assert_ne!(again["token"], out["token"]);
    assert_eq!(again["teacher"]["id"], me["id"]);
    assert_eq!(count(&db.pool, "teachers").await, 1);

    // Đăng xuất: mã phiên cũ hết dùng được, phiên kia vẫn còn.
    let (status, _) = app.call("POST", "/api/auth/logout", None, &auth).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = app.call("GET", "/api/auth/me", None, &auth).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = app.call("GET", "/api/teacher/classes", None, &auth).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let other = format!("Bearer {}", again["token"].as_str().unwrap());
    let (status, me2) = app.call("GET", "/api/auth/me", None, &[("authorization", &other)]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me2["email"], "lan@truong.edu.vn");
    db.drop().await;
}

/// TC-040-2: vé tự ký bằng khoá khác (gắn đúng `kid` của Google) bị chặn.
#[tokio::test]
async fn tc_040_2_ve_ky_bang_khoa_khac_bi_chan() {
    let Some(db) = TestDb::new().await else { return };
    let app = google_app(db.pool.clone());
    let forged = sign_with(OTHER_PRIVATE, KID, &claims("uid-lan", "lan@example.com"));
    assert_rejected(&app, &db.pool, &forged, "ký bằng khoá khác").await;
    db.drop().await;
}

/// TC-040-3: vé hết hạn 1 giờ trước bị chặn.
#[tokio::test]
async fn tc_040_3_ve_het_han_bi_chan() {
    let Some(db) = TestDb::new().await else { return };
    let app = google_app(db.pool.clone());
    let mut c = claims("uid-lan", "lan@example.com");
    c["iat"] = json!(now() - 7200);
    c["auth_time"] = json!(now() - 7200);
    c["exp"] = json!(now() - 3600);
    assert_rejected(&app, &db.pool, &sign(&c), "hết hạn 1 giờ trước").await;
    db.drop().await;
}

/// TC-040-4: vé hợp lệ nhưng cấp cho ứng dụng (dự án Firebase) khác bị chặn.
#[tokio::test]
async fn tc_040_4_ve_cua_ung_dung_khac_bi_chan() {
    let Some(db) = TestDb::new().await else { return };
    let app = google_app(db.pool.clone());
    let mut c = claims("uid-lan", "lan@example.com");
    c["aud"] = json!("ung-dung-khac");
    c["iss"] = json!("https://securetoken.google.com/ung-dung-khac");
    assert_rejected(&app, &db.pool, &sign(&c), "của ứng dụng khác").await;
    let mut c = claims("uid-lan", "lan@example.com");
    c["aud"] = json!("ung-dung-khac");
    assert_rejected(&app, &db.pool, &sign(&c), "sai aud").await;
    let mut c = claims("uid-lan", "lan@example.com");
    c["iss"] = json!("https://securetoken.google.com/ung-dung-khac");
    assert_rejected(&app, &db.pool, &sign(&c), "sai iss").await;
    db.drop().await;
}

#[tokio::test]
async fn ve_khong_chung_minh_duoc_la_giao_vien_google_bi_chan() {
    let Some(db) = TestDb::new().await else { return };
    let app = google_app(db.pool.clone());
    let base = || claims("uid-lan", "lan@example.com");

    let mut cases: Vec<(&str, String)> = Vec::new();
    let mut c = base();
    c["email_verified"] = json!(false);
    cases.push(("email chưa xác minh", sign(&c)));
    let mut c = base();
    c["firebase"]["sign_in_provider"] = json!("password");
    cases.push(("đăng nhập email/mật khẩu", sign(&c)));
    let mut c = base();
    c["firebase"]["sign_in_provider"] = json!("anonymous");
    cases.push(("ẩn danh", sign(&c)));
    let mut c = base();
    c.as_object_mut().unwrap().remove("firebase");
    cases.push(("không có firebase.sign_in_provider", sign(&c)));
    let mut c = base();
    c.as_object_mut().unwrap().remove("email");
    cases.push(("không có email", sign(&c)));
    let mut c = base();
    c["sub"] = json!("");
    cases.push(("sub rỗng", sign(&c)));
    let mut c = base();
    c["iat"] = json!(now() + 3600);
    cases.push(("cấp trong tương lai", sign(&c)));
    cases.push(("kid lạ", sign_with(GOOGLE_PRIVATE, "k2", &base())));
    cases.push(("không phải JWT", "khong-phai-jwt".into()));
    let hs = encode(&Header::new(Algorithm::HS256), &base(), &EncodingKey::from_secret(b"bi-mat")).unwrap();
    cases.push(("HS256", hs));

    for (why, token) in cases {
        assert_rejected(&app, &db.pool, &token, why).await;
    }
    // Đã bật Google thì đăng nhập theo tên bị từ chối.
    let (status, _) = app.call("POST", "/api/auth/login", Some(json!({ "subject": "Cô Lan" })), &[]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "đặt cả hai kiểu thì đăng nhập phát triển bị từ chối");
    assert_eq!(count(&db.pool, "teachers").await, 0);
    db.drop().await;
}

#[tokio::test]
async fn chua_cau_hinh_dang_nhap_thi_503_con_luyen_tap_van_chay() {
    let Some(db) = TestDb::new().await else { return };
    let app = App(router(AppState::new(db.pool.clone(), None)));

    let (status, health) = app.call("GET", "/api/health", None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(health["auth"], Value::Null);
    let (status, out) = app.call("POST", "/api/teacher/classes", Some(json!({ "name": "9A" })), &[("authorization", "Bearer abc")]).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(out["error"], "Máy chủ chưa bật đăng nhập giáo viên.");
    for (method, path, body) in [
        ("POST", "/api/auth/login", Some(json!({ "id_token": "x" }))),
        ("GET", "/api/auth/me", None),
        ("POST", "/api/auth/logout", None),
        ("GET", "/api/teacher/classes", None),
    ] {
        let (status, _) = app.call(method, path, body, &[]).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{method} {path}");
    }
    assert_eq!(count(&db.pool, "classes").await, 0);

    // Bài luyện tự do vẫn chấm được.
    let (_, list) = app.call("GET", "/api/passages", None, &[]).await;
    let id = list.as_array().unwrap().iter().find(|p| p["slug"] == "thu-dieu").unwrap()["id"].as_str().unwrap().to_string();
    let (_, p) = app.call("GET", &format!("/api/passages/{id}"), None, &[]).await;
    let q = &p["questions"][0];
    let (status, _) = app.call("POST", &format!("/api/passages/{id}/grade"), Some(json!({ "answers": [{ "question_id": q["id"], "choice": 0, "text": "yên tĩnh", "evidence": [0] }] })), &[]).await;
    assert_eq!(status, StatusCode::OK);
    db.drop().await;
}

async fn dev_login(app: &App, name: &str) -> String {
    let (status, out) = app.call("POST", "/api/auth/login", Some(json!({ "subject": name })), &[]).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    format!("Bearer {}", out["token"].as_str().unwrap())
}

#[tokio::test]
async fn giao_vien_tao_lop_bang_tai_khoan_va_chi_thay_lop_cua_minh() {
    let Some(db) = TestDb::new().await else { return };
    let app = dev_app(db.pool.clone());
    let (_, health) = app.call("GET", "/api/health", None, &[]).await;
    assert_eq!(health["auth"], "dev");

    // Đăng nhập phát triển chỉ nhận tên, không nhận ID token.
    let (status, _) = app.call("POST", "/api/auth/login", Some(json!({ "id_token": sign(&claims("uid-lan", "lan@example.com")) })), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let a = dev_login(&app, "Cô Lan").await;
    let b = dev_login(&app, "Thầy Minh").await;
    let (status, _) = app.call("POST", "/api/teacher/classes", Some(json!({ "name": "9A" })), &[]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "tạo lớp không phiên trả 401");
    let (status, c9a) = app.call("POST", "/api/teacher/classes", Some(json!({ "name": "9A" })), &[("authorization", &a)]).await;
    assert_eq!(status, StatusCode::OK);
    assert!(c9a.get("teacher_key").is_none(), "lớp tạo bằng tài khoản không có khoá");
    let (_, c8c) = app.call("POST", "/api/teacher/classes", Some(json!({ "name": "8C" })), &[("authorization", &b)]).await;

    let code = c9a["code"].as_str().unwrap();
    let (status, _) = app.call("POST", "/api/join", Some(json!({ "code": code, "nickname": "Mèo", "parent_consent": true })), &[]).await;
    assert_eq!(status, StatusCode::OK, "học sinh vào lớp không cần đăng nhập");

    let (_, list) = app.call("GET", "/api/teacher/classes", None, &[("authorization", &a)]).await;
    assert_eq!(list, json!([{ "id": c9a["id"], "name": "9A", "code": code, "member_count": 1, "assignment_count": 0, "mine": true }]));

    // owned_class: lớp của người khác trả 404 như lớp không tồn tại.
    let state = AppState::new(db.pool.clone(), None).with_auth(Some(Arc::new(TeacherAuth::Dev)));
    let id: uuid::Uuid = sqlx::query_scalar("SELECT id FROM teachers WHERE google_sub = 'dev:Cô Lan'").fetch_one(&db.pool).await.unwrap();
    let teacher_a = &readclue_server::auth::Teacher { id, email: "cô lan".into(), display_name: None, is_admin: false };
    let own: uuid::Uuid = c9a["id"].as_str().unwrap().parse().unwrap();
    let others: uuid::Uuid = c8c["id"].as_str().unwrap().parse().unwrap();
    assert_eq!(owned_class(&state, teacher_a, own).await.unwrap().name, "9A");
    let err = owned_class(&state, teacher_a, others).await.unwrap_err();
    assert_eq!(err.status, StatusCode::NOT_FOUND);
    assert_eq!(owned_class(&state, teacher_a, uuid::Uuid::new_v4()).await.unwrap_err().message, err.message);

    // Phiên hết hạn thì 401, và lần đăng nhập sau dọn phiên hết hạn.
    sqlx::query("UPDATE teacher_sessions SET expires_at = now() - interval '1 minute'").execute(&db.pool).await.unwrap();
    let (status, _) = app.call("GET", "/api/teacher/classes", None, &[("authorization", &a)]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    dev_login(&app, "Cô Lan").await;
    assert_eq!(count(&db.pool, "teacher_sessions").await, 1);
    db.drop().await;
}

/// Migration 0003 chạy được cả trên cơ sở dữ liệu mới lẫn trên dữ liệu cũ của 0001.
#[tokio::test]
async fn migration_0003_nang_cap_du_lieu_cu_giu_nguyen_lop_bang_khoa() {
    let Some(db) = TestDb::empty().await else { return };
    migrator_up_to(1).run(&db.pool).await.unwrap();
    let pid: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO passages (slug, title, license, genre, grade, level, body) VALUES ('cu', 'Cũ', 'original', 'tho', 6, 1, 'Một câu.') RETURNING id",
    )
    .fetch_one(&db.pool)
    .await
    .unwrap();
    let class: uuid::Uuid = sqlx::query_scalar("INSERT INTO classes (name, code, teacher_key_hash) VALUES ('9A', 'ABCDEF', 'bam-khoa-cu') RETURNING id").fetch_one(&db.pool).await.unwrap();
    let member: uuid::Uuid = sqlx::query_scalar("INSERT INTO class_members (class_id, nickname, token_hash, parent_consent_at) VALUES ($1, 'Mèo', 'bam-the', now()) RETURNING id")
        .bind(class)
        .fetch_one(&db.pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO submissions (member_id, passage_id, score) VALUES ($1, $2, 0.5)").bind(member).bind(pid).execute(&db.pool).await.unwrap();

    migrator().run(&db.pool).await.unwrap();

    let row: (Option<String>, Option<uuid::Uuid>) = sqlx::query_as("SELECT teacher_key_hash, teacher_id FROM classes WHERE id = $1").bind(class).fetch_one(&db.pool).await.unwrap();
    assert_eq!(row, (Some("bam-khoa-cu".into()), None), "lớp cũ giữ khoá, chưa có chủ");
    assert_eq!(count(&db.pool, "submissions").await, 1);
    let neither = sqlx::query("INSERT INTO classes (name, code) VALUES ('9B', 'BCDEFG')").execute(&db.pool).await;
    assert!(neither.is_err(), "lớp phải có chủ hoặc khoá (classes_owner)");
    db.drop().await;

    // Cơ sở dữ liệu mới: chạy sạch mọi migration.
    let Some(fresh) = TestDb::new().await else { return };
    assert_eq!(count(&fresh.pool, "teachers").await, 0);
    fresh.drop().await;
}
