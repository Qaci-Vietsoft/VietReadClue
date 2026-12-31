//! Test API của vòng sửa một lần (T26-2, change `add-revise-loop`, nhóm task 1 và 2).
//!
//! Test case FR-060 (TC-060-1 → 3), FR-061 (TC-061-1 → 3) và các scenario trong
//! `openspec/changes/add-revise-loop/specs/practice/revision/spec.md`.
//!
//! Cần `READCLUE_TEST_DATABASE_URL` như `tests/api.rs`. Mỗi test tạo một cơ sở dữ liệu tạm.

mod support;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use http_body_util::BodyExt;
use readclue_server::attempt::AttemptKey;
use readclue_server::auth::TeacherAuth;
use readclue_server::content::{upsert, SeedPassage};
use readclue_server::Tutor;
use readclue_server::voice::Voice;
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
    /// Cơ sở dữ liệu tạm trống (chưa chạy migration).
    async fn empty() -> Option<Self> {
        let Ok(admin_url) = std::env::var("READCLUE_TEST_DATABASE_URL") else {
            eprintln!("bỏ qua: chưa đặt READCLUE_TEST_DATABASE_URL");
            return None;
        };
        let name = format!("readclue_test_{}", uuid::Uuid::new_v4().simple());
        let mut admin = PgConnection::connect(&admin_url).await.expect("kết nối Postgres quản trị");
        sqlx::query(&format!("CREATE DATABASE {name}")).execute(&mut admin).await.unwrap();
        let (base, rest) = admin_url.rsplit_once('/').expect("URL có tên cơ sở dữ liệu");
        let query = rest.split_once('?').map(|(_, q)| format!("?{q}")).unwrap_or_default();
        let pool = PgPoolOptions::new().max_connections(5).connect(&format!("{base}/{name}{query}")).await.unwrap();
        Some(Self { admin_url, name, pool })
    }

    /// Cơ sở dữ liệu tạm đã chạy mọi migration và nạp ngữ liệu mẫu.
    async fn new() -> Option<Self> {
        let db = Self::empty().await?;
        sqlx::migrate!("../../migrations").run(&db.pool).await.unwrap();
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/seed");
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let p: SeedPassage = serde_json::from_str(&std::fs::read_to_string(entry.path()).unwrap()).unwrap();
            upsert(&db.pool, &p, true).await.unwrap();
        }
        Some(db)
    }

    async fn drop(self) {
        self.pool.close().await;
        let mut admin = PgConnection::connect(&self.admin_url).await.unwrap();
        let _ = sqlx::query(&format!("DROP DATABASE {} WITH (FORCE)", self.name)).execute(&mut admin).await;
    }
}

use support::banh_troi_cu;

const SECRET: &[u8] = b"khoa-ky-ma-lan-lam-chi-dung-trong-test";

#[derive(Clone)]
struct App(axum::Router);

impl App {
    /// Mỗi `App` là một máy chủ riêng (bộ nhớ câu đã sửa riêng) nhưng cùng khoá ký.
    fn new(pool: PgPool) -> Self {
        Self(router(AppState::new(pool, None).with_auth(Some(std::sync::Arc::new(TeacherAuth::Dev))).with_attempt_key(AttemptKey::new(SECRET).unwrap())))
    }

    /// Máy chủ có máy đọc giả trả lại đúng yêu cầu nhận được, để biết cô đọc chữ nào.
    async fn with_voice(pool: PgPool) -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, axum::Router::new().route("/doc", axum::routing::post(|b: axum::body::Bytes| async { b }))).await });
        let mut tutor = Tutor::default();
        tutor.voice = Some(Voice::new(&url).unwrap());
        Self(router(AppState::new(pool, None).with_attempt_key(AttemptKey::new(SECRET).unwrap()).with_tutor(tutor)))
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

/// Bài B (0,5 điểm: chỉ có ý 1) và bài A (1 điểm: đủ hai ý) cho câu "tấm lòng son".
const BAI_B: &str = "Người phụ nữ rất thủy chung và trong sạch.";
const BAI_A: &str = "Tấm lòng son cho thấy người phụ nữ luôn giữ phẩm giá, thủy chung dù số phận do người khác định đoạt.";

fn result<'a>(r: &'a Value, qid: &str) -> &'a Value {
    r["results"].as_array().unwrap().iter().find(|x| x["question_id"] == qid || x["lan_sua"]["question_id"] == qid).unwrap()
}

fn token(r: &Value) -> String {
    r["lan_lam"].as_str().expect("có mã lần làm").to_string()
}

