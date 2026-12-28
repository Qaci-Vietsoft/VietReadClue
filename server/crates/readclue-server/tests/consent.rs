//! Đồng ý của phụ huynh, yêu cầu xoá và xoá tài khoản giáo viên (T29, change `prepare-pilot`).

mod support;

use std::sync::Arc;

use axum::http::StatusCode;
use readclue_server::auth::TeacherAuth;
use readclue_server::consent::{purge_expired, Consent, Policy};
use readclue_server::{router, AppState};
use serde_json::{json, Value};
use support::{App, TestDb};

fn s(v: &Value) -> String {
    v.as_str().unwrap_or_else(|| panic!("không phải chuỗi: {v}")).to_string()
}

fn consent(approved: Option<&str>) -> Consent {
    Consent { enforce: true, policy: approved.map(|d| Policy { version: "2027-01-v1".into(), approved_on: d.parse().unwrap() }) }
}

struct Ctx {
    app: App,
    db: TestDb,
    bearer: String,
    class: String,
    code: String,
    passage: String,
    assignment: String,
}

impl Ctx {
    async fn new(policy: Consent) -> Option<Self> {
        let db = TestDb::new().await?;
        let app = App(router(AppState::new(db.pool.clone(), None).with_auth(Some(Arc::new(TeacherAuth::Dev))).with_consent(policy)));
        let (_, out) = app.call("POST", "/api/auth/login", Some(json!({ "subject": "Cô Lan" })), &[]).await;
        let bearer = format!("Bearer {}", s(&out["token"]));
        let auth = [("authorization", bearer.as_str())];
        let (_, c) = app.call("POST", "/api/teacher/classes", Some(json!({ "name": "9A" })), &auth).await;
        let (_, list) = app.call("GET", "/api/passages", None, &[]).await;
        let passage = s(&list[0]["id"]);
        let (class, code) = (s(&c["id"]), s(&c["code"]));
        let (_, a) = app.call("POST", &format!("/api/teacher/classes/{class}/assignments"), Some(json!({ "passage_id": passage })), &auth).await;
        Some(Self { assignment: s(&a["id"]), app, db, bearer, class, code, passage })
    }

    /// Vào lớp; trả (thẻ, id thành viên).
    async fn join(&self, nickname: &str) -> (String, String) {
        let (_, j) = self.app.call("POST", "/api/join", Some(json!({ "code": self.code, "nickname": nickname, "parent_consent": true })), &[]).await;
        let (_, d) = self.teacher("GET", "", None).await;
        let id = d["members"].as_array().unwrap().iter().find(|m| m["nickname"] == nickname).unwrap();
        (s(&j["member_token"]), s(&id["id"]))
    }

    async fn teacher(&self, method: &str, rest: &str, body: Option<Value>) -> (StatusCode, Value) {
        self.app.call(method, &format!("/api/teacher/classes/{}{rest}", self.class), body, &[("authorization", &self.bearer)]).await
    }

    async fn confirm(&self, id: &str) -> (StatusCode, Value) {
        self.teacher("POST", &format!("/members/{id}/consent"), Some(json!({ "form_kind": "giay", "report_channel": "zalo" }))).await
    }

    async fn submit(&self, token: &str) -> Value {
        let (_, p) = self.app.call("GET", &format!("/api/passages/{}", self.passage), None, &[]).await;
        let answers = json!([{ "question_id": p["questions"][0]["id"], "choice": 0, "text": "a" }]);
        let (status, out) =
            self.app.call("POST", &format!("/api/passages/{}/grade", self.passage), Some(json!({ "answers": answers, "assignment_id": self.assignment })), &[("x-member-token", token)]).await;
        assert_eq!(status, StatusCode::OK, "{out}");
        out
    }

    async fn count(&self, sql: &str) -> i64 {
        sqlx::query_scalar(sql).fetch_one(&self.db.pool).await.unwrap()
    }
}

