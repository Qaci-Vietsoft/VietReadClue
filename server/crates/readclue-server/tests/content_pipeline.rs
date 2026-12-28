//! Test dây chuyền nội dung với PostgreSQL thật: nạp tệp nháp, sửa trên trang duyệt, nạp lại,
//! xuất câu đã duyệt và nạp vào cơ sở dữ liệu mới. TC-032-2, TC-033-1, TC-033-2.
//!
//! Cần `READCLUE_TEST_DATABASE_URL` như `tests/api.rs`; không đặt thì bỏ qua. Mỗi test tạo cơ sở
//! dữ liệu tạm riêng.

mod support;

use std::borrow::Cow;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use llm_gateway::{DeterministicFakeProvider, Gateway};
use readclue_server::content::{upsert, SeedPassage};
use readclue_server::drafting::draft_file;
use readclue_server::export::export_approved;
use readclue_server::{router, AppState};
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Connection, PgConnection, PgPool};
use tower::ServiceExt;
use uuid::Uuid;

const REVIEWER_KEY: &str = "khoa-duyet-thu-nghiem-t25";

struct TestDb {
    admin_url: String,
    name: String,
    pool: PgPool,
}

impl TestDb {
    /// Cơ sở dữ liệu trống (đã chạy migration); `seed = true` thì nạp thêm `content/seed` với
    /// `--approve-demo` như bản chạy thử.
    async fn new(seed: bool) -> Option<Self> {
        let Ok(admin_url) = std::env::var("READCLUE_TEST_DATABASE_URL") else {
            eprintln!("bỏ qua: chưa đặt READCLUE_TEST_DATABASE_URL");
            return None;
        };
        std::env::set_var("READCLUE_REVIEWER_KEY", REVIEWER_KEY);
        let name = format!("readclue_test_{}", Uuid::new_v4().simple());
        let mut admin = PgConnection::connect(&admin_url).await.expect("kết nối Postgres quản trị");
        sqlx::query(&format!("CREATE DATABASE {name}")).execute(&mut admin).await.unwrap();
        let (base, rest) = admin_url.rsplit_once('/').unwrap();
        let query = rest.split_once('?').map(|(_, q)| format!("?{q}")).unwrap_or_default();
        let pool = PgPoolOptions::new().max_connections(5).connect(&format!("{base}/{name}{query}")).await.unwrap();
        sqlx::migrate!("../../migrations").run(&pool).await.unwrap();
        if seed {
            let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/seed");
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let p: SeedPassage = serde_json::from_str(&std::fs::read_to_string(entry.path()).unwrap()).unwrap();
                upsert(&pool, &p, true).await.unwrap();
            }
        }
        Some(Self { admin_url, name, pool })
    }

    async fn drop(self) {
        self.pool.close().await;
        let mut admin = PgConnection::connect(&self.admin_url).await.unwrap();
        let _ = sqlx::query(&format!("DROP DATABASE {} WITH (FORCE)", self.name)).execute(&mut admin).await;
    }
}

async fn call(pool: &PgPool, method: &str, path: &str, body: Option<Value>, reviewer: bool) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(path);
    if reviewer {
        req = req.header("x-reviewer-key", REVIEWER_KEY);
    }
    let req = match body {
        Some(b) => req.header("content-type", "application/json").body(Body::from(b.to_string())).unwrap(),
        None => req.body(Body::empty()).unwrap(),
    };
    let res = router(AppState::new(pool.clone(), None)).oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

/// Chạy `draft-content` với mô hình giả trên văn bản rừng ngập mặn, trả tệp nháp.
async fn drafted() -> SeedPassage {
    let out = std::env::temp_dir().join(format!("readclue-draft-{}", Uuid::new_v4().simple()));
    let gateway = Gateway::new(Arc::new(DeterministicFakeProvider), Duration::from_secs(5));
    let input = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rung-ngap-man.txt");
    let (path, _) = draft_file(Some(&gateway), &input, &out, false).await.unwrap();
    let p = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    std::fs::remove_dir_all(out).ok();
    p
}

