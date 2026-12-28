//! Vận hành lớp thử nghiệm (T29). Chạy bằng `DATABASE_URL` của bản thử nghiệm:
//!
//! ```text
//! cargo run --bin pilot -- enroll --class K7M2QP --day1 2027-01-11 --exam-a <id> --exam-b <id>
//! cargo run --bin pilot -- group  --class K7M2QP     # sau khi đề trước đóng
//! cargo run --bin pilot -- price  --class K7M2QP     # mở gửi báo cáo kèm giá
//! cargo run --bin pilot -- end    --class K7M2QP     # chốt số liệu, xoá bảng nối
//! ```

use anyhow::{bail, Context, Result};
use readclue_server::pilot;
use sqlx::PgPool;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opt = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).map(String::as_str).with_context(|| format!("thiếu {name}"));
    let pool = PgPool::connect(&std::env::var("DATABASE_URL").context("thiếu DATABASE_URL")?).await.context("không kết nối được PostgreSQL")?;
    let mut rng = rand::thread_rng();
    match args.first().map(String::as_str) {
        Some("enroll") => {
            let day1 = opt("--day1")?.parse().context("--day1 cần dạng YYYY-MM-DD")?;
            let n = pilot::enroll(&pool, opt("--class")?, day1, opt("--exam-a")?.parse()?, opt("--exam-b")?.parse()?, &mut rng).await?;
            println!("Đã ghi danh {n} học sinh, ngày 1 là {day1}.");
        }
        Some("group") => {
            let (a, b) = pilot::group(&pool, opt("--class")?, &mut rng).await?;
            println!("Đã chia nhóm: {a} em làm bài giáo viên giao, {b} em tự chọn.");
        }
        Some("price") => {
            pilot::open_price(&pool, opt("--class")?).await?;
            println!("Đã mở giai đoạn gửi báo cáo kèm giá.");
        }
        Some("end") => println!("Đã kết thúc. Số liệu chốt:\n{}", serde_json::to_string_pretty(&pilot::end(&pool, opt("--class")?).await?)?),
        _ => bail!("dùng: pilot enroll|group|price|end --class <mã lớp> …"),
    }
    Ok(())
}
