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
use uuid::Uuid;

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

// ---------- Thẻ "ai cần chú ý" (T33-2, TC-091-1 → 3) ----------

/// Bài nộp dựng thẳng trong cơ sở dữ liệu để đặt đúng điểm và thời điểm nộp.
/// `answers`: (thứ tự câu trong văn bản, đếm từ 1; điểm); kỹ năng lấy theo câu hỏi.
async fn insert_submission(pool: &PgPool, member: Uuid, assignment: Uuid, days_ago: i32, score: f32, answers: &[(i32, f32)]) {
    let passage: Uuid = sqlx::query_scalar("SELECT passage_id FROM assignments WHERE id = $1").bind(assignment).fetch_one(pool).await.unwrap();
    let sid: Uuid = sqlx::query_scalar(
        "INSERT INTO submissions (member_id, assignment_id, passage_id, score, created_at)
         VALUES ($1, $2, $3, $4, now() - make_interval(days => $5)) RETURNING id",
    )
    .bind(member)
    .bind(assignment)
    .bind(passage)
    .bind(score)
    .bind(days_ago)
    .fetch_one(pool)
    .await
    .unwrap();
    for (position, s) in answers {
        let done = sqlx::query(
            "INSERT INTO submission_answers (submission_id, question_id, skill, score, graded_by)
             SELECT $1, q.id, q.skill, $2, 'rule' FROM questions q WHERE q.passage_id = $3 AND q.position = $4 - 1",
        )
        .bind(sid)
        .bind(s)
        .bind(passage)
        .bind(position)
        .execute(pool)
        .await
        .unwrap();
        assert_eq!(done.rows_affected(), 1, "không có câu ở vị trí {position}");
    }
}

