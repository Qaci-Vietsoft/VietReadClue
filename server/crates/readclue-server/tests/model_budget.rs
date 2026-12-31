//! Test API cho trần chi phí, lỗi phân biệt, lưu tạm và lọc lộ ý khi chấm bằng mô hình (T23-2,
//! change `add-rubric-item-grading`, nhóm task 4; TC-012-1 → TC-012-3, TC-013-1 → TC-013-5).
//!
//! Dùng nhà cung cấp mô hình giả (không ra mạng), đi qua đúng gateway và lớp che như mô hình
//! thật. Cần `READCLUE_TEST_DATABASE_URL` như `tests/api.rs`.

mod support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Once};
use std::time::Duration;

use async_trait::async_trait;
use axum::http::StatusCode;
use llm_gateway::{Gateway, ModelProvider, ModelReply, ProviderError, SealedPrompt};
use readclue_server::{router, AppState, BudgetConfig};
use serde_json::{json, Value};
use sqlx::PgPool;
use support::{App, TestDb};
use tokio::sync::Notify;

/// Cách nhà cung cấp giả trả lời.
#[derive(Clone)]
enum Reply {
    Text(String),
    /// Lỗi mô hình (ví dụ mã 500).
    Fails,
    /// Dịch vụ quá tải (503).
    Overloaded,
    /// Chờ tới khi được thả rồi mới trả lời (để giữ chỗ gọi đồng thời).
    Hold(Arc<Notify>, String),
}

struct Fake {
    reply: Reply,
    calls: Arc<AtomicUsize>,
    seen: Arc<std::sync::Mutex<Vec<String>>>,
}

#[async_trait]
impl ModelProvider for Fake {
    async fn complete(&self, prompt: SealedPrompt) -> Result<ModelReply, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.seen.lock().unwrap().push(prompt.masked_text().to_string());
        match &self.reply {
            Reply::Text(text) => Ok(ModelReply::new(text.clone())),
            Reply::Fails => Err(ProviderError::Failed("mô hình trả mã 500".into())),
            Reply::Overloaded => Err(ProviderError::Overloaded { status: 503 }),
            Reply::Hold(gate, text) => {
                gate.notified().await;
                Ok(ModelReply::new(text.clone()))
            }
        }
    }
}

struct Model {
    app: App,
    calls: Arc<AtomicUsize>,
    seen: Arc<std::sync::Mutex<Vec<String>>>,
}

fn model(pool: PgPool, reply: Reply, cfg: BudgetConfig) -> Model {
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let fake = Fake { reply, calls: calls.clone(), seen: seen.clone() };
    let gateway = Arc::new(Gateway::new(Arc::new(fake), Duration::from_secs(5)));
    let state = AppState::new(pool, Some(gateway))
        .with_ai_grading(true)
        .with_budget(cfg)
        .with_model_name("gia")
        .with_auth(Some(Arc::new(readclue_server::auth::TeacherAuth::Dev)));
    Model { app: App(router(state)), calls, seen }
}

impl Model {
    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

fn verdicts(items: &[(bool, &str)], nhan_xet: &str) -> String {
    let y: Vec<Value> = items.iter().map(|(dat, trich)| json!({"dat": dat, "trich": trich})).collect();
    json!({"y": y, "nhan_xet": nhan_xet, "goi_y": "Em thử đọc lại câu thơ thứ ba."}).to_string()
}

fn ok_reply() -> Reply {
    Reply::Text(verdicts(&[(true, "thủy chung"), (false, "")], "Em đã nêu được phẩm chất."))
}

const BAI_A: &str = "Tấm lòng son cho thấy người phụ nữ luôn giữ phẩm giá, thủy chung dù số phận do người khác định đoạt.";
const BAI_B: &str = "Người phụ nữ rất thủy chung và trong sạch.";
const REVIEWER_KEY: &str = "khoa-duyet-chi-dung-trong-test";

fn reviewer() -> [(&'static str, &'static str); 1] {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| std::env::set_var("READCLUE_REVIEWER_KEY", REVIEWER_KEY));
    [("x-reviewer-key", REVIEWER_KEY)]
}

