//! Test API tích hợp với PostgreSQL thật.
//!
//! Cần `READCLUE_TEST_DATABASE_URL` trỏ tới một máy Postgres có quyền tạo cơ sở dữ liệu (ví dụ
//! `postgres://readclue:change-me@127.0.0.1:5433/readclue`). Mỗi test tạo một cơ sở dữ liệu tạm,
//! nạp ngữ liệu mẫu, rồi xoá khi xong. Không đặt biến này thì test bỏ qua (in ra lý do).

mod support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Once};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use llm_gateway::{DeterministicFakeProvider, Gateway, ModelProvider, ModelReply, ProviderError, SealedPrompt};
use readclue_server::content::{upsert, SeedPassage};
use readclue_server::auth::TeacherAuth;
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
    /// Ứng dụng không mô hình, đăng nhập giáo viên ở chế độ phát triển (đăng nhập theo tên).
    fn new(pool: PgPool) -> Self {
        Self(router(AppState::new(pool, None).with_auth(Some(Arc::new(TeacherAuth::Dev)))))
    }

    /// Ứng dụng có mô hình giả tiền định (chấm luôn trả `diem` 0,5).
    fn with_fake_model(pool: PgPool) -> Self {
        let gateway = Gateway::new(Arc::new(DeterministicFakeProvider), Duration::from_secs(5));
        Self(router(AppState::new(pool, Some(Arc::new(gateway))).with_ai_grading(true)))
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

/// Lớp của một giáo viên đã đăng nhập (đăng nhập phát triển theo tên).
struct TeacherClass {
    /// Giá trị header `authorization`.
    bearer: String,
    id: String,
    code: String,
}

impl TeacherClass {
    fn auth(&self) -> [(&str, &str); 1] {
        [("authorization", self.bearer.as_str())]
    }
    /// Đường giáo viên của lớp này, `rest` bắt đầu bằng `/` hoặc rỗng.
    fn path(&self, rest: &str) -> String {
        format!("/api/teacher/classes/{}{rest}", self.id)
    }
}

async fn teacher_login(app: &App, teacher: &str) -> String {
    let (status, out) = app.call("POST", "/api/auth/login", Some(json!({"subject": teacher})), &[]).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    format!("Bearer {}", out["token"].as_str().unwrap())
}

/// Giáo viên `teacher` đăng nhập rồi tạo lớp `name`.
async fn teacher_class(app: &App, teacher: &str, name: &str) -> TeacherClass {
    let bearer = teacher_login(app, teacher).await;
    let (status, c) = app.call("POST", "/api/teacher/classes", Some(json!({"name": name})), &[("authorization", bearer.as_str())]).await;
    assert_eq!(status, StatusCode::OK, "{c}");
    TeacherClass { bearer, id: c["id"].as_str().unwrap().to_string(), code: c["code"].as_str().unwrap().to_string() }
}

/// Số tệp văn bản mẫu trong `content/seed` thỏa điều kiện: thêm bài mẫu thì test không phải sửa số.
fn seed_files(keep: impl Fn(&Value) -> bool) -> usize {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/seed");
    std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| serde_json::from_str::<Value>(&std::fs::read_to_string(e.path()).unwrap()).unwrap())
        .filter(|p| keep(p))
        .count()
}

#[tokio::test]
async fn luyen_tap_khong_lo_dap_an_va_cham_dung() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());

    let (status, list) = app.call("GET", "/api/passages?genre=tho", None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), seed_files(|p| p["genre"] == "tho"));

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
    // Chấm từ khoá cũng trả `cham_y` đúng mẫu, trích dẫn là đoạn học sinh viết.
    assert_eq!(res["cham_y"]["cach_cham"], "rule");
    assert_eq!(res["cham_y"]["du_phong"], Value::Null);
    assert_eq!(res["cham_y"]["y"][0]["trich"], "yen tinh");
    assert_eq!(res["cham_y"]["diem"], res["score"]);
    assert_no_rubric_leak(&r);
    db.drop().await;
}

// ---------- Chấm từng ý với máy chấm giả (TC-011-1 → TC-011-5) ----------

/// Máy chấm giả: trả đúng câu trả lời viết sẵn và đếm số lần được gọi. Nó chỉ nhận
/// `SealedPrompt`, nên vẫn đi qua gateway và lớp che như mô hình thật.
struct ScriptedGrader {
    reply: String,
    calls: Arc<AtomicUsize>,
}

#[async_trait]
impl ModelProvider for ScriptedGrader {
    async fn complete(&self, _prompt: SealedPrompt) -> Result<ModelReply, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(ModelReply::new(self.reply.clone()))
    }
}

fn app_with_model(pool: PgPool, provider: Arc<dyn ModelProvider>, ai_grading: bool) -> App {
    let gateway = Arc::new(Gateway::new(provider, Duration::from_secs(5)));
    App(router(AppState::new(pool, Some(gateway)).with_ai_grading(ai_grading)))
}

fn scripted(pool: PgPool, reply: &str) -> (App, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let provider = Arc::new(ScriptedGrader { reply: reply.to_string(), calls: calls.clone() });
    (app_with_model(pool, provider, true), calls)
}

const BAI_A: &str = "Tấm lòng son cho thấy người phụ nữ luôn giữ phẩm giá, thủy chung dù số phận do người khác định đoạt.";
const BAI_B: &str = "Người phụ nữ rất thủy chung và trong sạch.";
const BAI_C: &str = "Nguoi phu nu van giu tam long thuy chung du so phan do nguoi khac quyet dinh.";

/// Nộp một câu trả lời cho câu 4 bài "Bánh trôi nước", trả về kết quả của câu đó.
async fn nop_cau_4(app: &App, text: &str) -> Value {
    let id = passage_id(app, "banh-troi-nuoc").await;
    let (_, p) = app.call("GET", &format!("/api/passages/{id}"), None, &[]).await;
    let q = p["questions"].as_array().unwrap().iter().find(|q| q["prompt"].as_str().unwrap().contains("tấm lòng son")).unwrap().clone();
    let (status, r) = app
        .call("POST", &format!("/api/passages/{id}/grade"), Some(json!({"answers": [{"question_id": q["id"], "text": text}]})), &[])
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_no_rubric_leak(&r);
    r["results"][0].clone()
}

/// Dữ liệu trả cho học sinh không có nội dung ý, từ khoá hay trọng số (design D1).
fn assert_no_rubric_leak(r: &Value) {
    let text = r.to_string();
    for secret in ["tu_khoa", "trong_so", "Thủy chung, son sắt", "Trong hoàn cảnh bị người khác định đoạt", "Tĩnh lặng, vắng vẻ"] {
        assert!(!text.contains(secret), "lộ {secret} cho học sinh");
    }
    for res in r["results"].as_array().unwrap() {
        for item in res["cham_y"]["y"].as_array().into_iter().flatten() {
            let mut keys: Vec<&str> = item.as_object().unwrap().keys().map(String::as_str).collect();
            keys.sort();
            assert_eq!(keys, ["dat", "goi_y", "i", "trich"], "mỗi ý chỉ có gợi ý, đạt hay không và trích dẫn");
        }
    }
}

fn verdicts(items: &[(bool, &str)], extra: &str) -> String {
    let y: Vec<Value> = items.iter().map(|(dat, trich)| json!({"dat": dat, "trich": trich})).collect();
    format!("{{\"y\": {}, \"nhan_xet\": \"Em đã nêu được phẩm chất.\", \"goi_y\": \"Em thử đọc lại câu thơ thứ ba.\"{extra}}}", Value::Array(y))
}

fn dat(res: &Value) -> Vec<bool> {
    res["cham_y"]["y"].as_array().unwrap().iter().map(|v| v["dat"].as_bool().unwrap()).collect()
}

#[tokio::test]
async fn tc_011_1_bai_du_y_duoc_diem_toi_da() {
    let Some(db) = TestDb::new().await else { return };
    let (app, calls) = scripted(db.pool.clone(), &verdicts(&[(true, "giữ phẩm giá, thủy chung"), (true, "số phận do người khác định đoạt")], ""));
    let res = nop_cau_4(&app, BAI_A).await;
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(res["score"], 1.0);
    assert_eq!(res["graded_by"], "model");
    assert_eq!(res["cham_y"]["cach_cham"], "model");
    assert_eq!(res["cham_y"]["du_phong"], Value::Null);
    assert_eq!(dat(&res), [true, true], "cả 2 ý ở danh sách đã nêu");
    assert_eq!(res["cham_y"]["y"][0]["trich"], "giữ phẩm giá, thủy chung");
    assert_eq!(res["cham_y"]["y"][1]["trich"], "số phận do người khác định đoạt");
    db.drop().await;
}