/// Câu chờ sửa không có đáp án đúng, giải thích chung hay câu căn cứ đúng.
fn assert_withheld(res: &Value) {
    assert_eq!(res["trang_thai"], "cho_sua");
    assert_eq!(res["correct_index"], Value::Null, "lộ đáp án đúng");
    assert_eq!(res["explanation"], Value::Null, "lộ giải thích");
    assert_eq!(res["dap_an"], Value::Null, "lộ đáp án");
    assert_eq!(res["loi_co"], json!([]), "cô đọc lộ đáp án");
    assert_eq!(res["expected_evidence"], json!([]), "lộ câu căn cứ đúng");
}

/// Không có gì giống đáp án trong một kết quả bị từ chối.
fn assert_no_answer(body: &Value) {
    let text = body.to_string();
    for key in ["correct_index", "explanation", "expected_evidence", "results"] {
        assert!(!text.contains(key), "trả lời lỗi chứa {key}: {text}");
    }
}

async fn count(pool: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

/// Giáo viên đăng nhập (chế độ phát triển) rồi tạo lớp `name`. Trả về (header phiên, id lớp, mã lớp).
async fn lop_moi(app: &App, teacher: &str, name: &str) -> (String, String, String) {
    let (status, out) = app.call("POST", "/api/auth/login", Some(json!({"subject": teacher})), &[]).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let bearer = format!("Bearer {}", out["token"].as_str().unwrap());
    let (status, c) = app.call("POST", "/api/teacher/classes", Some(json!({"name": name})), &[("authorization", bearer.as_str())]).await;
    assert_eq!(status, StatusCode::OK, "{c}");
    (bearer, c["id"].as_str().unwrap().to_string(), c["code"].as_str().unwrap().to_string())
}

/// Lớp có một học sinh và một bài giao "Bánh trôi nước". Trả về ((phiên GV, id lớp), mã truy cập HS, id bài giao).
async fn lop_co_bai_giao(app: &App, pid: &str, nickname: &str) -> ((String, String), String, String) {
    let (bearer, class_id, code) = lop_moi(app, "gv-8a", "8A").await;
    let (_, joined) = app.call("POST", "/api/join", Some(json!({"code": code, "nickname": nickname, "parent_consent": true})), &[]).await;
    let member = joined["member_token"].as_str().unwrap().to_string();
    let (_, a) = app
        .call("POST", &format!("/api/teacher/classes/{class_id}/assignments"), Some(json!({"passage_id": pid})), &[("authorization", bearer.as_str())])
        .await;
    ((bearer, class_id), member, a["id"].as_str().unwrap().to_string())
}

// ---------- FR-061: chưa sửa thì không lộ đáp án ----------

// TC-061-1 và scenario "Dữ liệu câu chờ sửa", "Câu đúng ngay", "Câu nào được sửa".
#[tokio::test]
async fn tc_061_1_chua_sua_thi_khong_lo_dap_an() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (pid, q) = banh_troi_cu(&db.pool).await;
    let (status, r) = app
        .call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"answers": [
            {"question_id": q[0], "choice": 3, "evidence": [0]},
            {"question_id": q[1], "choice": 0, "evidence": [3]},
            {"question_id": q[3], "text": BAI_B},
        ]})), &[])
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!token(&r).is_empty());

    let right = result(&r, &q[0]);
    assert_eq!(right["trang_thai"], "chot", "trắc nghiệm đúng thì chốt ngay");
    assert_eq!(right["correct_index"], 3);
    assert!(right["explanation"].is_string());
    assert_eq!(right["expected_evidence"], json!([0]));

    let wrong = result(&r, &q[1]);
    assert_withheld(wrong);
    assert_eq!(wrong["correct"], false);
    assert_eq!(wrong["evidence_ok"], false, "vẫn báo căn cứ đã tô đúng hay chưa");
    assert!(!wrong["feedback"].to_string().contains("tô vàng"), "góp ý không nhắc câu căn cứ đang bị giấu");

    let short = result(&r, &q[3]);
    assert_withheld(short);
    assert_eq!(short["score"], 0.5, "trả lời ngắn đạt 1 trong 2 ý thì chờ sửa");
    assert_eq!(short["cham_y"]["y"].as_array().unwrap().len(), 2, "vẫn có danh sách ý đã nêu / còn thiếu");

    // Mã lần làm chỉ mang trạng thái và điểm, không mang đáp án.
    let payload = String::from_utf8(URL_SAFE_NO_PAD.decode(token(&r).split('.').next().unwrap()).unwrap()).unwrap();
    for secret in ["answer", "correct_index", "explanation", "evidence", "tu_khoa"] {
        assert!(!payload.contains(secret), "mã lần làm chứa {secret}");
    }
    db.drop().await;
}