/// Mã văn bản và câu hỏi 4 ("tấm lòng son") của bài "Bánh trôi nước".
async fn cau_4(app: &App) -> (String, Value) {
    let (_, list) = app.call("GET", "/api/passages", None, &[]).await;
    let id = list.as_array().unwrap().iter().find(|p| p["slug"] == "banh-troi-nuoc").unwrap()["id"].as_str().unwrap().to_string();
    let (_, p) = app.call("GET", &format!("/api/passages/{id}"), None, &[]).await;
    let q = p["questions"].as_array().unwrap().iter().find(|q| q["prompt"].as_str().unwrap().contains("tấm lòng son")).unwrap().clone();
    (id, q)
}

/// Nộp một câu trả lời cho câu 4, trả về kết quả của câu đó.
async fn nop(app: &App, text: &str, headers: &[(&str, &str)]) -> Value {
    let (id, q) = cau_4(app).await;
    let (status, r) = app
        .call("POST", &format!("/api/passages/{id}/grade"), Some(json!({"answers": [{"question_id": q["id"], "text": text}]})), headers)
        .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    r["results"][0].clone()
}

fn cach(res: &Value) -> (&str, &Value) {
    (res["cham_y"]["cach_cham"].as_str().unwrap(), &res["cham_y"]["du_phong"])
}

/// Mỗi bảng (trừ bảng của sqlx) và số hàng.
async fn row_counts(pool: &PgPool) -> Vec<(String, i64)> {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name::text FROM information_schema.tables WHERE table_schema = 'public' AND table_type = 'BASE TABLE' AND table_name NOT LIKE '_sqlx%' ORDER BY 1",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    let mut out = Vec::new();
    for t in tables {
        let n: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {t}")).fetch_one(pool).await.unwrap();
        out.push((t, n));
    }
    out
}

async fn usage_today(pool: &PgPool) -> i32 {
    sqlx::query_scalar("SELECT coalesce(sum(calls), 0)::int FROM llm_usage").fetch_one(pool).await.unwrap()
}

// ---------- TC-012: lọc lộ ý, lưu tạm ----------

#[tokio::test]
async fn tc_012_1_nhan_xet_lo_y_thieu_khong_toi_hoc_sinh() {
    let Some(db) = TestDb::new().await else { return };
    let reply = verdicts(&[(true, "thủy chung"), (false, "")], "Em cần nói thêm số phận bị người khác định đoạt");
    let m = model(db.pool.clone(), Reply::Text(reply), BudgetConfig::default());
    let res = nop(&m.app, BAI_B, &[]).await;
    assert_eq!(cach(&res), ("model", &Value::Null));
    let goi_y_soan_san = "Câu thơ thứ ba cho thấy cuộc đời người phụ nữ do ai định đoạt?";
    assert_eq!(res["cham_y"]["nhan_xet"], goi_y_soan_san);
    assert!(res["feedback"].as_array().unwrap().iter().any(|f| f == goi_y_soan_san));
    let shown = format!("{} {}", res["feedback"], res["cham_y"]);
    for leak in ["người khác", "số phận bị"] {
        assert!(!shown.contains(leak), "lộ ý còn thiếu: {leak}");
    }
    db.drop().await;
}

#[tokio::test]
async fn tc_012_2_nop_lai_cung_bai_khong_goi_lai() {
    let Some(db) = TestDb::new().await else { return };
    let m = model(db.pool.clone(), ok_reply(), BudgetConfig::default());
    let first = nop(&m.app, BAI_A, &[]).await;
    // Khác khoảng trắng vẫn là cùng bài làm.
    let second = nop(&m.app, &format!("  {}  ", BAI_A.replace(' ', "  ")), &[]).await;
    assert_eq!(m.calls(), 1, "lần hai lấy từ bộ nhớ tạm");
    assert_eq!(first["cham_y"], second["cham_y"]);
    assert_eq!(first["score"], second["score"]);
    assert_eq!(usage_today(&db.pool).await, 1, "lấy từ bộ nhớ tạm không tốn lượt");
    // Bài khác thì gọi lại.
    nop(&m.app, BAI_B, &[]).await;
    assert_eq!(m.calls(), 2);
    db.drop().await;
}

