//! Soạn nháp 5 câu hỏi đúng cấu trúc đề vào 10 cho từng tệp văn bản:
//! `cargo run --bin draft-content -- <tệp.txt>... [--out ../content/drafts] [--force]`.
//!
//! Tệp văn bản có phần đầu kiểu front matter (`title`, `author`, `source`, `license`,
//! `license_note`, `genre`, `grade`, `in_textbook`), slug lấy từ tên tệp. Mô hình cấu hình bằng
//! `READCLUE_LLM_URL`, `READCLUE_LLM_MODEL`, `READCLUE_LLM_API_KEY` như máy chủ; mọi lời gọi đi qua
//! `llm-gateway` (che định danh). Tệp nháp ghi ra luôn nạp ở trạng thái nháp: nạp bằng
//! `seed ../content/drafts`, duyệt trên `/duyet`, rồi `seed --export-approved`.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{bail, Context};
use readclue_server::drafting::draft_file;
use readclue_server::gateway_from_env_with_timeout;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let mut inputs = Vec::new();
    let mut out = PathBuf::from("../content/drafts");
    let mut force = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--out" => out = PathBuf::from(args.next().context("--out cần một thư mục")?),
            "--force" => force = true,
            flag if flag.starts_with("--") => bail!("không hiểu tuỳ chọn {flag}"),
            _ => inputs.push(PathBuf::from(a)),
        }
    }
    if inputs.is_empty() {
        bail!("cách dùng: draft-content <tệp.txt>... [--out ../content/drafts] [--force]");
    }
    let gateway = gateway_from_env_with_timeout(Duration::from_secs(180))?;
    let mut failed = 0;
    for input in &inputs {
        let started = Instant::now();
        match draft_file(gateway.as_deref(), input, &out, force).await {
            Ok((path, d)) => println!("{}: ghi {} ({} lần gọi mô hình, {:.0} giây)", input.display(), path.display(), d.attempts, started.elapsed().as_secs_f32()),
            Err(e) => {
                failed += 1;
                eprintln!("{}: LỖI {e:#}", input.display());
            }
        }
    }
    if failed > 0 {
        bail!("{failed}/{} tệp không soạn được", inputs.len());
    }
    Ok(())
}
