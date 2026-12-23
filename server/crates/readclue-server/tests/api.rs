//! Test API tích hợp với PostgreSQL thật.
//!
//! Cần `READCLUE_TEST_DATABASE_URL` trỏ tới một máy Postgres có quyền tạo cơ sở dữ liệu (ví dụ
//! `postgres://readclue:change-me@127.0.0.1:5433/readclue`). Mỗi test tạo một cơ sở dữ liệu tạm,
//! nạp ngữ liệu mẫu, rồi xoá khi xong. Không đặt biến này thì test bỏ qua (in ra lý do).

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use readclue_server::content::{upsert, SeedPassage};
use readclue_server::{router, AppState};
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Connection, PgConnection, PgPool};
use tower::ServiceExt;

struct TestDb {
    admin_url: String,
    name: String,
    pool: PgPool,
}

impl TestDb {
    async fn new() -> Option<Self> {
        let Ok(admin_url) = std::env::var("READCLUE_TEST_DATABASE_URL") else {
            eprintln!("bỏ qua: chưa đặt READCLUE_TEST_DATABASE_URL");
            return None;
        };
        let name = format!("readclue_test_{}", uuid::Uuid::new_v4().simple());
        let mut admin = PgConnection::connect(&admin_url).await.expect("kết nối Postgres quản trị");
        sqlx::query(&format!("CREATE DATABASE {name}")).execute(&mut admin).await.unwrap();
        let url = replace_db(&admin_url, &name);
        let pool = PgPoolOptions::new().max_connections(5).connect(&url).await.unwrap();
        sqlx::migrate!("../../migrations").run(&pool).await.unwrap();
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/seed");
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let p: SeedPassage = serde_json::from_str(&std::fs::read_to_string(entry.path()).unwrap()).unwrap();
            upsert(&pool, &p, true).await.unwrap();
        }
        Some(Self { admin_url, name, pool })
    }

    async fn drop(self) {
        self.pool.close().await;
        let mut admin = PgConnection::connect(&self.admin_url).await.unwrap();
        let _ = sqlx::query(&format!("DROP DATABASE {} WITH (FORCE)", self.name)).execute(&mut admin).await;
    }
}

fn replace_db(url: &str, name: &str) -> String {
    let (base, rest) = url.rsplit_once('/').expect("URL có tên cơ sở dữ liệu");
    let query = rest.split_once('?').map(|(_, q)| format!("?{q}")).unwrap_or_default();
    format!("{base}/{name}{query}")
}

struct App(axum::Router);

impl App {
    fn new(pool: PgPool) -> Self {
        Self(router(AppState::new(pool, None)))
    }

    async fn call(&self, method: &str, path: &str, body: Option<Value>, headers: &[(&str, &str)]) -> (StatusCode, Value) {
        let mut req = Request::builder().method(method).uri(path);
        for (k, v) in headers {
            req = req.header(*k, *v);
        }
        let req = match body {
            Some(b) => req.header("content-type", "application/json").body(Body::from(b.to_string())).unwrap(),
            None => req.body(Body::empty()).unwrap(),
        };
        let res = self.0.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }
}