#[tokio::test]
async fn tc_012_3_tu_luyen_khong_luu_bai_khoi_dong_lai_thi_cham_lai() {
    let Some(db) = TestDb::new().await else { return };
    let m = model(db.pool.clone(), ok_reply(), BudgetConfig::default());
    cau_4(&m.app).await;
    let before = row_counts(&db.pool).await;
    nop(&m.app, BAI_A, &[]).await;
    let after = row_counts(&db.pool).await;
    let changed: Vec<&str> = before.iter().zip(&after).filter(|(b, a)| b != a).map(|(b, _)| b.0.as_str()).collect();
    assert_eq!(changed, ["llm_usage"], "luyện tự do chỉ để lại số đếm lời gọi");
    assert_eq!(usage_today(&db.pool).await, 1);

    // "Khởi động lại": trạng thái máy chủ mới, bộ nhớ tạm trống, nên mô hình được gọi lại.
    let restarted = model(db.pool.clone(), ok_reply(), BudgetConfig::default());
    nop(&restarted.app, BAI_A, &[]).await;
    assert_eq!(restarted.calls(), 1);
    db.drop().await;
}

#[tokio::test]
async fn sua_rubric_thi_cham_lai() {
    let Some(db) = TestDb::new().await else { return };
    let key = reviewer();
    let m = model(db.pool.clone(), ok_reply(), BudgetConfig::default());
    nop(&m.app, BAI_B, &[]).await;
    nop(&m.app, BAI_B, &[]).await;
    assert_eq!(m.calls(), 1);

    let (_, q) = cau_4(&m.app).await;
    let (_, list) = m.app.call("GET", "/api/review/questions?status=approved", None, &key).await;
    let full = list.as_array().unwrap().iter().find(|x| x["id"] == q["id"]).unwrap().clone();
    let mut rubric = full["rubric"].clone();
    rubric[0]["goi_y"] = json!("Người phụ nữ vẫn giữ được điều gì?");
    let (status, _) = m.app.call("PATCH", &format!("/api/review/questions/{}", q["id"].as_str().unwrap()), Some(json!({"rubric": rubric})), &key).await;
    assert_eq!(status, StatusCode::OK);
    let res = nop(&m.app, BAI_B, &[]).await;
    assert_eq!(m.calls(), 2, "rubric mới thì chấm lại");
    assert_eq!(res["cham_y"]["y"][0]["goi_y"], "Người phụ nữ vẫn giữ được điều gì?");
    db.drop().await;
}

// ---------- TC-013: trần ngày, giới hạn người gửi, lỗi phân biệt ----------

#[tokio::test]
async fn tc_013_1_het_tran_ngay_thi_cham_tu_khoa() {
    let Some(db) = TestDb::new().await else { return };
    let m = model(db.pool.clone(), ok_reply(), BudgetConfig { daily_cap: 3, ..BudgetConfig::default() });
    for n in 1..=5 {
        let res = nop(&m.app, &format!("{BAI_B} Bài số {n}."), &[]).await;
        if n <= 3 {
            assert_eq!(cach(&res), ("model", &Value::Null), "bài {n}");
        } else {
            assert_eq!(cach(&res), ("rule", &json!("het_tran_ngay")), "bài {n}");
            assert_eq!(res["graded_by"], "rule");
            assert_eq!(res["score"], 0.5, "vẫn có điểm từ khoá");
        }
    }
    assert_eq!(m.calls(), 3, "lời gọi thứ 4 không được gửi");
    assert_eq!(usage_today(&db.pool).await, 3);
    db.drop().await;
}

#[tokio::test]
async fn tran_1_thi_bai_thu_hai_het_tran_va_tran_0_khong_goi() {
    let Some(db) = TestDb::new().await else { return };
    let m = model(db.pool.clone(), ok_reply(), BudgetConfig { daily_cap: 1, ..BudgetConfig::default() });
    assert_eq!(cach(&nop(&m.app, BAI_A, &[]).await).0, "model");
    assert_eq!(cach(&nop(&m.app, BAI_B, &[]).await), ("rule", &json!("het_tran_ngay")));
    // Bài đã chấm vẫn lấy được từ bộ nhớ tạm dù đã hết trần.
    assert_eq!(cach(&nop(&m.app, BAI_A, &[]).await).0, "model");

    let zero = model(db.pool.clone(), ok_reply(), BudgetConfig { daily_cap: 0, ..BudgetConfig::default() });
    assert_eq!(cach(&nop(&zero.app, BAI_B, &[]).await), ("rule", &json!("het_tran_ngay")));
    assert_eq!(zero.calls(), 0);
    db.drop().await;
}

