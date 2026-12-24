//! Test API của gợi ý ba bậc (T26-4, change `add-revise-loop` nhóm task 4, spec `practice/hints`).
//!
//! Dùng nhà cung cấp mô hình giả (không ra mạng), đi qua đúng gateway và lớp che như mô hình
//! thật. Cần `READCLUE_TEST_DATABASE_URL` như `tests/api.rs`.

mod support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::http::StatusCode;
use llm_gateway::{Gateway, ModelProvider, ModelReply, ProviderError, SealedPrompt, Task};
use readclue_server::{router, AppState, BudgetConfig};
use serde_json::{json, Value};
use sqlx::PgPool;
use support::{App, TestDb};

/// Chấm: ý 1 đạt, ý 2 thiếu. Gợi ý: câu `hint` cho sẵn.
struct Fake {
    hint: String,
    hint_calls: Arc<AtomicUsize>,
    seen: Arc<std::sync::Mutex<Vec<String>>>,
}

#[async_trait]
impl ModelProvider for Fake {
    async fn complete(&self, prompt: SealedPrompt) -> Result<ModelReply, ProviderError> {
        match prompt.task() {
            Task::Hint => {
                self.hint_calls.fetch_add(1, Ordering::SeqCst);
                self.seen.lock().unwrap().push(prompt.masked_text().to_string());
                Ok(ModelReply::new(self.hint.clone()))
            }
            _ => Ok(ModelReply::new(
                json!({"y": [{"dat": true, "trich": "thủy chung"}, {"dat": false, "trich": ""}], "nhan_xet": "Em đã nêu được phẩm chất.", "goi_y": ""}).to_string(),
            )),
        }
    }
}

struct Model {
    app: App,
    hint_calls: Arc<AtomicUsize>,
    seen: Arc<std::sync::Mutex<Vec<String>>>,
}

fn model(pool: PgPool, hint: &str, daily_cap: u32) -> Model {
    let hint_calls = Arc::new(AtomicUsize::new(0));
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let fake = Fake { hint: hint.into(), hint_calls: hint_calls.clone(), seen: seen.clone() };
    let gateway = Arc::new(Gateway::new(Arc::new(fake), Duration::from_secs(5)));
    let state = AppState::new(pool, Some(gateway))
        .with_ai_grading(true)
        .with_budget(BudgetConfig { daily_cap, ..BudgetConfig::default() })
        .with_auth(Some(Arc::new(readclue_server::auth::TeacherAuth::Dev)));
    Model { app: App(router(state)), hint_calls, seen }
}

/// Máy chủ không có mô hình (AI chấm tắt), giáo viên đăng nhập kiểu phát triển.
fn plain(pool: PgPool) -> App {
    App(router(AppState::new(pool, None).with_auth(Some(Arc::new(readclue_server::auth::TeacherAuth::Dev)))))
}

/// Bài "Bánh trôi nước": id văn bản và 5 câu hỏi theo thứ tự. Câu 4 ("tấm lòng son", trả lời
/// ngắn 2 ý) có căn cứ là câu 3 và câu 2; câu 2 trắc nghiệm, đáp án 2.
async fn banh_troi(app: &App) -> (String, Vec<String>) {
    let (_, list) = app.call("GET", "/api/passages", None, &[]).await;
    let pid = list.as_array().unwrap().iter().find(|p| p["slug"] == "banh-troi-nuoc").unwrap()["id"].as_str().unwrap().to_string();
    let (_, p) = app.call("GET", &format!("/api/passages/{pid}"), None, &[]).await;
    let qs = p["questions"].as_array().unwrap().iter().map(|q| q["id"].as_str().unwrap().to_string()).collect();
    (pid, qs)
}

const BAI_B: &str = "Người phụ nữ rất thủy chung và trong sạch.";

/// Nộp lần đầu: câu 1 đúng (chốt), câu 2 sai (chờ sửa), câu 4 nửa điểm (chờ sửa).
async fn nop_lan_dau(app: &App, pid: &str, q: &[String], headers: &[(&str, &str)], assignment: Option<&str>) -> String {
    let mut body = json!({"answers": [
        {"question_id": q[0], "choice": 3},
        {"question_id": q[1], "choice": 0},
        {"question_id": q[3], "text": BAI_B},
    ]});
    if let Some(a) = assignment {
        body["assignment_id"] = json!(a);
    }
    let (status, r) = app.call("POST", &format!("/api/passages/{pid}/grade"), Some(body), headers).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    r["lan_lam"].as_str().unwrap().to_string()
}

async fn goi_y(app: &App, qid: &str, body: Value, headers: &[(&str, &str)]) -> (StatusCode, Value) {
    app.call("POST", &format!("/api/questions/{qid}/hint"), Some(body), headers).await
}