// Scenario "Xin đáp án khi chưa nộp", TC-060-3 "Mã lần làm bị sửa", và các mã sai khác.
#[tokio::test]
async fn ma_lan_lam_thieu_hoac_sai_thi_400_va_khong_cham() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (pid, q) = banh_troi_cu(&db.pool).await;
    let reveal = format!("/api/passages/{pid}/reveal");
    let revise = format!("/api/passages/{pid}/revise");

    // Chưa nộp lần đầu: không có mã.
    for body in [json!({"question_ids": [q[1]]}), json!({"lan_lam": "", "question_ids": [q[1]]})] {
        let (status, r) = app.call("POST", &reveal, Some(body), &[]).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_no_answer(&r);
    }
    let (status, r) = app.call("POST", &revise, Some(json!({"answers": [{"question_id": q[1], "choice": 2}]})), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_no_answer(&r);

    let (_, first) = app
        .call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"answers": [
            {"question_id": q[0], "choice": 3}, {"question_id": q[1], "choice": 0}
        ]})), &[])
        .await;
    let good = token(&first);

    // TC-060-3: đổi một ký tự trong payload thì bị từ chối, không chấm.
    let mut chars: Vec<char> = good.chars().collect();
    chars[10] = if chars[10] == 'A' { 'B' } else { 'A' };
    let forged: String = chars.into_iter().collect();
    let (status, r) = app.call("POST", &revise, Some(json!({"lan_lam": forged, "answers": [{"question_id": q[1], "choice": 2}]})), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_no_answer(&r);

    // Scenario "Mã bị sửa": đổi câu chốt ngay sang chờ sửa, giữ chữ ký cũ.
    let (payload, sig) = good.split_once('.').unwrap();
    let json_text = String::from_utf8(URL_SAFE_NO_PAD.decode(payload).unwrap()).unwrap();
    let forged = format!("{}.{sig}", URL_SAFE_NO_PAD.encode(json_text.replace("\"chot\"", "\"cho_sua\"")));
    let (status, r) = app.call("POST", &reveal, Some(json!({"lan_lam": forged, "question_ids": [q[0]]})), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_no_answer(&r);

    // Mã thật nhưng câu đã chốt ngay: không cần sửa.
    let (status, r) = app.call("POST", &reveal, Some(json!({"lan_lam": good, "question_ids": [q[0]]})), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_no_answer(&r);
    // Câu không có trong lần làm.
    let (status, _) = app.call("POST", &reveal, Some(json!({"lan_lam": good, "question_ids": [q[2]]})), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Mã của văn bản khác.
    let (_, list) = app.call("GET", "/api/passages", None, &[]).await;
    let other = list.as_array().unwrap().iter().find(|p| p["slug"] == "thu-dieu").unwrap()["id"].as_str().unwrap().to_string();
    let (status, r) = app.call("POST", &format!("/api/passages/{other}/reveal"), Some(json!({"lan_lam": good, "question_ids": [q[1]]})), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_no_answer(&r);

    // Mã ký bằng khoá khác (máy chủ khác hoặc đã đổi khoá).
    let stranger = App(router(AppState::new(db.pool.clone(), None)));
    let (status, _) = stranger.call("POST", &reveal, Some(json!({"lan_lam": good, "question_ids": [q[1]]})), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Mã thật vẫn dùng được sau các lần thử sai.
    let (status, r) = app.call("POST", &reveal, Some(json!({"lan_lam": good, "question_ids": [q[1]]})), &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(r["results"][0]["correct_index"], 2);
    db.drop().await;
}

// ---------- FR-061: sửa một lần, bỏ sửa ----------

// TC-061-2 và scenario "Sửa xong thì hiện đáp án". Tự luyện: gửi lại cùng mã cũng bị từ chối.
#[tokio::test]
async fn tc_061_2_chi_duoc_sua_mot_lan() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (pid, q) = banh_troi_cu(&db.pool).await;
    let (_, first) = app
        .call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"answers": [{"question_id": q[1], "choice": 0}]})), &[])
        .await;
    let old = token(&first);
    let revise = format!("/api/passages/{pid}/revise");

    // Lần sửa vẫn chọn sai: vẫn hiện đáp án, vì câu đã dùng quyền sửa.
    let (status, r) = app.call("POST", &revise, Some(json!({"lan_lam": old, "answers": [{"question_id": q[1], "choice": 1, "evidence": [0]}]})), &[]).await;
    assert_eq!(status, StatusCode::OK);
    let res = result(&r, &q[1]);
    assert_eq!(res["lan_dau"], json!({"score": 0.0, "correct": false}));
    let lan_sua = &res["lan_sua"];
    assert_eq!(lan_sua["trang_thai"], "da_sua");
    assert_eq!(lan_sua["correct_index"], 2);
    assert!(lan_sua["explanation"].is_string());
    assert_eq!(lan_sua["expected_evidence"], json!([0]));
    assert_eq!(lan_sua["evidence_ok"], true);
    let new = token(&r);
    assert_ne!(new, old);

    // Lần hai: cùng mã cũ, hay mã mới, đều bị từ chối.
    for t in [&old, &new] {
        let (status, body) = app.call("POST", &revise, Some(json!({"lan_lam": t, "answers": [{"question_id": q[1], "choice": 2}]})), &[]).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_no_answer(&body);
    }
    db.drop().await;
}

// TC-061-3 và scenario "Bỏ sửa câu trắc nghiệm".
#[tokio::test]
async fn tc_061_3_bo_sua_thi_xem_dap_an() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (pid, q) = banh_troi_cu(&db.pool).await;
    let (_, first) = app
        .call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"answers": [
            {"question_id": q[1], "choice": 0}, {"question_id": q[3], "text": BAI_B}
        ]})), &[])
        .await;
    let old = token(&first);

    let (status, r) = app.call("POST", &format!("/api/passages/{pid}/reveal"), Some(json!({"lan_lam": old, "question_ids": [q[1], q[3]]})), &[]).await;
    assert_eq!(status, StatusCode::OK);
    let mcq = result(&r, &q[1]);
    assert_eq!(mcq["trang_thai"], "bo_sua");
    assert_eq!(mcq["correct_index"], 2);
    assert!(mcq["explanation"].is_string());
    assert_eq!(mcq["expected_evidence"], json!([0]));
    assert_eq!(mcq["cham_y_day_du"], Value::Null);
    // Trả lời ngắn 0,5 bỏ sửa: thấy căn cứ đúng, lời giải và gợi ý của mọi ý.
    let short = result(&r, &q[3]);
    assert_eq!(short["dap_an"].as_array().unwrap().len(), 2, "bỏ sửa thì thấy đáp án");
    let loi: Vec<&str> = short["loi_co"].as_array().unwrap().iter().map(|l| l["loi"].as_str().unwrap()).collect();
    assert_eq!(loi[0], "Mình cùng xem đáp án nhé.");
    let marks = ["Câu trả lời cần đủ 2 ý.", "Vậy em cần nêu:"];
    let giai = short["giai"].as_u64().unwrap() as usize;
    assert!(loi.iter().any(|l| l.starts_with(marks[giai])), "cô đọc đáp án theo lời gốc {giai}: {loi:?}");
    assert_eq!(short["expected_evidence"], json!([3, 2]));
    let items = short["cham_y_day_du"]["y"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert!(items.iter().all(|y| !y["goi_y"].as_str().unwrap().is_empty()));
    assert_eq!(items.iter().map(|y| y["dat"].as_bool().unwrap()).collect::<Vec<_>>(), [true, false]);
    assert!(!r.to_string().contains("tu_khoa"), "không lộ từ khoá chấm");
    assert_eq!(r["score_lan_dau"], 0.25);
    assert_eq!(r["score_sau_sua"], 0.25, "bỏ sửa không có điểm lần sửa");

    // Sau khi bỏ sửa thì không gửi bài sửa được nữa, bằng mã cũ hay mã mới.
    for t in [old, token(&r)] {
        let (status, body) = app
            .call("POST", &format!("/api/passages/{pid}/revise"), Some(json!({"lan_lam": t, "answers": [{"question_id": q[1], "choice": 2}]})), &[])
            .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_no_answer(&body);
    }
    db.drop().await;
}