#[tokio::test]
async fn sang_ngay_moi_lai_goi_duoc() {
    let Some(db) = TestDb::new().await else { return };
    // Hôm qua (giờ Việt Nam) đã chạm trần: hôm nay vẫn gọi bình thường.
    let yesterday = readclue_server::model_budget::vn_day(chrono::Utc::now()) - chrono::Duration::days(1);
    sqlx::query("INSERT INTO llm_usage (day, calls) VALUES ($1, 500)").bind(yesterday).execute(&db.pool).await.unwrap();
    let m = model(db.pool.clone(), ok_reply(), BudgetConfig { daily_cap: 500, ..BudgetConfig::default() });
    assert_eq!(cach(&nop(&m.app, BAI_B, &[]).await), ("model", &Value::Null));
    db.drop().await;
}

const PROXY: &str = "khoa-cong-web-trong-test";

fn from_ip(ip: &str) -> [(&'static str, String); 2] {
    [("x-readclue-proxy", PROXY.to_string()), ("x-readclue-client-ip", ip.to_string())]
}

#[tokio::test]
async fn tc_013_3_mot_ip_gui_qua_nhanh() {
    let Some(db) = TestDb::new().await else { return };
    let cfg = BudgetConfig { per_min: 20, proxy_secret: Some(PROXY.into()), ..BudgetConfig::default() };
    let m = model(db.pool.clone(), ok_reply(), cfg);
    let ip = from_ip("203.0.113.7");
    let headers: Vec<(&str, &str)> = ip.iter().map(|(k, v)| (*k, v.as_str())).collect();
    for n in 1..=20 {
        assert_eq!(cach(&nop(&m.app, &format!("{BAI_B} Lần {n}."), &headers).await).0, "model", "lần {n}");
    }
    let res = nop(&m.app, &format!("{BAI_B} Lần 21."), &headers).await;
    assert_eq!(cach(&res), ("rule", &json!("qua_nhanh")));
    assert_eq!(m.calls(), 20);

    // IP khác (qua cổng web có khoá) không bị ảnh hưởng.
    let other = from_ip("203.0.113.8");
    let other: Vec<(&str, &str)> = other.iter().map(|(k, v)| (*k, v.as_str())).collect();
    assert_eq!(cach(&nop(&m.app, &format!("{BAI_B} IP khác."), &other).await).0, "model");

    // Header IP giả mạo (sai khoá cổng) thì tính theo địa chỉ kết nối, không thoát được giới hạn
    // bằng cách đổi IP trong header.
    let spoof = |ip: &'static str| [("x-readclue-proxy", "doan-bua"), ("x-readclue-client-ip", ip)];
    let mut fast = 0;
    for (n, ip) in ["198.51.100.1", "198.51.100.2", "198.51.100.3"].into_iter().cycle().take(21).enumerate() {
        let res = nop(&m.app, &format!("{BAI_B} Giả {n}."), &spoof(ip)).await;
        if res["cham_y"]["du_phong"] == "qua_nhanh" {
            fast += 1;
        }
    }
    assert_eq!(fast, 1, "21 lần từ cùng một địa chỉ kết nối: lần 21 bị chặn dù header IP đổi");
    db.drop().await;
}

#[tokio::test]
async fn hai_hoc_sinh_cung_ip_khong_chung_gioi_han() {
    let Some(db) = TestDb::new().await else { return };
    let cfg = BudgetConfig { per_min: 1, proxy_secret: Some(PROXY.into()), ..BudgetConfig::default() };
    let m = model(db.pool.clone(), ok_reply(), cfg);
    // Lớp do giáo viên đăng nhập tạo (T27-2: không còn tạo lớp không cần đăng nhập).
    let (_, login) = m.app.call("POST", "/api/auth/login", Some(json!({"subject": "gv-9a"})), &[]).await;
    let bearer = format!("Bearer {}", login["token"].as_str().unwrap());
    let (_, class) = m.app.call("POST", "/api/teacher/classes", Some(json!({"name": "9A"})), &[("authorization", bearer.as_str())]).await;
    let code = class["code"].as_str().unwrap().to_string();
    let mut tokens = Vec::new();
    for nick in ["Mèo", "Sẻ"] {
        let (_, joined) = m.app.call("POST", "/api/join", Some(json!({"code": code, "nickname": nick, "parent_consent": true})), &[]).await;
        tokens.push(joined["member_token"].as_str().unwrap().to_string());
    }
    let school = [("x-readclue-proxy", PROXY), ("x-readclue-client-ip", "203.0.113.20")];
    fn student(token: &str) -> [(&str, &str); 3] {
        [("x-readclue-proxy", PROXY), ("x-readclue-client-ip", "203.0.113.20"), ("x-member-token", token)]
    }
    for (n, token) in tokens.iter().enumerate() {
        let res = nop(&m.app, &format!("{BAI_B} Học sinh {n}."), &student(token)).await;
        assert_eq!(cach(&res).0, "model", "học sinh {n} tính theo thẻ riêng");
    }
    // Học sinh thứ nhất gửi tiếp trong cùng phút: vượt giới hạn của chính thẻ mình.
    assert_eq!(cach(&nop(&m.app, &format!("{BAI_B} Lần hai."), &student(&tokens[0])).await), ("rule", &json!("qua_nhanh")));
    // Người tự luyện cùng IP trường vẫn còn lượt của IP.
    assert_eq!(cach(&nop(&m.app, &format!("{BAI_B} Tự luyện."), &school).await).0, "model");
    db.drop().await;
}

#[tokio::test]
async fn tc_013_5_mo_hinh_loi_va_qua_tai() {
    let Some(db) = TestDb::new().await else { return };
    let key = reviewer();
    let failing = model(db.pool.clone(), Reply::Fails, BudgetConfig::default());
    let res = nop(&failing.app, BAI_A, &[]).await;
    assert_eq!(cach(&res), ("rule", &json!("loi_mo_hinh")));
    assert!(res["score"].as_f64().unwrap() > 0.0, "vẫn có điểm từ khoá");
    // Kết quả dự phòng không được lưu tạm: nộp lại thì thử mô hình lần nữa.
    nop(&failing.app, BAI_A, &[]).await;
    assert_eq!(failing.calls(), 2);

    let (id, _) = cau_4(&failing.app).await;
    let (status, body) = failing.app.call("POST", &format!("/api/review/passages/{id}/draft-questions"), None, &key).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(body["code"], "loi_mo_hinh");
    assert!(!body["error"].as_str().unwrap().is_empty());

    // Dịch vụ quá tải (503): báo "mô hình đang bận", khác lỗi mô hình.
    let busy = model(db.pool.clone(), Reply::Overloaded, BudgetConfig::default());
    assert_eq!(cach(&nop(&busy.app, BAI_A, &[]).await), ("rule", &json!("ban")));
    let (status, body) = busy.app.call("POST", &format!("/api/review/passages/{id}/draft-questions"), None, &key).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["code"], "ban");

    // Mô hình trả sai định dạng khi soạn nháp cũng là lỗi mô hình.
    let junk = model(db.pool.clone(), Reply::Text("không phải JSON".into()), BudgetConfig::default());
    let (status, body) = junk.app.call("POST", &format!("/api/review/passages/{id}/draft-questions"), None, &key).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(body["code"], "loi_mo_hinh");
    db.drop().await;
}

