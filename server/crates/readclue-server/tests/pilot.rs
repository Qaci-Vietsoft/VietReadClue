//! Báo cáo phụ huynh (T30) và lớp thử nghiệm (T29): báo cáo, ghi danh, chia nhóm, sự kiện, giá, kết thúc.

mod support;

use std::sync::Arc;

use axum::http::StatusCode;
use rand::rngs::StdRng;
use rand::SeedableRng;
use readclue_server::auth::TeacherAuth;
use readclue_server::consent::{Consent, Policy};
use readclue_server::exam::{upsert_exam, upsert_template, ExamFile, ExamTemplate};
use readclue_server::{pilot, router, AppState};
use serde_json::{json, Value};
use support::{App, TestDb};
use uuid::Uuid;

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/../../../content/exams/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}
fn s(v: &Value) -> String {
    v.as_str().unwrap_or_else(|| panic!("không phải chuỗi: {v}")).to_string()
}

const KEY: &str = "khoa-van-hanh-thu";

struct Ctx {
    app: App,
    db: TestDb,
    bearer: String,
    class: String,
    code: String,
    exams: [Uuid; 2],
}

impl Ctx {
    async fn new() -> Option<Self> {
        let db = TestDb::new().await?;
        upsert_template(&db.pool, &ExamTemplate::parse(&read("templates/ha-noi-2026.json")).unwrap()).await.unwrap();
        let mut exams = Vec::new();
        for f in ["ha-noi-2026-de-03.json", "ha-noi-2026-de-04.json"] {
            let file: ExamFile = serde_json::from_str(&read(f)).unwrap();
            exams.push(upsert_exam(&db.pool, &file, false).await.unwrap());
        }
        sqlx::query("UPDATE questions SET status = 'approved' WHERE exam_id IS NOT NULL").execute(&db.pool).await.unwrap();
        let consent = Consent { enforce: true, policy: Some(Policy { version: "v1".into(), approved_on: "2027-01-05".parse().unwrap() }) };
        let state = AppState::new(db.pool.clone(), None).with_auth(Some(Arc::new(TeacherAuth::Dev))).with_consent(consent).with_pilot_key(Some(KEY.into()));
        let app = App(router(state));
        let (_, out) = app.call("POST", "/api/auth/login", Some(json!({ "subject": "Cô Lan" })), &[]).await;
        let bearer = format!("Bearer {}", s(&out["token"]));
        let (_, c) = app.call("POST", "/api/teacher/classes", Some(json!({ "name": "9A" })), &[("authorization", &bearer)]).await;
        Some(Self { app, db, bearer, class: s(&c["id"]), code: s(&c["code"]), exams: [exams[0], exams[1]] })
    }

    async fn teacher(&self, method: &str, rest: &str, body: Option<Value>) -> (StatusCode, Value) {
        self.app.call(method, &format!("/api/teacher/classes/{}{rest}", self.class), body, &[("authorization", &self.bearer)]).await
    }

    /// Vào lớp, xác nhận phiếu với kênh `channel` (rỗng = để chờ). Trả (thẻ, id).
    async fn join(&self, nickname: &str, channel: &str) -> (String, Uuid) {
        let (_, j) = self.app.call("POST", "/api/join", Some(json!({ "code": self.code, "nickname": nickname, "parent_consent": true })), &[]).await;
        let id: Uuid = sqlx::query_scalar("SELECT id FROM class_members WHERE nickname = $1").bind(nickname).fetch_one(&self.db.pool).await.unwrap();
        if !channel.is_empty() {
            let (status, out) = self.teacher("POST", &format!("/members/{id}/consent"), Some(json!({ "form_kind": "giay", "report_channel": channel }))).await;
            assert_eq!(status, StatusCode::OK, "{out}");
        }
        (s(&j["member_token"]), id)
    }

    async fn member(&self, method: &str, path: &str, body: Option<Value>, token: &str) -> (StatusCode, Value) {
        self.app.call(method, path, body, &[("x-member-token", token)]).await
    }