/// Cô chỉ đọc lời của câu đã chốt, và chỉ đọc lời máy chủ soạn.
#[tokio::test]
async fn co_chi_doc_loi_cua_cau_da_chot() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::with_voice(db.pool.clone()).await;
    let (pid, q) = banh_troi_cu(&db.pool).await;
    let (_, first) = app.call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"answers": [{"question_id": q[3], "text": BAI_B}]})), &[]).await;
    let path = format!("/api/questions/{}/co-doc", q[3]);
    let read = |lan_lam: String, doan: usize| json!({"lan_lam": lan_lam, "giong": "bac-nu", "doan": doan, "loi": "chữ em tự gửi"});

    let (status, body) = app.call("POST", &path, Some(read(token(&first), 0)), &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "câu còn chờ sửa thì cô chưa đọc gì");
    assert_no_answer(&body);
    // Gợi ý thì cô đọc được, nhưng chỉ lời soạn sẵn.
    for (loi, want) in [("Cô khoanh khổ 1 trong bài rồi.", StatusCode::OK), ("chữ em tự gửi", StatusCode::NOT_FOUND)] {
        let (status, _) = app.call("POST", &path, Some(json!({"lan_lam": token(&first), "giong": "bac-nu", "loi": loi})), &[]).await;
        assert_eq!(status, want, "{loi}");
    }

    let (_, r) = app.call("POST", &format!("/api/passages/{pid}/reveal"), Some(json!({"lan_lam": token(&first), "question_ids": [q[3]]})), &[]).await;
    let can_thu = readclue_server::lines_to_record(&db.pool, false).await.unwrap();
    for (i, l) in result(&r, &q[3])["loi_co"].as_array().unwrap().iter().enumerate() {
        assert!(can_thu.contains(l["loi"].as_str().unwrap()), "chưa liệt kê để thu tiếng: {}", l["loi"]);
        let mut ask = read(token(&r), i);
        ask["giai"] = result(&r, &q[3])["giai"].clone();
        // Lần hai lấy tiếng đã giữ, vẫn đúng lời.
        for _ in 0..2 {
            let (status, body) = app.call("POST", &path, Some(ask.clone()), &[]).await;
            assert_eq!((status, &body["loi"]), (StatusCode::OK, &l["loi"]));
        }
    }
    let (status, _) = app.call("POST", &path, Some(read(token(&r), 99)), &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Máy chủ không có máy đọc vẫn phát được tiếng đã giữ; lời chưa thu thì báo không có, em chỉ đọc chữ.
    let quiet = App::new(db.pool.clone());
    let mut kept = read(token(&r), 0);
    kept["giai"] = result(&r, &q[3])["giai"].clone();
    assert_eq!(quiet.call("POST", &path, Some(kept.clone()), &[]).await.0, StatusCode::OK);
    assert_eq!(quiet.call("GET", "/api/health", None, &[]).await.1["doc_loi_chua"], true);
    sqlx::query("DELETE FROM voice_clips").execute(&db.pool).await.unwrap();
    assert_eq!(quiet.call("POST", &path, Some(kept), &[]).await.0, StatusCode::NOT_FOUND);
    assert_eq!(quiet.call("GET", "/api/health", None, &[]).await.1["doc_loi_chua"], false);
    let (status, _) = app.call("POST", &path, Some(read("sai".into(), 0)), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    db.drop().await;
}

// Scenario "Trả lời ngắn vẫn dưới ngưỡng sau khi sửa" (dưới 0,6 cả hai lần).
#[tokio::test]
async fn tra_loi_ngan_van_duoi_nguong_sau_khi_sua() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (pid, q) = banh_troi_cu(&db.pool).await;
    let (_, first) = app
        .call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"answers": [{"question_id": q[3], "text": "Em chưa biết."}]})), &[])
        .await;
    assert_eq!(result(&first, &q[3])["score"], 0.0);
    let (status, r) = app
        .call("POST", &format!("/api/passages/{pid}/revise"), Some(json!({"lan_lam": token(&first), "answers": [{"question_id": q[3], "text": BAI_B}]})), &[])
        .await;
    assert_eq!(status, StatusCode::OK);
    let lan_sua = &result(&r, &q[3])["lan_sua"];
    assert_eq!(lan_sua["score"], 0.5);
    assert_eq!(lan_sua["dap_an"].as_array().unwrap().len(), 2, "sửa xong vẫn thiếu ý thì thấy đáp án");
    assert_eq!(lan_sua["expected_evidence"], json!([3, 2]), "thấy căn cứ đúng");
    assert!(lan_sua["cham_y"]["y"].as_array().unwrap().iter().all(|y| !y["goi_y"].as_str().unwrap().is_empty()), "thấy gợi ý của mọi ý");
    db.drop().await;
}

