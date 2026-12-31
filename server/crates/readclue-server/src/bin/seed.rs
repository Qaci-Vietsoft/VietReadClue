//! Nạp ngữ liệu mẫu: `cargo run --bin seed -- ../content/seed [--approve-demo] [--check [--db]]`.
//!
//! `--check` chỉ kiểm tệp (giấy phép, đáp án, neo căn cứ), in độ khó và báo cáo độ phủ kho, không
//! cần cơ sở dữ liệu. Thêm `--db` (cần `DATABASE_URL`) để so số câu đã duyệt trong kho với trong tệp.
//! `--approve-demo` đánh dấu câu hỏi mẫu (nguồn `seed`, chưa có bản ghi duyệt) là đã duyệt để chạy
//! thử. Câu hỏi mẫu do AI soạn: giáo viên thật phải duyệt lại trước khi dùng với học sinh. Câu
//! nguồn `ai` (tệp của `draft-content`) luôn nạp ở trạng thái nháp.
//!
//! `--export-approved [--to <thư mục>]`: ghi câu đã duyệt trong kho về tệp của từng văn bản trong
//! thư mục (hoặc sang thư mục `--to`, ví dụ `content/drafts` → `content/seed`).
//!
//! Đề thi thử: `cargo run --bin seed -- ../content/exams [--check]`. Mẫu đề nằm ở
//! `<thư mục>/templates/*.json`; tệp có khoá `mau` là tệp đề. Câu đề nguồn `ai` chỉ được duyệt
//! khi tệp có bản ghi `review` (bỏ qua `--approve-demo`).
//!
//! Đề mới trên tác phẩm chưa xin phép: `seed ../corpus/private/de-moi --templates ../content/exams/templates`.
//! Ngoài `corpus/private/`, văn bản quyền `unverified` bị từ chối.
//!
//! Kho đề thật (T38): `cargo run --bin seed -- ../corpus/private/exams [--check] [--approve-demo]
//! [--taxonomy <tệp>]`. Tệp có khoá `ma` là tệp đề chuẩn hoá (`<ma>.json`, có thể nằm trong thư mục
//! con theo năm). Bảng dạng câu hỏi mặc định `../content/taxonomy/question-types.json`. `--check`
//! báo mọi lỗi của từng tệp (thiếu link gốc, dạng lạ, quyền thiếu người xác nhận, câu AI trong đề
//! chính thức...) và câu sẽ nạp ở nháp; tệp ghi `xac_minh: chua_tim_thay` được bỏ qua.
//!
//! Lời giải soạn sẵn: `cargo run --bin seed -- ../corpus/private/giai-thich [--check]`. Tệp có khoá `giai_thich`; văn bản và
//! đáp án để kiểm lấy ở `content/seed`, `content/drafts`. Nạp vào ở trạng thái chờ duyệt (`/duyet`, thẻ Lời giải của cô),
//! `--approve-demo` không duyệt thay; chạy lại không đè lên lời đã có người duyệt.
//!
//! Lớp mẫu giả lập (T28): `cargo run --bin seed -- --demo --teacher-email <email>` trên cơ sở dữ liệu demo
//! riêng, với `READCLUE_DEMO_MODE=true`. Chạy lại thì xoá lớp mẫu và dựng lại y như cũ.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context};
use readclue_server::content::{check, is_private, practice_problems, upsert, SeedPassage, Sources};
use readclue_server::coverage::Coverage;
use readclue_server::exam::{self, ExamFile, ExamTemplate};
use readclue_server::exam_bank::{self, BankFile, Taxonomy};
use readclue_server::exam_style;
use readclue_server::giai_soan::{self, Pack};
use readclue_server::export::{approved_in_db, export_approved};
use readclue_server::text::features;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

/// Bảng dạng câu hỏi: `--taxonomy` nếu có, không thì tìm ở `content/taxonomy` của repo.
fn find_taxonomy(given: Option<PathBuf>) -> anyhow::Result<Option<Taxonomy>> {
    if let Some(p) = given {
        return Ok(Some(Taxonomy::read(&p)?));
    }
    let candidates = [
        PathBuf::from("../content/taxonomy/question-types.json"),
        PathBuf::from("content/taxonomy/question-types.json"),
        PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/taxonomy/question-types.json")),
    ];
    candidates.iter().find(|p| p.is_file()).map(|p| Taxonomy::read(p)).transpose()
}