#[tokio::test]
async fn tc_011_2_bai_thieu_y_duoc_nua_diem() {
    let Some(db) = TestDb::new().await else { return };
    let (app, _) = scripted(db.pool.clone(), &verdicts(&[(true, "thủy chung"), (false, "")], ""));
    let res = nop_cau_4(&app, BAI_B).await;
    assert_eq!(res["score"], 0.5);
    assert_eq!(dat(&res), [true, false]);
    let missing = &res["cham_y"]["y"][1];
    assert_eq!(missing["trich"], "");
    assert!(missing["goi_y"].as_str().unwrap().starts_with("Câu thơ thứ ba"), "ý còn thiếu kèm gợi ý soạn sẵn");
    db.drop().await;
}

#[tokio::test]
async fn tc_011_3_chan_may_cham_bia_cau_chu() {
    let Some(db) = TestDb::new().await else { return };
    let (app, _) = scripted(db.pool.clone(), &verdicts(&[(true, "thủy chung"), (true, "do người khác định đoạt")], ""));
    let res = nop_cau_4(&app, BAI_B).await;
    assert_eq!(dat(&res), [true, false], "ý 2 có trích dẫn không nằm trong bài B nên không đạt");
    assert_eq!(res["cham_y"]["y"][1]["trich"], "");
    assert_eq!(res["score"], 0.5);
    db.drop().await;
}

#[tokio::test]
async fn tc_011_4_bai_go_khong_dau_van_khop() {
    let Some(db) = TestDb::new().await else { return };
    let (app, _) = scripted(db.pool.clone(), &verdicts(&[(true, "thủy chung"), (false, "")], ""));
    let res = nop_cau_4(&app, BAI_C).await;
    assert_eq!(res["cham_y"]["y"][0]["dat"], true);
    assert_eq!(res["cham_y"]["y"][0]["trich"], "thuy chung", "trích trả về đúng nguyên văn học sinh gõ");
    db.drop().await;
}

#[tokio::test]
async fn tc_011_5_bo_qua_diem_may_tu_cho() {
    let Some(db) = TestDb::new().await else { return };
    let (app, _) = scripted(db.pool.clone(), &verdicts(&[(true, "thủy chung"), (false, "")], ", \"diem\": 1.0"));
    let res = nop_cau_4(&app, BAI_B).await;
    assert_eq!(res["score"], 0.5);
    assert_eq!(res["cham_y"]["diem"], 0.5);
    db.drop().await;
}

#[tokio::test]
async fn may_cham_gia_tien_dinh_diem_theo_mo_hinh() {
    let Some(db) = TestDb::new().await else { return };
    let fake = app_with_model(db.pool.clone(), Arc::new(DeterministicFakeProvider), true);
    for bai in [BAI_A, BAI_B, BAI_C] {
        let by_model = nop_cau_4(&fake, bai).await;
        assert_eq!(by_model["cham_y"]["cach_cham"], "model");
        assert_eq!(by_model["cham_y"]["y"].as_array().unwrap().len(), 2);
        // Mô hình giả chỉ cho ý 1 đạt: ý 2 có khớp từ khoá (bài A) cũng không tự được điểm.
        assert_eq!(dat(&by_model), [true, false], "{bai}");
        assert_eq!(by_model["score"], 0.5);
    }
    db.drop().await;
}

#[tokio::test]
async fn cham_tu_khoa_khi_tat_ai_cau_trong_hoac_mo_hinh_tra_sai() {
    let Some(db) = TestDb::new().await else { return };
    // AI chấm tắt: không gọi mô hình, không ghi lý do dự phòng.
    let calls = Arc::new(AtomicUsize::new(0));
    let provider = Arc::new(ScriptedGrader { reply: verdicts(&[(true, "thủy chung"), (true, "trong sạch")], ""), calls: calls.clone() });
    let off = app_with_model(db.pool.clone(), provider, false);
    let res = nop_cau_4(&off, BAI_B).await;
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(res["cham_y"]["cach_cham"], "rule");
    assert_eq!(res["cham_y"]["du_phong"], Value::Null);
    let (_, health) = off.call("GET", "/api/health", None, &[]).await;
    assert_eq!(health["ai_grading"], false);

    // Câu trống: không gọi mô hình, mọi ý không đạt.
    let (on, calls) = scripted(db.pool.clone(), &verdicts(&[(true, "x"), (true, "y")], ""));
    let res = nop_cau_4(&on, "  ").await;
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(dat(&res), [false, false]);
    assert_eq!(res["cham_y"]["cach_cham"], "rule");
    let (_, health) = on.call("GET", "/api/health", None, &[]).await;
    assert_eq!(health["ai_grading"], true);

    // Mô hình trả sai định dạng hoặc sai số ý: chấm từ khoá, ghi lý do mô hình lỗi.
    let thieu_mot_y = verdicts(&[(true, "thủy chung")], "");
    for reply in ["không phải JSON", thieu_mot_y.as_str()] {
        let (bad, calls) = scripted(db.pool.clone(), reply);
        let res = nop_cau_4(&bad, BAI_B).await;
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(res["graded_by"], "rule");
        assert_eq!(res["cham_y"]["cach_cham"], "rule");
        assert_eq!(res["cham_y"]["du_phong"], "loi_mo_hinh");
        assert_eq!(res["score"], 0.5, "điểm từ khoá của bài B");
    }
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

    let class = teacher_class(&app, "Cô Lan", "9A").await;
    let code = class.code.to_lowercase();
    let teacher = class.auth();

    let (status, _) = app.call("POST", "/api/join", Some(json!({"code": code, "nickname": "Mèo", "parent_consent": false})), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "thiếu phụ huynh đồng ý phải bị từ chối");
    let (status, _) = app.call("POST", "/api/join", Some(json!({"code": code, "nickname": "0912345678", "parent_consent": true})), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "biệt danh giống số điện thoại phải bị từ chối");
    let (_, joined) = app.call("POST", "/api/join", Some(json!({"code": code, "nickname": "Mèo", "parent_consent": true})), &[]).await;
    let token = joined["member_token"].as_str().unwrap().to_string();
    let member = [("x-member-token", token.as_str())];

    let pid = passage_id(&app, "doc-sach-moi-ngay").await;
    let (_, a) = app.call("POST", &class.path("/assignments"), Some(json!({"passage_id": pid})), &teacher).await;
    let (_, me) = app.call("GET", "/api/me", None, &member).await;
    assert_eq!(me["assignments"].as_array().unwrap().len(), 1);

    let (_, p) = app.call("GET", &format!("/api/passages/{pid}"), None, &[]).await;
    let answers: Vec<Value> = p["questions"].as_array().unwrap().iter().map(|q| json!({"question_id": q["id"], "choice": 0, "text": "mười lăm phút mỗi ngày", "evidence": [0]})).collect();
    let (status, _) = app.call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"answers": &answers, "assignment_id": a["id"]})), &member).await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = app.call("GET", &class.path("/gradebook"), None, &[]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (_, book) = app.call("GET", &class.path("/gradebook"), None, &teacher).await;
    assert_eq!(book["members"][0]["nickname"], "Mèo");
    assert_eq!(book["submissions"].as_array().unwrap().len(), 1);
    let sid = book["submissions"][0]["id"].as_str().unwrap();
    let (_, detail) = app.call("GET", &class.path(&format!("/submissions/{sid}")), None, &teacher).await;
    assert_eq!(detail["answers"].as_array().unwrap().len(), answers.len(), "đủ các câu tự luận đã duyệt");
    assert!(!answers.is_empty());

    // Lớp khác (của giáo viên khác) không xem được bài làm của lớp này, kể cả qua đường lớp mình.
    let other = teacher_class(&app, "Thầy Minh", "9B").await;
    let (status, _) = app.call("GET", &other.path(&format!("/submissions/{sid}")), None, &other.auth()).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = app.call("GET", &class.path(&format!("/submissions/{sid}")), None, &other.auth()).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    db.drop().await;
}

