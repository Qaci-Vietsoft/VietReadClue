//! Kho đề thật có nguồn (T38): nạp tệp đề chuẩn hoá, cổng quyền sử dụng, API kho đề và luyện theo
//! dạng. Mỗi test ứng với một scenario của `content/exam-bank` hoặc `practice/exam-bank-practice`.
//!
//! Dữ liệu ở `tests/fixtures/exam-bank` là đề GIẢ do nhóm tự viết (không chép đề thật). Test cần
//! cơ sở dữ liệu bỏ qua khi chưa đặt `READCLUE_TEST_DATABASE_URL`.

mod support;

use std::path::{Path, PathBuf};

use axum::http::StatusCode;
use readclue_server::exam::{upsert_template, ExamTemplate};
use readclue_server::exam_bank::{self, BankFile, Taxonomy};
use readclue_server::{router, AppState};
use serde_json::{json, Value};
use sqlx::PgPool;
use support::{migrator, migrator_up_to, App, TestDb};
use uuid::Uuid;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/exam-bank"))
}

fn taxonomy() -> Taxonomy {
    Taxonomy::read(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/taxonomy/question-types.json"))).unwrap()
}

fn fixture(ma: &str) -> BankFile {
    let path = exam_bank::json_files_recursive(&fixtures_dir()).unwrap().into_iter().find(|p| p.file_stem().unwrap() == ma).unwrap();
    BankFile::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Nạp bảng dạng và mọi đề giả. `approve_demo` như `seed --approve-demo` (duyệt sẵn đáp án tham khảo).
async fn load_fixtures(pool: &PgPool, approve_demo: bool) {
    let tax = taxonomy();
    tax.upsert(pool).await.unwrap();
    for path in exam_bank::json_files_recursive(&fixtures_dir()).unwrap() {
        let f = BankFile::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
        exam_bank::upsert(pool, &f, &tax, approve_demo).await.unwrap();
    }
}

fn app(pool: PgPool, preview: bool) -> App {
    App(router(AppState::new(pool, None).with_exam_bank_preview(preview)))
}

async fn exam_id(pool: &PgPool, ma: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM exams WHERE slug = $1").bind(ma).fetch_one(pool).await.unwrap()
}

async fn submissions(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM submissions").fetch_one(pool).await.unwrap()
}

fn card<'a>(list: &'a Value, ma: &str) -> &'a Value {
    list["de"].as_array().unwrap().iter().find(|d| d["ma"] == ma).unwrap_or_else(|| panic!("không có thẻ {ma}: {list}"))
}

fn codes(list: &Value) -> Vec<String> {
    list["de"].as_array().unwrap().iter().map(|d| d["ma"].as_str().unwrap().to_string()).collect()
}

/// Không lộ rubric, từ khoá, đáp án hay căn cứ cho học sinh trước khi chấm.
fn assert_no_answer_leak(v: &Value) {
    let s = v.to_string();
    for secret in ["rubric", "tu_khoa", "answer_index", "\"evidence\"", "explanation", "huong_dan", "Thể thơ năm chữ", "Nhấn mạnh sự lắng nghe"] {
        assert!(!s.contains(secret), "lộ {secret} cho học sinh: {s}");
    }
}

// ---------- content/exam-bank ----------

#[tokio::test]
async fn de_ha_noi_2026_nap_dung_nguon_va_mac_dinh_chua_ro_quyen() {
    let Some(db) = TestDb::new().await else { return };
    load_fixtures(&db.pool, false).await;
    let (kind, source, year, region, issuer, verification, answer, note): (String, String, i16, String, String, String, String, String) = sqlx::query_as(
        "SELECT exam_kind, exam_source, exam_year, region, issuer, verification, answer_source, answer_note FROM exams WHERE slug = 'vao-10-ha-noi-2026-chinh-thuc'",
    )
    .fetch_one(&db.pool)
    .await
    .unwrap();
    assert_eq!(
        (kind.as_str(), source.as_str(), year, region.as_str(), issuer.as_str(), verification.as_str()),
        ("vao_10", "chinh_thuc", 2026, "Hà Nội", "Sở GD&ĐT Hà Nội", "da_doi_chieu")
    );
    assert_eq!((answer.as_str(), note.as_str()), ("tham_khao", "Trang tổng hợp giả"));
    // Văn bản không ghi quyền: lưu "chưa rõ"; tác giả, xuất xứ, chủ đề giữ như tệp.
    let (license, author, source, topics): (String, String, String, Vec<String>) =
        sqlx::query_as("SELECT license, author, source, topics FROM passages WHERE slug = 'vao-10-ha-noi-2026-chinh-thuc-van-ban-1'").fetch_one(&db.pool).await.unwrap();
    assert_eq!((license.as_str(), author.as_str()), ("unverified", "Lê Thanh Thảo"));
    assert!(source.contains("tự viết"));
    assert_eq!(topics, ["gia đình", "thiên nhiên"]);
    // Văn bản đã xác nhận quyền ghi người và ngày vào license_note.
    let note: String = sqlx::query_scalar("SELECT license_note FROM passages WHERE slug = 'vao-10-ninh-binh-2026-chinh-thuc-van-ban-1'").fetch_one(&db.pool).await.unwrap();
    assert_eq!(note, "Xác nhận: Nhóm ReadClue, 2026-12-23");
    // Câu: origin exam, dạng, nhãn đáp án; đáp án tham khảo nạp ở nháp khi không duyệt sẵn.
    let rows: Vec<(i16, String, String, String, String)> = sqlx::query_as(
        "SELECT exam_part, origin, question_type, answer_source, status FROM questions WHERE exam_id = (SELECT id FROM exams WHERE slug = 'vao-10-ha-noi-2026-chinh-thuc') ORDER BY exam_part",
    )
    .fetch_all(&db.pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 5);
    assert!(rows.iter().all(|r| r.1 == "exam" && r.3 == "tham_khao" && r.4 == "draft"), "{rows:?}");
    assert_eq!(rows[2].2, "bien_phap_tu_tu");
    // Đề chính thức Ninh Bình: hướng dẫn chấm chính thức, duyệt khi nạp.
    let approved: i64 = sqlx::query_scalar("SELECT count(*) FROM questions q JOIN exams e ON e.id = q.exam_id WHERE e.slug = 'vao-10-ninh-binh-2026-chinh-thuc' AND q.status = 'approved'")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(approved, 5);
    // Nạp lại không nhân đôi đề, văn bản, câu.
    load_fixtures(&db.pool, false).await;
    let n: (i64, i64) = sqlx::query_as("SELECT (SELECT count(*) FROM exams), (SELECT count(*) FROM questions WHERE origin = 'exam')").fetch_one(&db.pool).await.unwrap();
    assert_eq!(n, (5, 24));
    db.drop().await;
}

