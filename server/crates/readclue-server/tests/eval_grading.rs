//! Test lệnh `eval-grading` (T24-1): TC-020-1 → 3 chạy đúng tệp thực thi, TC-021-1 → 4 chạy cả
//! lần đo với máy chấm giả có kết quả biết trước. Không test nào gọi mô hình hay cần mạng.
//!
//! Bộ đo mẫu `tests/fixtures/eval/grading-mau.jsonl` là **dữ liệu giả lập** để kiểm công cụ:
//! nhãn trong đó do máy sinh theo khuôn, không phải nhãn giáo viên.

use std::cell::Cell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use llm_gateway::{Gateway, ModelProvider, ModelReply, ProviderError, SealedPrompt};
use readclue_server::eval::{
    diem_gv, do_bo_do, doc_ten_cho_phep, kiem_bo_do, BaiNhan, BoDo, CachCham, CauHinhDo, DuongCham, KetQuaMay, KhoCauHoi, MayCham, YeuCauDoPhu,
};
use readclue_server::grading::PASS;
use serde_json::Value;

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn fixtures() -> PathBuf {
    manifest().join("tests/fixtures/eval")
}

fn seed_dir() -> PathBuf {
    manifest().join("../../../content/seed")
}

fn mau() -> String {
    std::fs::read_to_string(fixtures().join("grading-mau.jsonl")).unwrap()
}

/// Thư mục tạm riêng cho một test; tệp ten-nhan-vat.txt của bộ mẫu được chép theo.
fn thu_muc_tam() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("readclue-eval-grading-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(fixtures().join("ten-nhan-vat.txt"), dir.join("ten-nhan-vat.txt")).unwrap();
    dir
}