#[tokio::test]
async fn phien_giao_vien_khong_sua_duoc_kho_cau_hoi() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let class = teacher_class(&app, "Cô Lan", "9A").await;
    let session = class.bearer.trim_start_matches("Bearer ").to_string();
    let (status, _) = app.call("GET", "/api/review/questions", None, &[("x-reviewer-key", session.as_str())]).await;
    assert!(status == StatusCode::FORBIDDEN || status == StatusCode::UNAUTHORIZED, "{status}");
    let (status, _) = app.call("GET", "/api/review/questions", None, &class.auth()).await;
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

    let class = teacher_class(&app, "Cô Lan", "7A").await;
    let code = class.code.clone();
    let teacher = class.auth();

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
        let (_, r) = app.call("POST", &class.path("/assignments"), Some(json!({"passage_id": pid})), &teacher).await;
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

    // Câu theo vị trí (đếm từ 1): mỗi bài [NB, NB, TH, TH, VD].
    // Ô thông hiểu (suy luận) × nghị luận: 6 câu của Minh, An, Bình, trung bình 40%.
    let (lan, minh, an, binh, chi) = (ids["Lan"], ids["Minh"], ids["An"], ids["Bình"], ids["Chi"]);
    // Minh: 80% ở 2 bài đầu, 50% ở 2 bài gần nhất → tụt 30 điểm.
    insert_submission(pool, minh, a[0], 13, 0.8, &[(1, 0.75), (2, 0.75), (3, 0.5)]).await;
    insert_submission(pool, minh, a[1], 9, 0.8, &[(1, 0.9), (3, 0.25)]).await;
    insert_submission(pool, minh, a[2], 5, 0.5, &[(1, 0.9)]).await;
    insert_submission(pool, minh, a[3], 1, 0.5, &[(1, 0.8)]).await;
    // Minh làm lại bài 4 được 100%: thẻ tụt điểm chỉ lấy bài nộp đầu tiên của mỗi bài giao.
    insert_submission(pool, minh, a[3], 0, 1.0, &[]).await;
    for (m, th1, th2) in [(an, 0.25, 0.5), (binh, 0.5, 0.4)] {
        insert_submission(pool, m, a[0], 13, 0.7, &[(1, 0.75), (2, 0.75), (3, th1)]).await;
        insert_submission(pool, m, a[1], 9, 0.7, &[(1, 0.9), (3, th2)]).await;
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
    let (status, book) = app.call("GET", &class.path("/gradebook"), None, &teacher).await;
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
    let (status, f) = app.call("GET", &class.path(&format!("/gradebook?assignment={}", a[0])), None, &teacher).await;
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

    // Bài giao của lớp khác không lọc được; thiếu phiên thì chưa xác thực.
    let other = teacher_class(&app, "Cô Lan", "7B").await;
    let (status, _) = app.call("GET", &other.path(&format!("/gradebook?assignment={}", a[0])), None, &other.auth()).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = app.call("GET", &class.path(&format!("/gradebook?assignment={}", a[0])), None, &[]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Lớp chưa có dữ liệu: thẻ yếu nhất trống (giao diện ghi "chưa đủ bài để nhận xét"), chưa giao bài thì không có thẻ chưa nộp.
    let (_, empty) = app.call("GET", &other.path("/gradebook"), None, &other.auth()).await;
    assert!(empty["attention"]["weakest"]["cell"].is_null());
    assert!(empty["attention"]["unsubmitted"].is_null());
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
    let class = teacher_class(&app, "Cô Lan", "7A").await;
    let teacher = class.auth();
    let (_, joined) = app.call("POST", "/api/join", Some(json!({"code": class.code, "nickname": "Sẻ", "parent_consent": true})), &[]).await;
    let token = joined["member_token"].as_str().unwrap().to_string();
    let pid = passage_id(&app, "banh-troi-nuoc").await;
    let (_, a) = app.call("POST", &class.path("/assignments"), Some(json!({"passage_id": pid})), &teacher).await;
    let (_, p) = app.call("GET", &format!("/api/passages/{pid}"), None, &[]).await;
    let q = &p["questions"][0];
    let (status, _) = app
        .call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"assignment_id": a["id"], "answers": [
            {"question_id": q["id"], "text": BAI_B, "highlights": [{"i": 3, "start": 14, "end": 26, "quote": "tam long son"}]}
        ]})), &[("x-member-token", token.as_str())])
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, book) = app.call("GET", &class.path("/gradebook"), None, &teacher).await;
    let sid = book["submissions"][0]["id"].as_str().unwrap();
    let (_, detail) = app.call("GET", &class.path(&format!("/submissions/{sid}")), None, &teacher).await;
    // Cột `evidence` sẵn có lưu số câu đã quy từ cụm (lưu bản thân cụm là việc của T26-2).
    assert_eq!(detail["answers"][0]["evidence"], json!([3]));
    assert_eq!(detail["answers"][0]["evidence_ok"], true);
    db.drop().await;
}

// ---------- Bổ sung cho add-baseline-specs ----------

const REVIEWER_KEY: &str = "khoa-duyet-chi-dung-trong-test";

/// Bật quyền duyệt cho cả tiến trình test. Mọi test dùng cùng một giá trị nên đặt song song vẫn an toàn.
fn reviewer() -> [(&'static str, &'static str); 1] {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| std::env::set_var("READCLUE_REVIEWER_KEY", REVIEWER_KEY));
    [("x-reviewer-key", REVIEWER_KEY)]
}

fn seed_file(slug: &str) -> SeedPassage {
    let path = format!("{}/../../../content/seed/{slug}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn assert_no_secret(v: &Value, where_: &str) {
    let text = v.to_string();
    for secret in ["answer_index", "rubric", "tu_khoa", "evidence"] {
        assert!(!text.contains(secret), "{where_} lộ trường {secret}");
    }
}

async fn count(pool: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

#[tokio::test]
async fn nap_lai_thay_cau_seed_nhung_giu_cau_ai() {
    let Some(db) = TestDb::new().await else { return };
    let seed = seed_file("thu-dieu");
    let pid: uuid::Uuid = sqlx::query_scalar("SELECT id FROM passages WHERE slug = 'thu-dieu'").fetch_one(&db.pool).await.unwrap();
    sqlx::query(
        "INSERT INTO questions (passage_id, position, kind, skill, prompt, choices, answer_index, evidence, status, origin)
         VALUES ($1, 99, 'mcq', 'nhan_biet', 'Câu AI soạn', '[\"A\",\"B\"]', 0, '[]', 'draft', 'ai')",
    )
    .bind(pid)
    .execute(&db.pool)
    .await
    .unwrap();

    upsert(&db.pool, &seed, true).await.unwrap();

    let n_seed = count(&db.pool, &format!("SELECT count(*) FROM questions WHERE passage_id = '{pid}' AND origin = 'seed'")).await;
    let n_ai = count(&db.pool, &format!("SELECT count(*) FROM questions WHERE passage_id = '{pid}' AND origin = 'ai'")).await;
    let (seed_q, ai_q): (Vec<_>, Vec<_>) = seed.questions.iter().partition(|q| q.origin() == "seed");
    assert_eq!(n_seed, seed_q.len() as i64, "câu seed được thay, không nhân đôi");
    assert_eq!(n_ai, 1 + ai_q.len() as i64, "câu AI soạn phải được giữ");
    db.drop().await;
}

#[tokio::test]
async fn duyet_cau_hoi_kiem_hop_le() {
    let Some(db) = TestDb::new().await else { return };
    support::banh_troi_cu(&db.pool).await;
    let app = App::new(db.pool.clone());
    let key = reviewer();

    let (status, list) = app.call("GET", "/api/review/questions?status=approved", None, &key).await;
    assert_eq!(status, StatusCode::OK);
    let list = list.as_array().unwrap().clone();
    let mcq = list.iter().find(|q| q["kind"] == "mcq").unwrap();
    let short = list.iter().find(|q| q["kind"] == "short").unwrap();
    let mcq_id = mcq["id"].as_str().unwrap();
    let short_id = short["id"].as_str().unwrap();

    let (status, _) = app.call("PATCH", &format!("/api/review/questions/{mcq_id}"), Some(json!({"choices": ["Chỉ một"], "answer_index": 0})), &key).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "trắc nghiệm dưới 2 lựa chọn");

    let (status, _) = app
        .call("PATCH", &format!("/api/review/questions/{short_id}"), Some(json!({"rubric": [{"y": "Ý", "tu_khoa": [], "goi_y": "Gợi ý"}]})), &key)
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "ý rubric không có từ khoá");

    let (status, _) = app.call("PATCH", &format!("/api/review/questions/{mcq_id}"), Some(json!({"evidence": [999]})), &key).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "căn cứ ngoài văn bản");

    // Bài luyện chỉ có tự luận: câu trắc nghiệm cũ gỡ xuống được nhưng không duyệt lại được.
    let mcq_path = format!("/api/review/questions/{mcq_id}");
    assert_eq!(app.call("PATCH", &mcq_path, Some(json!({"status": "draft"})), &key).await.0, StatusCode::OK);
    let (status, body) = app.call("PATCH", &mcq_path, Some(json!({"status": "approved"})), &key).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().unwrap().contains("Tự luận"), "{body}");

    // Chuyển về nháp thì biến mất khỏi bài luyện.
    let pid = short["passage_id"].as_str().unwrap();
    let (status, _) = app.call("PATCH", &format!("/api/review/questions/{short_id}"), Some(json!({"status": "draft"})), &key).await;
    assert_eq!(status, StatusCode::OK);
    let (_, p) = app.call("GET", &format!("/api/passages/{pid}"), None, &[]).await;
    assert!(p["questions"].as_array().unwrap().iter().all(|q| q["id"] != short["id"]), "câu nháp vẫn hiện cho học sinh");

    // Chưa có mô hình thì AI soạn nháp trả 503.
    let (status, _) = app.call("POST", &format!("/api/review/passages/{pid}/draft-questions"), None, &key).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    db.drop().await;
}

