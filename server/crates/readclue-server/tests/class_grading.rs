//! Giáo viên kiểm bài (T33, change `add-class-grading-review`): sửa từng ý, đã kiểm, duyệt xong,
//! xuất CSV, độ khớp AI, và quyền theo lớp. Chấm từ khoá (không mô hình) nên kết quả tiền định.

mod support;

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use readclue_server::auth::TeacherAuth;
use readclue_server::{router, AppState};
use serde_json::{json, Value};
use support::{App, TestDb};
use tower::ServiceExt;
use uuid::Uuid;

struct Ctx {
    app: App,
    bearer: String,
    class: String,
    member: String,
    passage: String,
    assignment: String,
}

impl Ctx {
    async fn new(db: &TestDb) -> Self {
        let app = App(router(AppState::new(db.pool.clone(), None).with_auth(Some(Arc::new(TeacherAuth::Dev)))));
        let bearer = login(&app, "Cô Lan").await;
        let auth = [("authorization", bearer.as_str())];
        let (_, c) = app.call("POST", "/api/teacher/classes", Some(json!({ "name": "9A" })), &auth).await;
        let class = s(&c["id"]);
        let (_, j) = app.call("POST", "/api/join", Some(json!({ "code": c["code"], "nickname": "=Mèo", "parent_consent": true })), &[]).await;
        let (_, list) = app.call("GET", "/api/passages", None, &[]).await;
        let passage = s(&list.as_array().unwrap().iter().find(|p| p["slug"] == "banh-troi-nuoc").unwrap()["id"]);
        let (_, a) = app.call("POST", &format!("/api/teacher/classes/{class}/assignments"), Some(json!({ "passage_id": passage })), &auth).await;
        Self { class, member: s(&j["member_token"]), passage, assignment: s(&a["id"]), bearer, app }
    }

    async fn teacher(&self, method: &str, rest: &str, body: Option<Value>) -> (StatusCode, Value) {
        self.app.call(method, &format!("/api/teacher/classes/{}{rest}", self.class), body, &[("authorization", &self.bearer)]).await
    }

    /// Nộp mọi câu, câu trả lời ngắn để trống ý. Trả id bài nộp.
    async fn submit(&self, text: &str) -> String {
        let (_, p) = self.app.call("GET", &format!("/api/passages/{}", self.passage), None, &[]).await;
        let answers: Vec<Value> = p["questions"].as_array().unwrap().iter().map(|q| json!({ "question_id": q["id"], "choice": 0, "text": text })).collect();
        let (status, out) = self
            .app
            .call("POST", &format!("/api/passages/{}/grade", self.passage), Some(json!({ "answers": answers, "assignment_id": self.assignment })), &[("x-member-token", &self.member)])
            .await;
        assert_eq!(status, StatusCode::OK, "{out}");
        let (_, book) = self.teacher("GET", "/gradebook", None).await;
        s(&book["submissions"][0]["id"])
    }
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or_else(|| panic!("không phải chuỗi: {v}")).to_string()
}

fn close(v: &Value, x: f64) -> bool {
    (v.as_f64().unwrap() - x).abs() < 1e-4
}

async fn login(app: &App, name: &str) -> String {
    let (_, out) = app.call("POST", "/api/auth/login", Some(json!({ "subject": name })), &[]).await;
    format!("Bearer {}", s(&out["token"]))
}

