//! Lớp theo tài khoản giáo viên (T27-2: FR-041, FR-043; nhóm task 4 của `add-teacher-accounts`)
//! với PostgreSQL thật. Giáo viên đăng nhập bằng đăng nhập phát triển (theo tên); kiểm ID token
//! Google nằm ở `teacher_auth.rs`.

mod support;

use std::sync::Arc;

use axum::http::StatusCode;
use readclue_server::auth::TeacherAuth;
use readclue_server::{router, AppState};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use support::{App, TestDb};
use uuid::Uuid;

fn dev_app(pool: PgPool) -> App {
    App(router(AppState::new(pool, None).with_auth(Some(Arc::new(TeacherAuth::Dev)))))
}

async fn login(app: &App, name: &str) -> String {
    let (status, out) = app.call("POST", "/api/auth/login", Some(json!({ "subject": name })), &[]).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    format!("Bearer {}", out["token"].as_str().unwrap())
}

/// Lớp vừa tạo bằng tài khoản: (id, mã lớp).
async fn create_class(app: &App, bearer: &str, name: &str) -> (String, String) {
    let (status, c) = app.call("POST", "/api/teacher/classes", Some(json!({ "name": name })), &[("authorization", bearer)]).await;
    assert_eq!(status, StatusCode::OK, "{c}");
    (c["id"].as_str().unwrap().to_string(), c["code"].as_str().unwrap().to_string())
}

/// Học sinh vào lớp, trả thẻ học sinh.
async fn join(app: &App, code: &str, nickname: &str) -> String {
    let (status, out) = app.call("POST", "/api/join", Some(json!({ "code": code, "nickname": nickname, "parent_consent": true })), &[]).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    out["member_token"].as_str().unwrap().to_string()
}

async fn passage_id(app: &App, slug: &str) -> String {
    let (_, list) = app.call("GET", "/api/passages", None, &[]).await;
    list.as_array().unwrap().iter().find(|p| p["slug"] == slug).unwrap()["id"].as_str().unwrap().to_string()
}

/// Giáo viên giao văn bản `slug` cho lớp, trả (id văn bản, id bài giao).
async fn assign(app: &App, bearer: &str, class: &str, slug: &str) -> (String, String) {
    let pid = passage_id(app, slug).await;
    let (status, a) = app.call("POST", &format!("/api/teacher/classes/{class}/assignments"), Some(json!({ "passage_id": pid })), &[("authorization", bearer)]).await;
    assert_eq!(status, StatusCode::OK, "{a}");
    (pid, a["id"].as_str().unwrap().to_string())
}

/// Học sinh làm bài giao (trả lời mọi câu).
async fn submit(app: &App, member: &str, passage: &str, assignment: &str) {
    let (_, p) = app.call("GET", &format!("/api/passages/{passage}"), None, &[]).await;
    let answers: Vec<Value> = p["questions"].as_array().unwrap().iter().map(|q| json!({ "question_id": q["id"], "choice": 0, "text": "em nghĩ vậy", "evidence": [0] })).collect();
    let (status, out) = app
        .call("POST", &format!("/api/passages/{passage}/grade"), Some(json!({ "answers": answers, "assignment_id": assignment })), &[("x-member-token", member)])
        .await;
    assert_eq!(status, StatusCode::OK, "{out}");
}

async fn scalar(pool: &PgPool, sql: &str, id: Uuid) -> i64 {
    sqlx::query_scalar(sql).bind(id).fetch_one(pool).await.unwrap()
}

fn hash(key: &str) -> String {
    hex::encode(Sha256::digest(key.as_bytes()))
}