// Scenario "Tổng kết sau khi sửa": 1; 0; 0,5; 1 → sửa câu 2 thành 1, bỏ sửa câu 3.
#[tokio::test]
async fn tong_ket_lan_dau_62_5_sau_sua_87_5() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (pid, q) = banh_troi_cu(&db.pool).await;
    let (_, first) = app
        .call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"answers": [
            {"question_id": q[0], "choice": 3}, {"question_id": q[1], "choice": 0},
            {"question_id": q[3], "text": BAI_B}, {"question_id": q[2], "choice": 3},
        ]})), &[])
        .await;
    assert_eq!(first["score"], 0.625);
    let (_, r) = app
        .call("POST", &format!("/api/passages/{pid}/revise"), Some(json!({"lan_lam": token(&first), "answers": [{"question_id": q[1], "choice": 2}]})), &[])
        .await;
    let res = result(&r, &q[1]);
    assert_eq!((res["lan_dau"]["score"].as_f64(), res["lan_sua"]["score"].as_f64()), (Some(0.0), Some(1.0)), "câu 2: 0% → 100%");
    assert_eq!(r["score_lan_dau"], 0.625);
    assert_eq!(r["score_sau_sua"], 0.875);
    let (_, r) = app.call("POST", &format!("/api/passages/{pid}/reveal"), Some(json!({"lan_lam": token(&r), "question_ids": [q[3]]})), &[]).await;
    assert_eq!(r["score_lan_dau"], 0.625, "điểm lần đầu không đổi");
    assert_eq!(r["score_sau_sua"], 0.875);
    db.drop().await;
}