#[tokio::test]
async fn cho_xac_nhan_thi_cham_nhung_khong_luu() {
    let Some(c) = Ctx::new(consent(Some("2027-01-05"))).await else { return };
    let (token, id) = c.join("Mây").await;
    let out = c.submit(&token).await;
    assert_eq!((&out["stored"], &out["reason"]), (&json!(false), &json!("cho_xac_nhan")));
    assert!(out["results"].is_array() && out["lan_lam"].is_string());
    assert_eq!(c.count("SELECT count(*) FROM submissions").await, 0);
    let (_, me) = c.app.call("GET", "/api/me", None, &[("x-member-token", &token)]).await;
    assert_eq!(me["cho_xac_nhan"], true);
    assert!(me["han_xac_nhan"].is_string());

    let (status, done) = c.confirm(&id).await;
    assert_eq!(status, StatusCode::OK, "{done}");
    assert_eq!((&done["policy_version"], &done["report_channel"]), (&json!("2027-01-v1"), &json!("zalo")));
    let out = c.submit(&token).await;
    assert!(out.get("stored").is_none());
    assert_eq!(c.count("SELECT count(*) FROM submissions").await, 1);
    c.join("Gió").await;
    let (_, d) = c.teacher("GET", "", None).await;
    assert_eq!((&d["dong_y"]["da_xac_nhan"], &d["dong_y"]["tong"], &d["dong_y"]["bat_buoc"]), (&json!(1), &json!(2), &json!(true)));

    // Hồ sơ không có cột nào chứa tên hay liên lạc của phụ huynh.
    let cols: Vec<String> = sqlx::query_scalar("SELECT column_name::text FROM information_schema.columns WHERE table_name = 'consent_records' ORDER BY 1").fetch_all(&c.db.pool).await.unwrap();
    assert_eq!(cols, ["confirmed_at", "confirmed_by", "form_kind", "member_id", "policy_version", "report_channel"]);
    c.db.drop().await;
}

#[tokio::test]
async fn chua_co_chinh_sach_thi_khong_xac_nhan_duoc() {
    let Some(c) = Ctx::new(consent(None)).await else { return };
    let (_, id) = c.join("Mây").await;
    let (status, out) = c.confirm(&id).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(out.to_string().contains("chính sách quyền riêng tư chưa được duyệt"), "{out}");
    let (_, p) = c.app.call("GET", "/api/policy", None, &[]).await;
    assert_eq!(p, json!({ "version": null, "approved_on": null }));
    c.db.drop().await;
}

#[tokio::test]
async fn cho_qua_han_bi_xoa_em_co_bai_thi_giu() {
    let Some(c) = Ctx::new(consent(Some("2020-01-01"))).await else { return };
    let (_, old) = c.join("Quá hạn").await;
    let (_, _new) = c.join("Mới vào").await;
    let (token, ok) = c.join("Đã xác nhận").await;
    c.confirm(&ok).await;
    c.submit(&token).await;
    sqlx::query("UPDATE class_members SET consent_due_at = now() - interval '1 day' WHERE nickname <> 'Mới vào'").execute(&c.db.pool).await.unwrap();
    // Chính sách mới duyệt hôm nay hoặc chưa duyệt: chưa xoá ai.
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
    assert_eq!(purge_expired(&c.db.pool, &consent(Some(&today))).await.unwrap(), 0);
    assert_eq!(purge_expired(&c.db.pool, &consent(None)).await.unwrap(), 0);
    // Lớp có từ trước khi bật cổng: em có bài mà chưa có hồ sơ không bị tự xoá.
    sqlx::query("DELETE FROM consent_records").execute(&c.db.pool).await.unwrap();
    assert_eq!(purge_expired(&c.db.pool, &consent(Some("2020-01-01"))).await.unwrap(), 1);
    let left: Vec<String> = sqlx::query_scalar("SELECT nickname FROM class_members ORDER BY nickname").fetch_all(&c.db.pool).await.unwrap();
    assert_eq!(left.len(), 2, "{left:?} (đã xoá {old})");
    assert!(!left.contains(&"Quá hạn".to_string()));
    assert_eq!(c.count("SELECT count(*) FROM deletion_log WHERE kind = 'het_han_cho'").await, 1);
    c.db.drop().await;
}