#[tokio::test]
async fn sua_tung_y_doi_diem_moi_noi() {
    let Some(db) = TestDb::new().await else { return };
    let c = Ctx::new(&db).await;
    let sid = c.submit("Người phụ nữ rất thủy chung.").await;
    let (_, d) = c.teacher("GET", &format!("/submissions/{sid}"), None).await;
    let q = d["answers"].as_array().unwrap().iter().find(|a| a["y"].as_array().is_some_and(|y| y.iter().any(|v| v["dat"] == true) && y.iter().any(|v| v["dat"] == false))).expect("có câu đạt một phần").clone();
    let hit = q["y"].as_array().unwrap().iter().find(|v| v["dat"] == true).unwrap();
    assert!(q["text"].as_str().unwrap().contains(hit["trich"].as_str().unwrap()), "cụm trích là chuỗi con của bài làm");
    assert_eq!(hit["teacher_dat"], Value::Null);
    assert_eq!(hit["cach_cham"], "rule");

    // Đổi mọi ý chưa đạt thành đạt: câu thành 100%, điểm bài, bảng điểm và /api/me đổi theo.
    let before = d["score"].as_f64().unwrap();
    let mut last = Value::Null;
    for v in q["y"].as_array().unwrap().iter().filter(|v| v["dat"] == false) {
        let (status, out) = c.teacher("PUT", &format!("/submissions/{sid}/items"), Some(json!({ "question_id": q["question_id"], "attempt": 1, "item_index": v["i"], "dat": true }))).await;
        assert_eq!(status, StatusCode::OK, "{out}");
        last = out;
    }
    assert!(close(&last["answer_score"], 1.0), "{last}");
    let n = d["answers"].as_array().unwrap().len() as f64;
    let expected = before + (1.0 - q["score"].as_f64().unwrap()) / n;
    assert!(close(&last["score"], expected), "{last} ≠ {expected}");
    let (_, book) = c.teacher("GET", "/gradebook", None).await;
    assert!(close(&book["submissions"][0]["score"], expected));
    assert_eq!(book["submissions"][0]["reviewed"], false);
    let (_, me) = c.app.call("GET", "/api/me", None, &[("x-member-token", &c.member)]).await;
    assert!(close(&me["assignments"][0]["best_score"], expected));
    // Phán định gốc của AI còn nguyên.
    let raw: f32 = sqlx::query_scalar("SELECT score FROM submissions WHERE id = $1").bind(Uuid::parse_str(&sid).unwrap()).fetch_one(&db.pool).await.unwrap();
    assert!((raw as f64 - before).abs() < 1e-4);

    // Câu trắc nghiệm và ý ngoài rubric bị từ chối.
    let mcq = d["answers"].as_array().unwrap().iter().find(|a| a["kind"] == "mcq").unwrap();
    for (qid, i) in [(&mcq["question_id"], 0), (&q["question_id"], 99)] {
        let (status, _) = c.teacher("PUT", &format!("/submissions/{sid}/items"), Some(json!({ "question_id": qid, "attempt": 1, "item_index": i, "dat": true }))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    // "Đã kiểm" ghi các ý còn lại là đồng ý, không đè ý đã sửa.
    let (status, _) = c.teacher("POST", &format!("/submissions/{sid}/reviewed"), None).await;
    assert_eq!(status, StatusCode::OK);
    let (_, d) = c.teacher("GET", &format!("/submissions/{sid}"), None).await;
    assert!(d["reviewed_at"].is_string());
    let items: Vec<&Value> = d["answers"].as_array().unwrap().iter().flat_map(|a| a["y"].as_array().unwrap()).collect();
    assert!(items.iter().all(|v| v["teacher_dat"].is_boolean()));
    assert!(close(&d["score"], expected), "điểm giữ nguyên sau khi bấm đã kiểm");
    let edited = items.iter().filter(|v| v["teacher_dat"] != v["dat"]).count();
    let (_, ag) = c.teacher("GET", "/ai-agreement", None).await;
    assert_eq!(ag["rule"], json!({ "checked": items.len(), "edited": edited }));
    assert_eq!(ag["model"], json!({ "checked": 0, "edited": 0 }));
    assert_eq!((ag["checked"].as_u64(), ag["total"].as_u64()), (Some(items.len() as u64), Some(items.len() as u64)));

    // Xoá học sinh xoá luôn phán định.
    sqlx::query("DELETE FROM class_members").execute(&db.pool).await.unwrap();
    let left: i64 = sqlx::query_scalar("SELECT (SELECT count(*) FROM answer_item_reviews) + (SELECT count(*) FROM answer_reviews)").fetch_one(&db.pool).await.unwrap();
    assert_eq!(left, 0);
    db.drop().await;
}

#[tokio::test]
async fn duyet_xong_ghi_phut_tu_bai_nop_dau() {
    let Some(db) = TestDb::new().await else { return };
    let c = Ctx::new(&db).await;
    let done = format!("/assignments/{}/done", c.assignment);
    let (status, _) = c.teacher("POST", &done, None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "chưa ai nộp");
    c.submit("em nghĩ vậy").await;
    sqlx::query("UPDATE submissions SET created_at = now() - interval '150 minutes'").execute(&db.pool).await.unwrap();
    c.submit("làm lại").await;
    let (status, out) = c.teacher("POST", &done, None).await;
    assert_eq!((status, out["review_minutes"].as_i64()), (StatusCode::OK, Some(150)));
    let (_, d) = c.teacher("GET", "", None).await;
    assert_eq!(d["assignments"][0]["review_minutes"], 150);
    db.drop().await;
}

#[tokio::test]
async fn csv_loc_theo_bai_giao_va_chan_cong_thuc() {
    let Some(db) = TestDb::new().await else { return };
    let c = Ctx::new(&db).await;
    c.submit("em nghĩ vậy").await;
    sqlx::query("INSERT INTO submissions (member_id, passage_id, score) SELECT m.id, p.id, 0.5 FROM class_members m, passages p WHERE p.slug = 'thu-dieu'").execute(&db.pool).await.unwrap();
    let get = |q: String| {
        let req = Request::builder().uri(format!("/api/teacher/classes/{}/export.csv{q}", c.class)).header("authorization", &c.bearer).body(Body::empty()).unwrap();
        let app = c.app.0.clone();
        async move {
            let res = app.oneshot(req).await.unwrap();
            assert_eq!(res.status(), StatusCode::OK);
            assert_eq!(res.headers()["content-type"], "text/csv; charset=utf-8");
            assert!(res.headers()["content-disposition"].to_str().unwrap().contains("readclue-"));
            String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
        }
    };
    let all = get(String::new()).await;
    assert!(all.starts_with('\u{feff}'));
    assert_eq!(all.lines().count(), 3);
    let one = get(format!("?assignment={}", c.assignment)).await;
    let lines: Vec<&str> = one.lines().collect();
    assert_eq!(lines[0].trim_start_matches('\u{feff}'), r#""biet_danh","bai","ngay_nop","diem_lan_dau","diem_lan_sua","da_kiem","nhan_biet","thong_hieu","van_dung""#);
    assert_eq!(lines.len(), 2);
    assert!(lines[1].starts_with(r#""'=Mèo","Bánh trôi nước","#), "{}", lines[1]);
    db.drop().await;
}

#[tokio::test]
async fn giao_vien_khac_khong_kiem_duoc_bai() {
    let Some(db) = TestDb::new().await else { return };
    let c = Ctx::new(&db).await;
    let sid = c.submit("Người phụ nữ rất thủy chung.").await;
    let other = login(&c.app, "Thầy Minh").await;
    let base = format!("/api/teacher/classes/{}", c.class);
    for (method, path, body) in [
        ("PUT", format!("{base}/submissions/{sid}/items"), Some(json!({ "question_id": Uuid::new_v4(), "attempt": 1, "item_index": 0, "dat": true }))),
        ("POST", format!("{base}/submissions/{sid}/reviewed"), None),
        ("POST", format!("{base}/assignments/{}/done", c.assignment), None),
        ("GET", format!("{base}/export.csv"), None),
        ("GET", format!("{base}/ai-agreement"), None),
    ] {
        assert_eq!(c.app.call(method, &path, body.clone(), &[("authorization", &other)]).await.0, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(c.app.call(method, &path, body, &[]).await.0, StatusCode::UNAUTHORIZED, "{path}");
    }
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM answer_item_reviews").fetch_one(&db.pool).await.unwrap();
    assert_eq!(n, 0);
    db.drop().await;
}