/// (id, status, origin, prompt, reviewed_by, reviewed_at) của câu nguồn `ai`, theo thứ tự.
type Row = (Uuid, String, String, String, Option<String>, Option<chrono::DateTime<chrono::Utc>>);

async fn ai_rows(pool: &PgPool) -> Vec<Row> {
    sqlx::query_as("SELECT id, status, origin, prompt, reviewed_by, reviewed_at FROM questions WHERE origin = 'ai' ORDER BY position")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn tc_032_2_cau_moi_nam_o_hang_cho_duyet_hoc_sinh_khong_thay() {
    let Some(db) = TestDb::new(false).await else { return };
    let draft = drafted().await;
    // Nạp bằng cờ duyệt sẵn của bản chạy thử: câu AI soạn vẫn phải là nháp.
    let pid = upsert(&db.pool, &draft, true).await.unwrap();
    let rows = ai_rows(&db.pool).await;
    assert_eq!(rows.len(), 5);
    assert!(rows.iter().all(|r| r.1 == "draft" && r.4.is_none()), "{rows:?}");
    assert_eq!(rows.iter().map(|r| Some(r.0)).collect::<Vec<_>>(), draft.questions.iter().map(|q| q.id).collect::<Vec<_>>(), "nạp đúng mã câu trong tệp");

    // Trang /duyet (bộ lọc nháp) thấy đủ 5 câu kèm đáp án, rubric, căn cứ.
    let (status, list) = call(&db.pool, "GET", "/api/review/questions?status=draft", None, true).await;
    assert_eq!(status, StatusCode::OK);
    let list = list.as_array().unwrap();
    assert_eq!(list.len(), 5);
    assert!(list.iter().all(|q| q["origin"] == "ai" && !q["evidence"].as_array().unwrap().is_empty()));
    assert!(list.iter().filter(|q| q["kind"] == "short").all(|q| q["rubric"].as_array().unwrap().len() >= 2));

    // Học sinh không thấy câu nào.
    let (_, p) = call(&db.pool, "GET", &format!("/api/passages/{pid}"), None, false).await;
    assert_eq!(p["questions"].as_array().unwrap().len(), 0);
    let (_, all) = call(&db.pool, "GET", "/api/passages", None, false).await;
    assert!(all.as_array().unwrap().iter().all(|x| x["id"] != json!(pid)), "văn bản chưa có câu duyệt không hiện trong thư viện");
    db.drop().await;
}

#[tokio::test]
async fn nap_tep_nhap_khong_xoa_cau_mau_san_co_cua_cung_van_ban() {
    let Some(db) = TestDb::new(true).await else { return };
    let pid = upsert(&db.pool, &drafted().await, true).await.unwrap();
    let (_, p) = call(&db.pool, "GET", &format!("/api/passages/{pid}"), None, false).await;
    assert_eq!(p["questions"].as_array().unwrap().len(), 5, "5 câu mẫu đã duyệt sẵn vẫn còn");
    let counts: (i64, i64) = sqlx::query_as("SELECT count(*) FILTER (WHERE origin = 'seed'), count(*) FILTER (WHERE origin = 'ai' AND status = 'draft') FROM questions WHERE passage_id = $1")
        .bind(pid)
        .fetch_one(&db.pool)
        .await
        .unwrap();
    // 5 câu nháp vừa nạp + 3 câu tự luận nháp có sẵn trong tệp mẫu (add-exam-style).
    assert_eq!(counts, (5, 8));
    db.drop().await;
}

#[tokio::test]
async fn tc_033_1_nap_lai_khong_mat_ban_sua() {
    let Some(db) = TestDb::new(false).await else { return };
    let draft = drafted().await;
    upsert(&db.pool, &draft, false).await.unwrap();
    let q2 = draft.questions[1].id.unwrap();

    // Sửa câu 2 trên /duyet (chưa duyệt, chỉ sửa đề).
    let (status, _) = call(&db.pool, "PATCH", &format!("/api/review/questions/{q2}"), Some(json!({"prompt": "Đề đã sửa bởi giáo viên"})), true).await;
    assert_eq!(status, StatusCode::OK);

    // Chạy seed lại (cả khi có cờ duyệt sẵn) với tệp nháp cũ.
    upsert(&db.pool, &draft, false).await.unwrap();
    upsert(&db.pool, &draft, true).await.unwrap();
    let rows = ai_rows(&db.pool).await;
    assert_eq!(rows.len(), 5, "không sinh câu trùng");
    assert_eq!(rows[1].3, "Đề đã sửa bởi giáo viên");
    assert!(rows[1].4.as_deref().unwrap().starts_with("reviewer:"));
    assert_eq!(rows[0].3, draft.questions[0].prompt, "câu chưa sửa vẫn theo tệp");
    db.drop().await;
}

#[tokio::test]
async fn tc_033_2_xuat_roi_nap_vao_may_moi() {
    let Some(db) = TestDb::new(false).await else { return };
    let draft = drafted().await;
    upsert(&db.pool, &draft, true).await.unwrap();
    let ids: Vec<Uuid> = draft.questions.iter().map(|q| q.id.unwrap()).collect();

    // Duyệt 4 câu (câu 1 có sửa đề), loại câu 3.
    for (n, id) in ids.iter().enumerate() {
        let patch = match n {
            0 => json!({"status": "approved", "prompt": "Rừng ngập mặn thường mọc ở đâu?"}),
            2 => json!({"status": "rejected"}),
            _ => json!({"status": "approved"}),
        };
        let (status, _) = call(&db.pool, "PATCH", &format!("/api/review/questions/{id}"), Some(patch), true).await;
        assert_eq!(status, StatusCode::OK);
    }

    let e = export_approved(&db.pool, &draft).await.unwrap().expect("kho có văn bản");
    assert_eq!((e.approved, e.drafts, e.rejected), (4, 0, 1));
    let exported = e.passage;
    assert_eq!(exported.questions.len(), 4, "đúng 4 câu đã duyệt, không có câu bị loại");
    assert!(exported.questions.iter().all(|q| q.id != Some(ids[2])));
    assert_eq!(exported.questions[0].prompt, "Rừng ngập mặn thường mọc ở đâu?");
    for q in &exported.questions {
        let r = q.review.as_ref().expect("có bản ghi duyệt");
        assert!(r.by.starts_with("reviewer:") && !r.by.contains(REVIEWER_KEY), "nhãn ẩn danh, không lộ khoá");
        assert_eq!(q.origin(), "ai");
        assert!(!q.evidence.is_empty());
    }
    // Giải thích phương án được nạp vào cột `choice_explanations` rồi xuất lại nguyên vẹn.
    assert_eq!(exported.questions[0].choice_explanations, draft.questions[0].choice_explanations);
    assert!(exported.questions[0].choice_explanations.is_some());
    // Siêu dữ liệu văn bản giữ nguyên.
    assert_eq!((exported.slug.as_str(), exported.title.as_str(), exported.body.as_str()), (draft.slug.as_str(), draft.title.as_str(), draft.body.as_str()));

    // Ghi ra tệp rồi đọc lại, nạp vào cơ sở dữ liệu trống (không có cờ duyệt sẵn).
    let text = serde_json::to_string_pretty(&exported).unwrap();
    let file: SeedPassage = serde_json::from_str(&text).unwrap();
    let Some(fresh) = TestDb::new(false).await else { return };
    upsert(&fresh.pool, &file, false).await.unwrap();

    let old: Vec<Row> = ai_rows(&db.pool).await.into_iter().filter(|r| r.1 == "approved").collect();
    let new: Vec<Row> = ai_rows(&fresh.pool).await.into_iter().filter(|r| r.1 == "approved").collect();
    assert_eq!(new.len(), old.len(), "số câu đã duyệt bằng nhau");
    assert_eq!(new, old, "đúng mã, nội dung, người duyệt và thời điểm duyệt");

    // Nạp lại tệp đã xuất vào kho cũ không đổi gì; tệp có bản ghi duyệt mới hơn thì cập nhật.
    upsert(&db.pool, &file, false).await.unwrap();
    assert_eq!(ai_rows(&db.pool).await.into_iter().filter(|r| r.1 == "approved").collect::<Vec<_>>(), old);
    let mut newer = file.clone();
    newer.questions[1].prompt = "Bản duyệt mới hơn".into();
    newer.questions[1].review.as_mut().unwrap().at += chrono::Duration::minutes(5);
    upsert(&db.pool, &newer, false).await.unwrap();
    let rows = ai_rows(&db.pool).await;
    assert!(rows.iter().any(|r| r.0 == newer.questions[1].id.unwrap() && r.3 == "Bản duyệt mới hơn"));
    fresh.drop().await;
    db.drop().await;
}

#[tokio::test]
async fn xuat_khong_ghi_duyet_san_demo_va_bo_qua_van_ban_chua_co() {
    let Some(db) = TestDb::new(true).await else { return };
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/seed/thu-dieu.json");
    let file: SeedPassage = serde_json::from_str(&std::fs::read_to_string(dir).unwrap()).unwrap();
    let e = export_approved(&db.pool, &file).await.unwrap().unwrap();
    assert_eq!(e.passage.questions.len(), 5);
    assert!(e.passage.questions.iter().all(|q| q.id.is_some() && q.review.is_none() && q.origin() == "seed"), "duyệt sẵn demo-seed không thành bản ghi duyệt thật");
    // Nạp lại tệp đã có mã (cờ duyệt sẵn) không sinh câu trùng.
    upsert(&db.pool, &e.passage, true).await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM questions q JOIN passages p ON p.id = q.passage_id WHERE p.slug = 'thu-dieu'")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(n, 8, "5 câu mẫu + 3 câu tự luận còn nháp, không câu nào bị nhân đôi");

    let mut missing = file.clone();
    missing.slug = "chua-co-trong-kho".into();
    assert!(export_approved(&db.pool, &missing).await.unwrap().is_none());
    db.drop().await;
}

/// Migration 0002 (T23) giữ số hiệu nhỏ hơn 0003/0005 đã chạy ở bản triển khai: nó vẫn chạy được
/// trên kho đã có 0003/0005 và dữ liệu cũ, chỉ thêm cột cho phép NULL và bảng `llm_usage`.
#[tokio::test]
async fn migration_0002_chay_sau_0003_0005_tren_kho_cu() {
    let Some(db) = support::TestDb::empty().await else { return };
    let mut old = support::migrator();
    old.migrations = Cow::Owned(old.migrations.iter().filter(|m| m.version != 2).cloned().collect());
    old.run(&db.pool).await.unwrap();
    let p: SeedPassage = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/seed/thu-dieu.json")).unwrap()).unwrap();
    let cols: i64 = sqlx::query_scalar("SELECT count(*) FROM information_schema.columns WHERE table_name = 'questions' AND column_name = 'choice_explanations'")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(cols, 0);
    sqlx::query("INSERT INTO passages (slug, title, license, genre, grade, level, body) VALUES ('cu', 'Cũ', 'original', 'tho', 6, 1, 'Một câu.')")
        .execute(&db.pool)
        .await
        .unwrap();
    let before: i64 = sqlx::query_scalar("SELECT count(*) FROM passages").fetch_one(&db.pool).await.unwrap();

    support::migrator().run(&db.pool).await.unwrap();

    for (table, column) in [("questions", "choice_explanations"), ("submission_answers", "items"), ("llm_usage", "calls")] {
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM information_schema.columns WHERE table_name = $1 AND column_name = $2")
            .bind(table)
            .bind(column)
            .fetch_one(&db.pool)
            .await
            .unwrap();
        assert_eq!(n, 1, "thiếu cột {table}.{column}");
    }
    assert_eq!(sqlx::query_scalar::<_, i64>("SELECT count(*) FROM passages").fetch_one(&db.pool).await.unwrap(), before);
    upsert(&db.pool, &p, true).await.unwrap();
    let banh: SeedPassage = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/seed/banh-troi-nuoc.json")).unwrap()).unwrap();
    upsert(&db.pool, &banh, true).await.unwrap();
    let with_ex: i64 = sqlx::query_scalar("SELECT count(*) FROM questions WHERE choice_explanations IS NOT NULL").fetch_one(&db.pool).await.unwrap();
    assert_eq!(with_ex, 3, "ba câu trắc nghiệm Bánh trôi nước có giải thích phương án");
    db.drop().await;
}
