//! Soi máy chấm tự luận bằng các luật luôn phải đúng (`probe.rs`), không cần nhãn giáo viên:
//! `cargo run --bin soi-cham -- [--chi-tu-khoa] [--lan 2] [--moi-phut 14] [--bao-cao <tệp.json>]`.
//!
//! Bài làm: bản nháp `../content/eval/nhap/*.csv` và bài dựng tự động cho mọi đề trong
//! `../content/exams`. Không thay cho `eval-grading`: đạt hết ở đây chưa đủ để bật AI chấm.
//!
//! Thử mô hình khác trên kernel GPU: `--xuat <tệp.jsonl>` ghi lời dặn và bài làm giả lập, chạy mô hình ở
//! nơi khác, rồi `--tra-loi <tệp.jsonl>` (mỗi dòng `{"id", "tra_loi"}`) chấm câu trả lời qua đúng
//! `merge_model` của máy chủ. Mỗi tệp trả lời là một lượt chạy; cho nhiều `--tra-loi` để so các lượt.
//! Mã thoát: 0 mọi luật đạt, 1 có luật chưa đạt, 2 lỗi cấu hình.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{bail, Context};
use llm_gateway::{system_prompt, Task};
use readclue_server::eval::{cham_bai, DuongCham, KetQuaMay, KhoCauHoi};
use readclue_server::grading::{grade_prompt, merge_model};
use readclue_server::probe::{bang, dao_dong, lech_khi_bo_dau, tu_csv, tu_de, KetQua, PhepThu};
use serde_json::json;

fn tep(dir: &str, duoi: &str) -> anyhow::Result<Vec<PathBuf>> {
    let mut v: Vec<_> = std::fs::read_dir(dir).with_context(|| format!("đọc {dir}"))?.filter_map(|e| Some(e.ok()?.path())).filter(|p| p.extension().is_some_and(|x| x == duoi)).collect();
    v.sort();
    Ok(v)
}

fn nap() -> anyhow::Result<Vec<PhepThu>> {
    let mut kho = KhoCauHoi::default();
    kho.nap_thu_muc("seed", Path::new("../content/seed"), true)?;
    let mut out = Vec::new();
    for p in tep("../content/eval/nhap", "csv")? {
        out.extend(tu_csv(&std::fs::read_to_string(&p)?, &kho)?);
    }
    for p in tep("../content/exams", "json")? {
        out.extend(tu_de(&serde_json::from_str(&std::fs::read_to_string(&p)?).with_context(|| p.display().to_string())?));
    }
    Ok(out)
}

/// Câu trả lời của mô hình chạy ở nơi khác, theo mã bài.
fn doc_tra_loi(p: &Path) -> anyhow::Result<HashMap<String, String>> {
    let mut m = HashMap::new();
    for (i, l) in std::fs::read_to_string(p).with_context(|| format!("đọc {}", p.display()))?.lines().enumerate() {
        let v: serde_json::Value = serde_json::from_str(l).with_context(|| format!("{} dòng {}", p.display(), i + 1))?;
        let (Some(id), Some(t)) = (v["id"].as_str(), v["tra_loi"].as_str()) else { bail!("{} dòng {}: cần id và tra_loi", p.display(), i + 1) };
        m.insert(id.to_string(), t.to_string());
    }
    Ok(m)
}

