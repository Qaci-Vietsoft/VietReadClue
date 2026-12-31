//! Văn bản riêng của giáo viên (T32, change `add-teacher-import`): nhập, soạn nháp, duyệt, giao,
//! và ai được xem.

mod support;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::http::StatusCode;
use llm_gateway::{Gateway, ModelProvider, ModelReply, ProviderError, SealedPrompt};
use readclue_server::auth::TeacherAuth;
use readclue_server::{router, AppState};
use serde_json::{json, Value};
use support::{App, TestDb};

const BODY: &str = "Đọc sách mỗi ngày giúp ta hiểu người khác. Một trang sách hay mở ra một cuộc đời. Ai cần hỏi thêm thì gọi số 0912345678. Vì vậy, hãy bắt đầu từ mười phút mỗi tối.";

fn s(v: &Value) -> String {
    v.as_str().unwrap_or_else(|| panic!("không phải chuỗi: {v}")).to_string()
}

/// Mô hình giả soạn sẵn 5 câu và ghi lại lời nhắc nhận được.
struct Drafter(Arc<Mutex<Vec<String>>>);

#[async_trait]
impl ModelProvider for Drafter {
    async fn complete(&self, prompt: SealedPrompt) -> Result<ModelReply, ProviderError> {
        self.0.lock().unwrap().push(prompt.masked_text().to_string());
        // Câu trắc nghiệm mô hình lỡ soạn thì máy chủ bỏ.
        let mcq = json!({ "kind": "mcq", "skill": "nhan_biet", "prompt": "Câu?", "choices": ["A", "B", "C", "D"], "answer_index": 1, "evidence": [0], "explanation": "Vì thế." });
        let short = |skill: &str| json!({ "kind": "short", "skill": skill, "prompt": "Vì sao?", "rubric": [{ "y": "Hiểu người khác", "tu_khoa": ["hiểu người"], "goi_y": "Đọc câu đầu." }], "evidence": [0] });
        Ok(ModelReply::new(json!({ "cau": [mcq, short("van_dung"), short("nhan_biet"), short("nhan_biet"), short("thong_hieu"), short("thong_hieu")] }).to_string()))
    }
}

fn app(db: &TestDb, seen: Option<Arc<Mutex<Vec<String>>>>) -> App {
    let gateway = seen.map(|s| Arc::new(Gateway::new(Arc::new(Drafter(s)), Duration::from_secs(5))));
    App(router(AppState::new(db.pool.clone(), gateway).with_auth(Some(Arc::new(TeacherAuth::Dev)))))
}

async fn login(app: &App, name: &str) -> String {
    let (_, out) = app.call("POST", "/api/auth/login", Some(json!({ "subject": name })), &[]).await;
    format!("Bearer {}", s(&out["token"]))
}

/// (id lớp, mã lớp)
async fn class(app: &App, bearer: &str, name: &str) -> (String, String) {
    let (_, c) = app.call("POST", "/api/teacher/classes", Some(json!({ "name": name })), &[("authorization", bearer)]).await;
    (s(&c["id"]), s(&c["code"]))
}

async fn join(app: &App, code: &str, nickname: &str) -> String {
    let (_, j) = app.call("POST", "/api/join", Some(json!({ "code": code, "nickname": nickname, "parent_consent": true })), &[]).await;
    s(&j["member_token"])
}

fn input() -> Value {
    json!({ "title": "Vì sao nên đọc", "genre": "nghi_luan", "grade": 9, "body": BODY, "confirm_rights": true })
}