#[tokio::test]
async fn nap_lai_khong_ghi_de_ban_giao_vien_da_sua() {
    let Some(db) = TestDb::new().await else { return };
    load_fixtures(&db.pool, false).await;
    let hn = exam_id(&db.pool, "vao-10-ha-noi-2026-chinh-thuc").await;
    sqlx::query("UPDATE questions SET status = 'approved', prompt = 'Đã sửa', reviewed_by = 'reviewer:x', reviewed_at = now() WHERE exam_id = $1 AND exam_part = 3")
        .bind(hn)
        .execute(&db.pool)
        .await
        .unwrap();
    load_fixtures(&db.pool, true).await;
    let (prompt, by): (String, String) = sqlx::query_as("SELECT prompt, reviewed_by FROM questions WHERE exam_id = $1 AND exam_part = 3").bind(hn).fetch_one(&db.pool).await.unwrap();
    assert_eq!((prompt.as_str(), by.as_str()), ("Đã sửa", "reviewer:x"));
    // Câu khác (chưa ai đụng) được duyệt sẵn khi nạp lại với --approve-demo.
    let by: String = sqlx::query_scalar("SELECT reviewed_by FROM questions WHERE exam_id = $1 AND exam_part = 1").bind(hn).fetch_one(&db.pool).await.unwrap();
    assert_eq!(by, "demo-seed");
    db.drop().await;
}

#[tokio::test]
async fn cau_ai_trong_de_chinh_thuc_bi_tu_choi_khi_nap() {
    let Some(db) = TestDb::new().await else { return };
    let mut f = fixture("vao-10-ninh-binh-2026-chinh-thuc");
    f.cau[3].origin = Some("ai".into());
    let err = exam_bank::upsert(&db.pool, &f, &taxonomy(), false).await.unwrap_err().to_string();
    assert!(err.contains("vao-10-ninh-binh-2026-chinh-thuc câu 4: câu do AI tạo"), "{err}");
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM exams").fetch_one(&db.pool).await.unwrap();
    assert_eq!(n, 0, "từ chối cả đề");
    db.drop().await;
}

#[tokio::test]
async fn trich_dan_giang_day_thieu_nguoi_xac_nhan_bi_tu_choi() {
    let Some(db) = TestDb::new().await else { return };
    let mut f = fixture("vao-10-ha-noi-2026-chinh-thuc");
    f.van_ban[0].quyen = Some("educational-quote".into());
    let err = exam_bank::upsert(&db.pool, &f, &taxonomy(), false).await.unwrap_err().to_string();
    assert!(err.contains("văn bản 1 (Trăng non trên bến sông)") && err.contains("cần người xác nhận"), "{err}");
    // Cơ sở dữ liệu cũng chặn quyền trích dẫn giảng dạy không có ghi chú xác nhận.
    let r = sqlx::query("INSERT INTO passages (slug, title, license, genre, grade, level, body) VALUES ('x', 'X', 'educational-quote', 'tho', 9, 5, 'a')").execute(&db.pool).await;
    assert!(r.is_err());
    db.drop().await;
}