// ---------- Giải thích phương án sai (FR-014) và kết quả theo ý (FR-015) ----------

/// Câu 1 "Bánh trôi nước": đáp án D "Thất ngôn tứ tuyệt", có giải thích cho A, B, C.
async fn cau_the_tho(pool: &PgPool) -> (String, Value) {
    let (id, q) = support::banh_troi_cu(pool).await;
    (id, json!({ "id": q[0] }))
}

async fn chon(app: &App, id: &str, q: &Value, choice: i64) -> Value {
    let (status, r) = app
        .call("POST", &format!("/api/passages/{id}/grade"), Some(json!({"answers": [{"question_id": q["id"], "choice": choice}]})), &[])
        .await;
    assert_eq!(status, StatusCode::OK);
    r["results"][0].clone()
}

#[tokio::test]
async fn tc_014_1_chon_sai_c_nhan_dung_giai_thich_cua_c() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (id, q) = cau_the_tho(&db.pool).await;

    // Trước khi nộp, học sinh không nhận giải thích phương án nào.
    let (_, p) = app.call("GET", &format!("/api/passages/{id}"), None, &[]).await;
    assert!(!p.to_string().contains("choice_explanations"), "lộ giải thích phương án trước khi nộp");
    assert!(!p.to_string().contains("Lục bát có câu sáu chữ"));
    let (_, items) = app.call("GET", "/api/placement/items", None, &[]).await;
    assert!(!items.to_string().contains("choice_explanations"));

    let res = chon(&app, &id, &q, 2).await;
    assert_eq!(res["correct"], false);
    let ex = res["choice_explanation"].as_str().expect("chọn C sai thì có giải thích của C");
    assert!(ex.starts_with("Lục bát"), "{ex}");
    let text = res.to_string();
    assert!(!text.contains("Thất ngôn bát cú có tám câu") && !text.contains("Thơ tự do không"), "không kèm giải thích của A hay B");

    let res = chon(&app, &id, &q, 1).await;
    assert!(res["choice_explanation"].as_str().unwrap().starts_with("Thơ tự do"));

    // Chọn đúng hoặc bỏ trống: không có giải thích phương án.
    assert_eq!(chon(&app, &id, &q, 3).await["choice_explanation"], Value::Null);
    let (_, r) = app.call("POST", &format!("/api/passages/{id}/grade"), Some(json!({"answers": [{"question_id": q["id"]}]})), &[]).await;
    assert_eq!(r["results"][0]["choice_explanation"], Value::Null);

    // Câu trắc nghiệm cũ không có giải thích phương án: chỉ góp ý chung.
    sqlx::query("UPDATE questions SET choice_explanations = NULL WHERE id = $1::uuid").bind(q["id"].as_str().unwrap()).execute(&db.pool).await.unwrap();
    let res = chon(&app, &id, &q, 1).await;
    assert_eq!(res["choice_explanation"], Value::Null);
    assert!(!res["feedback"].as_array().unwrap().is_empty());
    db.drop().await;
}

#[tokio::test]
async fn giai_thich_lo_dap_an_bi_tu_choi_khi_duyet() {
    let Some(db) = TestDb::new().await else { return };
    let (id, sq) = cau_the_tho(&db.pool).await;
    let app = App::new(db.pool.clone());
    let key = reviewer();
    let (_, list) = app.call("GET", "/api/review/questions?status=approved", None, &key).await;
    let q = list
        .as_array()
        .unwrap()
        .iter()
        .find(|q| q["passage_title"] == "Bánh trôi nước" && q["prompt"] == "Bài thơ được viết theo thể thơ nào?")
        .unwrap()
        .clone();
    let qid = q["id"].as_str().unwrap();
    let path = format!("/api/review/questions/{qid}");
    // Người duyệt thấy giải thích đã nạp, vị trí đáp án (D) là null.
    assert_eq!(q["choice_explanations"].as_array().unwrap().len(), 4);
    assert_eq!(q["choice_explanations"][3], Value::Null);

    // Giải thích phương án B chép nguyên văn đáp án đúng (kể cả gõ không dấu): 400 nêu phương án B.
    for leak in ["Đáp án đúng là Thất ngôn tứ tuyệt.", "phai la that ngon tu tuyet"] {
        let (status, body) = app.call("PATCH", &path, Some(json!({"choice_explanations": ["a", leak, "c", null]})), &key).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(body["error"].as_str().unwrap().contains("phương án B"), "{body}");
    }
    // Thiếu giải thích một phương án sai, hoặc sai số phần tử.
    let (status, body) = app.call("PATCH", &path, Some(json!({"choice_explanations": ["a", "b", null, null]})), &key).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().unwrap().contains("thiếu giải thích phương án C"), "{body}");
    let (status, _) = app.call("PATCH", &path, Some(json!({"choice_explanations": ["a", "b"]})), &key).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Đổi đáp án mà không sửa giải thích: giải thích cũ của phương án mới đúng không còn hợp.
    let (status, body) = app.call("PATCH", &path, Some(json!({"choices": ["Thất ngôn bát cú", "Thơ tự do", "Lục bát", "Bảy chữ"], "answer_index": 2})), &key).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().unwrap().contains("Đổi lựa chọn hoặc đáp án"), "{body}");

    // Lưu hợp lệ: chữ ở vị trí đáp án bị bỏ, học sinh chọn A nhận đúng bản mới.
    let (status, _) = app.call("PATCH", &path, Some(json!({"choice_explanations": [" Bài chỉ có bốn câu. ", "Câu nào cũng bảy chữ.", "Không có câu sáu chữ.", "bỏ qua"]})), &key).await;
    assert_eq!(status, StatusCode::OK);
    let stored: Value = sqlx::query_scalar("SELECT choice_explanations FROM questions WHERE id = $1::uuid").bind(qid).fetch_one(&db.pool).await.unwrap();
    assert_eq!(stored, json!(["Bài chỉ có bốn câu.", "Câu nào cũng bảy chữ.", "Không có câu sáu chữ.", null]));
    assert_eq!(chon(&app, &id, &sq, 0).await["choice_explanation"], "Bài chỉ có bốn câu.");

    // Gửi null thì xoá giải thích; câu trả lời ngắn không nhận giải thích phương án.
    let (status, _) = app.call("PATCH", &path, Some(json!({"choice_explanations": null})), &key).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(chon(&app, &id, &sq, 0).await["choice_explanation"], Value::Null);
    let short = list.as_array().unwrap().iter().find(|q| q["kind"] == "short").unwrap();
    let (status, _) = app.call("PATCH", &format!("/api/review/questions/{}", short["id"].as_str().unwrap()), Some(json!({"choice_explanations": ["a"]})), &key).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    db.drop().await;
}

#[tokio::test]
async fn tc_015_2_ket_qua_theo_y_khong_lo_tu_khoa_hay_noi_dung_y() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let res = nop_cau_4(&app, BAI_B).await; // đã kiểm không có khoá tu_khoa, trong_so, nội dung ý
    assert_eq!(dat(&res), [true, false]);
    let items = res["cham_y"]["y"].as_array().unwrap();
    assert_eq!(items[0]["trich"], "thủy chung", "ý đã nêu kèm đúng chữ học sinh viết");
    assert!(items[1]["goi_y"].as_str().unwrap().starts_with("Câu thơ thứ ba"), "ý còn thiếu chỉ có gợi ý");
    // Từ khoá của ý còn thiếu không xuất hiện ở bất kỳ đâu trong kết quả. ("số phận" không xét:
    // chính gợi ý soạn sẵn của ý 2 có cụm này; sửa gợi ý thì đổi băm rubric mà bộ đo T24 đã gán nhãn.)
    let text = res.to_string().to_lowercase();
    for kw in ["hoàn cảnh", "kẻ nặn", "phụ thuộc", "người khác", "không tự quyết"] {
        assert!(!text.contains(kw), "lộ từ khoá \"{kw}\" của ý còn thiếu");
    }
    db.drop().await;
}