#[tokio::test]
async fn tc_013_4_soan_nhap_khi_het_tran_tra_429() {
    let Some(db) = TestDb::new().await else { return };
    let key = reviewer();
    let m = model(db.pool.clone(), ok_reply(), BudgetConfig { daily_cap: 0, ..BudgetConfig::default() });
    let (id, _) = cau_4(&m.app).await;
    let (status, body) = m.app.call("POST", &format!("/api/review/passages/{id}/draft-questions"), None, &key).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["code"], "het_tran_ngay");
    assert!(body["error"].as_str().unwrap().contains("hết lượt"), "{body}");
    assert_eq!(m.calls(), 0);

    // Soạn nháp không phụ thuộc công tắc AI chấm, và có trần thì chạy được.
    let calls = Arc::new(AtomicUsize::new(0));
    let fake = Fake { reply: Reply::Text(r#"{"cau": [{"kind": "mcq", "skill": "nhan_biet", "prompt": "Câu?", "choices": ["A", "B"], "answer_index": 0, "evidence": [0]}, {"kind": "short", "skill": "nhan_biet", "prompt": "Xác định thể thơ.", "rubric": [{"y": "Tứ tuyệt", "tu_khoa": ["tứ tuyệt"], "goi_y": "Đếm số dòng."}], "evidence": [0]}]}"#.into()), calls: calls.clone(), seen: Default::default() };
    let state = AppState::new(db.pool.clone(), Some(Arc::new(Gateway::new(Arc::new(fake), Duration::from_secs(5)))));
    let off = App(router(state));
    let (status, body) = off.call("POST", &format!("/api/review/passages/{id}/draft-questions"), None, &key).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["drafted"], 1, "câu trắc nghiệm mô hình lỡ soạn bị bỏ");
    db.drop().await;
}