async fn passage_id(app: &App, slug: &str) -> String {
    let (_, list) = app.call("GET", "/api/passages", None, &[]).await;
    list.as_array().unwrap().iter().find(|p| p["slug"] == slug).unwrap()["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn luyen_tap_khong_lo_dap_an_va_cham_dung() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());

    let (status, list) = app.call("GET", "/api/passages?genre=tho", None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 3);

    let id = passage_id(&app, "thu-dieu").await;
    let (_, p) = app.call("GET", &format!("/api/passages/{id}"), None, &[]).await;
    let text = p.to_string();
    for secret in ["answer_index", "rubric", "evidence", "tu_khoa"] {
        assert!(!text.contains(secret), "lộ {secret} cho học sinh");
    }
    assert_eq!(p["sentences"].as_array().unwrap().len(), 8);

    let qs = p["questions"].as_array().unwrap();
    let short = qs.iter().find(|q| q["kind"] == "short").unwrap();
    let (status, r) = app
        .call("POST", &format!("/api/passages/{id}/grade"), Some(json!({"answers": [
            {"question_id": short["id"], "text": "Canh thu rat yen tinh, vang ve", "evidence": [1, 5]}
        ]})), &[])
        .await;
    assert_eq!(status, StatusCode::OK);
    let res = &r["results"][0];
    assert_eq!(res["graded_by"], "rule");
    assert!(res["score"].as_f64().unwrap() >= 0.5);
    assert_eq!(res["evidence_ok"], true);
    db.drop().await;
}

#[tokio::test]
async fn cau_hoi_cua_van_ban_khac_bi_tu_choi() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let a = passage_id(&app, "thu-dieu").await;
    let b = passage_id(&app, "rung-ngap-man").await;
    let (_, pb) = app.call("GET", &format!("/api/passages/{b}"), None, &[]).await;
    let (status, _) = app
        .call("POST", &format!("/api/passages/{a}/grade"), Some(json!({"answers": [{"question_id": pb["questions"][0]["id"], "choice": 0}]})), &[])
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    db.drop().await;
}

#[tokio::test]
async fn luong_lop_hoc_tu_dau_den_cuoi() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());

    let (_, class) = app.call("POST", "/api/classes", Some(json!({"name": "9A"})), &[]).await;
    let key = class["teacher_key"].as_str().unwrap().to_string();
    let code = class["code"].as_str().unwrap().to_lowercase();
    let teacher = [("x-teacher-key", key.as_str())];

    let (status, _) = app.call("POST", "/api/join", Some(json!({"code": code, "nickname": "Mèo", "parent_consent": false})), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "thiếu phụ huynh đồng ý phải bị từ chối");
    let (status, _) = app.call("POST", "/api/join", Some(json!({"code": code, "nickname": "0912345678", "parent_consent": true})), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "biệt danh giống số điện thoại phải bị từ chối");
    let (_, joined) = app.call("POST", "/api/join", Some(json!({"code": code, "nickname": "Mèo", "parent_consent": true})), &[]).await;
    let token = joined["member_token"].as_str().unwrap().to_string();
    let member = [("x-member-token", token.as_str())];

    let pid = passage_id(&app, "doc-sach-moi-ngay").await;
    let (_, a) = app.call("POST", "/api/teacher/assignments", Some(json!({"passage_id": pid})), &teacher).await;
    let (_, me) = app.call("GET", "/api/me", None, &member).await;
    assert_eq!(me["assignments"].as_array().unwrap().len(), 1);

    let (_, p) = app.call("GET", &format!("/api/passages/{pid}"), None, &[]).await;
    let answers: Vec<Value> = p["questions"].as_array().unwrap().iter().map(|q| json!({"question_id": q["id"], "choice": 0, "text": "mười lăm phút mỗi ngày", "evidence": [0]})).collect();
    let (status, _) = app.call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"answers": answers, "assignment_id": a["id"]})), &member).await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = app.call("GET", "/api/teacher/gradebook", None, &[]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (_, book) = app.call("GET", "/api/teacher/gradebook", None, &teacher).await;
    assert_eq!(book["members"][0]["nickname"], "Mèo");
    assert_eq!(book["submissions"].as_array().unwrap().len(), 1);
    let sid = book["submissions"][0]["id"].as_str().unwrap();
    let (_, detail) = app.call("GET", &format!("/api/teacher/submissions/{sid}"), None, &teacher).await;
    assert_eq!(detail["answers"].as_array().unwrap().len(), 5);

    // Lớp khác không xem được bài làm của lớp này.
    let (_, other) = app.call("POST", "/api/classes", Some(json!({"name": "9B"})), &[]).await;
    let other_key = other["teacher_key"].as_str().unwrap();
    let (status, _) = app.call("GET", &format!("/api/teacher/submissions/{sid}"), None, &[("x-teacher-key", other_key)]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    db.drop().await;
}

#[tokio::test]
async fn khoa_lop_khong_sua_duoc_kho_cau_hoi() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (_, class) = app.call("POST", "/api/classes", Some(json!({"name": "9A"})), &[]).await;
    let key = class["teacher_key"].as_str().unwrap();
    let (status, _) = app.call("GET", "/api/review/questions", None, &[("x-reviewer-key", key)]).await;
    assert!(status == StatusCode::FORBIDDEN || status == StatusCode::UNAUTHORIZED, "{status}");
    db.drop().await;
}