#[tokio::test]
async fn luyen_tu_do_khong_luu_va_chan_bai_qua_dai() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let id = passage_id(&app, "thu-dieu").await;
    let (_, p) = app.call("GET", &format!("/api/passages/{id}"), None, &[]).await;
    let short = p["questions"].as_array().unwrap().iter().find(|q| q["kind"] == "short").unwrap().clone();

    let (status, _) = app
        .call("POST", &format!("/api/passages/{id}/grade"), Some(json!({"answers": [{"question_id": short["id"], "text": "Cảnh thu yên tĩnh"}]})), &[])
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(count(&db.pool, "SELECT count(*) FROM submissions").await, 0, "luyện tự do không được lưu bài");

    let long = "a".repeat(2_001);
    let (status, _) = app.call("POST", &format!("/api/passages/{id}/grade"), Some(json!({"answers": [{"question_id": short["id"], "text": long}]})), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    db.drop().await;
}

#[tokio::test]
async fn cham_bang_mo_hinh_gia() {
    let Some(db) = TestDb::new().await else { return };
    let plain = App::new(db.pool.clone());
    let model = App::with_fake_model(db.pool.clone());
    let id = passage_id(&plain, "thu-dieu").await;
    let (_, p) = plain.call("GET", &format!("/api/passages/{id}"), None, &[]).await;
    let short = p["questions"].as_array().unwrap().iter().find(|q| q["kind"] == "short").unwrap().clone();
    let body = json!({"answers": [{"question_id": short["id"], "text": "Canh thu rat yen tinh, vang ve"}]});

    let (_, by_rule) = plain.call("POST", &format!("/api/passages/{id}/grade"), Some(body.clone()), &[]).await;
    let (status, by_model) = model.call("POST", &format!("/api/passages/{id}/grade"), Some(body), &[]).await;
    assert_eq!(status, StatusCode::OK);
    let r = &by_model["results"][0];
    assert_eq!(r["graded_by"], "model");
    assert_eq!(r["cham_y"]["cach_cham"], "model");
    // T23: điểm tính từ các ý đạt (0–1), không lấy max với điểm từ khoá nữa.
    let score = r["score"].as_f64().unwrap();
    assert!((0.0..=1.0).contains(&score), "điểm ngoài khoảng 0–1: {score}");
    assert_eq!(by_rule["results"][0]["graded_by"], "rule");

    // Câu trống không gọi mô hình.
    let (_, blank) = model
        .call("POST", &format!("/api/passages/{id}/grade"), Some(json!({"answers": [{"question_id": short["id"], "text": "   "}]})), &[])
        .await;
    assert_eq!(blank["results"][0]["graded_by"], "rule");
    assert_eq!(blank["results"][0]["score"], 0.0);
    db.drop().await;
}

#[tokio::test]
async fn de_xep_muc_khong_lo_dap_an() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (status, items) = app.call("GET", "/api/placement/items", None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    let items = items.as_array().unwrap();
    assert!(!items.is_empty());
    assert_no_secret(&json!(items), "đề xếp mức");
    let mut seen = std::collections::HashSet::new();
    for it in items {
        assert!(seen.insert(it["id"].as_str().unwrap().to_string()), "một văn bản xuất hiện hai lần");
        assert_eq!((&it["question"]["kind"], &it["question"]["choices"]), (&json!("short"), &Value::Null));
        assert_ne!(it["question"]["skill"], "van_dung");
    }
    // Kiểm một câu: chấm bằng từ khoá, chỉ trả `correct`; trống thì 400; câu tự luận không nhận `choice`.
    sqlx::query("UPDATE questions SET status = 'approved' WHERE origin = 'ai'").execute(&db.pool).await.unwrap();
    let (_, items) = app.call("GET", "/api/placement/items", None, &[]).await;
    let items = items.as_array().unwrap();
    assert!(items.iter().all(|i| i["question"]["skill"] == "nhan_biet"), "có câu nhận biết đã duyệt thì hỏi câu ấy");
    let q = &items.iter().find(|i| i["slug"] == "banh-troi-nuoc").unwrap()["question"];
    let check = format!("/api/questions/{}/check", q["id"].as_str().unwrap());
    for (text, dung) in [("Thất ngôn tứ tuyệt", true), ("that ngon tu tuyet", true), ("Lục bát", false)] {
        assert_eq!(app.call("POST", &check, Some(json!({ "text": text })), &[]).await, (StatusCode::OK, json!({ "correct": dung })), "{text}");
    }
    for body in [json!({ "text": "  " }), json!({}), json!({ "choice": 0 })] {
        assert_eq!(app.call("POST", &check, Some(body.clone()), &[]).await.0, StatusCode::BAD_REQUEST, "{body}");
    }
    // Trang cũ còn mở gửi `choice` cho câu trắc nghiệm cũ thì vẫn trả lời.
    let (_, cu) = support::banh_troi_cu(&db.pool).await;
    let (status, r) = app.call("POST", &format!("/api/questions/{}/check", cu[0]), Some(json!({ "choice": 3 })), &[]).await;
    assert_eq!((status, r), (StatusCode::OK, json!({ "correct": true })));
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

/// Đề tự soạn trên tác phẩm chưa xin phép: không có trong danh sách, mở thẳng thì 404; bật xem trước mới
/// thấy, kèm tên tác giả thật để ghi công.
#[tokio::test]
async fn de_tu_soan_tren_tac_pham_chua_xin_phep_khong_hien_cho_hoc_sinh() {
    let Some(db) = TestDb::new().await else { return };
    nap_mau_ha_noi(&db.pool).await;
    let mut f = de_ha_noi(5);
    f.van_ban[0].passage.license = "unverified".into();
    f.van_ban[0].passage.author = Some("Tác giả Thử".into());
    assert!(upsert_exam(&db.pool, &f, false).await.is_err(), "không có cờ nội bộ thì không nạp");
    f.noi_bo = true;
    let exam = upsert_exam(&db.pool, &f, false).await.unwrap();
    let app = App::new(db.pool.clone());
    assert_eq!(app.call("GET", "/api/exams", None, &[]).await.1.as_array().unwrap().len(), 0);
    assert_eq!(app.call("GET", &format!("/api/exams/{exam}"), None, &[]).await.0, StatusCode::NOT_FOUND);
    assert_eq!(app.call("POST", &format!("/api/exams/{exam}/submit"), Some(json!({ "answers": [] })), &[]).await.0, StatusCode::NOT_FOUND);
    let xem = App(router(AppState::new(db.pool.clone(), None).with_exam_bank_preview(true)));
    let (status, v) = xem.call("GET", &format!("/api/exams/{exam}"), None, &[]).await;
    assert_eq!((status, v["tac_gia_that"].as_str()), (StatusCode::OK, Some("Tác giả Thử")));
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

    // Thư viện: đủ mọi văn bản luyện tập trong content/seed, không có văn bản của đề.
    let (_, list) = app.call("GET", "/api/passages", None, &[]).await;
    assert_eq!(list.as_array().unwrap().len(), seed_files(|_| true));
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
    let class = teacher_class(&app, "Cô Lan", "9A").await;
    let (status, _) = app.call("POST", &class.path("/assignments"), Some(json!({"passage_id": exam_pid})), &class.auth()).await;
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
async fn lop_hoc_quy_tac_ma_lop_biet_danh_va_bai_giao() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());

    let lan = teacher_login(&app, "Cô Lan").await;
    for _ in 0..50 {
        let (_, c) = app.call("POST", "/api/teacher/classes", Some(json!({"name": "Lớp thử"})), &[("authorization", lan.as_str())]).await;
        let code = c["code"].as_str().unwrap();
        assert_eq!(code.len(), 6);
        assert!(!code.chars().any(|ch| "0O1IL".contains(ch)), "mã lớp {code} có ký tự dễ nhầm");
    }

    let a = teacher_class(&app, "Cô Lan", "9A").await;
    let b = teacher_class(&app, "Thầy Minh", "9B").await;

    let join = json!({"code": a.code, "nickname": "Mèo", "parent_consent": true});
    let (_, joined) = app.call("POST", "/api/join", Some(join.clone()), &[]).await;
    let (status, _) = app.call("POST", "/api/join", Some(join), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "biệt danh trùng trong lớp");

    // Giao lại cùng văn bản: cập nhật hạn nộp, không tạo bài giao thứ hai.
    let pid = passage_id(&app, "doc-sach-moi-ngay").await;
    let (_, first) = app.call("POST", &a.path("/assignments"), Some(json!({"passage_id": pid})), &a.auth()).await;
    let (_, second) = app.call("POST", &a.path("/assignments"), Some(json!({"passage_id": pid, "due_at": "2027-01-15T10:00:00Z"})), &a.auth()).await;
    assert_eq!(first["id"], second["id"]);
    let (n, due): (i64, Option<chrono::DateTime<chrono::Utc>>) =
        sqlx::query_as("SELECT count(*), max(due_at) FROM assignments WHERE passage_id = $1").bind(uuid::Uuid::parse_str(&pid).unwrap()).fetch_one(&db.pool).await.unwrap();
    assert_eq!(n, 1);
    assert_eq!(due.unwrap().to_rfc3339(), "2027-01-15T10:00:00+00:00");

    // Nộp kèm mã bài giao của lớp khác: bài vẫn lưu nhưng không tính cho bài giao đó.
    let (_, other) = app.call("POST", &b.path("/assignments"), Some(json!({"passage_id": pid})), &b.auth()).await;
    let token = joined["member_token"].as_str().unwrap();
    let (_, p) = app.call("GET", &format!("/api/passages/{pid}"), None, &[]).await;
    let answers: Vec<Value> = p["questions"].as_array().unwrap().iter().map(|q| json!({"question_id": q["id"], "choice": 0, "text": "đọc sách"})).collect();
    let (status, _) = app
        .call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"answers": answers, "assignment_id": other["id"]})), &[("x-member-token", token)])
        .await;
    assert_eq!(status, StatusCode::OK);
    let linked = count(&db.pool, "SELECT count(*) FROM submissions WHERE assignment_id IS NOT NULL").await;
    let total = count(&db.pool, "SELECT count(*) FROM submissions").await;
    assert_eq!((total, linked), (1, 0));

    // Dữ liệu bài giao của học sinh không lộ đáp án.
    let (_, me) = app.call("GET", "/api/me", None, &[("x-member-token", token)]).await;
    assert_eq!(me["assignments"].as_array().unwrap().len(), 1);
    assert_no_secret(&me, "/api/me");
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