async fn chay() -> anyhow::Result<bool> {
    let (mut tu_khoa, mut lan, mut moi_phut, mut bao_cao) = (false, 1usize, 14u64, None::<PathBuf>);
    let (mut xuat, mut tra_loi) = (None::<PathBuf>, Vec::<PathBuf>::new());
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut gia_tri = || args.next().with_context(|| format!("{a} cần một giá trị"));
        match a.as_str() {
            "--chi-tu-khoa" => tu_khoa = true,
            "--lan" => lan = gia_tri()?.parse()?,
            "--moi-phut" => moi_phut = gia_tri()?.parse()?,
            "--bao-cao" => bao_cao = Some(gia_tri()?.into()),
            "--xuat" => xuat = Some(gia_tri()?.into()),
            "--tra-loi" => tra_loi.push(gia_tri()?.into()),
            khac => bail!("tham số lạ: {khac}"),
        }
    }
    if lan == 0 || moi_phut == 0 {
        bail!("--lan và --moi-phut phải lớn hơn 0");
    }
    if let Some(p) = xuat {
        let dan = system_prompt(&Task::Grade);
        let dong: Vec<String> = nap()?
            .iter()
            .map(|t| json!({ "id": t.bai.id, "system": dan, "user": grade_prompt(&t.bai.body, &t.bai.prompt, &t.bai.rubric, &t.bai.bai_lam) }).to_string())
            .collect();
        std::fs::write(&p, dong.join("\n") + "\n").with_context(|| format!("ghi {}", p.display()))?;
        println!("{} bài → {}", dong.len(), p.display());
        return Ok(true);
    }
    let duong = if tu_khoa || !tra_loi.is_empty() {
        DuongCham::TuKhoa
    } else {
        dotenvy::dotenv().ok();
        let gateway = readclue_server::gateway_from_env()?.context("thiếu cấu hình mô hình (READCLUE_LLM_URL…); hoặc dùng --chi-tu-khoa")?;
        DuongCham::MoHinh { gateway, ten_mo_hinh: std::env::var("READCLUE_LLM_MODEL").unwrap_or_default() }
    };
    let mut kq: Vec<KetQua> = nap()?.into_iter().map(|phep| KetQua { phep, lan: Vec::new() }).collect();
    let mut nhip = tokio::time::interval(Duration::from_millis(60_000 / moi_phut));
    nhip.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    for p in &tra_loi {
        let m = doc_tra_loi(p)?;
        for k in &mut kq {
            let b = &k.phep.bai;
            let r = m.get(&b.id).and_then(|t| merge_model(&b.bai_lam, &b.rubric, t));
            k.lan.push(r.map(|g| KetQuaMay { y: g.items.iter().map(|v| v.dat).collect(), diem: g.diem }));
        }
    }
    if !tra_loi.is_empty() {
        lan = 0;
    }
    for _ in 0..lan {
        for k in &mut kq {
            let mut ra = None;
            for cho in [0, 20, 40] {
                if !tu_khoa {
                    tokio::time::sleep(Duration::from_secs(cho)).await;
                    nhip.tick().await;
                }
                match tokio::time::timeout(Duration::from_secs(30), cham_bai(&duong, &k.phep.bai)).await {
                    Ok(Ok(r)) => {
                        ra = Some(r);
                        break;
                    }
                    Ok(Err(e)) => eprintln!("{}: {e}", k.phep.bai.id),
                    Err(_) => eprintln!("{}: quá 30 giây", k.phep.bai.id),
                }
            }
            k.lan.push(ra);
        }
    }

    println!("{:<24}{:>10}{:>12}{:>8}   luật", "kiểu bài", "đúng luật", "từ khoá", "lỗi");
    let mut dat_het = true;
    for (kieu, d) in bang(&kq) {
        dat_het &= d.dat == d.tong;
        println!("{:<24}{:>10}{:>12}{:>8}   {}", kieu.ten(), format!("{}/{}", d.dat, d.tong), format!("{}/{}", d.dat_tu_khoa, d.tong), d.loi, kieu.luat());
    }
    let (lech, so) = lech_khi_bo_dau(&kq);
    println!("\nBỏ dấu làm đổi phán định: {}/{so} câu {lech:?}", lech.len());
    let (doi, du) = dao_dong(&kq);
    if du > 0 {
        println!("Phán định đổi giữa các lần chạy: {doi}/{du} bài");
    }
    println!("\nBài trái luật:");
    for k in kq.iter().filter(|k| k.dat() == Some(false)) {
        let diem: Vec<String> = k.lan.iter().map(|l| l.as_ref().map_or("lỗi".into(), |r| format!("{:.2}{:?}", r.diem, r.y))).collect();
        println!("- {} [{}] {}\n    hỏi: {}\n    ý: {}\n    bài: {}", k.phep.bai.id, k.phep.kieu.luat(), diem.join(" "), k.phep.bai.prompt, k.phep.bai.rubric.iter().map(|p| p.y.as_str()).collect::<Vec<_>>().join(" | "), k.phep.bai.bai_lam.replace('\n', " / "));
    }
    if let Some(p) = bao_cao {
        let bai: Vec<_> = kq.iter().map(|k| json!({ "id": k.phep.bai.id, "kieu": k.phep.kieu.ten(), "muc": k.phep.bai.muc, "dat_luat": k.dat(), "lan": k.lan.iter().map(|l| l.as_ref().map(|r| json!({ "y": r.y, "diem": r.diem }))).collect::<Vec<_>>() })).collect();
        let ngoai = tra_loi.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ");
        let ten = match &duong {
            _ if !tra_loi.is_empty() => &ngoai,
            DuongCham::TuKhoa => "từ khoá",
            DuongCham::MoHinh { ten_mo_hinh, .. } => ten_mo_hinh,
        };
        let theo_kieu: Vec<_> = bang(&kq).into_iter().map(|(k, d)| json!({ "kieu": k.ten(), "luat": k.luat(), "tong": d.tong, "dung_luat": d.dat, "tu_khoa_dung_luat": d.dat_tu_khoa, "loi": d.loi })).collect();
        let v = json!({ "may": ten, "ghi_chu": "Phép thử tính chất, không phải nhãn giáo viên; không dùng để bật AI chấm.", "so_lan": lan.max(tra_loi.len()), "theo_kieu": theo_kieu, "bo_dau_doi_phan_dinh": { "cau": lech, "tong": so }, "doi_giua_cac_lan": { "bai": doi, "tong": du }, "bai": bai });
        std::fs::write(&p, format!("{}\n", serde_json::to_string_pretty(&v)?)).with_context(|| format!("ghi {}", p.display()))?;
    }
    Ok(dat_het)
}

#[tokio::main]
async fn main() {
    std::process::exit(match chay().await {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(e) => {
            eprintln!("lỗi: {e:#}");
            2
        }
    });
}