#[tokio::test]
async fn cau_thieu_huong_dan_cham_de_khong_mo_toi_khi_duyet() {
    let Some(db) = TestDb::new().await else { return };
    load_fixtures(&db.pool, true).await;
    let app = app(db.pool.clone(), false);
    let (_, list) = app.call("GET", "/api/exam-bank", None, &[]).await;
    let hue = card(&list, "vao-10-hue-2026-minh-hoa");
    assert_eq!((hue["co_the_lam"].clone(), hue["exam_id"].clone()), (json!(false), Value::Null));
    assert!(hue["ly_do"].as_str().unwrap().contains("duyệt"));
    let id = exam_id(&db.pool, "vao-10-hue-2026-minh-hoa").await;
    assert_eq!(app.call("GET", &format!("/api/exams/{id}"), None, &[]).await.0, StatusCode::NOT_FOUND);
    // Giáo viên duyệt barem AI soạn của câu 5: đề mở.
    sqlx::query("UPDATE questions SET status = 'approved', reviewed_by = 'reviewer:x', reviewed_at = now() WHERE exam_id = $1 AND exam_part = 5").bind(id).execute(&db.pool).await.unwrap();
    let (_, list) = app.call("GET", "/api/exam-bank", None, &[]).await;
    assert_eq!(card(&list, "vao-10-hue-2026-minh-hoa")["exam_id"], json!(id));
    let (status, detail) = app.call("GET", &format!("/api/exams/{id}"), None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["nguon"]["loai"], "minh_hoa");
    db.drop().await;
}

