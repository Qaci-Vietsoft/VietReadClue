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

// ---------- Đề thi thử (T31-1) ----------

use readclue_server::exam::{upsert_exam, upsert_template, ExamFile, ExamTemplate, Review};

/// Mẫu thật ở `content/exams/templates`, dữ liệu thử ở `tests/fixtures/exams` (nhóm tự viết).
fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("đọc {path}: {e}"))
}

macro_rules! fixture {
    ($name:literal) => {
        read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/exams/", $name))
    };
}

async fn nap_mau_ha_noi(pool: &PgPool) {
    let t = ExamTemplate::parse(&read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/exams/templates/ha-noi-2026.json"))).unwrap();
    upsert_template(pool, &t).await.unwrap();
}

/// Đề thử Hà Nội với `duyet` câu đầu đã có bản ghi duyệt.
fn de_ha_noi(duyet: usize) -> ExamFile {
    let mut f: ExamFile = serde_json::from_str(&fixture!("ha-noi-2026-de-thu.json")).unwrap();
    for q in f.cau.iter_mut().take(duyet) {
        q.review = Some(Review { by: "reviewer:test".into(), at: chrono::Utc::now() });
    }
    f
}

async fn exam_question_ids(pool: &PgPool, exam: uuid::Uuid) -> Vec<String> {
    let ids: Vec<uuid::Uuid> = sqlx::query_scalar("SELECT id FROM questions WHERE exam_id = $1 ORDER BY exam_part").bind(exam).fetch_all(pool).await.unwrap();
    ids.into_iter().map(|i| i.to_string()).collect()
}

#[tokio::test]
async fn nap_de_doc_lai_5_cau_nhap_theo_ma() {
    let Some(db) = TestDb::new().await else { return };
    nap_mau_ha_noi(&db.pool).await;
    let exam = upsert_exam(&db.pool, &de_ha_noi(0), true).await.unwrap();

    let rows: Vec<(i16, String, String, String)> = sqlx::query_as("SELECT exam_part, status, origin, skill FROM questions WHERE exam_id = $1 ORDER BY exam_part")
        .bind(exam)
        .fetch_all(&db.pool)
        .await
        .unwrap();
    assert_eq!(rows.iter().map(|r| r.0).collect::<Vec<_>>(), vec![1, 2, 3, 4, 5]);
    assert!(rows.iter().all(|r| r.1 == "draft" && r.2 == "ai"), "câu đề nguồn ai luôn nháp dù có --approve-demo: {rows:?}");
    assert_eq!(rows.iter().map(|r| r.3.as_str()).collect::<Vec<_>>(), vec!["nhan_biet", "nhan_biet", "thong_hieu", "thong_hieu", "van_dung"]);

    // Người duyệt sửa câu 3 trong kho; nạp lại tệp (chưa có bản ghi duyệt) không ghi đè, không nhân đôi câu.
    sqlx::query("UPDATE questions SET status = 'approved', prompt = 'Đã sửa', reviewed_by = 'reviewer:x', reviewed_at = now() WHERE exam_id = $1 AND exam_part = 3")
        .bind(exam)
        .execute(&db.pool)
        .await
        .unwrap();
    assert_eq!(upsert_exam(&db.pool, &de_ha_noi(0), false).await.unwrap(), exam);
    let (n, kept): (i64, String) = sqlx::query_as("SELECT count(*), max(prompt) FILTER (WHERE exam_part = 3) FROM questions WHERE exam_id = $1")
        .bind(exam)
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!((n, kept.as_str()), (5, "Đã sửa"));
    db.drop().await;
}

/// TC-070-1: thêm mẫu TP.HCM (2 văn bản, 3 + 1 điểm) chỉ bằng tệp dữ liệu.
#[tokio::test]
async fn tc_070_1_them_tinh_khac_bang_du_lieu() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let t = ExamTemplate::parse(&fixture!("templates/tp-hcm-2026.json")).unwrap();
    upsert_template(&db.pool, &t).await.unwrap();
    let (total, texts): (f64, i64) = sqlx::query_as("SELECT total_points::float8, jsonb_array_length(texts)::int8 FROM exam_templates WHERE code = 'tp-hcm-2026'")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!((total, texts), (4.0, 2));

    let mut f: ExamFile = serde_json::from_str(&fixture!("tp-hcm-2026-de-thu.json")).unwrap();
    for q in &mut f.cau {
        q.review = Some(Review { by: "reviewer:test".into(), at: chrono::Utc::now() });
    }
    let exam = upsert_exam(&db.pool, &f, false).await.unwrap();

    // Mỗi câu gắn đúng văn bản của nó theo mẫu: câu 1–4 văn bản 1 (3 điểm), câu 5 văn bản 2 (1 điểm).
    let slots: Vec<(i16, i16)> = sqlx::query_as(
        "SELECT q.exam_part, ep.slot FROM questions q JOIN exam_passages ep ON ep.passage_id = q.passage_id WHERE q.exam_id = $1 ORDER BY q.exam_part",
    )
    .bind(exam)
    .fetch_all(&db.pool)
    .await
    .unwrap();
    assert_eq!(slots, vec![(1, 1), (2, 1), (3, 1), (4, 1), (5, 2)]);

    let (status, list) = app.call("GET", "/api/exams", None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    let e = &list.as_array().unwrap()[0];
    assert_eq!(e["mau"]["ten"], "TP.HCM · tuyển sinh 10 năm 2026");
    assert_eq!((e["mau"]["tong"].as_f64(), e["mau"]["so_van_ban"].as_i64()), (Some(4.0), Some(2)));
    db.drop().await;
}

/// TC-070-2: văn bản và câu của đề không hiện ở thư viện, bài đọc, xếp mức, và không chấm qua bài luyện.
#[tokio::test]
async fn tc_070_2_bai_trong_de_khong_hien_o_luyen_tap() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    nap_mau_ha_noi(&db.pool).await;
    let exam = upsert_exam(&db.pool, &de_ha_noi(5), false).await.unwrap();
    let exam_pid: uuid::Uuid = sqlx::query_scalar("SELECT passage_id FROM exam_passages WHERE exam_id = $1").bind(exam).fetch_one(&db.pool).await.unwrap();
    let exam_pid = exam_pid.to_string();
    let qids = exam_question_ids(&db.pool, exam).await;
    let leaked = |v: &Value| {
        let s = v.to_string();
        s.contains(&exam_pid) || s.contains("thu-de-ha-noi") || s.contains("Khói bay lên") || qids.iter().any(|q| s.contains(q.as_str()))
    };

    // Thư viện: đủ 9 văn bản luyện tập, không có văn bản của đề.
    let (_, list) = app.call("GET", "/api/passages", None, &[]).await;
    assert_eq!(list.as_array().unwrap().len(), 9);
    assert!(!leaked(&list), "thư viện lộ văn bản đề");
    let (_, poems) = app.call("GET", "/api/passages?genre=tho&grade=9", None, &[]).await;
    assert!(!leaked(&poems));

    // Bài đọc (dùng cho luyện tập và ôn tập): văn bản của đề coi như không có.
    let (status, _) = app.call("GET", &format!("/api/passages/{exam_pid}"), None, &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Đề xếp mức.
    let (_, items) = app.call("GET", "/api/placement/items", None, &[]).await;
    assert!(!items.as_array().unwrap().is_empty());
    assert!(!leaked(&items), "đề xếp mức lộ văn bản đề");

    // Đường chấm bài luyện từ chối câu của đề, qua văn bản của đề lẫn văn bản luyện tập.
    let answer = json!({"answers": [{"question_id": qids[0], "text": "mẹ nhóm bếp", "evidence": [1]}]});
    let (status, _) = app.call("POST", &format!("/api/passages/{exam_pid}/grade"), Some(answer.clone()), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let practice = passage_id(&app, "thu-dieu").await;
    let (status, _) = app.call("POST", &format!("/api/passages/{practice}/grade"), Some(answer), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app.call("POST", &format!("/api/questions/{}/check", qids[0]), Some(json!({"choice": 0})), &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Giáo viên không giao được văn bản của đề như bài luyện.
    let (_, class) = app.call("POST", "/api/classes", Some(json!({"name": "9A"})), &[]).await;
    let key = class["teacher_key"].as_str().unwrap();
    let (status, _) = app.call("POST", "/api/teacher/assignments", Some(json!({"passage_id": exam_pid})), &[("x-teacher-key", key)]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Đề vẫn có trong danh sách đề thi thử.
    let (_, exams) = app.call("GET", "/api/exams", None, &[]).await;
    assert_eq!(exams.as_array().unwrap().len(), 1);
    assert_eq!(exams[0]["mau"]["ten"], "Hà Nội · tuyển sinh 10 năm 2026");
    assert_eq!(exams[0]["mau"]["tong"].as_f64(), Some(4.0));
    db.drop().await;
}

/// TC-070-3: đề có 4/5 câu đã duyệt (hoặc câu duyệt lệch mức) không hiện trong danh sách đề.
#[tokio::test]
async fn tc_070_3_de_thieu_cau_khong_hien() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    nap_mau_ha_noi(&db.pool).await;
    let exam = upsert_exam(&db.pool, &de_ha_noi(4), false).await.unwrap();

    let (status, list) = app.call("GET", "/api/exams", None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list, json!([]), "đề còn câu 5 nháp không được hiện");

    // Duyệt câu 5 trong kho: đề tự mở, không cần nạp lại.
    sqlx::query("UPDATE questions SET status = 'approved', reviewed_at = now() WHERE exam_id = $1 AND exam_part = 5").bind(exam).execute(&db.pool).await.unwrap();
    let (_, list) = app.call("GET", "/api/exams", None, &[]).await;
    assert_eq!(list.as_array().unwrap().len(), 1);

    // Vị trí câu 5 (vận dụng) gắn câu đã duyệt mức thông hiểu: đề đóng lại.
    sqlx::query("UPDATE questions SET skill = 'thong_hieu' WHERE exam_id = $1 AND exam_part = 5").bind(exam).execute(&db.pool).await.unwrap();
    let (_, list) = app.call("GET", "/api/exams", None, &[]).await;
    assert_eq!(list, json!([]));
    db.drop().await;
}

#[tokio::test]
async fn van_ban_khong_thuoc_hai_de_hay_trung_bai_luyen() {
    let Some(db) = TestDb::new().await else { return };
    nap_mau_ha_noi(&db.pool).await;
    upsert_exam(&db.pool, &de_ha_noi(0), false).await.unwrap();

    let mut other = de_ha_noi(0);
    other.slug = "ha-noi-2026-de-thu-khac".into();
    for q in &mut other.cau {
        q.id = Some(uuid::Uuid::new_v4());
    }
    let err = upsert_exam(&db.pool, &other, false).await.unwrap_err().to_string();
    assert!(err.contains("thuộc hai đề"), "{err}");

    // Dùng văn bản luyện tập làm văn bản đề bị từ chối.
    other.van_ban[0].passage.slug = "thu-dieu".into();
    let err = upsert_exam(&db.pool, &other, false).await.unwrap_err().to_string();
    assert!(err.contains("luyện tập"), "{err}");
    db.drop().await;
}
