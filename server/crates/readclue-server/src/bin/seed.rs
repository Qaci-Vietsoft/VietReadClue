//! Nạp ngữ liệu mẫu: `cargo run --bin seed -- ../content/seed [--approve-demo] [--check]`.
//!
//! `--check` chỉ kiểm tệp (giấy phép, đáp án, neo căn cứ) và in độ khó, không cần cơ sở dữ liệu.
//! `--approve-demo` đánh dấu câu hỏi mẫu là đã duyệt để chạy thử. Câu hỏi mẫu do AI soạn:
//! giáo viên thật phải duyệt lại trước khi dùng với học sinh.

use anyhow::{bail, Context};
use readclue_server::content::{check, upsert, SeedPassage};
use readclue_server::text::features;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = args.iter().find(|a| !a.starts_with("--")).cloned().unwrap_or_else(|| "../content/seed".into());
    let approve = args.iter().any(|a| a == "--approve-demo");
    let only_check = args.iter().any(|a| a == "--check");

    let mut files: Vec<_> = std::fs::read_dir(&dir).with_context(|| format!("đọc thư mục {dir}"))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    if files.is_empty() {
        bail!("không có tệp .json nào trong {dir}");
    }
    let mut passages = Vec::new();
    for f in &files {
        let p: SeedPassage = serde_json::from_str(&std::fs::read_to_string(f)?).with_context(|| format!("đọc {}", f.display()))?;
        check(&p)?;
        let feat = features(&p.body, p.genre == "tho");
        println!("{:<28} {:<10} lớp {}  mức {:>2}  {:>4} âm tiết  {:>5.1} âm tiết/câu  hiếm {:.2}  {} câu hỏi",
            p.slug, p.genre, p.grade, feat.level, feat.syllables, feat.avg_sentence_syllables, feat.rare_ratio, p.questions.len());
        passages.push(p);
    }
    if only_check {
        return Ok(());
    }
    let url = std::env::var("DATABASE_URL").context("thiếu DATABASE_URL")?;
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    for p in &passages {
        upsert(&pool, p, approve).await?;
    }
    println!("Đã nạp {} văn bản{}.", passages.len(), if approve { " (câu hỏi đánh dấu đã duyệt để chạy thử)" } else { "" });
    Ok(())
}
