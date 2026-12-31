//! Test API hỏi cô 1-1: tắt mặc định, trích dẫn phải có thật, văn bản của đề chỉ hỏi sau khi nộp, báo sai tới người
//! duyệt và đã che thông tin cá nhân. Mô hình giả, đi qua đúng gateway. Cần `READCLUE_TEST_DATABASE_URL`.

mod support;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::http::StatusCode;
use llm_gateway::{Gateway, ModelProvider, ModelReply, ProviderError, SealedPrompt};
use readclue_server::{router, AppState, Tutor};
use serde_json::{json, Value};
use support::{banh_troi_cu, App, TestDb};

struct Fake(Value, Arc<Mutex<Vec<String>>>);

#[async_trait]
impl ModelProvider for Fake {
    async fn complete(&self, prompt: SealedPrompt) -> Result<ModelReply, ProviderError> {
        self.1.lock().unwrap().push(prompt.masked_text().to_string());
        Ok(ModelReply::new(self.0.to_string()))
    }
}

fn app(db: &TestDb, reply: Value, on: bool) -> (App, Arc<Mutex<Vec<String>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let gateway = Arc::new(Gateway::new(Arc::new(Fake(reply, seen.clone())), Duration::from_secs(5)));
    let state = AppState::new(db.pool.clone(), Some(gateway));
    (App(router(if on { state.with_tutor(Tutor::enabled()) } else { state })), seen)
}

/// Quá tải ở lời gọi đầu, lời sau trả lời được.
struct Flaky(Value, Mutex<u32>);

#[async_trait]
impl ModelProvider for Flaky {
    async fn complete(&self, _: SealedPrompt) -> Result<ModelReply, ProviderError> {
        let mut n = self.1.lock().unwrap();
        *n += 1;
        if *n == 1 { Err(ProviderError::Overloaded { status: 503 }) } else { Ok(ModelReply::new(self.0.to_string())) }
    }
}

#[tokio::test]
async fn mo_hinh_qua_tai_mot_lan_thi_tu_thu_lai() {
    let Some(db) = TestDb::new().await else { return };
    let (p, _) = banh_troi_cu(&db.pool).await;
    let reply = json!({ "loai": "tra_loi", "loi": "Đúng rồi. Đó là chuyện chìm nổi, em ạ. Em đọc lại nhé, xem bánh thế nào?", "trich": "Bảy nổi ba chìm" });
    let gateway = Arc::new(Gateway::new(Arc::new(Flaky(reply, Mutex::new(0))), Duration::from_secs(5)));
    let on = App(router(AppState::new(db.pool.clone(), Some(gateway)).with_tutor(Tutor::enabled())));
    let (st, r) = on.call("POST", "/api/hoi-co", Some(json!({ "passage_id": p, "hoi": "là gì ạ?", "da_noi": ["Bánh chìm rồi nổi."] })), &[]).await;
    assert_eq!((st, r["so_doan"].as_u64()), (StatusCode::OK, Some(2)));
}

#[tokio::test]
async fn em_noi_thu_thi_buoi_hoc_biet_re_huong_nao() {
    let Some(db) = TestDb::new().await else { return };
    let (p, _) = banh_troi_cu(&db.pool).await;
    let (on, seen) = app(&db, json!({ "muc": "gan", "loi": "Em nói đúng là chìm rồi nổi. Còn đời người thì sao?", "trich": "Bảy nổi ba chìm" }), true);
    let body = json!({ "passage_id": p, "hoi": "bánh chìm rồi nổi ạ", "thu": { "cau_hoi": "Bảy nổi ba chìm là gì?", "y": "Cuộc đời long đong." } });
    let (st, r) = on.call("POST", "/api/hoi-co", Some(body), &[]).await;
    assert_eq!((st, r["muc"].as_str(), r["cau"].as_i64(), r["so_doan"].as_u64()), (StatusCode::OK, Some("gan"), Some(1), Some(2)));
    let sent = seen.lock().unwrap()[0].clone();
    assert!(sent.contains("Ý CẦN HIỂU: Cuộc đời long đong.") && sent.contains("HỌC SINH NÓI:\nbánh chìm rồi nổi ạ"), "{sent}");
    db.drop().await;
}