fn json_files(dir: &Path) -> anyhow::Result<Vec<std::path::PathBuf>> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .with_context(|| format!("đọc thư mục {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    Ok(files)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let mut dir = None;
    let mut to = None;
    let mut taxonomy_path = None;
    let mut templates_path = None;
    let (mut demo, mut teacher_email) = (false, std::env::var("READCLUE_DEMO_TEACHER_EMAIL").unwrap_or_default());
    let (mut approve, mut only_check, mut with_db, mut export) = (false, false, false, false);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--approve-demo" => approve = true,
            "--check" => only_check = true,
            "--db" => with_db = true,
            "--export-approved" => export = true,
            "--to" => to = Some(PathBuf::from(args.next().context("--to cần một thư mục")?)),
            "--demo" => demo = true,
            "--teacher-email" => teacher_email = args.next().context("--teacher-email cần một email")?,
            "--templates" => templates_path = Some(PathBuf::from(args.next().context("--templates cần một thư mục")?)),
            "--taxonomy" => taxonomy_path = Some(PathBuf::from(args.next().context("--taxonomy cần một tệp")?)),
            flag if flag.starts_with("--") => bail!("không hiểu tuỳ chọn {flag}"),
            _ => dir = Some(PathBuf::from(a)),
        }
    }
    if demo {
        let script = std::fs::read_to_string(dir.unwrap_or_else(|| "../content/demo/answers.json".into())).context("đọc content/demo/answers.json")?;
        let pool = connect().await?;
        let built = readclue_server::demo::build(&pool, readclue_server::gate::demo_mode_from_env(), &teacher_email, &script).await?;
        println!("Đã dựng lớp mẫu {} với 25 học sinh giả lập, {} bài nộp.", built.code, built.submissions);
        match built.exam {
            Some(t) => println!("Đề thử trong lớp: {t}."),
            None => println!("Chưa có đề Hà Nội nào đủ câu đã duyệt: lớp mẫu chưa có phần đề thử."),
        }
        return Ok(());
    }
    let dir = dir.unwrap_or_else(|| "../content/seed".into());

    let files = exam_bank::json_files_recursive(&dir)?;
    let templates_dir = templates_path.unwrap_or_else(|| dir.join("templates"));
    let template_files = if templates_dir.is_dir() { json_files(&templates_dir)? } else { Vec::new() };
    if files.is_empty() && template_files.is_empty() {
        bail!("không có tệp .json nào trong {}", dir.display());
    }

    let mut templates: Vec<ExamTemplate> = Vec::new();
    for f in &template_files {
        let t = ExamTemplate::parse(&std::fs::read_to_string(f)?).with_context(|| format!("đọc {}", f.display()))?;
        println!("mẫu {:<22} {}", t.code, t.summary());
        templates.push(t);
    }

    // Danh sách nguồn nằm cạnh thư mục ngữ liệu (`content/sources.json`); thư mục khác thì bỏ qua bước này.
    let sources: Option<Sources> = match std::fs::read_to_string(dir.join("../sources.json")) {
        Ok(s) => Some(serde_json::from_str(&s).context("đọc content/sources.json")?),
        Err(_) => None,
    };
    let year = chrono::Datelike::year(&chrono::Utc::now());
    let mut passages = Vec::new();
    let mut coverage = Coverage::default();
    let mut exams: Vec<ExamFile> = Vec::new();
    let mut bank: Vec<(PathBuf, BankFile)> = Vec::new();
    let mut packs: Vec<Pack> = Vec::new();
    for f in &files {
        let raw: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(f)?).with_context(|| format!("đọc {}", f.display()))?;
        if raw.get("ma").is_some() {
            bank.push((f.clone(), BankFile::parse(&raw.to_string()).with_context(|| format!("đọc tệp đề {}", f.display()))?));
            continue;
        }
        if raw.get("giai_thich").is_some() {
            packs.push(serde_json::from_value(raw).with_context(|| format!("đọc lời giải soạn sẵn {}", f.display()))?);
            continue;
        }
        if raw.get("mau").is_some() {
            let mut e: ExamFile = serde_json::from_value(raw).with_context(|| format!("đọc tệp đề {}", f.display()))?;
            e.noi_bo = is_private(f);
            if let Some(s) = &sources {
                // Đề cũ nhóm tự viết chưa ghi người biên tập, nên chỉ kiểm tác phẩm hết bảo hộ.
                for v in e.van_ban.iter().filter(|v| v.passage.license == "public-domain") {
                    s.check(&v.passage, year).with_context(|| format!("tệp đề {}", f.display()))?;
                }
            }
            exams.push(e);
            continue;
        }
        let p: SeedPassage = serde_json::from_value(raw).with_context(|| format!("đọc {}", f.display()))?;
        check(&p)?;
        if let Some(s) = &sources {
            s.check(&p, year)?;
        }
        let feat = features(&p.body, p.genre == "tho");
        println!("{:<28} {:<10} lớp {}  mức {:>2}  {:>4} âm tiết  {:>5.1} âm tiết/câu  hiếm {:.2}  {} câu hỏi",
            p.slug, p.genre, p.grade, feat.level, feat.syllables, feat.avg_sentence_syllables, feat.rare_ratio, p.questions.len());
        coverage.add(&p, feat.level);
        passages.push((f.clone(), p));
    }

    let taxonomy = find_taxonomy(taxonomy_path)?;
    check_style(&templates, &exams, taxonomy.as_ref())?;
    let practice: Vec<String> = passages.iter().flat_map(|(_, p)| practice_problems(p)).collect();
    if !practice.is_empty() {
        eprintln!("\nLỗi câu hỏi bài luyện:\n{}", practice.join("\n"));
        bail!("{} lỗi câu hỏi bài luyện", practice.len());
    }
    let practice_slugs: Vec<&str> = passages.iter().map(|(_, p)| p.slug.as_str()).collect();
    for (e, (t, c)) in exams.iter().zip(exam::check_set(&templates, &exams, &practice_slugs)?) {
        let status = if c.open_problems.is_empty() {
            "mở".to_string()
        } else {
            format!("chưa mở: {}", c.open_problems.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "))
        };
        println!("đề {:<24} {} · {} văn bản · {}/{} câu đã duyệt · {status}", e.slug, t.ten, e.van_ban.len(), c.approved, t.cau.len());
    }
    if !bank.is_empty() {
        let tax = taxonomy.as_ref().context("tệp đề thật cần bảng dạng câu hỏi: không tìm thấy content/taxonomy/question-types.json (dùng --taxonomy)")?;
        check_bank(&mut bank, tax, approve)?;
    }
    let explained = check_packs(&packs)?;
    if only_check {
        if passages.is_empty() && exams.is_empty() && templates.is_empty() {
            return Ok(());
        }
        print!("{}", coverage.render());
        if with_db {
            compare_with_db(&connect().await?, &passages).await?;
        }
        return Ok(());
    }
    let pool = connect().await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    if export {
        return export_all(&pool, &passages, to.as_deref().unwrap_or(&dir)).await;
    }
    for t in &templates {
        exam::upsert_template(&pool, t).await?;
    }
    for (_, p) in &passages {
        upsert(&pool, p, approve).await?;
    }
    for e in &exams {
        exam::upsert_exam(&pool, e, approve).await?;
    }
    if let Some(tax) = &taxonomy {
        tax.upsert(&pool).await?;
    }
    for (_, f) in &bank {
        exam_bank::upsert(&pool, f, taxonomy.as_ref().expect("đã kiểm bảng dạng"), approve).await?;
    }
    if !packs.is_empty() {
        let n = giai_soan::load(&pool, &explained).await?;
        for t in &n.thieu {
            println!("bỏ qua, kho chưa có câu này: {t}");
        }
        println!("Lời giải soạn sẵn: {} lời mới, {} lời thay chữ, {} lời giữ nguyên, {} lời bỏ qua. Lời mới chờ duyệt ở /duyet, học sinh chưa nghe được.", n.moi, n.sua, n.giu, n.thieu.len());
        if passages.is_empty() && exams.is_empty() && bank.is_empty() && templates.is_empty() {
            return Ok(());
        }
    }
    if !bank.is_empty() {
        println!("Đã nạp {} đề thật (văn bản chưa ghi quyền mang quyền \"chưa rõ\", không hiện cho học sinh trên bản mạng).", bank.len());
    }
    println!(
        "Đã nạp {} văn bản, {} mẫu đề, {} đề{}.",
        passages.len(),
        templates.len(),
        exams.len(),
        if approve { " (câu hỏi mẫu đánh dấu đã duyệt để chạy thử; câu AI soạn và câu đề nguồn ai vẫn là nháp trừ khi tệp có bản ghi duyệt)" } else { "" }
    );
    Ok(())
}

