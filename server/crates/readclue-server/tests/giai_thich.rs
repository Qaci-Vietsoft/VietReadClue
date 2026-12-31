//! Test API kho lời giải: em bấm "Chưa hiểu" thì nghe lời khác, hết lời thì AI sinh thêm, lời sinh ra dùng lại cho em
//! sau. Mô hình giả, đi qua đúng gateway. Cần `READCLUE_TEST_DATABASE_URL`.

mod support;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::http::StatusCode;
use llm_gateway::{Gateway, ModelProvider, ModelReply, ProviderError, SealedPrompt};
use readclue_server::content::SeedPassage;
use readclue_server::giai_soan::{self, Loaded, Pack};
use readclue_server::{router, AppState, Tutor};
use serde_json::{json, Value};
use support::{banh_troi_cu, App, TestDb};

/// Trả lần lượt từng lời, hết thì lặp lời cuối.
struct Fake(Vec<Value>, Arc<Mutex<Vec<String>>>);

#[async_trait]
impl ModelProvider for Fake {
    async fn complete(&self, prompt: SealedPrompt) -> Result<ModelReply, ProviderError> {
        let mut seen = self.1.lock().unwrap();
        seen.push(prompt.masked_text().to_string());
        Ok(ModelReply::new(self.0[(seen.len() - 1).min(self.0.len() - 1)].to_string()))
    }
}

fn app(db: &TestDb, replies: Vec<Value>, on: bool) -> (App, Arc<Mutex<Vec<String>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let gateway = Arc::new(Gateway::new(Arc::new(Fake(replies, seen.clone())), Duration::from_secs(5)));
    let state = AppState::new(db.pool.clone(), Some(gateway));
    (App(router(if on { state.with_tutor(Tutor::enabled()) } else { state })), seen)
}

const BAI: &str = "Em xin giấu câu này của em, số 0912345678.";

/// Làm sai câu 4 rồi xem đáp án. Trả (mã lần làm, số của lời giải đầu tiên).
async fn wrong(app: &App, pid: &str, q: &str) -> (String, i64) {
    let (st, first) = app.call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({ "answers": [{ "question_id": q, "text": BAI }] })), &[]).await;
    assert_eq!(st, StatusCode::OK, "{first}");
    let (st, _) = app.call("POST", &format!("/api/questions/{q}/giai-thich"), Some(json!({ "lan_lam": first["lan_lam"], "da_nghe": [0] })), &[]).await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "còn được sửa thì chưa giải thích");
    let (st, r) = app.call("POST", &format!("/api/passages/{pid}/reveal"), Some(json!({ "lan_lam": first["lan_lam"], "question_ids": [q] })), &[]).await;
    assert_eq!(st, StatusCode::OK, "{r}");
    (r["lan_lam"].as_str().unwrap().into(), r["results"][0]["giai"].as_i64().unwrap())
}

async fn again(app: &App, q: &str, lan_lam: &str, heard: &[i64]) -> (StatusCode, Value) {
    app.call("POST", &format!("/api/questions/{q}/giai-thich"), Some(json!({ "lan_lam": lan_lam, "da_nghe": heard })), &[]).await
}

async fn stats(db: &TestDb) -> Vec<(i16, i32, i32)> {
    sqlx::query_as("SELECT so, hien, chua_hieu FROM explanation_variants ORDER BY so").fetch_all(&db.pool).await.unwrap()
}