    /// Nộp đề: câu có trong `full` trả lời đủ từ khoá, câu khác bỏ trống.
    async fn submit_exam(&self, exam: Uuid, assignment: &str, token: &str, full: &[i16]) -> (StatusCode, Value) {
        let rows: Vec<(Uuid, i16, Value)> = sqlx::query_as("SELECT id, exam_part, rubric FROM questions WHERE exam_id = $1").bind(exam).fetch_all(&self.db.pool).await.unwrap();
        let answers: Vec<Value> = rows
            .iter()
            .filter(|r| full.contains(&r.1))
            .map(|(id, _, r)| json!({ "question_id": id, "text": r.as_array().unwrap().iter().flat_map(|p| p["tu_khoa"].as_array().unwrap()).map(s).collect::<Vec<_>>().join(". ") }))
            .collect();
        self.member("POST", &format!("/api/exams/{exam}/submit"), Some(json!({ "answers": answers, "assignment_id": assignment })), token).await
    }

    async fn count(&self, sql: &str) -> i64 {
        sqlx::query_scalar(sql).fetch_one(&self.db.pool).await.unwrap()
    }

    async fn stats(&self) -> Value {
        let (status, out) = self.app.call("GET", &format!("/api/pilot/stats?class={}", self.code), None, &[("x-pilot-key", KEY)]).await;
        assert_eq!(status, StatusCode::OK, "{out}");
        out["lop"][0].clone()
    }
}