// ---------- Triển khai trên mạng (T28-1, change deploy-demo) ----------

use readclue_server::gate::ProxySecret;

const PROXY_KEY: &str = "khoa-cong-web-thu-nghiem-123";

fn test_db_url(db: &TestDb) -> String {
    replace_db(&db.admin_url, &db.name)
}

/// Scenario "Phản hồi bình thường": 200, đủ cờ và mã phiên bản, không lộ khoá mô hình hay chuỗi kết nối.
#[tokio::test]
async fn health_binh_thuong_khong_lo_bi_mat() {
    let Some(db) = TestDb::new().await else { return };
    let llm_key = "AIzaSyKHOA-MO-HINH-TRONG-TEST-health-000";
    let provider = llm_gateway::LocalModelProvider::new(llm_gateway::Vendor::Other, "http://may-mo-hinh-noi-bo.internal:8080", "gemini-test").unwrap().with_api_key(llm_key);
    let gateway = Arc::new(Gateway::new(Arc::new(provider), Duration::from_secs(5)));
    let app = App(router(AppState::new(db.pool.clone(), Some(gateway)).with_version("abc1234").with_proxy_secret(ProxySecret::new(PROXY_KEY))));

    let (status, h) = app.call("GET", "/api/health", None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!((h["ok"].as_bool(), h["db"].as_bool(), h["model"].as_bool(), h["demo"].as_bool()), (Some(true), Some(true), Some(true), Some(false)));
    assert_eq!(h["version"], "abc1234");
    let text = h.to_string();
    let url = test_db_url(&db);
    for secret in [llm_key, url.as_str(), &db.name, PROXY_KEY, "may-mo-hinh-noi-bo", "gemini-test", "postgres://"] {
        assert!(!text.contains(secret), "health lộ {secret}: {text}");
    }
    db.drop().await;
}

/// Scenario "Cơ sở dữ liệu mất kết nối": đóng pool thì 503, `db=false`.
#[tokio::test]
async fn health_mat_co_so_du_lieu_tra_503() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    db.pool.close().await;
    let (status, h) = app.call("GET", "/api/health", None, &[]).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!((h["ok"].as_bool(), h["db"].as_bool()), (Some(false), Some(false)));
    assert!(h["version"].as_str().is_some_and(|v| !v.is_empty()));
    db.drop().await;
}

/// Scenario "Gọi thẳng địa chỉ máy chủ" và "Kiểm tra sức khoẻ gọi thẳng".
#[tokio::test]
async fn proxy_khoa_cong_web() {
    let Some(db) = TestDb::new().await else { return };
    let app = App(router(AppState::new(db.pool.clone(), None).with_proxy_secret(ProxySecret::new(PROXY_KEY))));

    let (status, body) = app.call("GET", "/api/passages", None, &[]).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "gọi thẳng không có khoá phải bị cấm");
    assert!(body["error"].as_str().is_some_and(|e| !e.contains(PROXY_KEY)));
    let (status, _) = app.call("GET", "/api/passages", None, &[("x-readclue-proxy", "khoa-sai")]).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "khoá sai phải bị cấm");
    let id = {
        let (status, list) = app.call("GET", "/api/passages", None, &[("x-readclue-proxy", PROXY_KEY)]).await;
        assert_eq!(status, StatusCode::OK, "qua cổng web với khoá đúng phải được phục vụ");
        list[0]["id"].as_str().unwrap().to_string()
    };
    let grade = json!({"answers": []});
    let (status, _) = app.call("POST", &format!("/api/passages/{id}/grade"), Some(grade.clone()), &[]).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "chấm bài gọi thẳng phải bị cấm");
    let proxied = [("x-readclue-proxy", PROXY_KEY), ("x-readclue-client-ip", "203.0.113.7")];
    let (status, _) = app.call("POST", &format!("/api/passages/{id}/grade"), Some(grade), &proxied).await;
    assert_ne!(status, StatusCode::FORBIDDEN);

    let (status, h) = app.call("GET", "/api/health", None, &[]).await;
    assert_eq!(status, StatusCode::OK, "health gọi thẳng vẫn trả lời");
    assert_eq!(h["db"], true);

    // Chưa đặt khoá (máy cá nhân): như cũ, không cần header.
    let open = App::new(db.pool.clone());
    let (status, _) = open.call("GET", "/api/passages", None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    db.drop().await;
}

/// Scenario "Học sinh thật vào lớp trên bản demo": 403, không tạo `class_members`; tự luyện vẫn được.
#[tokio::test]
async fn demo_mode_chan_vao_lop() {
    let Some(db) = TestDb::new().await else { return };
    let normal = App::new(db.pool.clone());
    let code = teacher_class(&normal, "gv-demo", "9A").await.code;

    let demo = App(router(AppState::new(db.pool.clone(), None).with_demo(true)));
    let join = json!({"code": code, "nickname": "Mèo", "parent_consent": true});
    let (status, body) = demo.call("POST", "/api/join", Some(join.clone()), &[]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(body["error"].as_str().unwrap().contains("bản trình diễn"), "{body}");
    let (status, _) = demo.call("POST", "/api/join/lien-ket-moi-abc", Some(join), &[]).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "đường vào lớp bằng liên kết dưới /api/join/ cũng bị chặn");
    assert_eq!(count(&db.pool, "SELECT count(*) FROM class_members").await, 0);

    let (_, h) = demo.call("GET", "/api/health", None, &[]).await;
    assert_eq!(h["demo"], true);
    let (status, list) = demo.call("GET", "/api/passages", None, &[]).await;
    assert_eq!(status, StatusCode::OK, "học sinh vẫn tự luyện được");
    assert!(!list.as_array().unwrap().is_empty());
    db.drop().await;
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

/// GET tối giản qua TCP (không dùng khách HTTP: `no_bypass.rs` chỉ cho một tệp của máy chủ dùng).
fn http_get(port: u16, path: &str) -> Option<(u16, Value)> {
    use std::io::{Read, Write};
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(10))).ok()?;
    write!(s, "GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n").ok()?;
    let mut raw = String::new();
    s.read_to_string(&mut raw).ok()?;
    let status = raw.split(' ').nth(1)?.parse().ok()?;
    let body = raw.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or_default();
    Some((status, serde_json::from_str(body).unwrap_or(Value::Null)))
}

