//! Nạp ngữ liệu mẫu: `cargo run --bin seed -- ../content/seed [--approve-demo] [--check]`.
//!
//! `--check` chỉ kiểm tệp (giấy phép, đáp án, neo căn cứ) và in độ khó, không cần cơ sở dữ liệu.
//! `--approve-demo` đánh dấu câu hỏi mẫu là đã duyệt để chạy thử. Câu hỏi mẫu do AI soạn:
//! giáo viên thật phải duyệt lại trước khi dùng với học sinh.
//!
//! Đề thi thử: `cargo run --bin seed -- ../content/exams [--check]`. Mẫu đề nằm ở
//! `<thư mục>/templates/*.json`; tệp có khoá `mau` là tệp đề. Câu đề nguồn `ai` chỉ được duyệt
//! khi tệp có bản ghi `review` (bỏ qua `--approve-demo`).

use std::path::Path;

use anyhow::{bail, Context};
use readclue_server::content::{check, upsert, SeedPassage};
use readclue_server::exam::{self, ExamFile, ExamTemplate};
use readclue_server::text::features;
use sqlx::postgres::PgPoolOptions;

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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = args.iter().find(|a| !a.starts_with("--")).cloned().unwrap_or_else(|| "../content/seed".into());
    let approve = args.iter().any(|a| a == "--approve-demo");
    let only_check = args.iter().any(|a| a == "--check");

    let files = json_files(Path::new(&dir))?;
    let templates_dir = Path::new(&dir).join("templates");
    let template_files = if templates_dir.is_dir() { json_files(&templates_dir)? } else { Vec::new() };
    if files.is_empty() && template_files.is_empty() {
        bail!("không có tệp .json nào trong {dir}");
    }

    let mut templates: Vec<ExamTemplate> = Vec::new();
    for f in &template_files {
        let t = ExamTemplate::parse(&std::fs::read_to_string(f)?).with_context(|| format!("đọc {}", f.display()))?;
        println!("mẫu {:<22} {}", t.code, t.summary());
        templates.push(t);
    }

    let mut passages = Vec::new();
    let mut exams: Vec<ExamFile> = Vec::new();
    for f in &files {
        let raw: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(f)?).with_context(|| format!("đọc {}", f.display()))?;
        if raw.get("mau").is_some() {
            exams.push(serde_json::from_value(raw).with_context(|| format!("đọc tệp đề {}", f.display()))?);
            continue;
        }
        let p: SeedPassage = serde_json::from_value(raw).with_context(|| format!("đọc {}", f.display()))?;
        check(&p)?;
        let feat = features(&p.body, p.genre == "tho");
        println!("{:<28} {:<10} lớp {}  mức {:>2}  {:>4} âm tiết  {:>5.1} âm tiết/câu  hiếm {:.2}  {} câu hỏi",
            p.slug, p.genre, p.grade, feat.level, feat.syllables, feat.avg_sentence_syllables, feat.rare_ratio, p.questions.len());
        passages.push(p);
    }

    let practice_slugs: Vec<&str> = passages.iter().map(|p| p.slug.as_str()).collect();
    for (e, (t, c)) in exams.iter().zip(exam::check_set(&templates, &exams, &practice_slugs)?) {
        let status = if c.open_problems.is_empty() {
            "mở".to_string()
        } else {
            format!("chưa mở: {}", c.open_problems.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "))
        };
        println!("đề {:<24} {} · {} văn bản · {}/{} câu đã duyệt · {status}", e.slug, t.ten, e.van_ban.len(), c.approved, t.cau.len());
    }
    if only_check {
        return Ok(());
    }

    let url = std::env::var("DATABASE_URL").context("thiếu DATABASE_URL")?;
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    for t in &templates {
        exam::upsert_template(&pool, t).await?;
    }
    for p in &passages {
        upsert(&pool, p, approve).await?;
    }
    for e in &exams {
        exam::upsert_exam(&pool, e, approve).await?;
    }
    println!(
        "Đã nạp {} văn bản, {} mẫu đề, {} đề{}.",
        passages.len(),
        templates.len(),
        exams.len(),
        if approve { " (câu hỏi mẫu đánh dấu đã duyệt để chạy thử; câu đề nguồn ai chỉ duyệt theo tệp)" } else { "" }
    );
    Ok(())
}