#[tokio::test]
async fn bao_cao_nhap_kiem_chot_gui_va_xoa() {
    let Some(c) = Ctx::new().await else { return };
    let (may, may_id) = c.join("Mây", "zalo").await;
    let (gio, _) = c.join("Gió", "khong").await;
    let (_, a) = c.teacher("POST", "/exam-assignments", Some(json!({ "exam_id": c.exams[0] }))).await;
    let aid = s(&a["id"]);
    let path = format!("/members/{may_id}/report");

    // Chưa có bài: nói rõ thiếu, tổng câu 0, không lẫn bài của bạn.
    c.submit_exam(c.exams[0], &aid, &gio, &[1, 2, 3, 4, 5]).await;
    let (status, r) = c.teacher("GET", &path, None).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert!(s(&r["draft"]["diem"]).contains("chưa đủ bài để nhận xét") && s(&r["draft"]["ky_nang"]).contains("chưa đủ bài để nhận xét"));
    assert_eq!(r["draft"]["tong_cau"], 0);
    assert!(!r.to_string().contains("Gió"));

    let (_, sub) = c.submit_exam(c.exams[0], &aid, &may, &[1]).await;
    let sid = s(&sub["submission_id"]);
    let (_, r) = c.teacher("GET", &path, None).await;
    assert!(s(&r["draft"]["diem"]).contains("0,5/4 ở lần làm đầu"), "{r}");
    assert_eq!((&r["draft"]["tong_cau"], &r["can_review"]), (&json!(5), &json!(false)));
    let pending = r["pending_items"].as_i64().unwrap();
    assert!(pending > 0);
    let week = r["week"].clone();
    let (status, out) = c.teacher("POST", &format!("{path}/review"), Some(json!({ "week": week }))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(out.to_string().contains(&format!("còn {pending} ý")), "{out}");

    c.teacher("POST", &format!("/submissions/{sid}/reviewed"), None).await;
    let (status, saved) = c.teacher("POST", &format!("{path}/review"), Some(json!({ "week": week }))).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let rid = s(&saved["id"]);
    let (_, r) = c.teacher("GET", &path, None).await;
    assert_eq!((&r["has_new_data"], &r["channel"], &r["offer_code"]), (&json!(false), &json!("zalo"), &Value::Null));
    let frozen = r["versions"][0]["content"].clone();
    assert_eq!(frozen["text"], r["draft"]["text"]);

    // Sửa phán định sau khi chốt: bản chốt giữ nguyên, có lời nhắc số liệu mới.
    let (_, d) = c.teacher("GET", &format!("/submissions/{sid}"), None).await;
    let q = &d["answers"][0];
    c.teacher("PUT", &format!("/submissions/{sid}/items"), Some(json!({ "question_id": q["question_id"], "attempt": 1, "item_index": 0, "dat": false }))).await;
    let (_, r) = c.teacher("GET", &path, None).await;
    assert_eq!((&r["has_new_data"], &r["versions"][0]["content"]), (&json!(true), &frozen));
    assert_ne!(r["draft"]["diem"], frozen["diem"]);

    let (status, out) = c.teacher("POST", &format!("/reports/{rid}/sent"), Some(json!({}))).await;
    assert_eq!((status, &out["sent_channel"]), (StatusCode::OK, &json!("zalo")));

    // Giáo viên khác: 404. Phụ huynh chọn không nhận: khoá gửi.
    let (_, o) = c.app.call("POST", "/api/auth/login", Some(json!({ "subject": "Thầy Minh" })), &[]).await;
    let other = format!("Bearer {}", s(&o["token"]));
    let (status, _) = c.app.call("GET", &format!("/api/teacher/classes/{}{path}", c.class), None, &[("authorization", &other)]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let gid: Uuid = sqlx::query_scalar("SELECT id FROM class_members WHERE nickname = 'Gió'").fetch_one(&c.db.pool).await.unwrap();
    let (_, r) = c.teacher("GET", &format!("/members/{gid}/report"), None).await;
    assert_eq!(r["send_block_reason"], "Phụ huynh chọn không nhận báo cáo.");

    c.teacher("DELETE", &format!("/members/{may_id}"), None).await;
    assert_eq!(c.count("SELECT count(*) FROM parent_reports").await, 0);
    c.db.drop().await;
}

#[tokio::test]
async fn bao_cao_ky_nang_yeu_va_viec_tuan_toi() {
    let Some(c) = Ctx::new().await else { return };
    let (may, id) = c.join("Mây", "zalo").await;
    // Làm trống mọi câu của các bài cùng một thể loại cho tới khi có ô đủ 3 câu.
    let (_, list) = c.app.call("GET", "/api/passages", None, &[]).await;
    let poems: Vec<&Value> = list.as_array().unwrap().iter().filter(|p| p["genre"] == "tho").collect();
    for p in &poems[..3] {
        let (_, d) = c.app.call("GET", &format!("/api/passages/{}", s(&p["id"])), None, &[]).await;
        let answers: Vec<Value> = d["questions"].as_array().unwrap().iter().map(|q| json!({ "question_id": q["id"], "text": "" })).collect();
        let (status, _) = c.member("POST", &format!("/api/passages/{}/grade", s(&p["id"])), Some(json!({ "answers": answers })), &may).await;
        assert_eq!(status, StatusCode::OK);
    }
    let path = format!("/members/{id}/report");
    let (_, r) = c.teacher("GET", &path, None).await;
    assert!(s(&r["draft"]["ky_nang"]).contains("trong thơ"), "{}", r["draft"]);
    assert!(s(&r["draft"]["diem"]).contains("chưa đủ bài để nhận xét"));
    let done: Vec<String> = poems[..3].iter().map(|p| s(&p["id"])).collect();
    let options = r["options"].as_array().unwrap();
    assert!(!options.is_empty() && options.iter().all(|o| !done.contains(&s(&o["id"]))));
    // Bài đã giao lên đầu; giáo viên đổi được sang bài khác trong danh sách.
    let last = options.last().unwrap()["id"].clone();
    c.teacher("POST", "/assignments", Some(json!({ "passage_id": last }))).await;
    let (_, r2) = c.teacher("GET", &path, None).await;
    assert_eq!((&r2["draft"]["next_passage_id"], &r2["options"][0]["da_giao"]), (&last, &json!(true)));
    assert!(s(&r2["draft"]["viec"]).contains("thầy cô đã giao"));
    let other = &options[0]["id"];
    let (_, r3) = c.teacher("GET", &format!("{path}?next={}", s(other)), None).await;
    assert_eq!(&r3["draft"]["next_passage_id"], other);
    let (status, _) = c.teacher("GET", &format!("{path}?next={}", done[0]), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    c.db.drop().await;
}

#[tokio::test]
async fn thu_nghiem_tu_ghi_danh_den_ket_thuc() {
    let Some(c) = Ctx::new().await else { return };
    let mut rng = StdRng::seed_from_u64(7);
    let mut kids = Vec::new();
    for i in 0..6 {
        kids.push(c.join(&format!("Em {i}"), "zalo").await);
    }
    let (_, waiting) = c.join("Chờ", "").await;
    let day1 = pilot::today();
    let [a, b] = c.exams;
    let err = pilot::enroll(&c.db.pool, &c.code, day1, a, b, &mut rng).await.unwrap_err();
    assert!(err.to_string().contains("còn 1 học sinh chưa có hồ sơ đồng ý"), "{err}");
    c.teacher("DELETE", &format!("/members/{waiting}"), None).await;
    assert_eq!(pilot::enroll(&c.db.pool, &c.code, day1, a, b, &mut rng).await.unwrap(), 6);
    assert_eq!(c.count("SELECT count(*) FROM pilot_members WHERE exam_order = 'AB'").await, 3);
    let (_, list) = c.app.call("GET", "/api/exams", None, &[]).await;
    assert_eq!(list.as_array().unwrap().len(), 0, "đề thử nghiệm không hiện ở danh sách chung");

    // Mỗi em thấy đề trước của mình, đề sau chưa mở và không nộp được.
    let mut first = Vec::new();
    for (i, (token, _)) in kids.iter().enumerate() {
        let (_, me) = c.member("GET", "/api/me", None, token).await;
        assert_eq!(me["assignments"], json!([]));
        let (now, later) = (&me["pilot"]["de_truoc"], &me["pilot"]["de_sau"]);
        assert_eq!((&now["dang_mo"], &later["dang_mo"]), (&json!(true), &json!(false)));
        let part = |v: &Value| (Uuid::parse_str(&s(&v["assignment"]["exam_id"])).unwrap(), s(&v["assignment"]["id"]));
        let ((e1, a1), (e2, a2)) = (part(now), part(later));
        let (status, _) = c.submit_exam(e2, &a2, token, &[]).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        let all = [1, 2, 3, 4, 5];
        let (status, out) = c.submit_exam(e1, &a1, token, &all[..i % 5]).await;
        assert_eq!(status, StatusCode::OK, "{out}");
        first.push((e2, a2));
    }
    // Vào sau khi ghi danh: nhận mã giả; ngày 1 chưa qua nên không tính muộn.
    c.join("Vào thêm", "giay").await;
    assert_eq!(c.count("SELECT count(*) FROM pilot_members WHERE NOT late").await, 7);
    sqlx::query("UPDATE pilot_members SET late = true WHERE member_id = (SELECT id FROM class_members WHERE nickname = 'Vào thêm')").execute(&c.db.pool).await.unwrap();

    assert_eq!(pilot::group(&c.db.pool, &c.code, &mut rng).await.unwrap(), (3, 3));
    assert!(pilot::group(&c.db.pool, &c.code, &mut rng).await.is_err(), "chỉ chia một lần");
    let (_, list) = c.app.call("GET", "/api/passages", None, &[]).await;
    c.teacher("POST", "/assignments", Some(json!({ "passage_id": list[0]["id"] }))).await;
    let mut seen = (0, 0);
    for (token, _) in &kids {
        let (_, me) = c.member("GET", "/api/me", None, token).await;
        match (me["pilot"]["nhom"].as_str().unwrap(), me["assignments"].as_array().unwrap().len()) {
            ("gv_giao", 1) => seen.0 += 1,
            ("tu_chon", 0) => seen.1 += 1,
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(seen, (3, 3));

    // Tự luyện trên máy: có sự kiện, không có bài làm. Em ngoài lớp thử nghiệm và loại lạ thì không.
    let before = c.count("SELECT count(*) FROM submissions").await;
    let (status, _) = c.member("POST", "/api/pilot/events", Some(json!({ "kind": "nop_bai_luyen" })), &kids[0].0).await;
    assert_eq!(status, StatusCode::OK);
    c.member("POST", "/api/pilot/events", Some(json!({ "kind": "nop_bai_luyen" })), &kids[0].0).await;
    let (status, _) = c.member("POST", "/api/pilot/events", Some(json!({ "kind": "nop_de_truoc" })), &kids[0].0).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(c.count("SELECT count(*) FROM submissions").await, before);

    // Lùi 6 ngày: sự kiện luyện vừa ghi rơi đúng ngày 7, sự kiện đề trước về ngày 1.
    sqlx::query("UPDATE pilot_classes SET day1 = day1 - 6").execute(&c.db.pool).await.unwrap();
    sqlx::query("UPDATE events SET at = at - interval '6 days' WHERE kind = 'nop_de_truoc'").execute(&c.db.pool).await.unwrap();
    let st = c.stats().await;
    assert_eq!((&st["ngay7"]["chung"]["tu"], &st["ngay7"]["chung"]["mau"], &st["ngay7"]["bat_dau_muon"]), (&json!(1), &json!(6), &json!(1)), "nộp lặp tính một em: {st}");
    assert_eq!(st["e1"]["can_do_lai"], true);

    // Ngày 14: 4 em làm đề sau, 2 em bỏ.
    sqlx::query("UPDATE pilot_classes SET day1 = day1 - 7").execute(&c.db.pool).await.unwrap();
    for (i, (e, a)) in first.iter().enumerate().take(4) {
        let (status, out) = c.submit_exam(*e, a, &kids[i].0, &[1, 2, 3, 4, 5]).await;
        assert_eq!(status, StatusCode::OK, "{out}");
    }
    let st = c.stats().await;
    assert_eq!((&st["truoc_sau"]["du_hai_de"], &st["truoc_sau"]["bo_do"]), (&json!(4), &json!(2)));
    assert!(st["truoc_sau"]["sau"].as_f64() > st["truoc_sau"]["truoc"].as_f64());

    // Mốc tuần 0 và điều chỉnh phút của giáo viên.
    let auth = [("authorization", c.bearer.as_str())];
    let base = json!({ "prep_min": 60, "grading_min": 60, "class_size": 7, "essay_questions": 5 });
    let (status, _) = c.app.call("PUT", "/api/teacher/pilot/baseline", Some(base), &auth).await;
    assert_eq!(status, StatusCode::OK);
    let aid = s(&json!(c.exams[0]));
    let asg: Uuid = sqlx::query_scalar("SELECT id FROM assignments WHERE exam_id = $1").bind(Uuid::parse_str(&aid).unwrap()).fetch_one(&c.db.pool).await.unwrap();
    sqlx::query("UPDATE assignments SET reviewed_at = (SELECT min(created_at) + interval '88 minutes' FROM submissions WHERE assignment_id = $1) WHERE id = $1").bind(asg).execute(&c.db.pool).await.unwrap();
    let (status, _) = c.teacher("PUT", &format!("/assignments/{asg}/time-adjust"), Some(json!({ "wait_min": 20, "outside_min": 10 }))).await;
    assert_eq!(status, StatusCode::OK);
    let e1 = c.stats().await["e1"].clone();
    assert_eq!((&e1["phut_cu"], &e1["phut_moi"]), (&json!(120), &json!(78)), "{e1}");
    assert!((e1["tiet_kiem"].as_f64().unwrap() - 0.35).abs() < 1e-9);

    // Giá: mở giai đoạn, chốt báo cáo, gửi; hai hộ trả lời, một hộ muộn, một hộ gửi lỗi.
    pilot::open_price(&c.db.pool, &c.code).await.unwrap();
    let mut codes = Vec::new();
    for (_, id) in &kids {
        let sub: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM submissions WHERE member_id = $1").bind(id).fetch_all(&c.db.pool).await.unwrap();
        for sid in sub {
            c.teacher("POST", &format!("/submissions/{sid}/reviewed"), None).await;
        }
        let (_, r) = c.teacher("GET", &format!("/members/{id}/report"), None).await;
        let (status, saved) = c.teacher("POST", &format!("/members/{id}/report/review"), Some(json!({ "week": r["week"] }))).await;
        assert_eq!(status, StatusCode::OK, "{saved}");
        codes.push((s(&r["offer_code"]), s(&saved["id"])));
    }
    assert_eq!(c.count("SELECT count(*) FROM price_offers").await, 6);
    for (i, (_, rid)) in codes.iter().enumerate() {
        let (status, _) = c.teacher("POST", &format!("/reports/{rid}/sent"), Some(json!({ "loi": i == 5 }))).await;
        assert_eq!(status, StatusCode::OK);
    }
    let offer = |code: &str| format!("/api/preorder/{code}");
    let (status, v) = c.app.call("GET", &offer(&codes[0].0), None, &[]).await;
    assert_eq!((status, v), (StatusCode::OK, json!({ "gia": 79000, "response": null, "preordered": false })), "không có dữ liệu học sinh");
    let choose = |i: usize, what: &'static str| c.app.call("POST", Box::leak(offer(&codes[i].0).into_boxed_str()), Some(json!({ "chon": what })), &[]);
    let (_, v) = choose(0, "dat_truoc").await;
    assert_eq!(v["preordered"], false, "phải chấp nhận giá trước");
    choose(0, "tu_choi").await;
    choose(0, "chap_nhan").await;
    let (_, v) = choose(0, "dat_truoc").await;
    assert_eq!((&v["response"], &v["preordered"]), (&json!("chap_nhan"), &json!(true)));
    choose(1, "tu_choi").await;
    sqlx::query("UPDATE price_offers SET sent_at = now() - interval '80 hours' WHERE code_hash = encode(sha256($1::bytea), 'hex') OR response = 'tu_choi'").bind(codes[2].0.as_bytes()).execute(&c.db.pool).await.unwrap();
    choose(2, "chap_nhan").await;
    let (_, v) = choose(1, "chap_nhan").await;
    assert_eq!(v["response"], "tu_choi", "phản hồi muộn không đè lựa chọn trong hạn");
    let (status, _) = c.app.call("GET", &offer("sai"), None, &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let gia = c.stats().await["gia"].clone();
    assert_eq!((&gia["chap_nhan"]["tu"], &gia["chap_nhan"]["mau"], &gia["gui_loi"], &gia["phan_hoi_muon"], &gia["dat_truoc"]), (&json!(1), &json!(5), &json!(1), &json!(1), &json!(1)), "{gia}");

    // Rút đồng ý một em: sự kiện của em cũng mất.
    let pseudo: Uuid = sqlx::query_scalar("SELECT pseudo_id FROM pilot_members WHERE member_id = $1").bind(kids[5].1).fetch_one(&c.db.pool).await.unwrap();
    c.teacher("DELETE", &format!("/members/{}?rut_dong_y=true", kids[5].1), None).await;
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM events WHERE pseudo_id = $1").bind(pseudo).fetch_one(&c.db.pool).await.unwrap();
    assert_eq!(left, 0);

    // Khoá thống kê: giáo viên không có khoá bị từ chối; không có biệt danh.
    let (status, _) = c.app.call("GET", "/api/pilot/stats", None, &auth).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let mut live = c.stats().await;
    assert!(!live.to_string().contains("Em "));
    pilot::end(&c.db.pool, &c.code).await.unwrap();
    let mut done = c.stats().await;
    assert!(done["ket_thuc"].is_string());
    live["ket_thuc"] = Value::Null;
    done["ket_thuc"] = Value::Null;
    assert_eq!(live, done, "số liệu chốt giữ nguyên");
    for t in ["pilot_members", "pilot_teachers", "price_offers"] {
        assert_eq!(c.count(&format!("SELECT count(*) FROM {t}")).await, 0, "{t}");
    }
    assert!(c.count("SELECT count(*) FROM events").await > 0);
    c.db.drop().await;
}