fn spawn_server(url: &str, port: u16, version: &str) -> std::process::Child {
    std::process::Command::new(env!("CARGO_BIN_EXE_server"))
        .env_clear()
        .current_dir(std::env::temp_dir()) // không đọc server/.env
        .env("DATABASE_URL", url)
        .env("READCLUE_ADDR", format!("127.0.0.1:{port}"))
        .env("READCLUE_VERSION", version)
        .env("READCLUE_PROXY_SECRET", PROXY_KEY)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("chạy nhị phân máy chủ")
}

/// Scenario "Di trú lỗi" (task 2.2): cùng một cơ sở dữ liệu, bản tốt khởi động và trả health; bản
/// gặp di trú lỗi (ở đây: một migration đã chạy bị sửa, nên `sqlx::migrate!` từ chối) thoát mã khác
/// 0, không mở cổng, lời báo không lộ chuỗi kết nối. Container Apps vì vậy không bao giờ chuyển
/// lưu lượng sang revision hỏng (readiness probe `/api/health` không bao giờ qua).
#[tokio::test]
async fn di_tru_loi_tien_trinh_thoat_khac_0() {
    let Some(db) = TestDb::new().await else { return };
    let url = test_db_url(&db);

    // Bản tốt.
    let port = free_port();
    let mut good = spawn_server(&url, port, "ban-tot");
    let mut up = None;
    for _ in 0..150 {
        if let Some(res) = http_get(port, "/api/health") {
            up = Some(res);
            break;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    let passages = http_get(port, "/api/passages");
    good.kill().unwrap();
    let _ = good.wait();
    let (status, h) = up.expect("bản tốt phải mở cổng và trả health");
    assert_eq!((status, h["db"].as_bool(), h["version"].as_str()), (200, Some(true), Some("ban-tot")));
    assert_eq!(passages.unwrap().0, 403, "nhị phân thật bật khoá cổng web theo READCLUE_PROXY_SECRET");

    // Bản gặp di trú lỗi.
    sqlx::query("UPDATE _sqlx_migrations SET checksum = '\\x00'::bytea WHERE version = (SELECT max(version) FROM _sqlx_migrations)")
        .execute(&db.pool)
        .await
        .unwrap();
    let port = free_port();
    let mut bad = spawn_server(&url, port, "ban-hong");
    let mut exited = None;
    for _ in 0..300 {
        if let Some(code) = bad.try_wait().unwrap() {
            exited = Some(code);
            break;
        }
        assert!(std::net::TcpStream::connect(("127.0.0.1", port)).is_err(), "bản di trú lỗi không được mở cổng");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let Some(code) = exited else {
        bad.kill().unwrap();
        panic!("bản di trú lỗi phải tự thoát");
    };
    let out = bad.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!code.success(), "di trú lỗi phải thoát mã khác 0");
    assert!(stderr.contains("migration"), "phải báo lỗi di trú: {stderr}");
    assert!(!stderr.contains(&url), "lời báo lộ chuỗi kết nối: {stderr}");
    assert!(std::net::TcpStream::connect(("127.0.0.1", port)).is_err());
    db.drop().await;
}

/// Bài luyện chỉ có tự luận, dù AI chấm bật hay tắt: có bao nhiêu câu đã duyệt thì hiện bấy nhiêu, xếp
/// nhận biết, thông hiểu, vận dụng.
#[tokio::test]
async fn bai_luyen_chi_co_tu_luan_du_ai_cham_bat_hay_tat() {
    let Some(db) = TestDb::new().await else { return };
    let on = app_with_model(db.pool.clone(), Arc::new(DeterministicFakeProvider), true);
    let off = App::new(db.pool.clone());
    let pid: uuid::Uuid = sqlx::query_scalar("SELECT id FROM passages WHERE slug = 'qua-deo-ngang'").fetch_one(&db.pool).await.unwrap();
    // Câu trắc nghiệm đã duyệt còn sót trong kho cũng không tới học sinh.
    sqlx::query("INSERT INTO questions (passage_id, position, kind, skill, prompt, choices, answer_index, evidence, status, origin) VALUES ($1, 0, 'mcq', 'nhan_biet', 'Câu cũ', '[\"A\",\"B\"]', 0, '[]', 'approved', 'teacher')")
        .bind(pid).execute(&db.pool).await.unwrap();
    let path = format!("/api/passages/{pid}");
    let skills = |v: &Value| -> Vec<String> {
        v["questions"].as_array().unwrap().iter().map(|q| { assert_eq!(q["kind"], "short"); q["skill"].as_str().unwrap().to_string() }).collect()
    };
    for (duyet, muc) in [(false, vec!["thong_hieu", "van_dung"]), (true, vec!["nhan_biet", "nhan_biet", "thong_hieu", "thong_hieu", "van_dung"])] {
        if duyet {
            sqlx::query("UPDATE questions SET status = 'approved', reviewed_by = 'reviewer:1234abcd', reviewed_at = now() WHERE passage_id = $1 AND origin = 'ai'")
                .bind(pid).execute(&db.pool).await.unwrap();
        }
        for app in [&on, &off] {
            assert_eq!(skills(&app.call("GET", &path, None, &[]).await.1), muc);
            let (_, list) = app.call("GET", "/api/passages", None, &[]).await;
            let row = list.as_array().unwrap().iter().find(|p| p["slug"] == "qua-deo-ngang").unwrap().clone();
            assert_eq!(row["question_count"], muc.len(), "số câu trên thẻ khớp số câu học sinh làm");
        }
    }
    db.drop().await;
}

/// Danh sách bài có sẵn lời mở đầu (câu đầu của văn xuôi, hai dòng đầu của thơ), web khỏi tải từng văn bản.
#[tokio::test]
async fn danh_sach_bai_co_loi_mo_dau() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (_, list) = app.call("GET", "/api/passages", None, &[]).await;
    let list = list.as_array().unwrap();
    assert!(!list.is_empty());
    for p in list {
        let (_, bai) = app.call("GET", &format!("/api/passages/{}", p["id"].as_str().unwrap()), None, &[]).await;
        let cau: Vec<&str> = bai["sentences"].as_array().unwrap().iter().map(|s| s["text"].as_str().unwrap()).collect();
        let mong = if p["genre"] == "tho" { cau[..2].join(" / ") } else { cau[0].to_string() };
        assert_eq!(p["opening"], json!(mong), "{}", p["slug"]);
    }
    assert!(list.iter().any(|p| p["genre"] == "tho") && list.iter().any(|p| p["genre"] != "tho"));
    db.drop().await;
}

/// Bài giao xếp nhận biết, thông hiểu, vận dụng cho cả học sinh lẫn giáo viên dù `position` trong kho lộn
/// xộn; đề thi giữ thứ tự câu của đề (đề TP.HCM có câu vận dụng trước câu thông hiểu).
#[tokio::test]
async fn bai_giao_xep_theo_muc_con_de_giu_thu_tu_cua_de() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let pid = passage_id(&app, "thu-dieu").await;
    sqlx::query("UPDATE questions SET status = 'approved', reviewed_by = 'reviewer:1234abcd', reviewed_at = now(), position = 100 - position WHERE passage_id = $1::uuid AND kind = 'short'")
        .bind(&pid).execute(&db.pool).await.unwrap();
    let class = teacher_class(&app, "Cô Lan", "7A").await;
    let (_, joined) = app.call("POST", "/api/join", Some(json!({"code": class.code, "nickname": "Sẻ", "parent_consent": true})), &[]).await;
    let token = joined["member_token"].as_str().unwrap().to_string();
    let hs = [("x-member-token", token.as_str())];
    let (_, a) = app.call("POST", &class.path("/assignments"), Some(json!({"passage_id": pid})), &class.auth()).await;
    let muc = |v: &Value| -> Vec<String> { v.as_array().unwrap().iter().map(|q| q["skill"].as_str().unwrap().to_string()).collect() };
    let mong = ["nhan_biet", "nhan_biet", "thong_hieu", "thong_hieu", "van_dung"];

    let (_, bai) = app.call("GET", &format!("/api/passages/{pid}"), None, &hs).await;
    assert_eq!(muc(&bai["questions"]), mong);
    let answers: Vec<Value> = bai["questions"].as_array().unwrap().iter().rev().map(|q| json!({ "question_id": q["id"], "text": "Em chưa rõ" })).collect();
    let (status, _) = app.call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({ "assignment_id": a["id"], "answers": answers })), &hs).await;
    assert_eq!(status, StatusCode::OK);
    let (_, book) = app.call("GET", &class.path("/gradebook"), None, &class.auth()).await;
    let (_, d) = app.call("GET", &class.path(&format!("/submissions/{}", book["submissions"][0]["id"].as_str().unwrap())), None, &class.auth()).await;
    assert_eq!(muc(&d["answers"]), mong, "giáo viên đọc theo đúng thứ tự học sinh làm");

    upsert_template(&db.pool, &ExamTemplate::parse(&fixture!("templates/tp-hcm-2026.json")).unwrap()).await.unwrap();
    let mut f: ExamFile = serde_json::from_str(&fixture!("tp-hcm-2026-de-thu.json")).unwrap();
    for q in &mut f.cau {
        q.review = Some(Review { by: "reviewer:test".into(), at: chrono::Utc::now() });
    }
    let exam = upsert_exam(&db.pool, &f, false).await.unwrap();
    let (_, de) = app.call("GET", &format!("/api/exams/{exam}"), None, &[]).await;
    let de: Vec<(i64, &str)> = de["cau"].as_array().unwrap().iter().map(|c| (c["so"].as_i64().unwrap(), c["muc"].as_str().unwrap())).collect();
    assert_eq!(de, [(1, "nhan_biet"), (2, "nhan_biet"), (3, "thong_hieu"), (4, "van_dung"), (5, "thong_hieu")]);
    db.drop().await;
}