// ---------- FR-060: điểm lần đầu khoá, tự luyện không lưu ----------

// TC-060-2 và scenario "Tự luyện có sửa".
#[tokio::test]
async fn tc_060_2_tu_luyen_khong_luu_gi() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (pid, q) = banh_troi_cu(&db.pool).await;
    let rows = "SELECT (SELECT count(*) FROM submissions) + (SELECT count(*) FROM submission_answers)";
    assert_eq!(count(&db.pool, rows).await, 0);
    let (_, first) = app
        .call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"answers": [
            {"question_id": q[1], "choice": 0}, {"question_id": q[3], "text": BAI_B}
        ]})), &[])
        .await;
    let (status, r) = app
        .call("POST", &format!("/api/passages/{pid}/revise"), Some(json!({"lan_lam": token(&first), "answers": [{"question_id": q[3], "text": BAI_A}]})), &[])
        .await;
    assert_eq!(status, StatusCode::OK, "máy chủ vẫn chấm lần sửa");
    assert_eq!(result(&r, &q[3])["lan_sua"]["score"], 1.0);
    let (status, _) = app.call("POST", &format!("/api/passages/{pid}/reveal"), Some(json!({"lan_lam": token(&r), "question_ids": [q[1]]})), &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(count(&db.pool, rows).await, 0, "tự luyện không để lại bản ghi nào");
    db.drop().await;
}