#[tokio::test]
async fn nhap_soan_duyet_giao_va_chi_lop_duoc_giao_xem() {
    let Some(db) = TestDb::new().await else { return };
    let seen = Arc::new(Mutex::new(Vec::new()));
    let app = app(&db, Some(seen.clone()));
    let lan = login(&app, "Cô Lan").await;
    let minh = login(&app, "Thầy Minh").await;
    let a = [("authorization", lan.as_str())];
    let b = [("authorization", minh.as_str())];

    let mut body = input();
    body["pasted_at"] = json!(chrono::Utc::now() - chrono::Duration::minutes(12));
    let (status, out) = app.call("POST", "/api/teacher/passages", Some(body), &a).await;
    assert_eq!((status, out["drafted"].as_i64(), out["draft_error"].is_null()), (StatusCode::OK, Some(5), true), "{out}");
    let pid = s(&out["passage_id"]);
    let prompt = seen.lock().unwrap().join("\n");
    assert!(prompt.contains("Đọc sách") && !prompt.contains("0912345678"), "số điện thoại phải được che trước khi gửi mô hình");

    let (_, mine) = app.call("GET", &format!("/api/teacher/passages/{pid}/questions"), None, &a).await;
    let qs = mine["questions"].as_array().unwrap().clone();
    assert!(qs.iter().all(|q| q["status"] == "draft" && q["origin"] == "ai"));
    let (c9a, code9a) = class(&app, &lan, "9A").await;
    let (c9b, code9b) = class(&app, &lan, "9B").await;
    let assign = format!("/api/teacher/classes/{c9a}/assignments");
    assert_eq!(app.call("POST", &assign, Some(json!({ "passage_id": pid })), &a).await.0, StatusCode::BAD_REQUEST, "chưa có câu duyệt");

    // Duyệt nguyên câu 1; sửa rồi duyệt câu 2; câu tự soạn.
    let patch = |q: &Value| format!("/api/teacher/questions/{}", q["id"].as_str().unwrap());
    let same = json!({ "prompt": qs[0]["prompt"], "rubric": qs[0]["rubric"], "evidence": [0], "status": "approved" });
    assert_eq!(app.call("PATCH", &patch(&qs[0]), Some(same), &a).await.0, StatusCode::OK);
    assert_eq!(app.call("PATCH", &patch(&qs[3]), Some(json!({ "prompt": "Vì sao tác giả khuyên đọc?", "status": "approved" })), &a).await.0, StatusCode::OK);
    let edited: Vec<bool> = sqlx::query_scalar("SELECT edited_before_review FROM questions WHERE status = 'approved' AND origin = 'ai' AND passage_id::text = $1 ORDER BY position").bind(&pid).fetch_all(&db.pool).await.unwrap();
    assert_eq!(edited, [false, true]);
    let add = format!("/api/teacher/passages/{pid}/questions");
    assert_eq!(app.call("POST", &add, Some(json!({ "kind": "short", "skill": "van_dung", "prompt": "Em sẽ làm gì?" })), &a).await.0, StatusCode::BAD_REQUEST, "thiếu rubric");
    let (status, out) = app.call("POST", &add, Some(json!({ "kind": "mcq", "skill": "nhan_biet", "prompt": "Câu?", "choices": ["A", "B"], "answer_index": 0, "evidence": [0] })), &a).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(out["error"].as_str().unwrap().contains("Tự luận"), "{out}");
    // Không ghi `kind` thì là câu tự luận.
    let (status, _) = app.call("POST", &add, Some(json!({ "skill": "van_dung", "prompt": "Em sẽ làm gì?", "rubric": [{ "y": "Việc làm", "tu_khoa": ["mỗi tối"], "goi_y": "Nghĩ tới buổi tối." }], "evidence": [3], "status": "approved" })), &a).await;
    assert_eq!(status, StatusCode::OK);

    assert_eq!(app.call("POST", &assign, Some(json!({ "passage_id": pid })), &a).await.0, StatusCode::OK);
    let (_, list) = app.call("GET", "/api/teacher/passages", None, &a).await;
    assert_eq!((list[0]["approved"].as_i64(), list[0]["draft"].as_i64(), list[0]["prep_minutes"].as_i64()), (Some(3), Some(3), Some(12)));
    assert_eq!(list[0]["classes"], json!(["9A"]));

    // Kho chung không có văn bản riêng.
    for path in ["/api/passages", "/api/placement/items"] {
        assert!(!app.call("GET", path, None, &[]).await.1.to_string().contains(&pid), "{path}");
    }
    // Học sinh 9A mở, nộp được và không thấy đáp án; mọi người khác 404 ở mọi đường.
    let meo = join(&app, &code9a, "Mèo").await;
    let cun = join(&app, &code9b, "Cún").await;
    let open = format!("/api/passages/{pid}");
    let (status, p) = app.call("GET", &open, None, &[("x-member-token", &meo)]).await;
    assert_eq!((status, p["questions"].as_array().map(Vec::len)), (StatusCode::OK, Some(3)));
    for secret in ["answer_index", "rubric", "evidence", "tu_khoa"] {
        assert!(!p.to_string().contains(secret), "lộ {secret}");
    }
    let grade = json!({ "answers": [{ "question_id": qs[0]["id"], "text": "Đọc để hiểu người khác." }] });
    let check = format!("/api/questions/{}/check", s(&qs[0]["id"]));
    for who in [vec![], vec![("x-member-token", cun.as_str())], vec![("authorization", minh.as_str())]] {
        assert_eq!(app.call("GET", &open, None, &who).await.0, StatusCode::NOT_FOUND);
        assert_eq!(app.call("POST", &format!("{open}/grade"), Some(grade.clone()), &who).await.0, StatusCode::NOT_FOUND);
        assert_eq!(app.call("POST", &check, Some(json!({ "text": "hiểu người khác" })), &who).await.0, StatusCode::NOT_FOUND);
    }
    assert_eq!(app.call("GET", &open, None, &a).await.0, StatusCode::OK, "chủ văn bản xem được");
    assert_eq!(app.call("POST", &check, Some(json!({ "text": "hiểu người khác" })), &[("x-member-token", &meo)]).await.1["correct"], true);
    let (status, g) = app.call("POST", &format!("{open}/grade"), Some(grade), &[("x-member-token", &meo)]).await;
    assert_eq!(status, StatusCode::OK, "{g}");

    // Mọi đường dùng mã lần làm (sửa, xem đáp án, gợi ý) cũng đóng khi lớp thôi được giao.
    let hs = [("x-member-token", meo.as_str())];
    let sai = json!({ "answers": [{ "question_id": qs[0]["id"], "text": "Em chưa rõ." }] });
    let (_, g) = app.call("POST", &format!("{open}/grade"), Some(sai), &hs).await;
    let hint = format!("/api/questions/{}/hint", s(&qs[0]["id"]));
    let xin = json!({ "lan_lam": g["lan_lam"], "level": 1 });
    assert_eq!(app.call("POST", &hint, Some(xin.clone()), &hs).await.0, StatusCode::OK);
    sqlx::query("UPDATE assignments SET class_id = $1::uuid WHERE class_id = $2::uuid").bind(&c9b).bind(&c9a).execute(&db.pool).await.unwrap();
    for (path, body) in [(hint.clone(), xin), (format!("{open}/reveal"), json!({ "lan_lam": g["lan_lam"], "question_ids": [qs[0]["id"]] })), (check.clone(), json!({ "text": "hiểu người" }))] {
        assert_eq!(app.call("POST", &path, Some(body), &hs).await.0, StatusCode::NOT_FOUND, "{path}");
    }
    sqlx::query("UPDATE assignments SET class_id = $2::uuid WHERE class_id = $1::uuid").bind(&c9b).bind(&c9a).execute(&db.pool).await.unwrap();

    // Giáo viên khác: 404 ở mọi đường, không lời gọi mô hình nào thêm.
    let calls = seen.lock().unwrap().len();
    let (c8, _) = class(&app, &minh, "8A").await;
    for (m, path, body) in [
        ("GET", add.clone(), None),
        ("POST", add.clone(), Some(json!({ "kind": "short", "skill": "van_dung", "prompt": "x" }))),
        ("POST", format!("/api/teacher/passages/{pid}/draft-questions"), None),
        ("DELETE", format!("/api/teacher/passages/{pid}"), None),
        ("PATCH", patch(&qs[0]), Some(json!({ "status": "rejected" }))),
        ("POST", format!("/api/teacher/classes/{c8}/assignments"), Some(json!({ "passage_id": pid }))),
    ] {
        assert_eq!(app.call(m, &path, body, &b).await.0, StatusCode::NOT_FOUND, "{m} {path}");
    }
    assert_eq!(seen.lock().unwrap().len(), calls);

    // Đã có bài nộp thì không xoá được.
    let (status, _) = app.call("DELETE", &format!("/api/teacher/passages/{pid}"), None, &a).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(app.call("GET", &open, None, &a).await.0, StatusCode::OK);
    db.drop().await;
}