/// Gửi một câu trả lời ngắn cho câu "tấm lòng son" của bài Bánh trôi nước, kèm `highlights`.
/// Trả về (mã trạng thái, kết quả của câu đó). Câu căn cứ của câu hỏi này là chỉ số 2 và 3.
async fn grade_banh_troi(app: &App, highlights: Value, evidence: Value) -> (StatusCode, Value) {
    let id = passage_id(app, "banh-troi-nuoc").await;
    let (_, p) = app.call("GET", &format!("/api/passages/{id}"), None, &[]).await;
    let q = p["questions"].as_array().unwrap().iter().find(|q| q["prompt"].as_str().unwrap().contains("tấm lòng son")).unwrap().clone();
    let (status, r) = app
        .call("POST", &format!("/api/passages/{id}/grade"), Some(json!({"answers": [
            {"question_id": q["id"], "text": "Người phụ nữ thủy chung, son sắt dù số phận do người khác định đoạt.",
             "evidence": evidence, "highlights": highlights}
        ]})), &[])
        .await;
    (status, r["results"][0].clone())
}

// Ghi chú: số câu trong API đếm từ 0, nên "câu 4" của test case là chỉ số 3, "câu 2 và câu 3" là 1 và 2.

#[tokio::test]
async fn tc_062_1_to_cum_giua_cau_quy_ve_cau_4() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (status, r) = grade_banh_troi(&app, json!([{"i": 3, "start": 14, "end": 26, "quote": "tấm lòng son"}]), json!([])).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(r["evidence"], json!([3]));
    assert_eq!(r["highlights"], json!([{"i": 3, "start": 14, "end": 26, "quote": "tấm lòng son"}]));
    assert_eq!(r["evidence_ok"], true, "tô một cụm trong câu căn cứ là đủ");
    db.drop().await;
}

#[tokio::test]
async fn tc_062_2_cum_vat_hai_cau_quy_ve_cau_2_va_3() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    // Gọi thẳng API (hoặc trình duyệt chưa tách cụm) gửi nguyên một cụm vắt hai dòng thơ.
    let (status, r) = grade_banh_troi(&app, json!([{"i": 1, "start": 20, "end": 39, "quote": "nước non.\nRắn nát"}]), json!([])).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(r["evidence"], json!([1, 2]));
    assert_eq!(r["highlights"], json!([
        {"i": 1, "start": 20, "end": 28, "quote": "nước non"},
        {"i": 2, "start": 0, "end": 7, "quote": "Rắn nát"}
    ]));
    // Trình duyệt đã tách cụm theo ranh giới câu: cùng kết quả.
    let (_, r) = grade_banh_troi(&app, json!([
        {"i": 1, "start": 20, "end": 28, "quote": "nước non"},
        {"i": 2, "start": 0, "end": 7, "quote": "Rắn nát"}
    ]), json!([])).await;
    assert_eq!(r["evidence"], json!([1, 2]));
    db.drop().await;
}

#[tokio::test]
async fn tc_062_3_trich_dan_khong_dau_van_khop_cau_4() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    // Vị trí ghi sai câu (0), trích dẫn gõ không dấu: máy chủ tin trích dẫn.
    let (status, r) = grade_banh_troi(&app, json!([{"i": 0, "start": 0, "end": 12, "quote": "tam long son"}]), json!([])).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(r["evidence"], json!([3]));
    assert_eq!(r["highlights"][0]["quote"], "tấm lòng son");
    assert_eq!(r["evidence_ok"], true);
    db.drop().await;
}