// TC-060-1, scenario "Giáo viên xem bài đã sửa", "Sửa đúng không đổi điểm lần đầu" và
// "Gửi lần sửa thứ hai cho bài giao".
#[tokio::test]
async fn tc_060_1_bai_giao_giu_diem_lan_dau() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (pid, q) = banh_troi_cu(&db.pool).await;
    let ((bearer, class_id), member, assignment) = lop_co_bai_giao(&app, &pid, "Sóc").await;
    let teacher = [("authorization", bearer.as_str())];
    let hs = [("x-member-token", member.as_str())];

    let (status, first) = app
        .call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"assignment_id": assignment, "answers": [
            {"question_id": q[0], "choice": 3},
            {"question_id": q[3], "text": BAI_B, "highlights": [{"i": 3, "start": 14, "end": 26, "quote": "tam long son"}]},
        ]})), &hs)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(first["score"], 0.75);
    let old = token(&first);

    // Mã của bài giao phải đi cùng mã truy cập của đúng học sinh.
    let revise = format!("/api/passages/{pid}/revise");
    let body = json!({"lan_lam": old, "answers": [{"question_id": q[3], "text": BAI_A, "evidence": [3]}]});
    let (status, r) = app.call("POST", &revise, Some(body.clone()), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "thiếu mã truy cập");
    assert_no_answer(&r);
    let (_, _, other_code) = lop_moi(&app, "gv-8b", "8B").await;
    let (_, other) = app.call("POST", "/api/join", Some(json!({"code": other_code, "nickname": "Mèo", "parent_consent": true})), &[]).await;
    let (status, _) = app.call("POST", &revise, Some(body.clone()), &[("x-member-token", other["member_token"].as_str().unwrap())]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "mã truy cập của học sinh khác");

    let (status, r) = app.call("POST", &revise, Some(body), &hs).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(result(&r, &q[3])["lan_sua"]["score"], 1.0);
    assert_eq!(r["score_lan_dau"], 0.75);
    assert_eq!(r["score_sau_sua"], 1.0);

    // Giáo viên mở bài nộp: lần đầu 0,5, lần sửa 1 cho câu này; điểm cả bài lần đầu không đổi.
    let (_, book) = app.call("GET", &format!("/api/teacher/classes/{class_id}/gradebook"), None, &teacher).await;
    assert_eq!(book["submissions"][0]["score"], 0.75, "bảng điểm dùng điểm lần đầu");
    let sid = book["submissions"][0]["id"].as_str().unwrap().to_string();
    let (_, detail) = app.call("GET", &format!("/api/teacher/classes/{class_id}/submissions/{sid}"), None, &teacher).await;
    assert_eq!(detail["score"], 0.75);
    assert_eq!(detail["revised_score"], 1.0);
    let answer = detail["answers"].as_array().unwrap().iter().find(|a| a["question_id"] == q[3]).unwrap();
    assert_eq!(answer["score"], 0.5);
    assert_eq!(answer["lan_sua"]["score"], 1.0);
    assert_eq!(answer["lan_sua"]["text"], BAI_A);
    assert_eq!(answer["highlights"], json!([{"i": 3, "start": 14, "end": 26, "quote": "tấm lòng son"}]), "lưu cụm đã tô lần đầu");
    let untouched = detail["answers"].as_array().unwrap().iter().find(|a| a["question_id"] == q[0]).unwrap();
    assert_eq!(untouched["lan_sua"], Value::Null);

    // `answer_attempts` có hai hàng cho câu đã sửa; `revised_items` đủ ý, cùng `rubric_sha`.
    let attempts: Vec<(i16, f32)> = sqlx::query_as(
        "SELECT attempt, score FROM answer_attempts WHERE submission_id = $1::uuid AND question_id = $2::uuid ORDER BY attempt",
    )
    .bind(&sid)
    .bind(&q[3])
    .fetch_all(&db.pool)
    .await
    .unwrap();
    assert_eq!(attempts, [(1, 0.5), (2, 1.0)]);
    let (items, revised_items): (Value, Value) =
        sqlx::query_as("SELECT items, revised_items FROM submission_answers WHERE submission_id = $1::uuid AND question_id = $2::uuid")
            .bind(&sid)
            .bind(&q[3])
            .fetch_one(&db.pool)
            .await
            .unwrap();
    assert_eq!(revised_items["y"].as_array().unwrap().len(), 2);
    assert_eq!(revised_items["rubric_sha"], items["rubric_sha"]);
    assert!(items["rubric_sha"].is_string());
    assert_eq!(count(&db.pool, "SELECT count(*) FROM answer_attempts").await, 3, "câu chốt ngay chỉ có một hàng");

    // Sửa lần hai: 409 và giữ kết quả lần sửa đầu. Máy chủ khác (không chung bộ nhớ) cũng bị
    // cơ sở dữ liệu chặn khi gửi lại mã cũ.
    let again = json!({"lan_lam": old, "answers": [{"question_id": q[3], "text": BAI_B}]});
    let (status, _) = app.call("POST", &revise, Some(json!({"lan_lam": token(&r), "answers": [{"question_id": q[3], "text": BAI_B}]})), &hs).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, body) = App::new(db.pool.clone()).call("POST", &revise, Some(again), &hs).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_no_answer(&body);
    let kept: f32 = sqlx::query_scalar("SELECT revised_score FROM submission_answers WHERE submission_id = $1::uuid AND question_id = $2::uuid")
        .bind(&sid)
        .bind(&q[3])
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(kept, 1.0);
    db.drop().await;
}

// Bỏ sửa bài giao: `revised_score` trống, `score` không đổi; sửa câu trả lời ngắn mà điểm
// không đổi vẫn ghi `revised_items` đủ ý.
#[tokio::test]
async fn bai_giao_bo_sua_va_sua_khong_doi_diem() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (pid, q) = banh_troi_cu(&db.pool).await;
    let (_, member, assignment) = lop_co_bai_giao(&app, &pid, "Sẻ").await;
    let hs = [("x-member-token", member.as_str())];
    let (_, first) = app
        .call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"assignment_id": assignment, "answers": [
            {"question_id": q[1], "choice": 0}, {"question_id": q[3], "text": BAI_B}
        ]})), &hs)
        .await;
    let (status, r) = app.call("POST", &format!("/api/passages/{pid}/reveal"), Some(json!({"lan_lam": token(&first), "question_ids": [q[1]]})), &hs).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = app
        .call("POST", &format!("/api/passages/{pid}/revise"), Some(json!({"lan_lam": token(&r), "answers": [{"question_id": q[3], "text": BAI_B}]})), &hs)
        .await;
    assert_eq!(status, StatusCode::OK);

    type Row = (uuid::Uuid, f32, Option<f32>, bool, bool, Option<Value>, Option<Value>);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT question_id, score, revised_score, revised_at IS NOT NULL, revision_skipped_at IS NOT NULL, items, revised_items
         FROM submission_answers ORDER BY score",
    )
    .fetch_all(&db.pool)
    .await
    .unwrap();
    let (_, score, revised, revised_at, skipped, _, revised_items) = &rows[0];
    assert_eq!((*score, *revised, *revised_at, *skipped), (0.0, None, false, true), "bỏ sửa: điểm lần sửa trống, lần đầu không đổi");
    assert_eq!(*revised_items, None);
    let (_, score, revised, revised_at, skipped, items, revised_items) = &rows[1];
    assert_eq!((*score, *revised, *revised_at, *skipped), (0.5, Some(0.5), true, false));
    let (items, revised_items) = (items.as_ref().unwrap(), revised_items.as_ref().unwrap());
    assert_eq!(revised_items["y"].as_array().unwrap().len(), 2, "điểm không đổi vẫn ghi đủ ý");
    assert_eq!(revised_items["rubric_sha"], items["rubric_sha"]);
    let (score, revised): (f32, Option<f32>) = sqlx::query_as("SELECT score, revised_score FROM submissions").fetch_one(&db.pool).await.unwrap();
    assert_eq!((score, revised), (0.25, Some(0.25)));
    db.drop().await;
}

