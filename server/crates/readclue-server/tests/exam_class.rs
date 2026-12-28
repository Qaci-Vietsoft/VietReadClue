//! Đề thi thử giao qua lớp và chữa bài (T31 nhóm 4.3, 6, 7; change `add-mock-exam`).

mod support;

use std::sync::Arc;

use axum::http::StatusCode;
use readclue_server::auth::TeacherAuth;
use readclue_server::exam::{upsert_exam, upsert_template, ExamFile, ExamTemplate};
use readclue_server::{router, AppState};
use serde_json::{json, Value};
use support::{App, TestDb};
use uuid::Uuid;

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/../../../content/exams/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or_else(|| panic!("không phải chuỗi: {v}")).to_string()
}

struct Ctx {
    app: App,
    db: TestDb,
    bearer: String,
    class: String,
    code: String,
    exam: String,
    questions: Vec<String>,
}

impl Ctx {
    async fn new() -> Option<Self> {
        let db = TestDb::new().await?;
        upsert_template(&db.pool, &ExamTemplate::parse(&read("templates/ha-noi-2026.json")).unwrap()).await.unwrap();
        let file: ExamFile = serde_json::from_str(&read("ha-noi-2026-de-03.json")).unwrap();
        let exam = upsert_exam(&db.pool, &file, false).await.unwrap();
        sqlx::query("UPDATE questions SET status = 'approved' WHERE exam_id = $1").bind(exam).execute(&db.pool).await.unwrap();
        let app = App(router(AppState::new(db.pool.clone(), None).with_auth(Some(Arc::new(TeacherAuth::Dev)))));
        let bearer = login(&app, "Cô Lan").await;
        let (_, c) = app.call("POST", "/api/teacher/classes", Some(json!({ "name": "9A" })), &[("authorization", &bearer)]).await;
        let (_, d) = app.call("GET", &format!("/api/exams/{exam}"), None, &[]).await;
        let questions = d["cau"].as_array().unwrap().iter().map(|q| s(&q["question_id"])).collect();
        Some(Self { app, db, bearer, class: s(&c["id"]), code: s(&c["code"]), exam: exam.to_string(), questions })
    }

    async fn join(&self, nickname: &str) -> String {
        let (_, j) = self.app.call("POST", "/api/join", Some(json!({ "code": self.code, "nickname": nickname, "parent_consent": true })), &[]).await;
        s(&j["member_token"])
    }

    async fn assign(&self) -> String {
        let (status, a) = self.teacher("POST", "/exam-assignments", Some(json!({ "exam_id": self.exam }))).await;
        assert_eq!(status, StatusCode::OK, "{a}");
        s(&a["id"])
    }

    async fn teacher(&self, method: &str, rest: &str, body: Option<Value>) -> (StatusCode, Value) {
        self.app.call(method, &format!("/api/teacher/classes/{}{rest}", self.class), body, &[("authorization", &self.bearer)]).await
    }

    async fn exam(&self, what: &str, body: Value, member: Option<&str>) -> (StatusCode, Value) {
        let headers: Vec<(&str, &str)> = member.map(|m| ("x-member-token", m)).into_iter().collect();
        self.app.call("POST", &format!("/api/exams/{}/{what}", self.exam), Some(body), &headers).await
    }

    async fn count(&self, sql: &str) -> i64 {
        sqlx::query_scalar(sql).fetch_one(&self.db.pool).await.unwrap()
    }

    /// Câu trả lời đủ mọi ý của câu thứ `i`: ghép từ khoá đầu của từng ý.
    async fn full_answer(&self, i: usize) -> String {
        let r: Value = sqlx::query_scalar("SELECT rubric FROM questions WHERE id = $1").bind(Uuid::parse_str(&self.questions[i]).unwrap()).fetch_one(&self.db.pool).await.unwrap();
        r.as_array().unwrap().iter().flat_map(|p| p["tu_khoa"].as_array().unwrap()).map(s).collect::<Vec<_>>().join(". ")
    }
}

async fn login(app: &App, name: &str) -> String {
    let (_, out) = app.call("POST", "/api/auth/login", Some(json!({ "subject": name })), &[]).await;
    format!("Bearer {}", s(&out["token"]))
}