#[tokio::test]
async fn em_a_nghe_het_thi_sinh_loi_thu_ba_va_em_b_duoc_dung_lai() {
    let Some(db) = TestDb::new().await else { return };
    let (pid, qs) = banh_troi_cu(&db.pool).await;
    let q = &qs[3];
    let points: Value = sqlx::query_scalar("SELECT rubric FROM questions WHERE id = $1::uuid").bind(q).fetch_one(&db.pool).await.unwrap();
    let y = points.as_array().unwrap().iter().map(|p| p["y"].as_str().unwrap()).collect::<Vec<_>>().join(", và ");
    let good = json!({ "loi": ["Em thử giữ một viên bánh trong tay.", "Tay người khác nặn sao cũng được, mà nhân thì còn nguyên: “tấm lòng son”.", format!("Vậy câu trả lời là: {y}.")] });
    let bad = json!({ "loi": ["Em đọc “một câu bịa không có”.", format!("Vậy là {y}.")] });
    let (on, seen) = app(&db, vec![bad, good], true);

    // Em A: hai lời gốc, rồi lời thứ ba do AI sinh. Lời đầu bị loại vì trích câu không có thật.
    let (a, g0) = wrong(&on, &pid, q).await;
    let (_, r1) = again(&on, q, &a, &[g0]).await;
    let g1 = r1["giai"].as_i64().unwrap();
    assert_eq!([g0.min(g1), g0.max(g1)], [0, 1]);
    assert_eq!(r1["loi_co"][0]["loi"], "Mình thử cách khác nhé.");
    assert!(seen.lock().unwrap().is_empty(), "còn lời trong kho thì không gọi mô hình");
    let (st, r2) = again(&on, q, &a, &[g0, g1]).await;
    assert_eq!((st, r2["giai"].as_i64()), (StatusCode::OK, Some(2)), "{r2}");
    let sent = seen.lock().unwrap().clone();
    assert_eq!(sent.len(), 2);
    assert!(sent[1].contains("BỊ LOẠI VÌ") && sent.iter().all(|s| !s.contains("Em xin giấu") && s.contains("NHỮNG CÁCH ĐÃ NÓI:\n1. ")), "không gửi chữ của học sinh");
    assert_eq!(stats(&db).await, [(0, 1, 1), (1, 1, 1), (2, 1, 0)]);
    // Bấm lại cùng một lời không làm lệch số đếm.
    again(&on, q, &a, &[g0]).await;
    assert_eq!(stats(&db).await.iter().map(|s| s.2).sum::<i32>(), 2);

    // Em B, trên máy chủ không cho sinh thêm: vẫn được cả ba lời, hết thì báo hết.
    let (off, unused) = app(&db, vec![json!({})], false);
    let (b, first) = wrong(&off, &pid, q).await;
    let mut heard = vec![first];
    for _ in 0..2 {
        let (_, r) = again(&off, q, &b, &heard).await;
        heard.push(r["giai"].as_i64().unwrap());
    }
    let mut all = heard.clone();
    all.sort_unstable();
    assert_eq!(all, [0, 1, 2]);
    assert_eq!(again(&off, q, &b, &heard).await.1, json!({ "het": true }));
    assert!(unused.lock().unwrap().is_empty());

    // Giáo viên sửa đáp án thì lời AI cũ thôi dùng.
    sqlx::query("UPDATE questions SET explanation = 'Lời giải mới.' WHERE id = $1::uuid").bind(q).execute(&db.pool).await.unwrap();
    let (c, first) = wrong(&off, &pid, q).await;
    let (_, r) = again(&off, q, &c, &[first]).await;
    assert_eq!(again(&off, q, &c, &[first, r["giai"].as_i64().unwrap()]).await.1["het"], true);
    assert!(!off.call("GET", "/api/review/giai-thich", None, &[]).await.0.is_success());
    db.drop().await;
}

const KHOA: &str = "khoa-duyet-thu-loi-giai";

async fn review(app: &App, body: Value) -> StatusCode {
    app.call("PATCH", "/api/review/giai-thich", Some(body), &[("x-reviewer-key", KHOA)]).await.0
}

async fn listed(app: &App) -> Vec<Value> {
    let (st, v) = app.call("GET", "/api/review/giai-thich", None, &[("x-reviewer-key", KHOA)]).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    v.as_array().unwrap().clone()
}