// Hai yêu cầu sửa cùng lúc cho một câu bài giao: chỉ một yêu cầu thành công, kể cả khi hai yêu
// cầu đến hai máy chủ khác nhau (không chung bộ nhớ, chỉ chung cơ sở dữ liệu).
#[tokio::test]
async fn hai_yeu_cau_sua_dong_thoi_chi_mot_thanh_cong() {
    let Some(db) = TestDb::new().await else { return };
    let app = App::new(db.pool.clone());
    let (pid, q) = banh_troi_cu(&db.pool).await;
    let (_, member, assignment) = lop_co_bai_giao(&app, &pid, "Cò").await;
    let hs = [("x-member-token", member.as_str())];
    let (_, first) = app
        .call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"assignment_id": assignment, "answers": [{"question_id": q[1], "choice": 0}]})), &hs)
        .await;
    let path = format!("/api/passages/{pid}/revise");
    let right = json!({"lan_lam": token(&first), "answers": [{"question_id": q[1], "choice": 2}]});
    let wrong = json!({"lan_lam": token(&first), "answers": [{"question_id": q[1], "choice": 1}]});

    let other = App::new(db.pool.clone());
    let ((s1, _), (s2, _)) = tokio::join!(app.call("POST", &path, Some(right.clone()), &hs), other.call("POST", &path, Some(wrong.clone()), &hs));
    let mut statuses = [s1, s2];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::OK, StatusCode::CONFLICT]);
    assert_eq!(count(&db.pool, "SELECT count(*) FROM submission_answers WHERE revised_at IS NOT NULL").await, 1);

    // Tự luyện, cùng một máy chủ: bộ nhớ câu đã sửa chặn yêu cầu thứ hai.
    let (_, solo) = app.call("POST", &format!("/api/passages/{pid}/grade"), Some(json!({"answers": [{"question_id": q[1], "choice": 0}]})), &[]).await;
    let a = json!({"lan_lam": token(&solo), "answers": [{"question_id": q[1], "choice": 2}]});
    let ((s1, _), (s2, _)) = tokio::join!(app.call("POST", &path, Some(a.clone()), &[]), app.call("POST", &path, Some(a), &[]));
    let mut statuses = [s1, s2];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::OK, StatusCode::CONFLICT]);
    db.drop().await;
}

// Task 1.1: cơ sở dữ liệu đang chạy đã có các migration số lớn hơn (0005 của T31) trước khi 0004
// có mặt. sqlx vẫn áp dụng 0004, và cột/view mới dùng được.
#[tokio::test]
async fn migration_0004_chay_sau_khi_da_co_migration_so_lon_hon() {
    let Some(db) = TestDb::empty().await else { return };
    let source = concat!(env!("CARGO_MANIFEST_DIR"), "/../../migrations");
    let older = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("migrations-{}", db.name));
    std::fs::create_dir_all(&older).unwrap();
    for entry in std::fs::read_dir(source).unwrap().flatten() {
        let name = entry.file_name().into_string().unwrap();
        // Từ 0007 trở đi dùng view của 0004 nên luôn chạy sau nó; chỉ 0005, 0006 từng có trước.
        if !name.starts_with("0004_") && name.as_str() < "0007" {
            std::fs::copy(entry.path(), older.join(&name)).unwrap();
        }
    }
    sqlx::migrate::Migrator::new(older.as_path()).await.unwrap().run(&db.pool).await.unwrap();
    std::fs::remove_dir_all(&older).unwrap();
    assert_eq!(count(&db.pool, "SELECT count(*) FROM pg_views WHERE viewname = 'answer_attempts'").await, 0);

    sqlx::migrate!("../../migrations").run(&db.pool).await.unwrap();
    assert_eq!(count(&db.pool, "SELECT count(*) FROM answer_attempts").await, 0);
    assert_eq!(count(&db.pool, "SELECT count(*) FROM _sqlx_migrations WHERE version = 4 AND success").await, 1);
    db.drop().await;
}
