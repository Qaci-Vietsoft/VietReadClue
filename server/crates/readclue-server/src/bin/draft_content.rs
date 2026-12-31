//! Soạn nháp 5 câu hỏi đúng cấu trúc đề vào 10 cho từng tệp văn bản:
//! `cargo run --bin draft-content -- <tệp.txt>... [--out ../content/drafts] [--force]`.
//!
//! Soạn cả đề Đọc hiểu tự luận theo khung đề thật (đề vào 10, cuối kì I lớp 6, 7…):
//! `cargo run --bin draft-content -- --exam cuoi-ki-1-lop-7-2026 <tệp.txt>... [--out ../content/exams]`.
//! Khung nằm ở `../content/exams/templates/<mã>.json`; đề sai khung hoặc quá dễ thì không ghi tệp
//! (xem `exam_style`).
//!
//! Có `../corpus/private/exams` thì kèm vài lời hỏi của đề thật làm mẫu giọng và chặn chép lại nguyên câu.
//! Tác phẩm chưa xin phép (`license: unverified`) phải để dưới `corpus/private/`, `--out` cũng vậy.
//!
//! Tệp văn bản có phần đầu kiểu front matter (`title`, `author`, `source`, `license`,
//! `license_note`, `genre`, `grade`, `in_textbook`), slug lấy từ tên tệp. Mô hình cấu hình bằng
//! `READCLUE_LLM_URL`, `READCLUE_LLM_MODEL`, `READCLUE_LLM_API_KEY` như máy chủ; mọi lời gọi đi qua
//! `llm-gateway` (che định danh). Tệp nháp ghi ra luôn nạp ở trạng thái nháp: nạp bằng
//! `seed ../content/drafts`, duyệt trên `/duyet`, rồi `seed --export-approved`.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{bail, Context};
use readclue_server::drafting::{draft_exam_file, draft_file};
use readclue_server::exam::ExamTemplate;
use readclue_server::exam_bank::Taxonomy;
use readclue_server::exam_style::RealPrompts;
use readclue_server::gateway_from_env_with_timeout;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let mut inputs = Vec::new();
    let mut out: Option<PathBuf> = None;
    let mut exam: Option<String> = None;
    let mut force = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--out" => out = Some(PathBuf::from(args.next().context("--out cần một thư mục")?)),
            "--force" => force = true,
            "--exam" => exam = Some(args.next().context("--exam cần mã khung đề (ví dụ ha-noi-2026)")?),
            flag if flag.starts_with("--") => bail!("không hiểu tuỳ chọn {flag}"),
            _ => inputs.push(PathBuf::from(a)),
        }
    }
    if inputs.is_empty() {
        bail!("cách dùng: draft-content [--exam <mã khung>] <tệp.txt>... [--out <thư mục>] [--force]");
    }
    let khung = match &exam {
        None => None,
        Some(code) => {
            let path = PathBuf::from(format!("../content/exams/templates/{code}.json"));
            let raw = std::fs::read_to_string(&path).with_context(|| format!("không đọc được khung đề {}", path.display()))?;
            Some((ExamTemplate::parse(&raw)?, Taxonomy::read(&PathBuf::from("../content/taxonomy/question-types.json"))?))
        }
    };
    let out = out.unwrap_or_else(|| PathBuf::from(if khung.is_some() { "../content/exams" } else { "../content/drafts" }));
    let real = if khung.is_some() { RealPrompts::read(&PathBuf::from("../corpus/private/exams"))? } else { RealPrompts::default() };
    let gateway = gateway_from_env_with_timeout(Duration::from_secs(180))?;
    let mut failed = 0;
    for input in &inputs {
        let started = Instant::now();
        let done = match &khung {
            Some((t, tax)) => draft_exam_file(gateway.as_deref(), t, tax, &real, input, &out, force).await,
            None => draft_file(gateway.as_deref(), input, &out, force).await.map(|(path, d)| (path, d.attempts)),
        };
        match done {
            Ok((path, attempts)) => println!("{}: ghi {} ({attempts} lần gọi mô hình, {:.0} giây)", input.display(), path.display(), started.elapsed().as_secs_f32()),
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