/// TC-041-1 (task 4.1, 4.2): hai giáo viên, mỗi người hai lớp. Danh sách chỉ có lớp của mình;
/// mọi đường của lớp người khác trả 404 không lộ tên lớp hay học sinh; không phiên thì 401.
#[tokio::test]
async fn tc_041_1_giao_vien_khong_vao_duoc_lop_nguoi_khac() {
    let Some(db) = TestDb::new().await else { return };
    let app = dev_app(db.pool.clone());
    let a = login(&app, "Cô Lan").await;
    let b = login(&app, "Thầy Minh").await;
    let (c9a, code9a) = create_class(&app, &a, "9A").await;
    let (c9b, _) = create_class(&app, &a, "9B").await;
    let (c8c, code8c) = create_class(&app, &b, "8C").await;
    create_class(&app, &b, "8D").await;

    // Lớp 9A có 2 học sinh và 1 bài giao; lớp 8C có học sinh "Bống" đã nộp bài.
    join(&app, &code9a, "Mèo").await;
    join(&app, &code9a, "Cún").await;
    assign(&app, &a, &c9a, "thu-dieu").await;
    let bong = join(&app, &code8c, "Bống").await;
    let (p8c, a8c) = assign(&app, &b, &c8c, "doc-sach-moi-ngay").await;
    submit(&app, &bong, &p8c, &a8c).await;

    let (status, list) = app.call("GET", "/api/teacher/classes", None, &[("authorization", &a)]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        list,
        json!([
            { "id": c9a, "name": "9A", "code": code9a, "member_count": 2, "assignment_count": 1, "mine": true },
            { "id": c9b, "name": "9B", "code": list[1]["code"].clone(), "member_count": 0, "assignment_count": 0, "mine": true },
        ])
    );
    let (_, list_b) = app.call("GET", "/api/teacher/classes", None, &[("authorization", &b)]).await;
    let names: Vec<&str> = list_b.as_array().unwrap().iter().map(|c| c["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["8C", "8D"]);

    // Giáo viên B xem được lớp mình (để lấy id bài làm, id học sinh).
    let (_, book) = app.call("GET", &format!("/api/teacher/classes/{c8c}/gradebook"), None, &[("authorization", &b)]).await;
    let sid = book["submissions"][0]["id"].as_str().unwrap().to_string();
    let (_, detail) = app.call("GET", &format!("/api/teacher/classes/{c8c}"), None, &[("authorization", &b)]).await;
    let mid = detail["members"][0]["id"].as_str().unwrap().to_string();
    let pid = passage_id(&app, "thu-dieu").await;

    let routes: Vec<(&str, String, Option<Value>)> = vec![
        ("GET", format!("/api/teacher/classes/{c8c}"), None),
        ("GET", format!("/api/teacher/classes/{c8c}/gradebook"), None),
        ("GET", format!("/api/teacher/classes/{c8c}/gradebook?assignment={a8c}"), None),
        ("GET", format!("/api/teacher/classes/{c8c}/submissions/{sid}"), None),
        ("POST", format!("/api/teacher/classes/{c8c}/assignments"), Some(json!({ "passage_id": pid }))),
        ("DELETE", format!("/api/teacher/classes/{c8c}/members/{mid}"), None),
        ("POST", format!("/api/teacher/classes/{c8c}/rotate-code"), None),
        // Qua đường lớp của chính A với id bài làm, học sinh, bài giao của lớp B.
        ("GET", format!("/api/teacher/classes/{c9a}/submissions/{sid}"), None),
        ("DELETE", format!("/api/teacher/classes/{c9a}/members/{mid}"), None),
        ("GET", format!("/api/teacher/classes/{c9a}/gradebook?assignment={a8c}"), None),
    ];
    for (method, path, body) in &routes {
        let (status, out) = app.call(method, path, body.clone(), &[("authorization", &a)]).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "A gọi {method} {path}: {out}");
        let text = out.to_string();
        assert!(!text.contains("8C") && !text.contains("Bống"), "lộ tên lớp hay học sinh: {text}");
        let (status, _) = app.call(method, path, body.clone(), &[]).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "không phiên gọi {method} {path}");
        let (status, _) = app.call(method, path, body.clone(), &[("authorization", "Bearer sai")]).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "phiên sai gọi {method} {path}");
    }
    // Lớp không tồn tại trả đúng lời báo như lớp của người khác.
    let (_, other) = app.call("GET", &format!("/api/teacher/classes/{c8c}"), None, &[("authorization", &a)]).await;
    let (_, missing) = app.call("GET", &format!("/api/teacher/classes/{}", Uuid::new_v4()), None, &[("authorization", &a)]).await;
    assert_eq!(other, missing);

    // Lớp của B còn nguyên: học sinh, bài làm, mã lớp, không thêm bài giao.
    let (_, after) = app.call("GET", &format!("/api/teacher/classes/{c8c}"), None, &[("authorization", &b)]).await;
    assert_eq!(after["code"], code8c);
    assert_eq!(after["members"].as_array().unwrap().len(), 1);
    assert_eq!(after["members"][0]["submission_count"], 1);
    assert_eq!(after["assignments"].as_array().unwrap().len(), 1);
    db.drop().await;
}