#[tokio::test]
async fn giao_de_nop_lan_dau_duoc_ghi_lam_lai_khong_de() {
    let Some(c) = Ctx::new().await else { return };
    let m = c.join("Mèo").await;
    // Giáo viên khác không giao được cho lớp này.
    let other = login(&c.app, "Thầy Minh").await;
    let (status, _) = c.app.call("POST", &format!("/api/teacher/classes/{}/exam-assignments", c.class), Some(json!({ "exam_id": c.exam })), &[("authorization", &other)]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let aid = c.assign().await;
    assert_eq!(c.assign().await, aid, "giao lại cùng đề chỉ đổi hạn");
    let (_, me) = c.app.call("GET", "/api/me", None, &[("x-member-token", &m)]).await;
    assert_eq!(me["assignments"][0]["exam_id"], json!(c.exam));
    assert_eq!(me["assignments"][0]["thang"], 4.0);

    // Chưa nộp thì không có gợi ý, kể cả không kèm mã lần làm.
    let hint = format!("/api/questions/{}/hint", c.questions[0]);
    let (status, _) = c.app.call("POST", &hint, Some(json!({ "level": 1 })), &[("x-member-token", &m)]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let answers = json!([{ "question_id": c.questions[0], "text": c.full_answer(0).await }]);
    // Tự luyện (không thẻ) dù gửi mã bài giao vẫn không ghi gì.
    let (_, solo) = c.exam("submit", json!({ "answers": answers, "assignment_id": aid }), None).await;
    assert_eq!(solo["submission_id"], Value::Null);
    assert_eq!(c.count("SELECT count(*) FROM submissions").await, 0);

    let (status, first) = c.exam("submit", json!({ "answers": answers, "assignment_id": aid, "elapsed_seconds": 900 }), Some(&m)).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    assert_eq!((first["lan"].as_str(), first["tong"].as_f64()), (Some("dau"), Some(0.5)));
    assert!(first["submission_id"].is_string());
    assert_eq!(c.count("SELECT count(*) FROM submission_answers").await, 5, "câu bỏ trống cũng có hàng");

    let (_, again) = c.exam("submit", json!({ "answers": [], "assignment_id": aid }), Some(&m)).await;
    assert_eq!((again["lan"].as_str(), again["submission_id"].is_null()), (Some("lam_lai"), true));
    assert_eq!(c.count("SELECT count(*) FROM submissions").await, 1);

    // Câu còn được sửa trả kết quả kiểu luyện đọc nhưng chưa lộ đáp án, câu căn cứ và giải thích.
    let open: Vec<&Value> = first["cau"].as_array().unwrap().iter().map(|c| &c["ket_qua"]).filter(|k| k["trang_thai"] == "cho_sua").collect();
    assert_eq!(open.len(), 4, "một câu đúng, bốn câu bỏ trống: {first}");
    for k in open {
        assert_eq!((&k["expected_evidence"], &k["explanation"], &k["correct_index"]), (&json!([]), &Value::Null, &Value::Null), "{k}");
    }

    // Giáo viên thấy điểm theo thang, thời gian làm; sửa một ý thì điểm bài tính theo trọng số câu.
    let sid = s(&first["submission_id"]);
    let (_, d) = c.teacher("GET", &format!("/submissions/{sid}"), None).await;
    assert_eq!((d["exam"]["thang"].as_f64(), d["exam"]["elapsed_seconds"].as_i64()), (Some(4.0), Some(900)));
    assert_eq!(d["answers"][4]["diem_toi_da"], 1.0);
    assert!((d["score"].as_f64().unwrap() - 0.125).abs() < 1e-6);
    let mut last = Value::Null;
    for v in d["answers"][4]["y"].as_array().unwrap() {
        last = c.teacher("PUT", &format!("/submissions/{sid}/items"), Some(json!({ "question_id": c.questions[4], "attempt": 1, "item_index": v["i"], "dat": true }))).await.1;
    }
    assert!((last["score"].as_f64().unwrap() - 0.375).abs() < 1e-4, "0,5 + 1 trên 4: {last}");

    sqlx::query("DELETE FROM class_members").execute(&c.db.pool).await.unwrap();
    assert_eq!(c.count("SELECT count(*) FROM submissions").await, 0);
    c.db.drop().await;
}

#[tokio::test]
async fn chua_bai_mot_lan_giu_diem_lan_dau() {
    let Some(c) = Ctx::new().await else { return };
    let m = c.join("Mèo").await;
    let aid = c.assign().await;
    let (_, first) = c.exam("submit", json!({ "answers": [], "assignment_id": aid }), Some(&m)).await;
    let q = &c.questions;
    let revise = json!({ "lan_lam": first["lan_lam"], "answers": [{ "question_id": q[2], "text": c.full_answer(2).await }] });
    assert_eq!(c.exam("revise", revise.clone(), None).await.0, StatusCode::BAD_REQUEST, "bài của lớp cần thẻ học sinh");
    let (status, out) = c.exam("revise", revise.clone(), Some(&m)).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    assert_eq!((out["tong_lan_dau"].as_f64(), out["tong_sau_sua"].as_f64(), out["thang"].as_f64()), (Some(0.0), Some(1.0), Some(4.0)));
    assert!(out["results"][0]["lan_sua"]["explanation"].is_string());
    assert_eq!(c.exam("revise", revise, Some(&m)).await.0, StatusCode::CONFLICT);

    // Gợi ý mở sau khi nộp; bỏ sửa thì có giải thích, điểm không đổi.
    let (status, h) = c.app.call("POST", &format!("/api/questions/{}/hint", q[1]), Some(json!({ "level": 1, "lan_lam": out["lan_lam"] })), &[("x-member-token", &m)]).await;
    assert_eq!(status, StatusCode::OK, "{h}");
    let (status, out) = c.exam("reveal", json!({ "lan_lam": out["lan_lam"], "question_ids": [q[1]] }), Some(&m)).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    assert!(!out["results"][0]["expected_evidence"].as_array().unwrap().is_empty(), "bỏ sửa thì thấy câu căn cứ: {out}");
    assert_eq!(out["cau"][1]["diem_sau_sua"], 0.0);
    assert_eq!(out["tong_sau_sua"], 1.0);

    let (score, revised): (f32, Option<f32>) = sqlx::query_as("SELECT score, revised_score FROM submissions").fetch_one(&c.db.pool).await.unwrap();
    assert_eq!((score, revised), (0.0, Some(0.25)), "điểm sau sửa tính theo điểm từng câu của đề");
    c.db.drop().await;
}