/// Kiểm lời giải soạn sẵn với văn bản và đáp án trong `content/seed`, `content/drafts`. In hết lỗi rồi mới dừng.
fn check_packs(packs: &[Pack]) -> anyhow::Result<Vec<giai_soan::Ready>> {
    if packs.is_empty() {
        return Ok(Vec::new());
    }
    let roots = [PathBuf::from("../content"), PathBuf::from("content"), PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content"))];
    let root = roots.iter().find(|r| r.join("seed").is_dir()).context("không tìm thấy content/seed để kiểm lời giải")?;
    let (mut ready, mut errors) = (Vec::new(), Vec::new());
    for pack in packs {
        let Some(file) = ["seed", "drafts"].iter().map(|d| root.join(d).join(format!("{}.json", pack.bai))).find(|f| f.is_file()) else {
            errors.push(format!("{}: không có văn bản này trong content/seed hay content/drafts", pack.bai));
            continue;
        };
        let p: SeedPassage = serde_json::from_str(&std::fs::read_to_string(&file)?).with_context(|| format!("đọc {}", file.display()))?;
        match giai_soan::check(pack, &p) {
            Ok(r) => {
                println!("{:<28} {} câu, {} lời giải soạn sẵn", pack.bai, pack.giai_thich.len(), r.len());
                ready.extend(r);
            }
            Err(e) => errors.extend(e),
        }
    }
    if !errors.is_empty() {
        eprintln!("\nLỗi lời giải soạn sẵn:\n{}", errors.join("\n"));
        bail!("{} lỗi lời giải soạn sẵn", errors.len());
    }
    Ok(ready)
}

/// Kiểm phong cách ra đề: dạng câu trong mẫu có thật, và mỗi đề theo đúng khung, không quá dễ.
/// In hết lỗi của mọi đề rồi mới dừng.
fn check_style(templates: &[ExamTemplate], exams: &[ExamFile], tax: Option<&Taxonomy>) -> anyhow::Result<()> {
    // Có dữ liệu đề thật trên máy thì kiểm thêm lời hỏi không chép của đề thật.
    let real = if exams.is_empty() { exam_style::RealPrompts::default() } else { exam_style::RealPrompts::read(Path::new("../corpus/private/exams"))? };
    let mut errors = Vec::new();
    for t in templates {
        for d in t.cau.iter().flat_map(|c| &c.dang) {
            if !tax.context("mẫu đề có dạng câu nhưng không tìm thấy bảng dạng câu hỏi (dùng --taxonomy)")?.contains(d) {
                errors.push(format!("mẫu {}: dạng '{d}' không có trong bảng dạng câu hỏi", t.code));
            }
        }
    }
    for e in exams {
        if let Some(t) = templates.iter().find(|t| t.code == e.mau) {
            errors.extend(exam_style::problems(t, e).into_iter().chain(real.problems(e)).map(|p| format!("đề {}: {p}", e.slug)));
        }
    }
    if !errors.is_empty() {
        eprintln!("\nLỗi phong cách đề:\n{}", errors.join("\n"));
        bail!("{} lỗi phong cách đề", errors.len());
    }
    Ok(())
}

/// Kiểm mọi tệp đề thật, in báo cáo từng đề và tổng số theo loại đáp án; bỏ tệp `chua_tim_thay`.
/// Có lỗi thì in hết rồi dừng, không nạp gì.
fn check_bank(bank: &mut Vec<(PathBuf, BankFile)>, tax: &Taxonomy, approve: bool) -> anyhow::Result<()> {
    bank.retain(|(_, f)| {
        if f.not_found() {
            println!("đề {} · bỏ qua: chưa tìm thấy toàn văn", f.ma);
        }
        !f.not_found()
    });
    let mut errors = Vec::new();
    if let Err(e) = exam_bank::check_set(bank) {
        errors.push(e.to_string());
    }
    let (mut official, mut reference, mut missing) = (0, 0, 0);
    for (path, f) in bank.iter() {
        match f.check(tax, approve) {
            Ok(c) => {
                println!("{}", f.report(&c));
                let complete = f.cau.iter().all(|q| !q.huong_dan_cham.is_empty());
                match (complete, c.answer_source.as_str()) {
                    (true, "chinh_thuc") => official += 1,
                    (true, "tham_khao") => reference += 1,
                    _ => missing += 1,
                }
            }
            Err(e) => errors.push(format!("{}:\n  {}", path.display(), e.to_string().replace('\n', "\n  "))),
        }
    }
    println!("Đề thật: {} tệp · đủ hướng dẫn chấm chính thức {official}, tham khảo {reference}, thiếu {missing}.", bank.len());
    if !errors.is_empty() {
        eprintln!("\nLỗi tệp đề thật:\n{}", errors.join("\n"));
        bail!("{} lỗi trong tệp đề thật", errors.len());
    }
    Ok(())
}

async fn connect() -> anyhow::Result<PgPool> {
    let url = std::env::var("DATABASE_URL").context("thiếu DATABASE_URL")?;
    Ok(PgPoolOptions::new().max_connections(2).connect(&url).await?)
}

/// Dựng hết các tệp trước (mỗi tệp đã qua bước kiểm), rồi mới ghi: một tệp lỗi thì không ghi tệp nào.
async fn export_all(pool: &PgPool, passages: &[(PathBuf, SeedPassage)], to: &Path) -> anyhow::Result<()> {
    let mut ready = Vec::new();
    for (file, p) in passages {
        let name = file.file_name().expect("tệp có tên");
        match export_approved(pool, p).await? {
            None => println!("{:<28} bỏ qua: kho chưa có văn bản này", p.slug),
            Some(e) if e.approved == 0 => println!("{:<28} bỏ qua: chưa có câu đã duyệt ({} nháp, {} bị loại)", p.slug, e.drafts, e.rejected),
            Some(e) => {
                println!("{:<28} {} câu đã duyệt (bỏ {} nháp, {} bị loại)", p.slug, e.approved, e.drafts, e.rejected);
                ready.push((to.join(name), e.passage));
            }
        }
    }
    std::fs::create_dir_all(to).with_context(|| format!("tạo thư mục {}", to.display()))?;
    for (path, p) in &ready {
        std::fs::write(path, format!("{}\n", serde_json::to_string_pretty(p)?)).with_context(|| format!("ghi {}", path.display()))?;
    }
    println!("Đã ghi {} tệp vào {}.", ready.len(), to.display());
    Ok(())
}

/// So số câu đã duyệt thật trong kho với số câu có bản ghi duyệt trong tệp.
async fn compare_with_db(pool: &PgPool, passages: &[(PathBuf, SeedPassage)]) -> anyhow::Result<()> {
    let mut behind = 0;
    println!("\nSo với kho (câu đã duyệt, không tính duyệt sẵn demo-seed):");
    for (_, p) in passages {
        let in_db = approved_in_db(pool, &p.slug).await?;
        let in_file = p.questions.iter().filter(|q| q.review.is_some()).count() as i64;
        if in_db != in_file {
            behind += 1;
            println!("  {:<28} kho {in_db}, tệp {in_file}", p.slug);
        }
    }
    if behind == 0 {
        println!("  Tệp khớp với kho.");
    } else {
        println!("  {behind} văn bản lệch: chạy `seed --export-approved` để ghi câu đã duyệt về tệp.");
    }
    Ok(())
}