#[tokio::test]
async fn loi_soan_san_cho_duyet_roi_hoc_sinh_moi_nghe_duoc() {
    let Some(db) = TestDb::new().await else { return };
    std::env::set_var("READCLUE_REVIEWER_KEY", KHOA);
    let file = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/seed/banh-troi-nuoc.json")).unwrap();
    let p: SeedPassage = serde_json::from_str(&file).unwrap();
    let pid = readclue_server::content::upsert(&db.pool, &p, true).await.unwrap().to_string();
    sqlx::query("UPDATE questions SET status = 'approved'").execute(&db.pool).await.unwrap();
    let cau = &p.questions[3].prompt;
    let q: String = sqlx::query_scalar("SELECT id::text FROM questions WHERE prompt = $1").bind(cau).fetch_one(&db.pool).await.unwrap();
    let pack = |a: &str, b: &str| -> Pack { serde_json::from_value(json!({ "bai": "banh-troi-nuoc", "giai_thich": [{ "cau": cau, "loi": [[a, "Đời người phụ nữ xưa cũng long đong như thế."], [b, "Câu thơ nói cuộc đời vất vả của người phụ nữ xưa."]] }] })).unwrap() };

    // Tệp sai thì nêu đúng câu, đúng cách, và không nạp gì.
    let e = giai_soan::check(&pack("Em đọc “một câu bịa”, bảy nổi ba chìm.", "Cụm “Bảy nổi ba chìm” ai cũng quen."), &p).err().unwrap();
    assert!(e.len() == 1 && e[0].contains("cách 1") && e[0].contains("không có thật"), "{e:?}");
    let first = giai_soan::check(&pack("Thành ngữ là “Bảy nổi ba chìm”.", "Bánh lên rồi xuống: “Bảy nổi ba chìm”."), &p).unwrap();
    assert_eq!(giai_soan::load(&db.pool, &first).await.unwrap(), Loaded { moi: 2, ..Default::default() });
    assert_eq!(giai_soan::load(&db.pool, &first).await.unwrap(), Loaded { giu: 2, ..Default::default() });

    // Chưa duyệt thì học sinh chỉ có hai lời gốc.
    let (off, _) = app(&db, vec![json!({})], false);
    let (lan, g0) = wrong(&off, &pid, &q).await;
    let g1 = again(&off, &q, &lan, &[g0]).await.1["giai"].as_i64().unwrap();
    assert_eq!(again(&off, &q, &lan, &[g0, g1]).await.1["het"], true);

    let all = listed(&off).await;
    assert_eq!(all.iter().map(|v| v["trang_thai"].as_str().unwrap()).collect::<Vec<_>>(), ["cho_duyet"; 2]);
    assert_eq!((all[0]["cau_so"].as_i64(), all[0]["ai_sinh"].as_bool()), (Some(4), Some(false)));
    let id = |k: usize| all[k]["id"].clone();
    assert_eq!(review(&off, json!({ "ids": [id(0), id(1)], "dung": true, "loi": ["Sửa hai lời một lúc."] })).await, StatusCode::BAD_REQUEST);
    assert!(!off.call("PATCH", "/api/review/giai-thich", Some(json!({ "ids": [id(0)], "dung": true })), &[]).await.0.is_success());

    // Sửa rồi duyệt lời thứ nhất, ẩn lời thứ hai: học sinh nghe đúng chữ đã sửa, và chỉ lời ấy.
    assert_eq!(review(&off, json!({ "ids": [id(0)], "dung": true, "loi": ["  Cô giáo sửa:   “Bảy nổi ba chìm”.  ", ""] })).await, StatusCode::OK);
    assert_eq!(review(&off, json!({ "ids": [id(1)], "dung": false })).await, StatusCode::OK);
    let r = again(&off, &q, &lan, &[g0, g1]).await.1;
    assert_eq!(r["loi_co"][1], json!({ "loi": "Cô giáo sửa: “Bảy nổi ba chìm”.", "cau": 1 }), "{r}");
    assert_eq!(again(&off, &q, &lan, &[g0, g1, r["giai"].as_i64().unwrap()]).await.1["het"], true);

    // Nạp lại tệp đã đổi chữ không đè lên lời đã có người duyệt.
    let second = giai_soan::check(&pack("Bốn chữ “Bảy nổi ba chìm” là thành ngữ.", "Lúc nổi lúc chìm: “Bảy nổi ba chìm”."), &p).unwrap();
    assert_eq!(giai_soan::load(&db.pool, &second).await.unwrap(), Loaded { giu: 2, ..Default::default() });

    // Đáp án đổi thì lời đã duyệt trở lại hàng chờ; duyệt lại thì dùng tiếp.
    sqlx::query("UPDATE questions SET explanation = 'Lời giải mới.' WHERE id = $1::uuid").bind(&q).execute(&db.pool).await.unwrap();
    let v = listed(&off).await;
    assert_eq!((v[0]["trang_thai"].as_str(), v[0]["doi_dap_an"].as_bool()), (Some("cho_duyet"), Some(true)));
    assert_eq!(review(&off, json!({ "ids": [id(0)], "dung": true })).await, StatusCode::OK);
    assert_eq!(listed(&off).await[0]["trang_thai"], "dung");
    db.drop().await;
}