#[tokio::test]
async fn the_can_chu_y_tren_lop_mau() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let pool = &db.pool;

    let (_, class) = app.call("POST", "/api/classes", Some(json!({"name": "7A"})), &[]).await;
    let key = class["teacher_key"].as_str().unwrap().to_string();
    let code = class["code"].as_str().unwrap().to_string();
    let teacher = [("x-teacher-key", key.as_str())];

    // Lớp mẫu 5 học sinh.
    let mut ids = std::collections::HashMap::new();
    for nick in ["Lan", "Minh", "An", "Bình", "Chi"] {
        let (status, _) = app.call("POST", "/api/join", Some(json!({"code": code, "nickname": nick, "parent_consent": true})), &[]).await;
        assert_eq!(status, StatusCode::OK);
        let id: Uuid = sqlx::query_scalar("SELECT id FROM class_members WHERE nickname = $1").bind(nick).fetch_one(pool).await.unwrap();
        ids.insert(nick, id);
    }

    // Bốn bài giao trong 2 tuần: bài 1–2 nghị luận (tuần trước), bài 3 thơ, bài 4 truyện (tuần này, đã quá hạn).
    let mut a = Vec::new();
    for (i, slug) in ["doc-sach-moi-ngay", "that-bai-la-nguoi-thay", "thu-dieu", "chiec-ao-len"].iter().enumerate() {
        let pid = passage_id(&app, slug).await;
        let (_, r) = app.call("POST", "/api/teacher/assignments", Some(json!({"passage_id": pid})), &teacher).await;
        let id: Uuid = r["id"].as_str().unwrap().parse().unwrap();
        sqlx::query("UPDATE assignments SET created_at = now() - make_interval(days => $2) WHERE id = $1")
            .bind(id)
            .bind(14 - 4 * i as i32)
            .execute(pool)
            .await
            .unwrap();
        a.push(id);
    }
    sqlx::query("UPDATE assignments SET due_at = now() - interval '1 hour' WHERE id = $1").bind(a[3]).execute(pool).await.unwrap();

    // Câu theo vị trí (đếm từ 1): bài 1 [NB, NB, TH, TH, VD], bài 2 [NB, TH, TH, TH, VD], bài 3 và 4 [NB, NB, TH, TH, VD].
    // Ô thông hiểu (suy luận) × nghị luận: 6 câu của Minh, An, Bình, trung bình 40%.
    let (lan, minh, an, binh, chi) = (ids["Lan"], ids["Minh"], ids["An"], ids["Bình"], ids["Chi"]);
    // Minh: 80% ở 2 bài đầu, 50% ở 2 bài gần nhất → tụt 30 điểm.
    insert_submission(pool, minh, a[0], 13, 0.8, &[(1, 0.75), (2, 0.75), (3, 0.5)]).await;
    insert_submission(pool, minh, a[1], 9, 0.8, &[(1, 0.9), (2, 0.25)]).await;
    insert_submission(pool, minh, a[2], 5, 0.5, &[(1, 0.9)]).await;
    insert_submission(pool, minh, a[3], 1, 0.5, &[(1, 0.8)]).await;
    // Minh làm lại bài 4 được 100%: thẻ tụt điểm chỉ lấy bài nộp đầu tiên của mỗi bài giao.
    insert_submission(pool, minh, a[3], 0, 1.0, &[]).await;
    for (m, th1, th2) in [(an, 0.25, 0.5), (binh, 0.5, 0.4)] {
        insert_submission(pool, m, a[0], 13, 0.7, &[(1, 0.75), (2, 0.75), (3, th1)]).await;
        insert_submission(pool, m, a[1], 9, 0.7, &[(1, 0.9), (2, th2)]).await;
        insert_submission(pool, m, a[2], 5, 0.7, &[(1, 0.9)]).await;
        insert_submission(pool, m, a[3], 1, 0.7, &[(1, 0.8)]).await;
    }
    // Lan chưa nộp bài 2 và bài 4 (mới nhất); chỉ có 2 bài nên không xét tụt dù điểm giảm.
    insert_submission(pool, lan, a[0], 12, 0.9, &[(1, 0.75), (2, 0.75)]).await;
    // Ô vận dụng × thơ: 2 câu 0% của 2 học sinh, dưới ngưỡng (TC-091-2).
    insert_submission(pool, lan, a[2], 4, 0.3, &[(1, 0.9), (5, 0.0)]).await;
    // Chi chưa nộp bài 1; 3 bài giao (90 → 30) vẫn chưa đủ để xét tụt.
    insert_submission(pool, chi, a[1], 8, 0.9, &[(1, 0.9)]).await;
    insert_submission(pool, chi, a[2], 4, 0.9, &[(1, 0.9), (5, 0.0)]).await;
    insert_submission(pool, chi, a[3], 1, 0.3, &[(1, 0.8)]).await;

    // TC-091-1: mở trang tổng quan.
    let (status, book) = app.call("GET", "/api/teacher/gradebook", None, &teacher).await;
    assert_eq!(status, StatusCode::OK);
    let att = &book["attention"];
    let weakest = &att["weakest"]["cell"];
    assert_eq!((weakest["skill"].as_str(), weakest["genre"].as_str()), (Some("thong_hieu"), Some("nghi_luan")), "{att}");
    assert_eq!(weakest["n"], 6);
    assert_eq!(weakest["students"], 3);
    assert!((weakest["avg"].as_f64().unwrap() - 0.4).abs() < 1e-6);

    let un = &att["unsubmitted"];
    assert_eq!(un["assignment"]["id"], a[3].to_string(), "không lọc thì xét bài giao mới nhất");
    assert_eq!(un["assignment"]["overdue"], true);
    let names: Vec<&str> = un["students"].as_array().unwrap().iter().map(|s| s["nickname"].as_str().unwrap()).collect();
    assert_eq!(names, ["Lan"]);
    let lan_missing: Vec<String> = un["students"][0]["missing"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_string()).collect();
    assert_eq!(lan_missing, [a[3].to_string(), a[1].to_string()], "tên Lan mở được cả bài giao 2 em chưa nộp");

    let declining = att["declining"]["students"].as_array().unwrap();
    assert_eq!(declining.len(), 1, "{declining:?}");
    assert_eq!(declining[0]["nickname"], "Minh");
    assert!((declining[0]["drop"].as_f64().unwrap() - 0.3).abs() < 1e-6);

    // TC-091-2: ô vận dụng × thơ 0% trên 2 câu có trong bảng điểm nhưng không được chọn.
    let lan_row = book["members"].as_array().unwrap().iter().find(|m| m["nickname"] == "Lan").unwrap();
    assert_eq!(lan_row["cells"]["van_dung|tho"]["avg"], 0.0);
    assert_ne!(weakest["skill"], "van_dung");

    // TC-091-3: lọc bài giao 1 → cả 3 thẻ, bảng điểm và danh sách bài làm chỉ tính bài giao 1.
    let (status, f) = app.call("GET", &format!("/api/teacher/gradebook?assignment={}", a[0]), None, &teacher).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(f["assignment"], a[0].to_string());
    let att = &f["attention"];
    // Trong bài 1, ô thông hiểu × nghị luận chỉ còn 3 câu (dưới ngưỡng); ô nhận biết × nghị luận 8 câu, 4 em.
    let weakest = &att["weakest"]["cell"];
    assert_eq!((weakest["skill"].as_str(), weakest["genre"].as_str()), (Some("nhan_biet"), Some("nghi_luan")), "{att}");
    assert_eq!(weakest["n"], 8);
    assert_eq!(weakest["students"], 4);
    assert_eq!(att["unsubmitted"]["assignment"]["id"], a[0].to_string());
    assert_eq!(att["unsubmitted"]["assignment"]["overdue"], false, "bài 1 không đặt hạn");
    let names: Vec<&str> = att["unsubmitted"]["students"].as_array().unwrap().iter().map(|s| s["nickname"].as_str().unwrap()).collect();
    assert_eq!(names, ["Chi"]);
    assert_eq!(att["declining"]["students"].as_array().unwrap().len(), 0, "một bài giao thì không ai đủ bài để so");
    let subs = f["submissions"].as_array().unwrap();
    assert_eq!(subs.len(), 4);
    assert!(subs.iter().all(|s| s["title"] == subs[0]["title"]));
    assert!(f["members"].as_array().unwrap().iter().all(|m| m["cells"].as_object().unwrap().keys().all(|k| k.ends_with("|nghi_luan"))));

    // Bài giao của lớp khác không lọc được; thiếu khoá thì chưa xác thực.
    let (_, other) = app.call("POST", "/api/classes", Some(json!({"name": "7B"})), &[]).await;
    let other_key = other["teacher_key"].as_str().unwrap();
    let (status, _) = app.call("GET", &format!("/api/teacher/gradebook?assignment={}", a[0]), None, &[("x-teacher-key", other_key)]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = app.call("GET", &format!("/api/teacher/gradebook?assignment={}", a[0]), None, &[]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Lớp chưa có dữ liệu: thẻ yếu nhất trống (giao diện ghi "chưa đủ bài để nhận xét"), chưa giao bài thì không có thẻ chưa nộp.
    let (_, empty) = app.call("GET", "/api/teacher/gradebook", None, &[("x-teacher-key", other_key)]).await;
    assert!(empty["attention"]["weakest"]["cell"].is_null());
    assert!(empty["attention"]["unsubmitted"].is_null());
    db.drop().await;
}