#[tokio::test]
async fn yeu_cau_xoa_khong_tu_xoa_va_giao_vien_xu_ly() {
    let Some(c) = Ctx::new(consent(Some("2027-01-05"))).await else { return };
    let (token, id) = c.join("Mây").await;
    c.confirm(&id).await;
    c.submit(&token).await;
    for nickname in ["mây", "Không có"] {
        let (status, out) = c.app.call("POST", "/api/deletion-requests", Some(json!({ "code": c.code, "nickname": nickname })), &[]).await;
        assert_eq!((status, out), (StatusCode::OK, json!({ "ok": true })), "không lộ biệt danh có hay không");
    }
    assert_eq!(c.count("SELECT count(*) FROM submissions").await, 1);
    let (_, d) = c.teacher("GET", "", None).await;
    let list = d["dong_y"]["yeu_cau_xoa"].as_array().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["member_id"], json!(id));

    let (status, out) = c.teacher("DELETE", &format!("/members/{id}?rut_dong_y=true"), None).await;
    assert_eq!((status, &out["deleted_submissions"]), (StatusCode::OK, &json!(1)));
    for t in ["submissions", "consent_records", "deletion_requests", "class_members"] {
        assert_eq!(c.count(&format!("SELECT count(*) FROM {t}")).await, 0, "{t}");
    }
    assert_eq!(c.count("SELECT count(*) FROM deletion_log WHERE kind = 'rut_dong_y'").await, 1);
    let log: Value = sqlx::query_scalar("SELECT to_jsonb(l) FROM deletion_log l").fetch_one(&c.db.pool).await.unwrap();
    assert!(!log.to_string().contains("Mây"));
    c.db.drop().await;
}

#[tokio::test]
async fn xoa_tai_khoan_giao_vien_xoa_moi_lop() {
    let Some(c) = Ctx::new(consent(Some("2027-01-05"))).await else { return };
    let (token, id) = c.join("Mây").await;
    c.confirm(&id).await;
    c.submit(&token).await;
    let auth = [("authorization", c.bearer.as_str())];
    let body = json!({ "title": "Bài riêng", "genre": "truyen", "grade": 8, "body": "Sáng nay trời mưa. Lan mang ô đến trường. Bạn che chung với em nhỏ. Hai chị em cùng cười. Mưa tạnh lúc nào không hay. ".repeat(4), "confirm_rights": true });
    let (status, p) = c.app.call("POST", "/api/teacher/passages", Some(body), &auth).await;
    assert_eq!(status, StatusCode::OK, "{p}");
    let (_, f) = c.app.call("GET", "/api/teacher/account", None, &auth).await;
    assert_eq!(f, json!({ "so_lop": 1, "so_hoc_sinh": 1 }));
    let (status, _) = c.app.call("DELETE", "/api/teacher/account", Some(json!({ "so_lop": 1, "so_hoc_sinh": 0 })), &auth).await;
    assert_eq!(status, StatusCode::CONFLICT, "con số đã xem phải còn đúng");
    let (status, _) = c.app.call("DELETE", "/api/teacher/account", Some(f), &auth).await;
    assert_eq!(status, StatusCode::OK);
    for t in ["teachers", "teacher_sessions", "classes", "class_members", "submissions", "consent_records"] {
        assert_eq!(c.count(&format!("SELECT count(*) FROM {t}")).await, 0, "{t}");
    }
    assert_eq!(c.count("SELECT count(*) FROM passages WHERE owner_teacher_id IS NOT NULL").await, 0);
    let (status, _) = c.app.call("GET", "/api/teacher/classes", None, &auth).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    c.db.drop().await;
}