#[tokio::test]
async fn khong_co_mo_hinh_van_luu_van_ban() {
    let Some(db) = TestDb::new().await else { return };
    let app = app(&db, None);
    let lan = login(&app, "Cô Lan").await;
    let a = [("authorization", lan.as_str())];
    for (key, value) in [("confirm_rights", json!(false)), ("body", json!("ngắn quá")), ("body", json!("a ".repeat(3_100))), ("title", json!(" ")), ("genre", json!("khac"))] {
        let mut bad = input();
        bad[key] = value;
        assert_eq!(app.call("POST", "/api/teacher/passages", Some(bad), &a).await.0, StatusCode::BAD_REQUEST, "{key}");
    }
    let mut body = input();
    body["pasted_at"] = json!(chrono::Utc::now() - chrono::Duration::days(2));
    let (status, out) = app.call("POST", "/api/teacher/passages", Some(body), &a).await;
    assert_eq!((status, out["draft_error"].as_str()), (StatusCode::OK, Some("no_model")));
    let (_, list) = app.call("GET", "/api/teacher/passages", None, &a).await;
    assert_eq!((list.as_array().map(Vec::len), list[0]["prep_minutes"].is_null()), (Some(1), true));
    let pasted: Option<chrono::DateTime<chrono::Utc>> = sqlx::query_scalar("SELECT pasted_at FROM passages WHERE owner_teacher_id IS NOT NULL").fetch_one(&db.pool).await.unwrap();
    assert_eq!(pasted, None, "mốc dán sớm hơn 24 giờ thì bỏ");
    let (status, _) = app.call("DELETE", &format!("/api/teacher/passages/{}", s(&out["passage_id"])), None, &a).await;
    assert_eq!(status, StatusCode::OK);
    assert!(sqlx::query("INSERT INTO passages (slug, title, license, genre, grade, level, body) VALUES ('x','x','teacher-use','tho',6,1,'x')").execute(&db.pool).await.is_err());
    db.drop().await;
}