/// TC-041-2 (task 4.3): lớp tạo bằng khoá cũ được nhận về tài khoản với đủ học sinh và bài làm;
/// khoá dùng lại bị từ chối với cùng lời báo như khoá sai; lớp vẫn thuộc người nhận đầu.
#[tokio::test]
async fn tc_041_2_nhan_lop_cu_bang_khoa_mot_lan() {
    let Some(db) = TestDb::new().await else { return };
    let app = dev_app(db.pool.clone());
    let key = "khoa-giao-vien-cu-9a";
    let old: Uuid = sqlx::query_scalar("INSERT INTO classes (name, code, teacher_key_hash) VALUES ('9A cũ', 'KHQ9AZ', $1) RETURNING id")
        .bind(hash(key))
        .fetch_one(&db.pool)
        .await
        .unwrap();
    let pid: Uuid = passage_id(&app, "thu-dieu").await.parse().unwrap();
    let assignment: Uuid = sqlx::query_scalar("INSERT INTO assignments (class_id, passage_id) VALUES ($1, $2) RETURNING id").bind(old).bind(pid).fetch_one(&db.pool).await.unwrap();
    let meo = join(&app, "khq9az", "Mèo").await;
    join(&app, "KHQ9AZ", "Cún").await;
    submit(&app, &meo, &pid.to_string(), &assignment.to_string()).await;

    let a = login(&app, "Cô Lan").await;
    let b = login(&app, "Thầy Minh").await;
    let (status, wrong) = app.call("POST", "/api/teacher/claim", Some(json!({ "teacher_key": "khoa-sai" })), &[("authorization", &a)]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = app.call("POST", "/api/teacher/claim", Some(json!({ "teacher_key": key })), &[]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "nhận lớp cần phiên giáo viên");

    let (status, claimed) = app.call("POST", "/api/teacher/claim", Some(json!({ "teacher_key": format!(" {key} ") })), &[("authorization", &a)]).await;
    assert_eq!(status, StatusCode::OK, "{claimed}");
    assert_eq!(claimed, json!({ "id": old, "name": "9A cũ", "code": "KHQ9AZ" }));
    let (_, list) = app.call("GET", "/api/teacher/classes", None, &[("authorization", &a)]).await;
    assert_eq!(list, json!([{ "id": old, "name": "9A cũ", "code": "KHQ9AZ", "member_count": 2, "assignment_count": 1, "mine": true }]));
    let (_, book) = app.call("GET", &format!("/api/teacher/classes/{old}/gradebook"), None, &[("authorization", &a)]).await;
    assert_eq!(book["submissions"].as_array().unwrap().len(), 1);
    assert_eq!(book["submissions"][0]["nickname"], "Mèo");
    let hash_left: Option<String> = sqlx::query_scalar("SELECT teacher_key_hash FROM classes WHERE id = $1").bind(old).fetch_one(&db.pool).await.unwrap();
    assert_eq!(hash_left, None, "khoá hết hiệu lực sau khi nhận");

    // Giáo viên khác (và chính A) nhập lại đúng khoá: cùng lời báo như khoá sai.
    for who in [&b, &a] {
        let (status, again) = app.call("POST", "/api/teacher/claim", Some(json!({ "teacher_key": key })), &[("authorization", who)]).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(again, wrong, "khoá đã dùng và khoá sai phải cùng lời báo");
    }
    let (_, list_b) = app.call("GET", "/api/teacher/classes", None, &[("authorization", &b)]).await;
    assert_eq!(list_b, json!([]));
    let owner: Uuid = sqlx::query_scalar("SELECT teacher_id FROM classes WHERE id = $1").bind(old).fetch_one(&db.pool).await.unwrap();
    let lan: Uuid = sqlx::query_scalar("SELECT id FROM teachers WHERE google_sub = 'dev:Cô Lan'").fetch_one(&db.pool).await.unwrap();
    assert_eq!(owner, lan, "lớp vẫn thuộc giáo viên nhận đầu");
    db.drop().await;
}

/// Hai giáo viên nhận cùng một lớp cùng lúc: đúng một người thắng (design D6).
#[tokio::test]
async fn nhan_lop_cung_luc_chi_mot_nguoi_thang() {
    let Some(db) = TestDb::new().await else { return };
    let app = dev_app(db.pool.clone());
    for i in 0..5 {
        let key = format!("khoa-dua-{i}");
        sqlx::query("INSERT INTO classes (name, code, teacher_key_hash) VALUES ($1, $2, $3)")
            .bind(format!("Lớp {i}"))
            .bind(format!("RACE{i}A"))
            .bind(hash(&key))
            .execute(&db.pool)
            .await
            .unwrap();
        let a = login(&app, &format!("A{i}")).await;
        let b = login(&app, &format!("B{i}")).await;
        let body = Some(json!({ "teacher_key": key }));
        let (ha, hb) = ([("authorization", a.as_str())], [("authorization", b.as_str())]);
        let ((sa, _), (sb, _)) = tokio::join!(
            app.call("POST", "/api/teacher/claim", body.clone(), &ha),
            app.call("POST", "/api/teacher/claim", body.clone(), &hb),
        );
        let mut got = [sa, sb];
        got.sort();
        assert_eq!(got, [StatusCode::OK, StatusCode::BAD_REQUEST], "lượt {i}");
    }
    db.drop().await;
}

/// Nhận lớp tối đa 10 lần thử mỗi phút mỗi giáo viên; giáo viên khác không bị ảnh hưởng.
#[tokio::test]
async fn nhan_lop_gioi_han_10_lan_moi_phut() {
    let Some(db) = TestDb::new().await else { return };
    let app = dev_app(db.pool.clone());
    let a = login(&app, "Cô Lan").await;
    let b = login(&app, "Thầy Minh").await;
    for i in 0..10 {
        let (status, _) = app.call("POST", "/api/teacher/claim", Some(json!({ "teacher_key": format!("doan-{i}") })), &[("authorization", &a)]).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "lần {i}");
    }
    let (status, out) = app.call("POST", "/api/teacher/claim", Some(json!({ "teacher_key": "doan-11" })), &[("authorization", &a)]).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{out}");
    let (status, _) = app.call("POST", "/api/teacher/claim", Some(json!({ "teacher_key": "doan" })), &[("authorization", &b)]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    db.drop().await;
}

/// TC-041-3 (task 4.3): khoá giáo viên cũ không còn mở được trang giáo viên nào.
#[tokio::test]
async fn tc_041_3_khoa_cu_khong_mo_trang_giao_vien() {
    let Some(db) = TestDb::new().await else { return };
    let app = dev_app(db.pool.clone());
    let key = "khoa-giao-vien-cu";
    let old: Uuid = sqlx::query_scalar("INSERT INTO classes (name, code, teacher_key_hash) VALUES ('9A', 'KHQ9AZ', $1) RETURNING id")
        .bind(hash(key))
        .fetch_one(&db.pool)
        .await
        .unwrap();
    let old_key = [("x-teacher-key", key)];
    for (method, path) in [
        ("GET", "/api/teacher/gradebook".to_string()),
        ("GET", "/api/teacher/class".to_string()),
        ("POST", "/api/teacher/assignments".to_string()),
        ("GET", format!("/api/teacher/submissions/{}", Uuid::new_v4())),
        ("POST", "/api/classes".to_string()),
        ("GET", format!("/api/teacher/classes/{old}")),
        ("GET", format!("/api/teacher/classes/{old}/gradebook")),
        ("GET", "/api/teacher/classes".to_string()),
    ] {
        let body = (method == "POST").then(|| json!({ "name": "9C", "passage_id": Uuid::new_v4() }));
        let (status, _) = app.call(method, &path, body, &old_key).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "khoá cũ gọi {method} {path}");
    }
    // Có phiên thì đường cũ cũng không mở được gì; lớp cũ chưa nhận không thuộc ai.
    let a = login(&app, "Cô Lan").await;
    let (status, _) = app.call("GET", "/api/teacher/gradebook", None, &[("authorization", &a), ("x-teacher-key", key)]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = app.call("GET", &format!("/api/teacher/classes/{old}/gradebook"), None, &[("authorization", &a), ("x-teacher-key", key)]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(scalar(&db.pool, "SELECT count(*) FROM classes WHERE id = $1 AND teacher_id IS NULL", old).await, 1);
    db.drop().await;
}

/// Task 4.4: đổi mã lớp thì mã cũ không tra, không vào lớp được; học sinh đã vào vẫn thấy bài giao.
/// Tra mã chỉ trả tên lớp.
#[tokio::test]
async fn doi_ma_lop_thi_ma_cu_het_hieu_luc_hoc_sinh_cu_van_vao_duoc() {
    let Some(db) = TestDb::new().await else { return };
    let app = dev_app(db.pool.clone());
    let a = login(&app, "Cô Lan").await;
    let (class, old_code) = create_class(&app, &a, "9A").await;
    let meo = join(&app, &old_code, "Mèo").await;
    assign(&app, &a, &class, "thu-dieu").await;

    let (status, found) = app.call("GET", &format!("/api/classes/lookup?code={}", old_code.to_lowercase()), None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(found, json!({ "name": "9A" }), "tra mã chỉ trả tên lớp");

    let (status, rotated) = app.call("POST", &format!("/api/teacher/classes/{class}/rotate-code"), None, &[("authorization", &a)]).await;
    assert_eq!(status, StatusCode::OK);
    let new_code = rotated["code"].as_str().unwrap().to_string();
    assert_ne!(new_code, old_code);
    assert_eq!(new_code.len(), 6);
    assert!(!new_code.chars().any(|ch| "0O1IL".contains(ch)));

    let (status, _) = app.call("GET", &format!("/api/classes/lookup?code={old_code}"), None, &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = app.call("POST", "/api/join", Some(json!({ "code": old_code, "nickname": "Cún", "parent_consent": true })), &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, me) = app.call("GET", "/api/me", None, &[("x-member-token", &meo)]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["assignments"].as_array().unwrap().len(), 1, "học sinh cũ vẫn thấy bài giao");

    let (_, found) = app.call("GET", &format!("/api/classes/lookup?code={new_code}"), None, &[]).await;
    assert_eq!(found, json!({ "name": "9A" }));
    join(&app, &new_code, "Cún").await;
    let (_, list) = app.call("GET", "/api/teacher/classes", None, &[("authorization", &a)]).await;
    assert_eq!(list[0]["code"], new_code.as_str());
    assert_eq!(list[0]["member_count"], 2);
    db.drop().await;
}

/// Task 4.4: tra mã và vào lớp bằng mã không có quá 30 lần mỗi phút thì bị chặn (429). Lần đúng
/// mã không bị đếm, để cả lớp dùng chung Wi-Fi trường vào cùng lúc được.
#[tokio::test]
async fn tra_ma_lop_gioi_han_30_lan_truot_moi_phut() {
    let Some(db) = TestDb::new().await else { return };
    let app = dev_app(db.pool.clone());
    let a = login(&app, "Cô Lan").await;
    let (_, code) = create_class(&app, &a, "9A").await;
    for i in 0..40 {
        let (status, _) = app.call("GET", &format!("/api/classes/lookup?code={code}"), None, &[]).await;
        assert_eq!(status, StatusCode::OK, "lần đúng mã {i}");
        join(&app, &code, &format!("Em {i}")).await;
    }
    for i in 0..15 {
        let (status, _) = app.call("GET", "/api/classes/lookup?code=ZZZZZZ", None, &[]).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "lần trượt {i}");
        let (status, _) = app.call("POST", "/api/join", Some(json!({ "code": "ZZZZZY", "nickname": "Dò", "parent_consent": true })), &[]).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "lần trượt {i}");
    }
    let (status, out) = app.call("GET", &format!("/api/classes/lookup?code={code}"), None, &[]).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{out}");
    let (status, _) = app.call("POST", "/api/join", Some(json!({ "code": code, "nickname": "Muộn", "parent_consent": true })), &[]).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    db.drop().await;
}

/// TC-043-1 (task 4.5): xoá học sinh "Mai" đã nộp 3 bài. Không còn bản ghi nào của Mai, bảng
/// điểm không còn tên Mai, thẻ cũ trả 401; học sinh khác giữ nguyên. Xoá học sinh lớp khác 404.
#[tokio::test]
async fn tc_043_1_xoa_hoc_sinh_xoa_sach_bai_lam() {
    let Some(db) = TestDb::new().await else { return };
    let app = dev_app(db.pool.clone());
    let a = login(&app, "Cô Lan").await;
    let b = login(&app, "Thầy Minh").await;
    let (class, code) = create_class(&app, &a, "9A").await;
    let (class_b, _) = create_class(&app, &b, "9B").await;
    let mai = join(&app, &code, "Mai").await;
    let ti = join(&app, &code, "Tí").await;
    let mut first = None;
    for slug in ["thu-dieu", "doc-sach-moi-ngay", "banh-troi-nuoc"] {
        let (pid, aid) = assign(&app, &a, &class, slug).await;
        submit(&app, &mai, &pid, &aid).await;
        first.get_or_insert((pid, aid));
    }
    let (pid, aid) = first.unwrap();
    submit(&app, &ti, &pid, &aid).await;

    let (_, detail) = app.call("GET", &format!("/api/teacher/classes/{class}"), None, &[("authorization", &a)]).await;
    let row = detail["members"].as_array().unwrap().iter().find(|m| m["nickname"] == "Mai").unwrap().clone();
    assert_eq!(row["submission_count"], 3, "hộp xác nhận cần số bài sẽ mất");
    let mid: Uuid = row["id"].as_str().unwrap().parse().unwrap();
    let mai_answers = "SELECT count(*) FROM submission_answers sa JOIN submissions s ON s.id = sa.submission_id WHERE s.member_id = $1";
    assert!(scalar(&db.pool, mai_answers, mid).await > 0);

    // Giáo viên khác xoá Mai (qua lớp mình hay lớp của A): 404, không xoá gì.
    for path in [format!("/api/teacher/classes/{class_b}/members/{mid}"), format!("/api/teacher/classes/{class}/members/{mid}")] {
        let (status, _) = app.call("DELETE", &path, None, &[("authorization", &b)]).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
    }
    assert_eq!(scalar(&db.pool, "SELECT count(*) FROM submissions WHERE member_id = $1", mid).await, 3);

    let (status, out) = app.call("DELETE", &format!("/api/teacher/classes/{class}/members/{mid}"), None, &[("authorization", &a)]).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    assert_eq!(out, json!({ "nickname": "Mai", "deleted_submissions": 3 }));

    assert_eq!(scalar(&db.pool, "SELECT count(*) FROM class_members WHERE id = $1", mid).await, 0);
    assert_eq!(scalar(&db.pool, "SELECT count(*) FROM submissions WHERE member_id = $1", mid).await, 0);
    assert_eq!(scalar(&db.pool, mai_answers, mid).await, 0);
    let orphans: i64 = sqlx::query_scalar("SELECT count(*) FROM submission_answers sa WHERE NOT EXISTS (SELECT 1 FROM submissions s WHERE s.id = sa.submission_id)")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(orphans, 0);
    // Mọi bảng tham chiếu học sinh hoặc bài làm phải xoá dây chuyền (design D8), kể cả bảng của change sau.
    let not_cascading: Vec<String> = sqlx::query_scalar(
        "SELECT conrelid::regclass::text || '.' || conname FROM pg_constraint
         WHERE contype = 'f' AND confrelid IN ('class_members'::regclass, 'submissions'::regclass) AND confdeltype <> 'c'",
    )
    .fetch_all(&db.pool)
    .await
    .unwrap();
    assert!(not_cascading.is_empty(), "khoá ngoại không ON DELETE CASCADE: {not_cascading:?}");

    let (_, book) = app.call("GET", &format!("/api/teacher/classes/{class}/gradebook"), None, &[("authorization", &a)]).await;
    assert!(!book.to_string().contains("Mai"), "bảng điểm còn tên Mai: {book}");
    let names: Vec<&str> = book["members"].as_array().unwrap().iter().map(|m| m["nickname"].as_str().unwrap()).collect();
    assert_eq!(names, ["Tí"]);
    assert_eq!(book["submissions"].as_array().unwrap().len(), 1);
    let (_, detail) = app.call("GET", &format!("/api/teacher/classes/{class}"), None, &[("authorization", &a)]).await;
    assert_eq!(detail["members"].as_array().unwrap().len(), 1);
    assert_eq!(detail["assignments"][0]["submitted"].as_i64().unwrap() + detail["assignments"][1]["submitted"].as_i64().unwrap() + detail["assignments"][2]["submitted"].as_i64().unwrap(), 1);

    // Thiết bị của Mai gọi lại trang lớp bằng thẻ cũ: 401. Tí vẫn vào được.
    let (status, _) = app.call("GET", "/api/me", None, &[("x-member-token", &mai)]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = app.call("GET", "/api/me", None, &[("x-member-token", &ti)]).await;
    assert_eq!(status, StatusCode::OK);

    // Xoá lần nữa: không còn học sinh đó.
    let (status, _) = app.call("DELETE", &format!("/api/teacher/classes/{class}/members/{mid}"), None, &[("authorization", &a)]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Mai vào lại bằng cùng biệt danh được (biệt danh đã giải phóng), bắt đầu không có bài nào.
    let again = join(&app, &code, "Mai").await;
    let (_, me) = app.call("GET", "/api/me", None, &[("x-member-token", &again)]).await;
    assert!(me["assignments"].as_array().unwrap().iter().all(|x| x["best_score"].is_null()));
    db.drop().await;
}

/// Task 4.6: học sinh vào lớp và làm bài giao không cần phiên giáo viên hay đăng nhập nào, kể cả
/// khi máy chủ chưa bật đăng nhập giáo viên.
#[tokio::test]
async fn hoc_sinh_vao_lop_va_lam_bai_khong_can_dang_nhap() {
    let Some(db) = TestDb::new().await else { return };
    let teacher: Uuid = sqlx::query_scalar("INSERT INTO teachers (google_sub, email) VALUES ('dev:co-lan', 'co-lan') RETURNING id").fetch_one(&db.pool).await.unwrap();
    let class: Uuid = sqlx::query_scalar("INSERT INTO classes (name, code, teacher_id) VALUES ('9A', 'HSV9AB', $1) RETURNING id").bind(teacher).fetch_one(&db.pool).await.unwrap();
    let app = App(router(AppState::new(db.pool.clone(), None)));
    let pid: Uuid = passage_id(&app, "thu-dieu").await.parse().unwrap();
    let assignment: Uuid = sqlx::query_scalar("INSERT INTO assignments (class_id, passage_id) VALUES ($1, $2) RETURNING id").bind(class).bind(pid).fetch_one(&db.pool).await.unwrap();

    let (status, found) = app.call("GET", "/api/classes/lookup?code=hsv9ab", None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(found, json!({ "name": "9A" }));
    let member = join(&app, "hsv9ab", "Mèo").await;
    let (status, me) = app.call("GET", "/api/me", None, &[("x-member-token", &member)]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["assignments"][0]["id"], assignment.to_string());
    submit(&app, &member, &pid.to_string(), &assignment.to_string()).await;
    let (_, me) = app.call("GET", "/api/me", None, &[("x-member-token", &member)]).await;
    assert!(me["assignments"][0]["best_score"].is_number(), "{me}");
    assert_eq!(scalar(&db.pool, "SELECT count(*) FROM submissions WHERE assignment_id = $1", assignment).await, 1);
    db.drop().await;
}

/// Quản trị (`READCLUE_ADMIN_EMAILS`): thấy và mở được lớp của mọi giáo viên, duyệt câu hỏi bằng
/// phiên đăng nhập không cần khoá duyệt. Giáo viên thường vẫn chỉ thấy lớp mình, không duyệt được.
#[tokio::test]
async fn quan_tri_thay_moi_lop_va_duyet_cau_hoi_bang_phien() {
    let Some(db) = TestDb::new().await else { return };
    std::env::set_var("READCLUE_ADMIN_EMAILS", "khac@truong.vn, Quan Tri Thu");
    let app = dev_app(db.pool.clone());

    let (status, out) = app.call("POST", "/api/auth/login", Some(json!({ "subject": "Quan Tri Thu" })), &[]).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    assert_eq!(out["teacher"]["is_admin"], true);
    let admin = format!("Bearer {}", out["token"].as_str().unwrap());
    let lan = login(&app, "Cô Lan").await;
    let (_, me) = app.call("GET", "/api/auth/me", None, &[("authorization", &lan)]).await;
    assert_eq!(me["is_admin"], false);

    let (lan_class, _) = create_class(&app, &lan, "6A").await;
    let (admin_class, _) = create_class(&app, &admin, "Lớp thử").await;

    let (_, list) = app.call("GET", "/api/teacher/classes", None, &[("authorization", &admin)]).await;
    let list = list.as_array().unwrap();
    assert_eq!(list[0]["id"], admin_class.as_str(), "lớp của mình đứng đầu");
    assert_eq!(list[0]["mine"], true);
    let other = list.iter().find(|c| c["id"] == lan_class.as_str()).expect("quản trị thấy lớp của cô Lan");
    assert_eq!(other["mine"], false);
    let (status, _) = app.call("GET", &format!("/api/teacher/classes/{lan_class}"), None, &[("authorization", &admin)]).await;
    assert_eq!(status, StatusCode::OK);

    let (_, list) = app.call("GET", "/api/teacher/classes", None, &[("authorization", &lan)]).await;
    assert!(list.as_array().unwrap().iter().all(|c| c["id"] != admin_class.as_str()));
    let (status, _) = app.call("GET", &format!("/api/teacher/classes/{admin_class}"), None, &[("authorization", &lan)]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, out) = app.call("GET", "/api/review/questions?status=approved", None, &[("authorization", &admin)]).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let (status, _) = app.call("GET", "/api/review/questions", None, &[("authorization", &lan)]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    db.drop().await;
}