#[tokio::test]
async fn tc_062_4_trich_dan_khong_co_trong_bai_bi_bo_qua() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (status, r) = grade_banh_troi(&app, json!([{"i": 3, "start": 14, "end": 23, "quote": "lòng vàng"}]), json!([])).await;
    assert_eq!(status, StatusCode::OK, "cụm lạ bị bỏ qua mà bài vẫn được chấm");
    assert_eq!(r["evidence"], json!([]));
    assert_eq!(r["highlights"], json!([]));
    assert_eq!(r["evidence_ok"], Value::Null, "không tính là căn cứ");
    assert!(r["score"].as_f64().unwrap() > 0.0);
    db.drop().await;
}

#[tokio::test]
async fn cum_to_gop_voi_so_cau_cu_va_gioi_han_dau_vao() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    // Cách gửi cũ (số câu) vẫn dùng được và được gộp với cụm tô.
    let (status, r) = grade_banh_troi(&app, json!([{"i": 3, "start": 14, "end": 26, "quote": "tấm lòng son"}]), json!([0])).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(r["evidence"], json!([0, 3]));

    let eleven: Vec<Value> = (0..11).map(|_| json!({"i": 3, "start": 14, "end": 26, "quote": "tấm lòng son"})).collect();
    let (status, _) = grade_banh_troi(&app, json!(eleven), json!([])).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "11 cụm phải bị từ chối");

    let long = "a".repeat(301);
    let (status, _) = grade_banh_troi(&app, json!([{"i": 3, "start": 0, "end": 1, "quote": long}]), json!([])).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "trích dẫn quá 300 ký tự phải bị từ chối");
    let (status, _) = grade_banh_troi(&app, json!([{"i": 3, "start": 0, "end": 0, "quote": ""}]), json!([])).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "trích dẫn rỗng phải bị từ chối");
    db.drop().await;
}

#[tokio::test]
async fn bai_giao_luu_cau_can_cu_da_quy_tu_cum() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (_, class) = app.call("POST", "/api/classes", Some(json!({"name": "7A"})), &[]).await;
    let key = class["teacher_key"].as_str().unwrap().to_string();
    let code = class["code"].as_str().unwrap().to_string();
    let teacher = [("x-teacher-key", key.as_str())];
    let (_, joined) = app.call("POST", "/api/join", Some(json!({"code": code, "nickname": "Sẻ", "parent_consent": true})), &[]).await;
    let token = joined["member_token"].as_str().unwrap().to_string();
    let pid = passage_id(&app, "banh-troi-nuoc").await;
    let (_, a) = app.call("POST", "/api/teacher/assignments", Some(json!({"passage_id": pid})), &teacher).await;
    let (_, p) = app.call("GET", &format!("/api/passages/{pid}"), None, &[]).await;
    let q = &p["questions"][0];
    let (status, _) = app
        .call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"assignment_id": a["id"], "answers": [
            {"question_id": q["id"], "choice": 3, "highlights": [{"i": 0, "start": 0, "end": 7, "quote": "than em"}]}
        ]})), &[("x-member-token", token.as_str())])
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, book) = app.call("GET", "/api/teacher/gradebook", None, &teacher).await;
    let sid = book["submissions"][0]["id"].as_str().unwrap();
    let (_, detail) = app.call("GET", &format!("/api/teacher/submissions/{sid}"), None, &teacher).await;
    // Cột `evidence` sẵn có lưu số câu đã quy từ cụm (lưu bản thân cụm là việc của T26-2).
    assert_eq!(detail["answers"][0]["evidence"], json!([0]));
    assert_eq!(detail["answers"][0]["evidence_ok"], true);
    db.drop().await;
}
