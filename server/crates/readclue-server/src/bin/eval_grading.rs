//! Đo chất lượng chấm trả lời ngắn so với nhãn giáo viên (T24):
//!
//! ```text
//! cargo run --bin eval-grading -- [--kiem | --chi-tu-khoa | --liet-ke-cau]
//!     [--tep ../content/eval/grading.jsonl] [--bao-cao <tệp.json>]
//!     [--seed ../content/seed] [--cau-hoi ../content/eval/questions] [--ten-cho-phep <tệp>]
//! ```
//!
//! - Mặc định: kiểm bộ đo rồi chấm bằng mô hình (`READCLUE_LLM_URL/MODEL/API_KEY` như máy chủ).
//! - `--kiem`: chỉ kiểm bộ đo, không gọi mô hình, không cần cơ sở dữ liệu. CI chạy chế độ này.
//! - `--chi-tu-khoa`: chấm bằng từ khoá rubric để có mốc so sánh, không kết luận ngưỡng.
//! - `--liet-ke-cau`: in mọi câu trả lời ngắn kèm `rubric_sha` để người gán nhãn điền.
//! - `--ten-cho-phep`: danh sách tên nhân vật được phép (mặc định `ten-nhan-vat.txt` cạnh tệp bộ đo).
//!
//! Mã thoát: 0 đạt ngưỡng (hoặc `--kiem` hợp lệ), 1 chưa đạt, 2 bộ đo hoặc cấu hình lỗi.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context};
use readclue_server::eval::{do_bo_do, doc_ten_cho_phep, kiem, kiem_bo_do, rubric_sha, CauHinhDo, DuongCham, KhoCauHoi};

struct ThamSo {
    kiem: bool,
    chi_tu_khoa: bool,
    liet_ke_cau: bool,
    tep: PathBuf,
    bao_cao: Option<PathBuf>,
    seed: PathBuf,
    cau_hoi: PathBuf,
    ten_cho_phep: Option<PathBuf>,
}

fn doc_tham_so() -> anyhow::Result<ThamSo> {
    let mut t = ThamSo {
        kiem: false,
        chi_tu_khoa: false,
        liet_ke_cau: false,
        tep: "../content/eval/grading.jsonl".into(),
        bao_cao: None,
        seed: "../content/seed".into(),
        cau_hoi: "../content/eval/questions".into(),
        ten_cho_phep: None,
    };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut gia_tri = || args.next().with_context(|| format!("{a} cần một giá trị"));
        match a.as_str() {
            "--kiem" => t.kiem = true,
            "--chi-tu-khoa" => t.chi_tu_khoa = true,
            "--liet-ke-cau" => t.liet_ke_cau = true,
            "--tep" => t.tep = gia_tri()?.into(),
            "--bao-cao" => t.bao_cao = Some(gia_tri()?.into()),
            "--seed" => t.seed = gia_tri()?.into(),
            "--cau-hoi" => t.cau_hoi = gia_tri()?.into(),
            "--ten-cho-phep" => t.ten_cho_phep = Some(gia_tri()?.into()),
            khac => bail!("tham số lạ: {khac}"),
        }
    }
    if [t.kiem, t.chi_tu_khoa, t.liet_ke_cau].iter().filter(|x| **x).count() > 1 {
        bail!("chỉ chọn một trong --kiem, --chi-tu-khoa, --liet-ke-cau");
    }
    Ok(t)
}

fn nap_kho(t: &ThamSo) -> anyhow::Result<KhoCauHoi> {
    let mut kho = KhoCauHoi::default();
    kho.nap_thu_muc("seed", &t.seed, true)?;
    kho.nap_thu_muc("eval", &t.cau_hoi, false)?;
    Ok(kho)
}

async fn chay() -> anyhow::Result<i32> {
    let t = doc_tham_so()?;
    let kho = nap_kho(&t)?;

    if t.liet_ke_cau {
        println!("nguon_cau_hoi\tvan_ban\tcau\tmuc\tso_y\trubric_sha\tcau_hoi");
        for (nguon, slug, i, q) in kho.cau_tra_loi_ngan() {
            println!("{nguon}\t{slug}\t{i}\t{}\t{}\t{}\t{}", q.skill, q.rubric.len(), rubric_sha(&q.rubric), q.prompt);
        }
        return Ok(0);
    }

    let noi_dung = std::fs::read_to_string(&t.tep).with_context(|| format!("đọc bộ đo {}", t.tep.display()))?;
    let duong_ten = t.ten_cho_phep.clone().unwrap_or_else(|| t.tep.parent().unwrap_or(Path::new(".")).join("ten-nhan-vat.txt"));
    let ten_cho_phep = match std::fs::read_to_string(&duong_ten) {
        Ok(s) => doc_ten_cho_phep(&s),
        Err(_) if t.ten_cho_phep.is_none() => Default::default(),
        Err(e) => bail!("đọc danh sách tên {}: {e}", duong_ten.display()),
    };
    let bo = kiem_bo_do(&noi_dung, &kho, &ten_cho_phep);
    let cfg = CauHinhDo::default();

    if t.kiem {
        let (out, ma) = kiem(&bo, &cfg.yeu_cau);
        print!("{out}");
        return Ok(ma);
    }

    let may = if t.chi_tu_khoa {
        DuongCham::TuKhoa
    } else {
        dotenvy::dotenv().ok();
        let Some(gateway) = readclue_server::gateway_from_env()? else {
            eprintln!("Thiếu cấu hình mô hình: đặt READCLUE_LLM_URL (và READCLUE_LLM_MODEL, READCLUE_LLM_API_KEY) hoặc dùng --kiem / --chi-tu-khoa.");
            return Ok(2);
        };
        let ten_mo_hinh = std::env::var("READCLUE_LLM_MODEL").unwrap_or_else(|_| "gemma-3-4b-it".into());
        DuongCham::MoHinh { gateway, ten_mo_hinh }
    };
    let (out, ma) = do_bo_do(&noi_dung, &bo, &may, &cfg, t.bao_cao.as_deref()).await?;
    print!("{out}");
    Ok(ma)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "warn".into())).init();
    let ma = match chay().await {
        Ok(ma) => ma,
        Err(e) => {
            eprintln!("lỗi: {e:#}");
            2
        }
    };
    std::process::exit(ma);
}
