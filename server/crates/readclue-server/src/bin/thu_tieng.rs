//! Thu sẵn tiếng cô cho phần chữa bài, để trang thật không cần máy đọc.
//!
//!     cargo run --bin thu-tieng -- --thieu /tmp/tieng.json          # lời nào của câu đã duyệt chưa có tiếng
//!     /tmp/vieneu/bin/python giong/thu-san.py /tmp/tieng.json /tmp/tieng   # thu trên máy, xem `giong/thu-san.py`
//!     cargo run --bin thu-tieng -- --nap /tmp/tieng                 # nạp vào kho
//!
//! `--lai`: thu lại hết, `--thieu` liệt kê mọi lời và `--nap` thay tiếng cũ. `--ca-nhap` tính cả câu còn chờ duyệt. Chạy lại lúc nào cũng được: chỉ thu và nạp phần còn thiếu. Kho lấy từ `DATABASE_URL`.

use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;

use anyhow::{bail, Context};
use readclue_server::{clip_key, lines_to_record};
use serde_json::json;
use sqlx::postgres::PgPoolOptions;

/// Trang chỉ dùng một giọng: cô Mây miền Bắc.
const GIONG: &str = "bac-nu";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let (mut missing, mut load, mut drafts, mut again) = (None, None, false, false);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut path = || args.next().map(PathBuf::from).with_context(|| format!("{a} cần một đường dẫn"));
        match a.as_str() {
            "--thieu" => missing = Some(path()?),
            "--nap" => load = Some(path()?),
            "--ca-nhap" => drafts = true,
            "--lai" => again = true,
            _ => bail!("không hiểu {a}"),
        }
    }
    let url = std::env::var("DATABASE_URL").context("thiếu DATABASE_URL")?;
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    let lines: BTreeMap<String, String> = lines_to_record(&pool, drafts).await?.into_iter().map(|l| (clip_key(GIONG, &l), l)).collect();
    let have: HashSet<String> = sqlx::query_scalar("SELECT khoa FROM voice_clips").fetch_all(&pool).await?.into_iter().collect();
    let need: BTreeMap<_, _> = lines.iter().filter(|(k, _)| again || !have.contains(*k)).collect();
    println!("{} lời, cần thu {} lời ({} ký tự).", lines.len(), need.len(), need.values().map(|l| l.chars().count()).sum::<usize>());
    if let Some(to) = missing {
        let list: Vec<_> = need.iter().map(|(khoa, loi)| json!({ "khoa": khoa, "loi": loi })).collect();
        std::fs::write(&to, serde_json::to_string_pretty(&json!({ "giong": GIONG, "loi": list }))?)?;
    } else if let Some(dir) = load {
        let mut n = 0;
        for khoa in need.keys() {
            let file = dir.join(format!("{khoa}.mp3"));
            if !file.is_file() {
                continue;
            }
            let mp3 = std::fs::read(&file)?;
            if mp3.len() < 500 {
                bail!("{} hỏng: chỉ có {} byte", file.display(), mp3.len());
            }
            sqlx::query("INSERT INTO voice_clips (khoa, mp3) VALUES ($1, $2) ON CONFLICT (khoa) DO UPDATE SET mp3 = excluded.mp3, created_at = now()").bind(khoa).bind(&mp3).execute(&pool).await?;
            n += 1;
        }
        println!("Đã nạp {n} tiếng, {} lời không có tệp.", need.len() - n);
    }
    Ok(())
}