#[tokio::test]
async fn hoi_co_tra_loi_co_cho_dua_va_bao_sai_duoc() {
    let Some(db) = TestDb::new().await else { return };
    let (p, q) = banh_troi_cu(&db.pool).await;
    let reply = json!({ "loai": "tra_loi", "loi": "Đó là chuyện chìm nổi, em ạ.", "trich": "Bảy nổi ba chìm" });
    let ask = |hoi: &str| Some(json!({ "passage_id": p, "hoi": hoi }));

    let (off, seen) = app(&db, reply.clone(), false);
    assert_eq!(off.call("POST", "/api/hoi-co", ask("Bảy nổi ba chìm là gì ạ?"), &[]).await.0, StatusCode::SERVICE_UNAVAILABLE);
    assert!(seen.lock().unwrap().is_empty());

    // AI chấm vẫn tắt mà hỏi cô chạy được: hai công tắc riêng.
    let (on, seen) = app(&db, reply, true);
    let (st, r) = on.call("POST", "/api/hoi-co", ask("Em ở số 0912345678, bảy nổi ba chìm là gì ạ?"), &[]).await;
    assert_eq!((st, r["loai"].as_str(), r["cau"].as_i64()), (StatusCode::OK, Some("tra_loi"), Some(1)));
    assert!(!seen.lock().unwrap()[0].contains("0912345678"), "số điện thoại không được rời hệ thống");
    assert_eq!(on.call("POST", "/api/hoi-co", ask(" "), &[]).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(on.call("POST", "/api/hoi-co", ask(&"a".repeat(301)), &[]).await.0, StatusCode::BAD_REQUEST);
    let id = r["id"].as_str().unwrap();
    assert_eq!(on.call("GET", &format!("/api/hoi-co/{id}/tieng?giong=bac-nu"), None, &[]).await.0, StatusCode::SERVICE_UNAVAILABLE);

    for _ in 0..2 {
        assert_eq!(on.call("POST", &format!("/api/hoi-co/{id}/bao-sai"), None, &[]).await.0, StatusCode::OK);
    }
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT hoi, loi FROM tutor_reports").fetch_all(&db.pool).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert!(!rows[0].0.contains("0912345678") && rows[0].1.contains("chìm nổi"));
    assert_ne!(on.call("GET", "/api/review/tutor-reports", None, &[]).await.0, StatusCode::OK);

    // Văn bản của đề: chưa nộp thì không hỏi được, kể cả khi gửi kèm câu hỏi mà không có mã lần làm.
    let exam: uuid::Uuid = sqlx::query_scalar(
        "WITH t AS (INSERT INTO exam_templates (code, province, exam_year, school_year, title, duration_minutes, total_points, texts, parts)
                    VALUES ('thu', 'Thử', 2026, '2026–2027', 'Thử', 60, 4, '[]', '[]') RETURNING id)
         INSERT INTO exams (slug, template_id, title) SELECT 'thu', id, 'Đề thử' FROM t RETURNING id",
    )
    .fetch_one(&db.pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO exam_passages (exam_id, slot, passage_id) VALUES ($1, 1, $2::uuid)").bind(exam).bind(&p).execute(&db.pool).await.unwrap();
    assert_eq!(on.call("POST", "/api/hoi-co", ask("Ý câu hai là gì?"), &[]).await.0, StatusCode::FORBIDDEN);
    assert_eq!(on.call("POST", "/api/hoi-co", Some(json!({ "passage_id": p, "question_id": q[0], "hoi": "Đáp án là gì?" })), &[]).await.0, StatusCode::BAD_REQUEST);
    db.drop().await;
}
