//! Lớp mẫu `seed --demo` (T28 nhóm 4, change `deploy-demo`).

mod support;

use std::sync::Arc;

use readclue_server::auth::TeacherAuth;
use readclue_server::exam::{upsert_exam, upsert_template, ExamFile, ExamTemplate};
use readclue_server::{demo, router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use support::{App, TestDb};

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/../../../content/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// Mọi bài nộp: biệt danh, tên bài, điểm lần đầu và sau sửa.
async fn scores(pool: &PgPool) -> Vec<(String, String, f32, Option<f32>)> {
    sqlx::query_as("SELECT m.nickname, p.slug, e.score, e.revised_score FROM submissions s JOIN class_members m ON m.id = s.member_id JOIN passages p ON p.id = s.passage_id JOIN effective_submission_scores e ON e.submission_id = s.id ORDER BY 1, 2")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn dung_lai_hai_lan_giong_nhau_va_du_tinh_huong() {
    let Some(db) = TestDb::new().await else { return };
    upsert_template(&db.pool, &ExamTemplate::parse(&read("exams/templates/ha-noi-2026.json")).unwrap()).await.unwrap();
    let file: ExamFile = serde_json::from_str(&read("exams/ha-noi-2026-de-03.json")).unwrap();
    let exam = upsert_exam(&db.pool, &file, false).await.unwrap();
    sqlx::query("UPDATE questions SET status = 'approved' WHERE exam_id = $1").bind(exam).execute(&db.pool).await.unwrap();
    let script = read("demo/answers.json");

    // Người trình bày đã đăng nhập trước khi dựng lớp: tài khoản đó thành giáo viên mẫu.
    let app = App(router(AppState::new(db.pool.clone(), None).with_auth(Some(Arc::new(TeacherAuth::Dev))).with_demo(true)));
    app.call("POST", "/api/auth/login", Some(json!({ "subject": "trinh@demo.vn" })), &[]).await;
    let built = demo::build(&db.pool, true, "Trinh@demo.vn", &script).await.unwrap();
    assert!(built.exam.is_some());
    let first = scores(&db.pool).await;
    assert_eq!(first.len(), built.submissions);

    let (_, l) = app.call("POST", "/api/auth/login", Some(json!({ "subject": "trinh@demo.vn" })), &[]).await;
    let bearer = format!("Bearer {}", l["token"].as_str().unwrap());
    let auth = [("authorization", bearer.as_str())];
    let base = format!("/api/teacher/classes/{}", demo::CLASS);
    let (_, d) = app.call("GET", &base, None, &auth).await;
    assert_eq!(d["members"].as_array().unwrap().len(), 25);
    let (_, book) = app.call("GET", &format!("{base}/gradebook"), None, &auth).await;
    let all: Vec<f64> = first.iter().map(|s| f64::from(s.2)).collect();
    assert!(all.iter().any(|x| *x < 0.5) && all.iter().any(|x| (0.5..0.8).contains(x)) && all.iter().any(|x| *x >= 0.8), "đủ ba ngưỡng màu");
    let text = book.to_string();
    assert!(text.contains("declining") && text.contains("unsubmitted"), "{}", &text[..300]);

    // View điểm cả bài không được gộp lại điểm của mọi bài cho từng dòng (0012): bản 0007 mất từ vài
    // giây tới 31 giây ở đúng câu truy vấn này, bản 0012 mất vài chục mili giây.
    let mut tx = db.pool.begin().await.unwrap();
    sqlx::query("SET LOCAL statement_timeout = '2s'").execute(&mut *tx).await.unwrap();
    let n: (i64, Option<f64>) = sqlx::query_as(
        "WITH firsts AS (SELECT DISTINCT ON (s.member_id, s.assignment_id) s.member_id, e.score
           FROM submissions s JOIN class_members m ON m.id = s.member_id JOIN effective_submission_scores e ON e.submission_id = s.id
          WHERE m.class_id = $1 AND s.assignment_id IS NOT NULL ORDER BY s.member_id, s.assignment_id, s.created_at)
         SELECT count(*), sum(f.score)::float8 FROM firsts f JOIN class_members m ON m.id = f.member_id",
    )
    .bind(demo::CLASS)
    .fetch_one(&mut *tx)
    .await
    .expect("tính điểm cả lớp quá 2 giây");
    assert!(n.0 > 100 && n.1.is_some());
    drop(tx);

    // Nhân vật chính: báo cáo tuần này đúng mẫu phụ lục C.
    let hero = d["members"].as_array().unwrap().iter().find(|m| m["nickname"] == "Mây").unwrap()["id"].as_str().unwrap().to_string();
    let (_, r) = app.call("GET", &format!("{base}/members/{hero}/report"), None, &auth).await;
    let (diem, kn) = (r["draft"]["diem"].as_str().unwrap(), r["draft"]["ky_nang"].as_str().unwrap());
    assert!(diem.contains("2,5/4") && diem.contains("Sau khi sửa: 3/4"), "{diem}");
    assert!(kn.contains("thông hiểu trong văn nghị luận") && kn.contains("tự bổ sung đúng"), "{kn}");
    assert_eq!((&r["can_review"], &r["send_block_reason"]), (&json!(true), &json!("Dữ liệu giả lập nên không gửi báo cáo.")));

    // Cụm trích của mọi ý đạt là chuỗi con của câu trả lời.
    let bad: i64 = sqlx::query_scalar("SELECT count(*) FROM answer_attempts a, jsonb_array_elements(a.items -> 'y') v WHERE (v ->> 'dat')::bool AND position(v ->> 'trich' in a.text) = 0").fetch_one(&db.pool).await.unwrap();
    assert_eq!(bad, 0);

    // Người trình bày giao thêm bài và tạo thêm lớp; dựng lại thì mất, số liệu y như lần đầu, phiên còn dùng được.
    let extra: Value = app.call("GET", "/api/passages", None, &[]).await.1.as_array().unwrap().iter().find(|p| p["slug"] == "banh-troi-nuoc").unwrap().clone();
    app.call("POST", &format!("{base}/assignments"), Some(json!({ "passage_id": extra["id"] })), &auth).await;
    app.call("POST", "/api/teacher/classes", Some(json!({ "name": "Thử" })), &auth).await;
    demo::build(&db.pool, true, "trinh@demo.vn", &script).await.unwrap();
    assert_eq!(scores(&db.pool).await, first);
    let (status, classes) = app.call("GET", "/api/teacher/classes", None, &auth).await;
    assert_eq!((status.as_u16(), classes.as_array().unwrap().len(), &classes[0]["assignment_count"]), (200, 1, &json!(7)));
    db.drop().await;
}

#[tokio::test]
async fn khong_dung_vao_co_so_du_lieu_that() {
    let Some(db) = TestDb::new().await else { return };
    let script = read("demo/answers.json");
    let count = || async { sqlx::query_scalar::<_, i64>("SELECT (SELECT count(*) FROM classes) + (SELECT count(*) FROM teachers)").fetch_one(&db.pool).await.unwrap() };
    assert!(demo::build(&db.pool, false, "a@b.vn", &script).await.is_err(), "thiếu READCLUE_DEMO_MODE");
    let app = App(router(AppState::new(db.pool.clone(), None).with_auth(Some(Arc::new(TeacherAuth::Dev)))));
    let (_, l) = app.call("POST", "/api/auth/login", Some(json!({ "subject": "Cô thật" })), &[]).await;
    let bearer = format!("Bearer {}", l["token"].as_str().unwrap());
    app.call("POST", "/api/teacher/classes", Some(json!({ "name": "9B" })), &[("authorization", &bearer)]).await;
    let before = count().await;
    let err = demo::build(&db.pool, true, "a@b.vn", &script).await.err().unwrap().to_string();
    assert!(err.contains("1 lớp không phải lớp mẫu"), "{err}");
    assert_eq!(count().await, before);
    db.drop().await;
}
