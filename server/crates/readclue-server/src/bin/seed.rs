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

use std::path::{Path, PathBuf};

use anyhow::{bail, Context};
use readclue_server::content::{check, upsert, SeedPassage};
use readclue_server::coverage::Coverage;
use readclue_server::export::{approved_in_db, export_approved};
use readclue_server::text::features;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let mut dir = None;
    let mut to = None;
    let (mut approve, mut only_check, mut with_db, mut export) = (false, false, false, false);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--approve-demo" => approve = true,
            "--check" => only_check = true,
            "--db" => with_db = true,
            "--export-approved" => export = true,
            "--to" => to = Some(PathBuf::from(args.next().context("--to cần một thư mục")?)),
            flag if flag.starts_with("--") => bail!("không hiểu tuỳ chọn {flag}"),
            _ => dir = Some(PathBuf::from(a)),
        }
    }
    let dir = dir.unwrap_or_else(|| "../content/seed".into());

    let mut files: Vec<_> = std::fs::read_dir(&dir).with_context(|| format!("đọc thư mục {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    if files.is_empty() {
        bail!("không có tệp .json nào trong {}", dir.display());
    }
    let mut passages = Vec::new();
    let mut coverage = Coverage::default();
    for f in &files {
        let p: SeedPassage = serde_json::from_str(&std::fs::read_to_string(f)?).with_context(|| format!("đọc {}", f.display()))?;
        check(&p)?;
        let feat = features(&p.body, p.genre == "tho");
        println!("{:<28} {:<10} lớp {}  mức {:>2}  {:>4} âm tiết  {:>5.1} âm tiết/câu  hiếm {:.2}  {} câu hỏi",
            p.slug, p.genre, p.grade, feat.level, feat.syllables, feat.avg_sentence_syllables, feat.rare_ratio, p.questions.len());
        coverage.add(&p, feat.level);
        passages.push((f.clone(), p));
    }
    if only_check {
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
    for (_, p) in &passages {
        upsert(&pool, p, approve).await?;
    }
    println!("Đã nạp {} văn bản{}.", passages.len(), if approve { " (câu hỏi mẫu đánh dấu đã duyệt để chạy thử; câu AI soạn vẫn là nháp)" } else { "" });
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
                println!("{:<28} {} câu đã duyệt (bỏ {} nháp, {} bị loại){}", p.slug, e.approved, e.drafts, e.rejected,
                    if e.explanations_lost > 0 { format!("; {} câu trắc nghiệm mất giải thích phương án vì người duyệt đã đổi lựa chọn (kho chưa lưu cột này)", e.explanations_lost) } else { String::new() });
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