#[tokio::test]
async fn het_cho_goi_dong_thoi_thi_cham_tu_khoa_ngay() {
    let Some(db) = TestDb::new().await else { return };
    let gate = Arc::new(Notify::new());
    let reply = verdicts(&[(true, "thủy chung"), (false, "")], "");
    let m = Arc::new(model(db.pool.clone(), Reply::Hold(gate.clone(), reply), BudgetConfig { concurrency: 1, ..BudgetConfig::default() }));
    let first = {
        let m = m.clone();
        tokio::spawn(async move { nop(&m.app, BAI_A, &[]).await })
    };
    // Đợi bài đầu chiếm chỗ gọi duy nhất.
    while m.calls() == 0 {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let second = nop(&m.app, BAI_B, &[]).await;
    assert_eq!(cach(&second), ("rule", &json!("ban")), "không chờ, chấm từ khoá ngay");
    gate.notify_one();
    let first = first.await.unwrap();
    assert_eq!(cach(&first).0, "model");
    db.drop().await;
}

// ---------- TC-010-2: chỉ chỗ giữ định danh rời hệ thống ----------

#[tokio::test]
async fn tc_010_2_so_dien_thoai_chi_gui_cho_giu() {
    let Some(db) = TestDb::new().await else { return };
    let m = model(db.pool.clone(), Reply::Text(verdicts(&[(true, "thủy chung"), (false, "")], "Em có nhắc [SDT_1].")), BudgetConfig::default());
    let res = nop(&m.app, "Em là Nguyễn Văn An, sđt 0912345678. Người phụ nữ rất thủy chung.", &[]).await;
    assert_eq!(cach(&res).0, "model");
    let seen = m.seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 1);
    assert!(seen[0].contains("[SDT_1]"), "{}", seen[0]);
    for secret in ["0912345678", "Nguyễn Văn An"] {
        assert!(!seen[0].contains(secret), "định danh rời hệ thống: {secret}");
    }
    db.drop().await;
}

// ---------- 7.2: AI chấm tắt thì bài luyện mẫu chấm như trước ----------

#[tokio::test]
async fn tat_ai_cham_moi_bai_mau_nhu_truoc_khong_goi_mo_hinh() {
    let Some(db) = TestDb::new().await else { return };
    let calls = Arc::new(AtomicUsize::new(0));
    let fake = Fake { reply: ok_reply(), calls: calls.clone(), seen: Default::default() };
    let gateway = Arc::new(Gateway::new(Arc::new(fake), Duration::from_secs(5)));
    let app = App(router(AppState::new(db.pool.clone(), Some(gateway)).with_budget(BudgetConfig::default())));
    let (_, list) = app.call("GET", "/api/passages", None, &[]).await;
    let mut shorts = 0;
    for p in list.as_array().unwrap() {
        let id = p["id"].as_str().unwrap();
        let (_, full) = app.call("GET", &format!("/api/passages/{id}"), None, &[]).await;
        let answers: Vec<Value> = full["questions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|q| json!({"question_id": q["id"], "choice": 0, "text": "Em nghĩ văn bản nói về tình cảm và bài học.", "evidence": [0]}))
            .collect();
        let (status, r) = app.call("POST", &format!("/api/passages/{id}/grade"), Some(json!({"answers": answers})), &[]).await;
        assert_eq!(status, StatusCode::OK);
        assert!(r["score"].is_number());
        for res in r["results"].as_array().unwrap() {
            assert_eq!(res["graded_by"], "rule");
            assert!(!res["feedback"].as_array().unwrap().is_empty(), "{}: mỗi câu vẫn có góp ý", p["slug"]);
            if res["kind"] == "short" {
                shorts += 1;
                assert_eq!(cach(res), ("rule", &Value::Null), "AI tắt thì không báo dự phòng");
                assert_eq!(res["cham_y"]["diem"], res["score"]);
            }
        }
    }
    assert!(shorts >= 9, "đủ câu trả lời ngắn của mọi bài mẫu: {shorts}");
    assert_eq!(calls.load(Ordering::SeqCst), 0, "AI chấm tắt thì không gọi mô hình");
    assert_eq!(usage_today(&db.pool).await, 0);
    db.drop().await;
}