/// Kho đang chạy còn câu trắc nghiệm và bài đã nộp: nạp tệp mới thì câu cũ rút khỏi bài luyện mà bài
/// nộp vẫn đủ câu, giáo viên vẫn đọc được; câu tự luận giữ nguyên mã.
#[tokio::test]
async fn nap_tep_moi_rut_trac_nghiem_ma_khong_mat_bai_da_nop() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (pid, cu) = support::banh_troi_cu(&db.pool).await;
    let class = teacher_class(&app, "Cô Lan", "7A").await;
    let (_, joined) = app.call("POST", "/api/join", Some(json!({"code": class.code, "nickname": "Sẻ", "parent_consent": true})), &[]).await;
    let token = joined["member_token"].as_str().unwrap().to_string();
    let (_, a) = app.call("POST", &class.path("/assignments"), Some(json!({"passage_id": pid})), &class.auth()).await;
    let answers: Vec<Value> = cu.iter().map(|q| json!({ "question_id": q, "choice": 3, "text": BAI_B })).collect();
    let (status, _) = app.call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({ "assignment_id": a["id"], "answers": answers })), &[("x-member-token", token.as_str())]).await;
    assert_eq!(status, StatusCode::OK);

    for _ in 0..2 {
        upsert(&db.pool, &seed_file("banh-troi-nuoc"), true).await.unwrap();
    }
    let (_, p) = app.call("GET", &format!("/api/passages/{pid}"), None, &[]).await;
    let nay: Vec<&str> = p["questions"].as_array().unwrap().iter().map(|q| q["id"].as_str().unwrap()).collect();
    assert_eq!(nay, [&cu[3], &cu[4]], "hai câu tự luận giữ mã, trắc nghiệm không còn");
    assert_eq!(count(&db.pool, &format!("SELECT count(*) FROM questions WHERE passage_id = '{pid}' AND kind = 'mcq' AND status = 'rejected'")).await, 3);

    let (_, book) = app.call("GET", &class.path("/gradebook"), None, &class.auth()).await;
    let sid = book["submissions"][0]["id"].as_str().unwrap();
    let (_, d) = app.call("GET", &class.path(&format!("/submissions/{sid}")), None, &class.auth()).await;
    let d = d["answers"].as_array().unwrap();
    assert_eq!((d.len(), d.iter().filter(|a| a["kind"] == "mcq").count()), (5, 3), "bài nộp cũ còn đủ câu");
    db.drop().await;
}

/// add-exam-style: mười đề nháp trong kho. Còn nháp thì học sinh không thấy; duyệt đủ câu thì mở, và
/// bài nêu đủ ý được trọn điểm theo thang của khung (4 cho Hà Nội, 5 cho cuối kì).
#[tokio::test]
async fn de_nhap_trong_kho_an_toi_khi_duyet_du_va_cham_dung_thang() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/exams");
    for (code, slug, tong, ky_thi, khoi) in [
        ("ha-noi-2026", "ha-noi-2026-de-01", 4.0, "vao_10", 9),
        ("ha-noi-2026", "ha-noi-2026-de-02", 4.0, "vao_10", 9),
        ("ha-noi-2026", "ha-noi-2026-de-03", 4.0, "vao_10", 9),
        ("ha-noi-2026", "ha-noi-2026-de-04", 4.0, "vao_10", 9),
        ("cuoi-ki-1-lop-6-2026", "cuoi-ki-1-lop-6-de-01", 5.0, "cuoi_ky", 6),
        ("cuoi-ki-1-lop-6-2026", "cuoi-ki-1-lop-6-de-02", 5.0, "cuoi_ky", 6),
        ("cuoi-ki-1-lop-6-2026", "cuoi-ki-1-lop-6-de-03", 5.0, "cuoi_ky", 6),
        ("cuoi-ki-1-lop-7-2026", "cuoi-ki-1-lop-7-de-01", 5.0, "cuoi_ky", 7),
        ("cuoi-ki-1-lop-7-2026", "cuoi-ki-1-lop-7-de-02", 5.0, "cuoi_ky", 7),
        ("cuoi-ki-1-lop-7-2026", "cuoi-ki-1-lop-7-de-03", 5.0, "cuoi_ky", 7),
    ] {
        let t = ExamTemplate::parse(&std::fs::read_to_string(format!("{dir}/templates/{code}.json")).unwrap()).unwrap();
        upsert_template(&db.pool, &t).await.unwrap();
        let f: ExamFile = serde_json::from_str(&std::fs::read_to_string(format!("{dir}/{slug}.json")).unwrap()).unwrap();
        // Kể cả khi nạp với `--approve-demo`, câu AI soạn vẫn là nháp.
        let id = upsert_exam(&db.pool, &f, true).await.unwrap();
        let path = format!("/api/exams/{id}");
        assert_eq!(app.call("GET", &path, None, &[]).await.0, StatusCode::NOT_FOUND, "{slug}");

        let duyet = "UPDATE questions SET status = 'approved', reviewed_by = 'reviewer:1234abcd', reviewed_at = now() WHERE exam_id = $1";
        sqlx::query(&format!("{duyet} AND exam_part > 1")).bind(id).execute(&db.pool).await.unwrap();
        assert_eq!(app.call("GET", &path, None, &[]).await.0, StatusCode::NOT_FOUND, "{slug}: còn một câu nháp");
        sqlx::query(duyet).bind(id).execute(&db.pool).await.unwrap();
        let (status, de) = app.call("GET", &path, None, &[]).await;
        assert_eq!(status, StatusCode::OK, "{slug}: {de}");
        assert!(de["cau"].as_array().unwrap().iter().all(|c| c["kind"] == "short"), "{slug}: toàn tự luận");
        // Web dựa vào ba trường này để đưa đề đúng lớp lên trang chủ và ghi nhãn AI.
        assert_eq!((&de["khoi"], &de["ky_thi"], &de["loai"]), (&json!(khoi), &json!(ky_thi), &json!("ai_tao")), "{slug}");
        let row: (String, String) = sqlx::query_as("SELECT exam_kind, exam_source FROM exams WHERE id = $1").bind(id).fetch_one(&db.pool).await.unwrap();
        assert_eq!((row.0.as_str(), row.1.as_str()), (ky_thi, "ai_tao"), "{slug}");

        let answers: Vec<Value> = f
            .cau
            .iter()
            .map(|q| {
                let text: Vec<String> = q.question.rubric.as_ref().unwrap().iter().map(|p| p.tu_khoa.join(", ")).collect();
                json!({ "question_id": q.id, "text": text.join(". ") })
            })
            .collect();
        let (status, r) = app.call("POST", &format!("{path}/submit"), Some(json!({ "answers": answers })), &[]).await;
        assert_eq!(status, StatusCode::OK, "{slug}: {r}");
        assert_eq!((r["tong"].as_f64(), r["thang"].as_f64()), (Some(tong), Some(tong)), "{slug}: {r}");
    }
    db.drop().await;
}