/// Chạy tệp thực thi `eval-grading` với bộ câu hỏi của bộ mẫu. Không đặt cấu hình mô hình.
fn chay(tep: &Path, them: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_eval-grading"))
        .args(them)
        .arg("--tep")
        .arg(tep)
        .arg("--seed")
        .arg(seed_dir())
        .arg("--cau-hoi")
        .arg(fixtures().join("questions"))
        .env_remove("READCLUE_LLM_URL")
        .env_remove("READCLUE_LLM_API_KEY")
        .output()
        .expect("chạy eval-grading")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

/// Bộ mẫu với dòng 2 được sửa bằng `sua`.
fn sua_dong_2(sua: impl FnOnce(&mut Value)) -> PathBuf {
    let mut dong: Vec<String> = mau().lines().take(3).map(str::to_string).collect();
    let mut v: Value = serde_json::from_str(&dong[1]).unwrap();
    sua(&mut v);
    dong[1] = v.to_string();
    let tep = thu_muc_tam().join("grading.jsonl");
    std::fs::write(&tep, dong.join("\n")).unwrap();
    tep
}

// ---- TC-020-1 · Bắt lỗi file bộ đo ----

#[test]
fn tc_020_1a_thieu_diem_gv_bao_dung_dong() {
    let tep = sua_dong_2(|v| {
        v["gv"].as_object_mut().unwrap().remove("y");
    });
    let o = chay(&tep, &["--kiem"]);
    let out = stdout(&o);
    assert_eq!(o.status.code(), Some(2), "{out}");
    assert!(out.contains("dòng 2: thiếu `gv.y`"), "{out}");
    assert!(!out.contains("dòng 1:") && !out.contains("dòng 3:"), "chỉ dòng 2 sai: {out}");
}

#[test]
fn tc_020_1b_nhan_y_ghi_co_bao_sai_kieu() {
    let tep = sua_dong_2(|v| v["gv"]["y"][0] = Value::String("có".into()));
    let o = chay(&tep, &["--kiem"]);
    let out = stdout(&o);
    assert_eq!(o.status.code(), Some(2), "{out}");
    assert!(out.contains("dòng 2: sai kiểu: `gv.y[0]` phải là true hoặc false"), "{out}");
}

#[test]
fn tc_020_1c_bai_lam_co_dinh_danh_ca_nhan() {
    let tep = sua_dong_2(|v| v["bai_lam"] = Value::String("Nguyễn Văn An 0912345678".into()));
    let o = chay(&tep, &["--kiem"]);
    let out = stdout(&o);
    assert_eq!(o.status.code(), Some(2), "{out}");
    assert!(out.contains("dòng 2: có định danh cá nhân trong `bai_lam`"), "{out}");
    assert!(out.contains("Số điện thoại") && out.contains("Tên người"), "{out}");
    assert!(!out.contains("0912345678") && !out.contains("Nguyễn Văn An"), "không in lại định danh: {out}");
}

// ---- TC-020-2 · Chạy trên CI không cần mạng; task 2.3 ----

#[test]
fn tc_020_2_kiem_bo_mau_khong_goi_mang_duoi_mot_phut() {
    let bat_dau = Instant::now();
    // Địa chỉ mô hình trỏ vào cổng đóng: nếu --kiem lỡ gọi mô hình thì sẽ lỗi.
    let o = Command::new(env!("CARGO_BIN_EXE_eval-grading"))
        .args(["--kiem", "--tep"])
        .arg(fixtures().join("grading-mau.jsonl"))
        .arg("--seed")
        .arg(seed_dir())
        .arg("--cau-hoi")
        .arg(fixtures().join("questions"))
        .env("READCLUE_LLM_URL", "http://127.0.0.1:9")
        .output()
        .unwrap();
    let out = stdout(&o);
    assert_eq!(o.status.code(), Some(0), "{out}{}", String::from_utf8_lossy(&o.stderr));
    assert!(out.contains("Bộ đo hợp lệ: 111 bài (không gọi mô hình)"), "{out}");
    assert!(bat_dau.elapsed() < Duration::from_secs(60));
}

#[test]
fn kiem_bo_mau_thoat_0_khi_khong_dat_cau_hinh_mo_hinh() {
    let o = chay(&fixtures().join("grading-mau.jsonl"), &["--kiem"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
}

#[test]
fn ci_co_buoc_kiem_bo_do() {
    let ci = std::fs::read_to_string(manifest().join("../../../.github/workflows/ci.yml")).unwrap();
    assert!(ci.contains("cargo run --bin eval-grading -- --kiem"), "CI phải có bước kiểm bộ đo");
}

#[test]
fn thieu_cau_hinh_mo_hinh_thi_thoat_2() {
    // Chạy trong thư mục tạm để `dotenvy` không đọc `server/.env` của máy dev (có thể có mô hình thật).
    let o = Command::new(env!("CARGO_BIN_EXE_eval-grading"))
        .arg("--tep")
        .arg(fixtures().join("grading-mau.jsonl"))
        .arg("--seed")
        .arg(seed_dir())
        .arg("--cau-hoi")
        .arg(fixtures().join("questions"))
        .env_remove("READCLUE_LLM_URL")
        .current_dir(thu_muc_tam())
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("Thiếu cấu hình mô hình"));
}

// ---- TC-020-3 · Báo thiếu nhóm bài ----

#[test]
fn tc_020_3_tam_muoi_bai_khong_co_bai_chep_nguyen_van() {
    let mau = mau();
    let dong: Vec<&str> = mau.lines().filter(|l| !l.contains("chep_nguyen_van")).take(80).collect();
    assert_eq!(dong.len(), 80);
    let tep = thu_muc_tam().join("grading.jsonl");
    std::fs::write(&tep, dong.join("\n")).unwrap();
    let o = chay(&tep, &["--kiem"]);
    let out = stdout(&o);
    assert_eq!(o.status.code(), Some(2), "{out}");
    assert!(out.contains("nhóm “chép nguyên văn” còn thiếu 8 bài (có 0, cần 8)"), "{out}");
    assert!(!out.contains("bài hợp lệ (có"), "đủ 80 bài thì không báo thiếu tổng: {out}");
}

// ---- TC-021 · Tính chỉ số với máy chấm giả ----

/// 10 bài đầu của bộ mẫu (có cả bài GV chấm đạt và không đạt).
fn muoi_bai() -> BoDo {
    let mut kho = KhoCauHoi::default();
    kho.nap_thu_muc("seed", &seed_dir(), true).unwrap();
    kho.nap_thu_muc("eval", &fixtures().join("questions"), true).unwrap();
    let ten: HashSet<String> = doc_ten_cho_phep(&std::fs::read_to_string(fixtures().join("ten-nhan-vat.txt")).unwrap());
    let mut bo = kiem_bo_do(&mau(), &kho, &ten);
    assert!(bo.loi.is_empty(), "{:?}", bo.loi);
    bo.bai.truncate(10);
    let dat: Vec<bool> = bo.bai.iter().map(|b| diem_gv(&b.rubric, &b.gv_y) >= PASS as f64).collect();
    assert!(dat.contains(&true) && dat.contains(&false), "10 bài phải có cả đạt và không đạt");
    bo
}

/// Máy chấm giả: trả đúng phán định GV, trừ các bài `lech` (đảo kết luận) và `loi` (luôn lỗi).
struct MayGia {
    ten: &'static str,
    lech: Vec<usize>,
    loi: Vec<usize>,
    thu_tu: Vec<String>,
    goi_bai_loi: Cell<usize>,
}

impl MayGia {
    fn new(ten: &'static str, bo: &BoDo, lech: &[usize], loi: &[usize]) -> Self {
        Self { ten, lech: lech.to_vec(), loi: loi.to_vec(), thu_tu: bo.bai.iter().map(|b| b.id.clone()).collect(), goi_bai_loi: Cell::new(0) }
    }
}

impl MayCham for MayGia {
    fn ten(&self) -> String {
        self.ten.into()
    }

    fn cach_cham(&self) -> CachCham {
        CachCham::MoHinh
    }

    async fn cham(&self, bai: &BaiNhan) -> Result<KetQuaMay, String> {
        let so = self.thu_tu.iter().position(|id| *id == bai.id).unwrap() + 1; // bài số 1..10
        if self.loi.contains(&so) {
            self.goi_bai_loi.set(self.goi_bai_loi.get() + 1);
            return Err("mô hình quá giờ (giả)".into());
        }
        let d = diem_gv(&bai.rubric, &bai.gv_y) as f32;
        if self.lech.contains(&so) {
            let dat_gv = d >= PASS;
            return Ok(KetQuaMay { y: vec![!dat_gv; bai.rubric.len()], diem: if dat_gv { 0.0 } else { 1.0 } });
        }
        Ok(KetQuaMay { y: bai.gv_y.clone(), diem: d })
    }
}

fn cfg_nho() -> CauHinhDo {
    CauHinhDo { thu_lai: vec![Duration::ZERO; 2], yeu_cau: YeuCauDoPhu::khong(), ..Default::default() }
}

fn dong_bai_lech(out: &str) -> Vec<String> {
    let tu = out.find("Bài lệch").expect("có mục bài lệch");
    out[tu..]
        .lines()
        .skip(1)
        .take_while(|l| !l.trim().is_empty())
        .filter(|l| !l.trim_start().starts_with("bài làm:"))
        .map(|l| l.split_whitespace().next().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn tc_021_1_khop_9_tren_10_bao_dat() {
    let bo = muoi_bai();
    let may = MayGia::new("mo-hinh-gia", &bo, &[10], &[]);
    let (out, ma) = do_bo_do("", &bo, &may, &cfg_nho(), None).await.unwrap();
    assert!(out.contains("khớp 90% (9/10)"), "{out}");
    assert_eq!(dong_bai_lech(&out), vec![bo.bai[9].id.clone()], "{out}");
    assert!(out.contains("Kết luận: ĐẠT NGƯỠNG BẬT AI CHẤM (mo-hinh-gia)"), "{out}");
    assert_eq!(ma, 0);
}

#[tokio::test]
async fn tc_021_2_khop_8_tren_10_bao_chua_dat() {
    let bo = muoi_bai();
    let may = MayGia::new("mo-hinh-gia", &bo, &[9, 10], &[]);
    let (out, ma) = do_bo_do("", &bo, &may, &cfg_nho(), None).await.unwrap();
    assert!(out.contains("khớp 80% (8/10)"), "{out}");
    assert!(out.to_lowercase().contains("chưa đạt"), "{out}");
    assert_eq!(ma, 1);
}

#[tokio::test]
async fn tc_021_3_may_cham_loi_tinh_khong_khop_khong_dung_tu_khoa() {
    let bo = muoi_bai();
    // Bài 1 là bài đủ ý: chấm từ khoá sẽ khớp GV, nên nếu lệnh lén dùng từ khoá thì độ khớp là 100%.
    assert!(bo.bai[0].gv_y.iter().all(|y| *y));
    let may = MayGia::new("mo-hinh-gia", &bo, &[], &[1]);
    let tep = thu_muc_tam().join("bao-cao.json");
    let (out, _) = do_bo_do("", &bo, &may, &cfg_nho(), Some(&tep)).await.unwrap();
    assert!(out.contains("lỗi mô hình: 1"), "{out}");
    assert!(out.contains("khớp 90% (9/10)"), "{out}");
    assert!(out.contains("(trên 9 bài)"), "sai số chỉ tính trên bài không lỗi: {out}");
    assert_eq!(dong_bai_lech(&out), vec![bo.bai[0].id.clone()]);
    assert!(out.contains("LỖI MÔ HÌNH"), "{out}");
    assert_eq!(may.goi_bai_loi.get(), 3, "1 lần + 2 lần thử lại");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&tep).unwrap()).unwrap();
    assert_eq!(v["tong"]["loi_mo_hinh"], 1);
    assert_eq!(v["bai_lech"][0]["loi_mo_hinh"], true);
    assert!(v["bai_lech"][0]["may_y"].is_null(), "không có phán định từ khoá thay vào");
}

#[tokio::test]
async fn tc_021_4_hai_cau_hinh_mo_hinh_hai_bao_cao_rieng() {
    let bo = muoi_bai();
    let dir = thu_muc_tam();
    let mut noi_dung = Vec::new();
    for (ten, lech) in [("mo-hinh-a", vec![10]), ("mo-hinh-b", vec![8, 9, 10])] {
        let tep = dir.join(format!("{ten}.json"));
        let may = MayGia::new(ten, &bo, &lech, &[]);
        let (out, _) = do_bo_do("bo-do", &bo, &may, &cfg_nho(), Some(&tep)).await.unwrap();
        assert!(out.contains(&format!("Cách chấm: mô hình ({ten})")), "{out}");
        noi_dung.push(std::fs::read_to_string(&tep).unwrap());
    }
    let a: Value = serde_json::from_str(&noi_dung[0]).unwrap();
    let b: Value = serde_json::from_str(&noi_dung[1]).unwrap();
    assert_eq!(a["mo_hinh"], "mo-hinh-a");
    assert_eq!(b["mo_hinh"], "mo-hinh-b");
    assert_eq!(a["ket_luan"], "dat");
    assert_eq!(b["ket_luan"], "chua_dat");
    assert_eq!(a["tep_bo_do_sha256"], b["tep_bo_do_sha256"], "cùng bộ đo");
    for (json, bai) in [(&noi_dung[0], &bo.bai[9]), (&noi_dung[1], &bo.bai[9])] {
        assert!(!json.contains(&bai.bai_lam), "báo cáo không chép bài làm");
    }
}

// ---- 3.1 · Đường mô hình thật (qua llm-gateway) với nhà cung cấp giả ----

/// Nhà cung cấp giả: đếm lời gọi, trả `reply` hoặc luôn lỗi khi `reply` là `None`.
struct NhaCungCapGia {
    reply: Option<&'static str>,
    goi: Arc<AtomicUsize>,
}

#[async_trait]
impl ModelProvider for NhaCungCapGia {
    async fn complete(&self, _prompt: SealedPrompt) -> Result<ModelReply, ProviderError> {
        self.goi.fetch_add(1, Ordering::SeqCst);
        self.reply.map(|r| ModelReply::new(r.to_string())).ok_or_else(|| ProviderError::Failed("hỏng (giả)".into()))
    }
}

fn duong_mo_hinh(reply: Option<&'static str>) -> (DuongCham, Arc<AtomicUsize>) {
    let goi = Arc::new(AtomicUsize::new(0));
    let gateway = Arc::new(Gateway::new(Arc::new(NhaCungCapGia { reply, goi: goi.clone() }), Duration::from_secs(5)));
    (DuongCham::MoHinh { gateway, ten_mo_hinh: "gia".into() }, goi)
}

#[tokio::test]
async fn duong_mo_hinh_goi_dung_mot_lan_moi_bai() {
    let mut bo = muoi_bai();
    bo.bai.retain(|b| !b.bai_lam.trim().is_empty() && b.rubric.len() == 2);
    let (may, goi) = duong_mo_hinh(Some(r#"{"y": [{"dat": false, "trich": ""}, {"dat": false, "trich": ""}], "nhan_xet": ""}"#));
    let (out, _) = do_bo_do(&mau(), &bo, &may, &cfg_nho(), None).await.unwrap();
    assert!(!bo.bai.is_empty());
    assert_eq!(goi.load(Ordering::SeqCst), bo.bai.len(), "{out}");
}

#[tokio::test]
async fn mo_hinh_luon_loi_thi_khong_bai_nao_khop_va_chua_dat() {
    let mut bo = muoi_bai();
    bo.bai.retain(|b| !b.bai_lam.trim().is_empty());
    let (may, goi) = duong_mo_hinh(None);
    let (out, ma) = do_bo_do(&mau(), &bo, &may, &cfg_nho(), None).await.unwrap();
    assert_eq!(goi.load(Ordering::SeqCst), 3 * bo.bai.len(), "một lần và hai lần thử lại mỗi bài");
    assert_eq!(ma, 1, "{out}");
}