#[tokio::test]
async fn thieu_link_goc_va_dang_la_seed_check_bao_loi() {
    let dir = std::env::temp_dir().join(format!("readclue-exam-bank-{}", Uuid::new_v4().simple()));
    std::fs::create_dir_all(dir.join("2026")).unwrap();
    let src = exam_bank::json_files_recursive(&fixtures_dir()).unwrap().into_iter().find(|p| p.file_stem().unwrap() == "vao-10-ha-noi-2026-chinh-thuc").unwrap();
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(src).unwrap()).unwrap();
    v["cau"][2]["dang"] = json!("tu_tu");
    v.as_object_mut().unwrap().remove("nguon_url");
    std::fs::write(dir.join("2026/vao-10-ha-noi-2026-chinh-thuc.json"), v.to_string()).unwrap();
    let taxonomy = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/taxonomy/question-types.json");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_seed")).arg(&dir).arg("--check").arg("--taxonomy").arg(taxonomy).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(stderr.contains("đề vao-10-ha-noi-2026-chinh-thuc: thiếu đường dẫn gốc"), "{stderr}");
    assert!(stderr.contains("đề vao-10-ha-noi-2026-chinh-thuc câu 3: dạng 'tu_tu' không có trong bảng dạng câu hỏi"), "{stderr}");
    // Bộ đề giả hợp lệ: --check xanh.
    let ok = std::process::Command::new(env!("CARGO_BIN_EXE_seed")).arg(fixtures_dir()).arg("--check").arg("--taxonomy").arg(taxonomy).output().unwrap();
    assert!(ok.status.success(), "{}", String::from_utf8_lossy(&ok.stderr));
    assert!(String::from_utf8_lossy(&ok.stdout).contains("Đề thật: 5 tệp"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn de_chua_ro_quyen_tren_ban_mang_chi_co_the_thong_tin() {
    let Some(db) = TestDb::new().await else { return };
    load_fixtures(&db.pool, true).await;
    let hn = exam_id(&db.pool, "vao-10-ha-noi-2026-chinh-thuc").await;
    let hn_q: Uuid = sqlx::query_scalar("SELECT id FROM questions WHERE exam_id = $1 AND exam_part = 3").bind(hn).fetch_one(&db.pool).await.unwrap();
    let online = app(db.pool.clone(), false);

    let (status, list) = online.call("GET", "/api/exam-bank", None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    let c = card(&list, "vao-10-ha-noi-2026-chinh-thuc");
    assert_eq!(c["co_the_lam"], false);
    assert_eq!(c["exam_id"], Value::Null);
    assert_eq!(c["nguon_url"], "https://example.invalid/de-gia/vao-10-ha-noi-2026-chinh-thuc");
    assert_eq!(c["van_ban"][0], json!({"ten": "Trăng non trên bến sông", "tac_gia": "Lê Thanh Thảo", "the_loai": "tho"}));
    assert!(c["ly_do"].as_str().unwrap().contains("quyền sử dụng"));
    assert!(!list.to_string().contains("Trăng non treo đầu bến"), "thẻ không có toàn văn");
    // Không làm được: xem, nộp đề, luyện, chấm câu đều không ra.
    assert_eq!(online.call("GET", &format!("/api/exams/{hn}"), None, &[]).await.0, StatusCode::NOT_FOUND);
    assert_eq!(online.call("POST", &format!("/api/exams/{hn}/submit"), Some(json!({"answers": []})), &[]).await.0, StatusCode::NOT_FOUND);
    let (_, exams) = online.call("GET", "/api/exams", None, &[]).await;
    assert!(!exams.to_string().contains(&hn.to_string()));
    let (_, qs) = online.call("GET", "/api/exam-bank/questions?dang=bien_phap_tu_tu&limit=50", None, &[]).await;
    assert!(!qs.to_string().contains(&hn_q.to_string()) && !qs.to_string().contains("Trăng non"));
    let (status, _) = online.call("POST", &format!("/api/exam-bank/questions/{hn_q}/grade"), Some(json!({"text": "điệp"})), &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Máy nội bộ bật xem trước: làm được.
    let preview = app(db.pool.clone(), true);
    let (_, list) = preview.call("GET", "/api/exam-bank", None, &[]).await;
    assert_eq!(card(&list, "vao-10-ha-noi-2026-chinh-thuc")["exam_id"], json!(hn));
    let (status, detail) = preview.call("GET", &format!("/api/exams/{hn}"), None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["nguon"]["dap_an_loai"], "tham_khao");
    db.drop().await;
}

/// Toàn văn đề thật không nằm trong tệp được git theo dõi: không tệp nào dưới `corpus/`, danh mục
/// công khai chỉ có thông tin và link, và (khi máy có `corpus/private/exams`) không dòng ngữ liệu
/// dài nào của đề thật xuất hiện trong repo.
#[test]
fn toan_van_de_that_khong_nam_trong_repo() {
    let root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../.."));
    let Ok(out) = std::process::Command::new("git").arg("-C").arg(&root).args(["ls-files", "-z"]).output() else {
        eprintln!("bỏ qua: không chạy được git");
        return;
    };
    if !out.status.success() {
        eprintln!("bỏ qua: không phải kho git");
        return;
    }
    let files: Vec<String> = String::from_utf8_lossy(&out.stdout).split('\0').filter(|s| !s.is_empty()).map(String::from).collect();
    assert!(!files.is_empty());
    assert!(files.iter().all(|f| !f.starts_with("corpus/")), "tệp dưới corpus/ bị git theo dõi");
    for f in files.iter().filter(|f| f.starts_with("content/exams/catalog/") && f.ends_with(".csv")) {
        let text = std::fs::read_to_string(root.join(f)).unwrap();
        for line in text.lines() {
            assert!(line.chars().count() < 1500, "{f}: dòng quá dài, danh mục chỉ ghi thông tin và link");
        }
    }

    // Dòng ngữ liệu của đề thật trên máy (nếu có): dòng văn bản trong tệp JSON chuẩn hoá và dòng
    // văn xuôi dài trong bản chép tay .md.
    let private = root.join("corpus/private/exams");
    if !private.is_dir() {
        return;
    }
    let mut lines: Vec<String> = Vec::new();
    // Nhan đề là thông tin công khai, kể cả khi trùng một câu thơ trong bài.
    let mut titles: Vec<String> = Vec::new();
    let mut stack = vec![private];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&p) else { continue };
            if p.extension().is_some_and(|x| x == "json") {
                if let Ok(v) = serde_json::from_str::<Value>(&text) {
                    for vb in v["van_ban"].as_array().into_iter().flatten() {
                        titles.extend(vb["ten"].as_str().map(str::to_lowercase));
                        lines.extend(vb["noi_dung"].as_str().unwrap_or("").lines().map(str::trim).filter(|l| l.chars().count() >= 25).map(String::from));
                    }
                }
            } else if p.extension().is_some_and(|x| x == "md") {
                lines.extend(text.lines().map(str::trim).filter(|l| l.chars().count() >= 80 && !l.contains("http") && !l.starts_with('|')).map(String::from));
            }
        }
    }
    // Dòng xuất xứ "(Tác giả, tác phẩm, NXB…, năm)" là thông tin nguồn công khai, danh mục cố ý ghi.
    lines.retain(|l| !l.starts_with('(') && !titles.contains(&l.to_lowercase()));
    lines.sort();
    lines.dedup();
    for f in &files {
        let Ok(text) = std::fs::read_to_string(root.join(f)) else { continue };
        if let Some(l) = lines.iter().find(|l| text.contains(l.as_str())) {
            panic!("{f} chứa một dòng ngữ liệu của đề thật: \"{l}\"");
        }
    }
}

#[tokio::test]
async fn migrate_tren_kho_da_co_de_t31() {
    let Some(db) = TestDb::empty().await else { return };
    migrator_up_to(5).run(&db.pool).await.unwrap();
    let t = ExamTemplate::parse(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/exams/templates/ha-noi-2026.json")).unwrap()).unwrap();
    let tid = upsert_template(&db.pool, &t).await.unwrap();
    sqlx::query("INSERT INTO exams (slug, template_id, title) VALUES ('de-cu', $1, 'Đề cũ')").bind(tid).execute(&db.pool).await.unwrap();
    migrator().run(&db.pool).await.unwrap();
    let (kind, source, answer, url): (String, String, String, Option<String>) =
        sqlx::query_as("SELECT exam_kind, exam_source, answer_source, source_url FROM exams WHERE slug = 'de-cu'").fetch_one(&db.pool).await.unwrap();
    assert_eq!((kind.as_str(), source.as_str(), answer.as_str(), url), ("vao_10", "tham_khao", "ai_soan_da_duyet", None));
    // Mẫu Hà Nội của T31 cùng cấu trúc với đề giả Hà Nội 2026: dùng chung, không tạo mẫu mới.
    let tax = taxonomy();
    tax.upsert(&db.pool).await.unwrap();
    exam_bank::upsert(&db.pool, &fixture("vao-10-ha-noi-2026-chinh-thuc"), &tax, false).await.unwrap();
    let shared: Uuid = sqlx::query_scalar("SELECT template_id FROM exams WHERE slug = 'vao-10-ha-noi-2026-chinh-thuc'").fetch_one(&db.pool).await.unwrap();
    assert_eq!(shared, tid);
    // Cùng mã mẫu mà khác cấu trúc: mẫu riêng có đuôi băm.
    let mut other = fixture("vao-10-ha-noi-2026-chinh-thuc");
    other.ma = "vao-10-ha-noi-2026-minh-hoa".into();
    other.loai = "minh_hoa".into();
    other.cau[0].diem = Some(1.0);
    other.cau[4].diem = Some(0.5);
    exam_bank::upsert(&db.pool, &other, &tax, false).await.unwrap();
    let code: String = sqlx::query_scalar("SELECT t.code FROM exams e JOIN exam_templates t ON t.id = e.template_id WHERE e.slug = 'vao-10-ha-noi-2026-minh-hoa'").fetch_one(&db.pool).await.unwrap();
    assert!(code.starts_with("ha-noi-2026-") && code.len() > "ha-noi-2026-".len(), "{code}");
    db.drop().await;
}

// ---------- practice/exam-bank-practice ----------

#[tokio::test]
async fn loc_tho_2026_va_tim_khong_dau() {
    let Some(db) = TestDb::new().await else { return };
    load_fixtures(&db.pool, true).await;
    let app = app(db.pool.clone(), false);
    let (status, list) = app.call("GET", "/api/exam-bank?nam=2026&the_loai=tho", None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    let mut got = codes(&list);
    got.sort();
    assert_eq!(got, ["vao-10-ha-noi-2026-chinh-thuc", "vao-10-ninh-binh-2026-chinh-thuc"]);
    for d in list["de"].as_array().unwrap() {
        assert_eq!((d["loai"].as_str(), d["ky_thi"].as_str(), d["nam"].as_i64()), (Some("chinh_thuc"), Some("vao_10"), Some(2026)));
        assert_eq!(d["khoi"].as_i64(), Some(9));
        assert!(d["van_ban"].as_array().unwrap().iter().any(|v| v["the_loai"] == "tho"));
        for key in ["ma", "exam_id", "dia_phuong", "don_vi", "nguon_url", "dap_an_loai", "dap_an_nguon", "so_cau", "tong_diem", "dang", "co_the_lam", "ly_do"] {
            assert!(d.get(key).is_some(), "thiếu {key}");
        }
    }
    let nb = card(&list, "vao-10-ninh-binh-2026-chinh-thuc");
    assert_eq!((nb["co_the_lam"].clone(), nb["so_cau"].clone(), nb["tong_diem"].clone(), nb["dap_an_loai"].clone()), (json!(true), json!(5), json!(4.0), json!("chinh_thuc")));
    // Bộ lọc liệt kê giá trị có trong kho.
    let (_, all) = app.call("GET", "/api/exam-bank", None, &[]).await;
    assert_eq!(all["de"].as_array().unwrap().len(), 5);
    assert_eq!(all["bo_loc"]["nam"], json!([2026, 2025]));
    assert_eq!(all["bo_loc"]["loai"], json!(["chinh_thuc", "minh_hoa"]));
    assert_eq!(all["bo_loc"]["the_loai"], json!(["tho", "truyen", "nghi_luan"]));
    assert!(all["bo_loc"]["dang"].as_array().unwrap().iter().any(|d| d == &json!({"ma": "bien_phap_tu_tu", "ten": "Biện pháp tu từ và tác dụng"})));
    assert!(all["bo_loc"]["dia_phuong"].as_array().unwrap().contains(&json!("Hà Nội")));

    // Tìm không dấu theo tác giả và theo tên văn bản.
    let (_, found) = app.call("GET", "/api/exam-bank?q=thanh%20thao", None, &[]).await;
    assert_eq!(codes(&found), ["vao-10-ha-noi-2026-chinh-thuc"]);
    let (_, found) = app.call("GET", "/api/exam-bank?q=CHIEC%20DIEU", None, &[]).await;
    assert_eq!(codes(&found), ["vao-10-da-nang-2025-chinh-thuc"]);
    // Lọc theo dạng và địa phương gõ không dấu.
    let (_, by_type) = app.call("GET", "/api/exam-bank?dang=ngoi_ke_diem_nhin", None, &[]).await;
    assert_eq!(codes(&by_type), ["vao-10-da-nang-2025-chinh-thuc"]);
    let (_, by_region) = app.call("GET", "/api/exam-bank?dia_phuong=ha%20noi&ky_thi=vao_10&loai=chinh_thuc", None, &[]).await;
    assert_eq!(codes(&by_region), ["vao-10-ha-noi-2026-chinh-thuc"]);
    // Gắn dạng hợp lệ: câu 3 Hà Nội ("phép điệp") nằm trong lọc dạng biện pháp tu từ.
    let (_, rhet) = app.call("GET", "/api/exam-bank?dang=bien_phap_tu_tu", None, &[]).await;
    assert!(codes(&rhet).contains(&"vao-10-ha-noi-2026-chinh-thuc".to_string()));
    let (_, types) = app.call("GET", "/api/exam-bank/question-types", None, &[]).await;
    assert_eq!(types.as_array().unwrap().len(), 13);
    assert_eq!(types[0], json!({"ma": "the_loai_the_tho", "ten": "Thể loại, thể thơ, đặc điểm hình thức", "mo_ta": types[0]["mo_ta"]}));
    db.drop().await;
}

#[tokio::test]
async fn lam_de_that_khong_gio_xem_huong_dan_tham_khao_khong_ghi_may_chu() {
    let Some(db) = TestDb::new().await else { return };
    load_fixtures(&db.pool, true).await;
    let app = app(db.pool.clone(), true);
    let hn = exam_id(&db.pool, "vao-10-ha-noi-2026-chinh-thuc").await;
    let (status, detail) = app.call("GET", &format!("/api/exams/{hn}"), None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_no_answer_leak(&detail);
    assert_eq!(detail["nguon"]["ma"], "vao-10-ha-noi-2026-chinh-thuc");
    assert_eq!(detail["nguon"]["nguon_url"], "https://example.invalid/de-gia/vao-10-ha-noi-2026-chinh-thuc");
    assert_eq!(detail["mau"]["tong"].as_f64(), Some(4.0));
    let cau = detail["cau"].as_array().unwrap();
    assert_eq!(cau.len(), 5);
    assert_eq!((cau[2]["diem"].as_f64(), cau[2]["dang"].as_str()), (Some(1.0), Some("bien_phap_tu_tu")));
    assert_eq!(detail["van_ban"][0]["passage"]["sentences"].as_array().unwrap().len(), 8);

    // Làm không giờ (không gửi thời gian): điểm vẫn theo thang của đề. Câu 3 đạt đủ ba ý
    // (0,25 + 0,5 + 0,25 = 1 điểm), câu 1 đạt, các câu khác bỏ trống.
    let before = submissions(&db.pool).await;
    let answers = json!([
        {"question_id": cau[0]["question_id"], "text": "Thể thơ năm chữ"},
        {"question_id": cau[2]["question_id"], "text": "Phép điệp \"Con nghe\" nhấn mạnh sự lắng nghe tinh tế, tạo nhịp cho khổ thơ.", "evidence": [4]}
    ]);
    let (status, r) = app.call("POST", &format!("/api/exams/{hn}/submit"), Some(json!({"answers": answers})), &[]).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!((r["tong"].as_f64(), r["thang"].as_f64(), r["timed_out"].clone(), r["lan"].clone()), (Some(1.5), Some(4.0), json!(false), json!("dau")));
    assert_eq!(r["cau"][2]["diem"].as_f64(), Some(1.0));
    assert_eq!(r["cau"][1]["diem"].as_f64(), Some(0.0));
    assert_eq!(r["theo_muc"][0], json!({"muc": "nhan_biet", "diem": 0.5, "toi_da": 1.0}));
    assert!(!r.to_string().contains("tu_khoa"));
    // Phần chữa: nhãn "đáp án tham khảo" và tên nguồn, không phải chính thức.
    let hd = r["huong_dan"].as_array().unwrap();
    assert_eq!(hd.len(), 5);
    assert!(hd.iter().all(|h| h["loai"] == "tham_khao" && h["nguon"] == "Trang tổng hợp giả"));
    assert_eq!(hd[2]["question_id"], cau[2]["question_id"]);
    assert!(hd[2]["y"].as_array().unwrap().iter().any(|y| y.as_str().unwrap().contains("lắng nghe")));
    // Tự luyện không ghi gì lên máy chủ.
    assert_eq!(submissions(&db.pool).await, before);

    // Có giờ: quá giờ thì kẹp thời gian và đánh dấu hết giờ.
    let (_, r) = app.call("POST", &format!("/api/exams/{hn}/submit"), Some(json!({"answers": [], "elapsed_seconds": 99999})), &[]).await;
    assert_eq!((r["elapsed_seconds"].as_i64(), r["timed_out"].clone(), r["tong"].as_f64()), (Some(40 * 60 + 120), json!(true), Some(0.0)));
    // Câu không thuộc đề bị từ chối.
    let (status, _) = app.call("POST", &format!("/api/exams/{hn}/submit"), Some(json!({"answers": [{"question_id": Uuid::new_v4(), "text": "x"}]})), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Đề chính thức có hướng dẫn chấm của Sở: nhãn chính thức, nguồn là ghi chú của tệp.
    let nb = exam_id(&db.pool, "vao-10-ninh-binh-2026-chinh-thuc").await;
    let (_, r) = app.call("POST", &format!("/api/exams/{nb}/submit"), Some(json!({"answers": []})), &[]).await;
    assert!(r["huong_dan"].as_array().unwrap().iter().all(|h| h["loai"] == "chinh_thuc" && h["nguon"] == "Hướng dẫn chấm của Sở (giả)"));
    db.drop().await;
}

#[tokio::test]
async fn muoi_cau_bien_phap_tu_tu_trong_tho_va_het_cau_that() {
    let Some(db) = TestDb::new().await else { return };
    load_fixtures(&db.pool, true).await;
    let app = app(db.pool.clone(), true);
    let (status, r) = app.call("GET", "/api/exam-bank/questions?dang=bien_phap_tu_tu&the_loai=tho&limit=10", None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_no_answer_leak(&r);
    let cau = r["cau"].as_array().unwrap();
    // Kho giả có 4 câu biện pháp tu từ trong thơ (Hà Nội 1, Ninh Bình 2, Nghệ An 1); Đà Nẵng là truyện.
    assert_eq!(cau.len(), 4);
    assert_eq!(r["het_cau_that"], false);
    for c in cau {
        assert_eq!((c["dang"].as_str(), c["van_ban"]["the_loai"].as_str(), c["van_ban"]["is_poem"].as_bool()), (Some("bien_phap_tu_tu"), Some("tho"), Some(true)));
        assert!(c["nguon"]["dia_phuong"].is_string() && c["nguon"]["nam"].is_i64() && c["nguon"]["nguon_url"].is_string());
        assert_eq!(c["diem"].as_f64(), Some(1.0));
        let s = &c["van_ban"]["sentences"][0];
        assert!(s["i"] == 0 && s["text"].is_string() && s["para"] == 0, "{s}");
    }
    let regions: std::collections::BTreeSet<&str> = cau.iter().map(|c| c["nguon"]["dia_phuong"].as_str().unwrap()).collect();
    assert_eq!(regions.into_iter().collect::<Vec<_>>(), ["Hà Nội", "Nghệ An", "Ninh Bình"]);
    // Cùng ngày cùng thứ tự; giới hạn số câu.
    let (_, again) = app.call("GET", "/api/exam-bank/questions?dang=bien_phap_tu_tu&the_loai=tho&limit=10", None, &[]).await;
    assert_eq!(again["cau"], r["cau"]);
    let (_, two) = app.call("GET", "/api/exam-bank/questions?dang=bien_phap_tu_tu&the_loai=tho&limit=2", None, &[]).await;
    assert_eq!((two["cau"].as_array().unwrap().len(), two["het_cau_that"].clone()), (2, json!(false)));

    // Đã làm cả 4 trên máy: hết câu thật, không trả câu nào.
    let ids: Vec<&str> = cau.iter().map(|c| c["id"].as_str().unwrap()).collect();
    let (_, done) = app.call("GET", &format!("/api/exam-bank/questions?dang=bien_phap_tu_tu&the_loai=tho&bo_qua={}", ids.join(",")), None, &[]).await;
    assert_eq!(done, json!({"cau": [], "het_cau_that": true}));
    // Còn một câu ngoài bo_qua: chưa hết.
    let (_, one) = app.call("GET", &format!("/api/exam-bank/questions?dang=bien_phap_tu_tu&the_loai=tho&bo_qua={}", ids[..3].join(",")), None, &[]).await;
    assert_eq!((one["cau"].as_array().unwrap().len(), one["het_cau_that"].clone()), (1, json!(false)));
    db.drop().await;
}

#[tokio::test]
async fn cham_mot_cau_luyen_theo_dang_khong_ghi_may_chu() {
    let Some(db) = TestDb::new().await else { return };
    load_fixtures(&db.pool, true).await;
    let app = app(db.pool.clone(), true);
    let nb = exam_id(&db.pool, "vao-10-ninh-binh-2026-chinh-thuc").await;
    let q3: Uuid = sqlx::query_scalar("SELECT id FROM questions WHERE exam_id = $1 AND exam_part = 3").bind(nb).fetch_one(&db.pool).await.unwrap();
    let before = submissions(&db.pool).await;
    // Đạt một trong hai ý: nửa điểm của câu 1 điểm.
    let (status, r) = app.call("POST", &format!("/api/exam-bank/questions/{q3}/grade"), Some(json!({"text": "Tác giả dùng phép so sánh.", "evidence": [2]})), &[]).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!((r["diem"].as_f64(), r["toi_da"].as_f64()), (Some(0.5), Some(1.0)));
    assert_eq!(r["huong_dan"]["loai"], "chinh_thuc");
    assert_eq!(r["huong_dan"]["y"], json!(["Chỉ ra phép so sánh", "Niềm vui rạng rỡ của bố mẹ"]));
    assert_eq!(r["expected_evidence"], json!([2]));
    assert_eq!(r["evidence_ok"], true);
    assert_eq!(r["cham_y"]["y"].as_array().unwrap().len(), 2);
    assert!(!r.to_string().contains("tu_khoa"));
    // Trắc nghiệm (Nghệ An câu 1): chọn đúng được đủ 0,5 điểm.
    let na = exam_id(&db.pool, "vao-10-nghe-an-2025-chinh-thuc").await;
    let q1: Uuid = sqlx::query_scalar("SELECT id FROM questions WHERE exam_id = $1 AND exam_part = 1").bind(na).fetch_one(&db.pool).await.unwrap();
    let (_, r) = app.call("POST", &format!("/api/exam-bank/questions/{q1}/grade"), Some(json!({"choice": 1})), &[]).await;
    assert_eq!((r["diem"].as_f64(), r["correct_index"].as_i64()), (Some(0.5), Some(1)));
    // Câu nháp (Huế câu 5) và mã lạ: 404.
    let hue = exam_id(&db.pool, "vao-10-hue-2026-minh-hoa").await;
    let q5: Uuid = sqlx::query_scalar("SELECT id FROM questions WHERE exam_id = $1 AND exam_part = 5").bind(hue).fetch_one(&db.pool).await.unwrap();
    assert_eq!(app.call("POST", &format!("/api/exam-bank/questions/{q5}/grade"), Some(json!({"text": "x"})), &[]).await.0, StatusCode::NOT_FOUND);
    assert_eq!(app.call("POST", &format!("/api/exam-bank/questions/{}/grade", Uuid::new_v4()), Some(json!({"text": "x"})), &[]).await.0, StatusCode::NOT_FOUND);
    assert_eq!(submissions(&db.pool).await, before, "tự luyện không ghi bài làm");
    db.drop().await;
}

#[tokio::test]
async fn de_t31_khong_co_khoi_nguon() {
    let Some(db) = TestDb::new().await else { return };
    let t = ExamTemplate::parse(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/exams/templates/ha-noi-2026.json")).unwrap()).unwrap();
    upsert_template(&db.pool, &t).await.unwrap();
    let f: readclue_server::exam::ExamFile =
        serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/exams/ha-noi-2026-de-thu.json")).unwrap()).unwrap();
    let id = readclue_server::exam::upsert_exam(&db.pool, &f, false).await.unwrap();
    sqlx::query("UPDATE questions SET status = 'approved', reviewed_by = 'reviewer:x', reviewed_at = now() WHERE exam_id = $1").bind(id).execute(&db.pool).await.unwrap();
    let app = app(db.pool.clone(), false);
    let (status, detail) = app.call("GET", &format!("/api/exams/{id}"), None, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["nguon"], Value::Null);
    assert!(detail["cau"].as_array().unwrap().iter().all(|c| c.get("dang") == Some(&Value::Null)), "đề T31 cũ: dang = null");
    assert_no_answer_leak(&detail);
    let (_, r) = app.call("POST", &format!("/api/exams/{id}/submit"), Some(json!({"answers": []})), &[]).await;
    assert_eq!(r["thang"].as_f64(), Some(4.0));
    assert!(r.get("huong_dan").is_none(), "đề T31 chữa theo vòng sửa, không trả hướng dẫn chấm khi nộp");
    // Đề T31 đang mở có thẻ trong kho đề, không link gốc.
    let (_, list) = app.call("GET", "/api/exam-bank", None, &[]).await;
    let c = card(&list, &f.slug);
    assert_eq!((c["co_the_lam"].clone(), c["nguon_url"].clone(), c["dap_an_loai"].clone()), (json!(true), Value::Null, json!("ai_soan_da_duyet")));
    db.drop().await;
}

/// Thu tiếng cô: đề làm được thì mọi lời chữa và gợi ý của nó có trong danh sách, đề chưa rõ quyền hay câu nháp thì không.
#[tokio::test]
async fn thu_tieng_chi_lay_loi_cua_de_lam_duoc() {
    let Some(db) = TestDb::new().await else { return };
    load_fixtures(&db.pool, true).await;
    let app = app(db.pool.clone(), false);
    let nb = exam_id(&db.pool, "vao-10-ninh-binh-2026-chinh-thuc").await;
    let (_, r) = app.call("POST", &format!("/api/exams/{nb}/submit"), Some(json!({"answers": []})), &[]).await;
    let lines = readclue_server::lines_to_record(&db.pool, false).await.unwrap();
    // Đề thật không có lượt sửa: nộp xong cô chữa ngay từng câu, và phát được tiếng đã thu của đúng lời ấy.
    for c in r["cau"].as_array().unwrap() {
        let k = &c["ket_qua"];
        assert_eq!(k["trang_thai"], "bo_sua", "{k}");
        let id = c["question_id"].as_str().unwrap();
        let said = k["loi_co"].as_array().unwrap();
        assert!(said.len() > 1, "{k}");
        for (i, l) in said.iter().enumerate() {
            let l = l["loi"].as_str().unwrap();
            assert!(lines.contains(l), "chưa liệt kê để thu tiếng: {l}");
            sqlx::query("INSERT INTO voice_clips (khoa, mp3) VALUES ($1, 'x') ON CONFLICT DO NOTHING").bind(readclue_server::clip_key("bac-nu", l)).execute(&db.pool).await.unwrap();
            let ask = json!({"lan_lam": r["lan_lam"], "giong": "bac-nu", "doan": i, "giai": k["giai"]});
            assert_eq!(app.call("POST", &format!("/api/questions/{id}/co-doc"), Some(ask), &[]).await.0, StatusCode::OK, "{l}");
        }
        let (status, _) = app.call("POST", &format!("/api/exams/{nb}/revise"), Some(json!({"lan_lam": r["lan_lam"], "answers": [{"question_id": id, "text": "x"}]})), &[]).await;
        assert_eq!(status, StatusCode::CONFLICT, "đề thật không sửa sau khi đã xem hướng dẫn chấm");
    }
    let has = |lines: &std::collections::BTreeSet<String>, h: &str| lines.iter().any(|l| l.contains(h));
    let open = hints(&db.pool, nb).await;
    assert!(!open.is_empty() && open.iter().all(|h| has(&lines, h)));
    let closed = hints(&db.pool, exam_id(&db.pool, "vao-10-ha-noi-2026-chinh-thuc").await).await;
    assert!(!closed.is_empty() && !closed.iter().any(|h| has(&lines, h)), "đề chưa rõ quyền không thu");

    sqlx::query("UPDATE questions SET status = 'draft' WHERE exam_id = $1").bind(nb).execute(&db.pool).await.unwrap();
    let lines = readclue_server::lines_to_record(&db.pool, true).await.unwrap();
    assert!(!open.iter().any(|h| has(&lines, h)), "câu nháp của đề thi không thu");
    db.drop().await;
}

async fn hints(pool: &PgPool, exam: Uuid) -> Vec<String> {
    sqlx::query_scalar("SELECT r->>'goi_y' FROM questions, jsonb_array_elements(rubric) r WHERE exam_id = $1 AND r->>'goi_y' <> ''").bind(exam).fetch_all(pool).await.unwrap()
}