#[tokio::test]
async fn ba_bac_theo_dung_hinh_dang_va_khong_lo_dap_an() {
    let Some(db) = TestDb::new().await else { return };
    let app = plain(db.pool.clone());
    let (pid, q) = banh_troi(&app).await;

    // Chưa nộp lần đầu: không có mã thì 400.
    let (status, r) = goi_y(&app, &q[3], json!({"level": 1}), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{r}");

    let lan_lam = nop_lan_dau(&app, &pid, &q, &[], None).await;

    // Bậc 1: đoạn (bài thơ một khổ nên là 0), không có số câu căn cứ.
    let (status, r) = goi_y(&app, &q[3], json!({"lan_lam": lan_lam, "level": 1}), &[]).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["doan"], 0);
    assert_eq!(r["can_cu"], Value::Null);

    // Bậc 2 khi AI tắt: gợi ý soạn sẵn của ý còn thiếu (ý 2), không phải dự phòng.
    let (_, r) = goi_y(&app, &q[3], json!({"lan_lam": lan_lam, "level": 2, "draft": BAI_B}), &[]).await;
    assert_eq!(r["cach_goi_y"], "rule");
    assert_eq!(r["du_phong"], Value::Null);
    assert_eq!(r["cau_hoi"], "Câu thơ thứ ba cho thấy số phận người phụ nữ do ai định đoạt?");

    // Bậc 3: số câu căn cứ, không có đáp án hay giải thích.
    let (_, r) = goi_y(&app, &q[3], json!({"lan_lam": lan_lam, "level": 3}), &[]).await;
    assert_eq!(r["can_cu"], json!([3, 2]));
    let text = r.to_string();
    for key in ["correct_index", "explanation", "tu_khoa", "thủy chung"] {
        assert!(!text.contains(key), "gợi ý chứa {key}: {text}");
    }

    // Trắc nghiệm không có bậc 2; câu đã đúng ngay không có gợi ý; bậc lạ thì 400.
    let (status, _) = goi_y(&app, &q[1], json!({"lan_lam": lan_lam, "level": 2}), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, r) = goi_y(&app, &q[1], json!({"lan_lam": lan_lam, "level": 3}), &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(r["can_cu"], json!([0]));
    let (status, _) = goi_y(&app, &q[0], json!({"lan_lam": lan_lam, "level": 1}), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "câu chốt ngay");
    let (status, _) = goi_y(&app, &q[3], json!({"lan_lam": lan_lam, "level": 4}), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Mã của văn bản khác hoặc bị sửa thì 400.
    let (status, _) = goi_y(&app, &q[3], json!({"lan_lam": format!("{lan_lam}x"), "level": 1}), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Bỏ sửa rồi thì hết gợi ý (409).
    let (status, shown) = app.call("POST", &format!("/api/passages/{pid}/reveal"), Some(json!({"lan_lam": lan_lam, "question_ids": [q[3]]})), &[]).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = goi_y(&app, &q[3], json!({"lan_lam": shown["lan_lam"], "level": 1}), &[]).await;
    assert_eq!(status, StatusCode::CONFLICT, "mã mới ghi bỏ sửa");
    let (status, _) = goi_y(&app, &q[3], json!({"lan_lam": lan_lam, "level": 1}), &[]).await;
    assert_eq!(status, StatusCode::CONFLICT, "mã cũ vẫn ghi chờ sửa nhưng máy chủ nhớ câu đã chốt");
    // Câu trắc nghiệm vẫn chờ sửa thì vẫn xin gợi ý được bằng mã cũ.
    let (status, _) = goi_y(&app, &q[1], json!({"lan_lam": lan_lam, "level": 1}), &[]).await;
    assert_eq!(status, StatusCode::OK);
    db.drop().await;
}

#[tokio::test]
async fn bac_2_mo_hinh_soan_cau_hoi_goi_mo() {
    let Some(db) = TestDb::new().await else { return };
    let m = model(db.pool.clone(), "Em thấy ai nặn nên hình dạng chiếc bánh?", 50);
    let (pid, q) = banh_troi(&m.app).await;
    let lan_lam = nop_lan_dau(&m.app, &pid, &q, &[], None).await;

    let (status, r) = goi_y(&m.app, &q[3], json!({"lan_lam": lan_lam, "level": 2, "draft": BAI_B}), &[]).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["cach_goi_y"], "model");
    assert_eq!(r["cau_hoi"], "Em thấy ai nặn nên hình dạng chiếc bánh?");
    assert_eq!(m.hint_calls.load(Ordering::SeqCst), 1);
    // Lời nhắc chỉ mang ý còn thiếu (ý 2), không mang ý đã đạt.
    let prompt = m.seen.lock().unwrap()[0].clone();
    assert!(prompt.contains("Ý CẦN GỢI MỞ: Trong hoàn cảnh bị người khác định đoạt"), "{prompt}");
    assert!(!prompt.contains("son sắt"), "lời nhắc không mang từ khoá của ý đã đạt");
    assert!(prompt.contains("TỪ KHÔNG ĐƯỢC DÙNG: hoàn cảnh; số phận"), "dặn mô hình tránh từ khoá của ý thiếu: {prompt}");

    // Bản nháp trống: không gọi mô hình, dùng gợi ý soạn sẵn.
    let (_, r) = goi_y(&m.app, &q[3], json!({"lan_lam": lan_lam, "level": 2, "draft": ""}), &[]).await;
    assert_eq!(r["cach_goi_y"], "rule");
    assert_eq!(m.hint_calls.load(Ordering::SeqCst), 1);
    db.drop().await;
}

#[tokio::test]
async fn bac_2_mo_hinh_lo_tu_khoa_thi_dung_goi_y_soan_san() {
    let Some(db) = TestDb::new().await else { return };
    let m = model(db.pool.clone(), "Người phụ nữ phụ thuộc vào ai trong câu thơ thứ ba?", 50);
    let (pid, q) = banh_troi(&m.app).await;
    let lan_lam = nop_lan_dau(&m.app, &pid, &q, &[], None).await;
    let (_, r) = goi_y(&m.app, &q[3], json!({"lan_lam": lan_lam, "level": 2, "draft": BAI_B}), &[]).await;
    assert_eq!(r["cach_goi_y"], "rule", "câu chứa từ khoá 'phụ thuộc' của ý thiếu bị loại");
    assert_eq!(r["cau_hoi"], "Câu thơ thứ ba cho thấy số phận người phụ nữ do ai định đoạt?");
    assert_eq!(r["du_phong"], Value::Null);
    db.drop().await;
}

#[tokio::test]
async fn bac_2_het_tran_ngay_bao_du_phong() {
    let Some(db) = TestDb::new().await else { return };
    let m = model(db.pool.clone(), "Em thấy ai nặn nên hình dạng chiếc bánh?", 0);
    let (pid, q) = banh_troi(&m.app).await;
    let lan_lam = nop_lan_dau(&m.app, &pid, &q, &[], None).await;
    let (_, r) = goi_y(&m.app, &q[3], json!({"lan_lam": lan_lam, "level": 2, "draft": BAI_B}), &[]).await;
    assert_eq!(r["cach_goi_y"], "rule");
    assert_eq!(r["du_phong"], "het_tran_ngay");
    assert_eq!(m.hint_calls.load(Ordering::SeqCst), 0);
    db.drop().await;
}

#[tokio::test]
async fn bai_giao_ghi_bac_cao_nhat_va_khong_luu_ban_nhap() {
    let Some(db) = TestDb::new().await else { return };
    let app = plain(db.pool.clone());
    let (pid, q) = banh_troi(&app).await;
    let (status, out) = app.call("POST", "/api/auth/login", Some(json!({"subject": "gv-9a"})), &[]).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let bearer = format!("Bearer {}", out["token"].as_str().unwrap());
    let auth = [("authorization", bearer.as_str())];
    let (_, c) = app.call("POST", "/api/teacher/classes", Some(json!({"name": "9A"})), &auth).await;
    let class_id = c["id"].as_str().unwrap();
    let (_, joined) = app.call("POST", "/api/join", Some(json!({"code": c["code"], "nickname": "Cò", "parent_consent": true})), &[]).await;
    let member = joined["member_token"].as_str().unwrap().to_string();
    let hs = [("x-member-token", member.as_str())];
    let (_, a) = app.call("POST", &format!("/api/teacher/classes/{class_id}/assignments"), Some(json!({"passage_id": pid})), &auth).await;
    let lan_lam = nop_lan_dau(&app, &pid, &q, &hs, a["id"].as_str()).await;

    // Mã bài giao mà không kèm mã truy cập thì 400.
    let (status, _) = goi_y(&app, &q[3], json!({"lan_lam": lan_lam, "level": 1}), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let draft = "Bản nháp bí mật của em: người phụ nữ thủy chung.";
    for level in [1, 2] {
        let (status, r) = goi_y(&app, &q[3], json!({"lan_lam": lan_lam, "level": level, "draft": draft}), &hs).await;
        assert_eq!(status, StatusCode::OK, "{r}");
    }
    let (status, _) = goi_y(&app, &q[3], json!({"lan_lam": lan_lam, "level": 1}), &hs).await;
    assert_eq!(status, StatusCode::OK);
    let level: i16 = sqlx::query_scalar("SELECT hint_level FROM submission_answers WHERE question_id = $1::uuid").bind(&q[3]).fetch_one(&db.pool).await.unwrap();
    assert_eq!(level, 2, "ghi bậc cao nhất đã xem, xem lại bậc 1 không hạ xuống");
    let stored: i64 = sqlx::query_scalar("SELECT count(*) FROM submission_answers WHERE text LIKE '%bí mật%' OR feedback LIKE '%bí mật%'").fetch_one(&db.pool).await.unwrap();
    assert_eq!(stored, 0, "bản nháp không được lưu");
    db.drop().await;
}
