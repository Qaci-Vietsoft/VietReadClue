//! Đo chất lượng chấm trả lời ngắn (T24, change `add-grading-eval`).
//!
//! Bộ đo `content/eval/grading.jsonl`: mỗi dòng là một bài làm cho một câu trả lời ngắn có
//! trong kho (`content/seed/`) hoặc trong tệp câu hỏi riêng của bộ đo (`content/eval/questions/`),
//! kèm phán định đạt/không đạt **từng ý** do giáo viên gán. Mô-đun này:
//! 1. đọc và kiểm bộ đo (định dạng, tham chiếu câu hỏi, băm rubric, người gán nhãn, định danh
//!    cá nhân, `id` trùng, độ phủ mức và nhóm);
//! 2. chấm từng bài bằng một máy chấm ([`MayCham`]) rồi tính độ khớp, sai số, độ khớp từng ý,
//!    tách theo mức và nhóm, đếm riêng lỗi mô hình;
//! 3. in bảng, ghi báo cáo JSON (không chép bài làm) và trả mã thoát 0/1/2.
//!
//! Mọi lời gọi tới hàm chấm của máy chủ đi qua **một** hàm duy nhất: [`cham_bai`]. Khi T23
//! (`add-rubric-item-grading`) merge `grading::rule_items` / `grading::merge_model` /
//! `grading::rubric_sha`, chỉ cần sửa [`cham_bai`] và [`rubric_sha`].

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use llm_gateway::{Gateway, Task};
use pii_shield::{PiiKind, PiiShield, ShieldSession};
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::content::{check, SeedPassage};
use crate::grading::{self, RubricPoint, PASS};

/// Ngưỡng bật AI chấm cho học sinh: độ khớp đạt/không đạt tối thiểu.
pub const NGUONG_KHOP: f64 = 0.85;
/// Ngưỡng bật AI chấm cho học sinh: sai số tuyệt đối trung bình tối đa (thang 0–1).
pub const NGUONG_SAI_SO: f64 = 0.2;
/// Bỏ qua sai số làm tròn khi so với ngưỡng (17/20 phải tính là đúng 85%).
const EPS: f64 = 1e-9;
/// Màn hình chỉ in tối đa chừng này bài lệch.
const TOI_DA_BAI_LECH_IN: usize = 30;

/// Ba mức câu hỏi, theo `skill` của câu hỏi trong kho.
pub const CAC_MUC: [(&str, &str); 3] = [("nhan_biet", "nhận biết"), ("thong_hieu", "thông hiểu"), ("van_dung", "vận dụng")];

// ---------------------------------------------------------------------------------------------
// Băm rubric
// ---------------------------------------------------------------------------------------------

/// Băm rubric lúc gán nhãn: 8 ký tự hex đầu của SHA-256 trên JSON chuẩn của rubric (T23 D1).
///
/// TẠM THỜI: T23 sẽ thêm `grading::rubric_sha` cùng thuật toán. Khi T23 merge, thay thân hàm
/// này bằng lời gọi `grading::rubric_sha(rubric)` (hoặc xoá hàm và đổi chỗ dùng).
pub fn rubric_sha(rubric: &[RubricPoint]) -> String {
    let canonical = serde_json::to_vec(rubric).expect("rubric luôn chuyển được sang JSON");
    hex::encode(Sha256::digest(&canonical))[..8].to_string()
}

// ---------------------------------------------------------------------------------------------
// Kho câu hỏi
// ---------------------------------------------------------------------------------------------

/// Một câu hỏi trong kho, đủ để chấm lại bài làm.
#[derive(Debug, Clone)]
pub struct CauHoi {
    pub body: String,
    pub prompt: String,
    pub kind: String,
    pub skill: String,
    pub rubric: Vec<RubricPoint>,
}

/// Câu hỏi của kho ngữ liệu (`seed`) và của bộ đo (`eval`), tra theo nguồn + `slug` + vị trí.
#[derive(Debug, Default)]
pub struct KhoCauHoi {
    van_ban: HashMap<(String, String), Vec<CauHoi>>,
}

impl KhoCauHoi {
    /// Thêm một văn bản sau khi qua đúng phép kiểm của `seed --check` (giấy phép, đáp án, căn cứ).
    pub fn them(&mut self, nguon: &str, p: &SeedPassage) -> Result<()> {
        check(p)?;
        let cau = p
            .questions
            .iter()
            .map(|q| CauHoi {
                body: p.body.clone(),
                prompt: q.prompt.clone(),
                kind: q.kind.clone(),
                skill: q.skill.clone(),
                rubric: q.rubric.clone().unwrap_or_default(),
            })
            .collect();
        if self.van_ban.insert((nguon.to_string(), p.slug.clone()), cau).is_some() {
            bail!("{nguon}/{}: slug bị trùng giữa hai tệp", p.slug);
        }
        Ok(())
    }

    /// Nạp mọi tệp `.json` trong thư mục. Thư mục không có thì bỏ qua khi `bat_buoc = false`.
    pub fn nap_thu_muc(&mut self, nguon: &str, dir: &Path, bat_buoc: bool) -> Result<usize> {
        if !dir.is_dir() {
            if bat_buoc {
                bail!("không có thư mục câu hỏi {}", dir.display());
            }
            return Ok(0);
        }
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .with_context(|| format!("đọc thư mục {}", dir.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        files.sort();
        for f in &files {
            let p: SeedPassage = serde_json::from_str(&std::fs::read_to_string(f)?).with_context(|| format!("đọc {}", f.display()))?;
            self.them(nguon, &p).with_context(|| format!("kiểm {}", f.display()))?;
        }
        Ok(files.len())
    }

    fn tim(&self, nguon: &str, slug: &str, cau: usize) -> Result<&CauHoi, String> {
        let ds = self
            .van_ban
            .get(&(nguon.to_string(), slug.to_string()))
            .ok_or_else(|| format!("không có văn bản `{slug}` trong nguồn `{nguon}`"))?;
        let q = ds.get(cau).ok_or_else(|| format!("văn bản `{slug}` không có câu {cau} (đếm từ 0, có {} câu)", ds.len()))?;
        if q.kind != "short" {
            return Err(format!("câu {cau} của `{slug}` là câu {}, không phải trả lời ngắn", q.kind));
        }
        Ok(q)
    }

    /// Mọi câu trả lời ngắn, sắp theo nguồn, văn bản, vị trí: để người gán nhãn tra `rubric_sha`.
    pub fn cau_tra_loi_ngan(&self) -> Vec<(String, String, usize, &CauHoi)> {
        let mut out: Vec<_> = self
            .van_ban
            .iter()
            .flat_map(|((nguon, slug), ds)| {
                ds.iter().enumerate().filter(|(_, q)| q.kind == "short").map(move |(i, q)| (nguon.clone(), slug.clone(), i, q))
            })
            .collect();
        out.sort_by(|a, b| (&a.0, &a.1, a.2).cmp(&(&b.0, &b.1, b.2)));
        out
    }
}

/// Danh sách tên nhân vật được phép (mỗi dòng một tên, dòng bắt đầu bằng `#` là chú thích).
/// Tên nhân vật trong văn bản (ví dụ "Lan") có thể bị lớp che nhận nhầm là họ tên học sinh.
pub fn doc_ten_cho_phep(noi_dung: &str) -> HashSet<String> {
    noi_dung
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(khoa_ten)
        .collect()
}

fn khoa_ten(ten: &str) -> String {
    vn_text::fold_diacritics(ten).to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}

// ---------------------------------------------------------------------------------------------
// Đọc và kiểm từng dòng
// ---------------------------------------------------------------------------------------------

/// Nhóm bài khó mà bộ đo phải có đủ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Nhom {
    LacDe,
    KhongDau,
    ChepNguyenVan,
}

impl Nhom {
    pub const TAT_CA: [Nhom; 3] = [Nhom::LacDe, Nhom::KhongDau, Nhom::ChepNguyenVan];

    pub fn ma(self) -> &'static str {
        match self {
            Nhom::LacDe => "lac_de",
            Nhom::KhongDau => "khong_dau",
            Nhom::ChepNguyenVan => "chep_nguyen_van",
        }
    }

    pub fn ten(self) -> &'static str {
        match self {
            Nhom::LacDe => "lạc đề",
            Nhom::KhongDau => "không dấu",
            Nhom::ChepNguyenVan => "chép nguyên văn",
        }
    }

    fn tu_ma(ma: &str) -> Option<Self> {
        Self::TAT_CA.into_iter().find(|n| n.ma() == ma)
    }
}

/// Một bài làm hợp lệ của bộ đo, đã nối với câu hỏi.
#[derive(Debug, Clone)]
pub struct BaiNhan {
    /// Số dòng trong tệp (đếm từ 1).
    pub dong: usize,
    pub id: String,
    pub nhom: Vec<Nhom>,
    /// Mức của câu hỏi (`nhan_biet`, `thong_hieu`, `van_dung`).
    pub muc: String,
    pub body: String,
    pub prompt: String,
    pub rubric: Vec<RubricPoint>,
    pub bai_lam: String,
    /// Phán định của giáo viên cho từng ý rubric, đúng thứ tự.
    pub gv_y: Vec<bool>,
}

/// Lỗi của một dòng: dòng đó bị loại khỏi bộ đo.
#[derive(Debug, Clone, PartialEq)]
pub struct LoiDong {
    pub dong: usize,
    pub loi: String,
}

impl std::fmt::Display for LoiDong {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "dòng {}: {}", self.dong, self.loi)
    }
}

/// Kết quả đọc tệp bộ đo.
#[derive(Debug, Default)]
pub struct BoDo {
    pub bai: Vec<BaiNhan>,
    pub loi: Vec<LoiDong>,
}

/// Đọc nội dung JSONL của bộ đo. Dòng trống bị bỏ qua; dòng sai bị loại kèm lý do và số dòng.
/// Lỗi không bao giờ in lại bài làm hay giá trị định danh.
pub fn kiem_bo_do(noi_dung: &str, kho: &KhoCauHoi, ten_cho_phep: &HashSet<String>) -> BoDo {
    let shield = PiiShield::new();
    let mut bo = BoDo::default();
    let mut da_gap: HashMap<String, usize> = HashMap::new();
    for (i, line) in noi_dung.lines().enumerate() {
        let dong = i + 1;
        if line.trim().is_empty() {
            continue;
        }
        match doc_dong(line, dong, kho, &shield, ten_cho_phep, &mut da_gap) {
            Ok(bai) => bo.bai.push(bai),
            Err(loi) => bo.loi.push(LoiDong { dong, loi }),
        }
    }
    bo
}

fn doc_dong(
    line: &str,
    dong: usize,
    kho: &KhoCauHoi,
    shield: &PiiShield,
    ten_cho_phep: &HashSet<String>,
    da_gap: &mut HashMap<String, usize>,
) -> Result<BaiNhan, String> {
    let v: Value = serde_json::from_str(line).map_err(|e| format!("không phải JSON hợp lệ ({e})"))?;
    if !v.is_object() {
        return Err("mỗi dòng phải là một đối tượng JSON".into());
    }
    let id = chuoi(&v, "id")?.to_string();
    if let Some(truoc) = da_gap.get(&id) {
        return Err(format!("`id` \"{id}\" bị trùng với dòng {truoc}"));
    }
    da_gap.insert(id.clone(), dong);

    let nguon = chuoi(&v, "nguon_cau_hoi")?;
    if nguon != "seed" && nguon != "eval" {
        return Err("`nguon_cau_hoi` phải là \"seed\" hoặc \"eval\"".into());
    }
    let van_ban = chuoi(&v, "van_ban")?;
    let cau = v
        .get("cau")
        .ok_or("thiếu `cau` (vị trí câu hỏi trong tệp, đếm từ 0)")?
        .as_u64()
        .ok_or("sai kiểu: `cau` phải là số nguyên không âm")? as usize;
    let q = kho.tim(nguon, van_ban, cau)?;
    if !CAC_MUC.iter().any(|(m, _)| *m == q.skill) {
        return Err(format!("câu {cau} của `{van_ban}` có mức lạ `{}`", q.skill));
    }

    let bai_lam = match v.get("bai_lam") {
        Some(Value::String(s)) => s.clone(),
        None | Some(Value::Null) => return Err("thiếu `bai_lam`".into()),
        Some(other) => return Err(format!("sai kiểu: `bai_lam` phải là chuỗi, gặp {}", mo_ta_kieu(other))),
    };

    match chuoi(&v, "nguon_bai")? {
        "gia_lap" => {}
        "that_an_danh" => {
            if v.get("dong_y") != Some(&Value::Bool(true)) {
                return Err("bài thật (`that_an_danh`) phải có `\"dong_y\": true`".into());
            }
        }
        _ => return Err("`nguon_bai` phải là \"gia_lap\" hoặc \"that_an_danh\"".into()),
    }

    let mut nhom = Vec::new();
    match v.get("nhom") {
        None | Some(Value::Null) => {}
        Some(Value::Array(ds)) => {
            for x in ds {
                let n = x
                    .as_str()
                    .and_then(Nhom::tu_ma)
                    .ok_or("`nhom` chỉ được gồm \"lac_de\", \"khong_dau\", \"chep_nguyen_van\"")?;
                if !nhom.contains(&n) {
                    nhom.push(n);
                }
            }
        }
        Some(other) => return Err(format!("sai kiểu: `nhom` phải là mảng, gặp {}", mo_ta_kieu(other))),
    }

    let gv = match v.get("gv") {
        Some(g @ Value::Object(_)) => g,
        None | Some(Value::Null) => return Err("thiếu `gv` (nhãn của giáo viên)".into()),
        Some(other) => return Err(format!("sai kiểu: `gv` phải là đối tượng, gặp {}", mo_ta_kieu(other))),
    };
    let nguoi_gan = gv.get("nguoi_gan").and_then(Value::as_str).unwrap_or("");
    if !la_ma_giao_vien(nguoi_gan) {
        // Không in lại giá trị: có thể là họ tên thật.
        return Err("`gv.nguoi_gan` phải là mã giáo viên dạng GV<số> (không ghi họ tên; nhãn do mô hình sinh bị loại)".into());
    }
    let gv_y = match gv.get("y") {
        None | Some(Value::Null) => return Err("thiếu `gv.y` (điểm giáo viên: phán định đúng/sai cho từng ý)".into()),
        Some(Value::Array(ds)) => ds
            .iter()
            .enumerate()
            .map(|(i, x)| {
                x.as_bool().ok_or_else(|| format!("sai kiểu: `gv.y[{i}]` phải là true hoặc false (đúng/sai), gặp {}", mo_ta_kieu(x)))
            })
            .collect::<Result<Vec<bool>, String>>()?,
        Some(other) => return Err(format!("sai kiểu: `gv.y` phải là mảng true/false, gặp {}", mo_ta_kieu(other))),
    };

    let sha = chuoi(&v, "rubric_sha")?;
    let hien_tai = rubric_sha(&q.rubric);
    if sha != hien_tai {
        return Err(format!("nhãn hết hiệu lực: rubric đã đổi sau khi gán nhãn (băm ghi {sha}, rubric hiện tại {hien_tai})"));
    }
    if gv_y.len() != q.rubric.len() {
        return Err(format!("`gv.y` có {} phần tử nhưng rubric có {} ý", gv_y.len(), q.rubric.len()));
    }

    let ghi_chu = gv.get("ghi_chu").and_then(Value::as_str).unwrap_or("");
    for (truong, van_ban_kiem) in [("bai_lam", bai_lam.as_str()), ("gv.ghi_chu", ghi_chu)] {
        let loai = dinh_danh(shield, van_ban_kiem, ten_cho_phep)?;
        if !loai.is_empty() {
            let ten: Vec<&str> = loai.iter().map(|k| k.display_name()).collect();
            return Err(format!("có định danh cá nhân trong `{truong}` ({}); hãy ẩn danh rồi chạy lại", ten.join(", ")));
        }
    }

    Ok(BaiNhan {
        dong,
        id,
        nhom,
        muc: q.skill.clone(),
        body: q.body.clone(),
        prompt: q.prompt.clone(),
        rubric: q.rubric.clone(),
        bai_lam,
        gv_y,
    })
}

fn chuoi<'a>(v: &'a Value, khoa: &str) -> Result<&'a str, String> {
    match v.get(khoa) {
        None | Some(Value::Null) => Err(format!("thiếu `{khoa}`")),
        Some(Value::String(s)) if s.trim().is_empty() => Err(format!("`{khoa}` rỗng")),
        Some(Value::String(s)) => Ok(s),
        Some(other) => Err(format!("sai kiểu: `{khoa}` phải là chuỗi, gặp {}", mo_ta_kieu(other))),
    }
}

/// Mô tả kiểu giá trị JSON. Chuỗi ngắn được in lại (ví dụ nhãn "có"); chuỗi dài thì không, để
/// không chép bài làm vào lỗi.
fn mo_ta_kieu(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => format!("{b}"),
        Value::Number(n) => format!("số {n}"),
        Value::String(s) if s.chars().count() <= 12 => format!("chuỗi \"{s}\""),
        Value::String(_) => "một chuỗi".into(),
        Value::Array(_) => "mảng".into(),
        Value::Object(_) => "đối tượng".into(),
    }
}

fn la_ma_giao_vien(ma: &str) -> bool {
    ma.strip_prefix("GV").is_some_and(|so| !so.is_empty() && so.bytes().all(|b| b.is_ascii_digit()))
}

/// Các loại định danh cá nhân lớp che tìm thấy (chạy cục bộ, không gọi mạng), trừ tên nhân vật
/// được phép. Lớp che lỗi thì coi là không kiểm được và loại dòng (đóng an toàn).
fn dinh_danh(shield: &PiiShield, van_ban: &str, ten_cho_phep: &HashSet<String>) -> Result<Vec<PiiKind>, String> {
    if van_ban.trim().is_empty() {
        return Ok(Vec::new());
    }
    let tim_thay = shield.detect_all(van_ban).map_err(|_| "lớp che định danh lỗi, không kiểm được dòng này".to_string())?;
    let vung = vung_ten_cho_phep(van_ban, ten_cho_phep);
    let duoc_phep = |m: &pii_shield::Match| {
        m.kind == PiiKind::TenNguoi && m.ranges.iter().all(|r| vung.iter().any(|v| r.start < v.end && v.start < r.end))
    };
    let mut loai: Vec<PiiKind> = tim_thay.into_iter().filter(|m| !duoc_phep(m)).map(|m| m.kind).collect();
    loai.sort();
    loai.dedup();
    Ok(loai)
}

/// Khoảng byte trong `van_ban` nơi một tên được phép xuất hiện (so theo dãy âm tiết đã bỏ dấu).
/// Lớp che có thể bắt lệch ranh giới tên ("tên là Lan" → "là Lan", "Hùng Vương thứ" →
/// "Vương thứ"), nên một tên người được bỏ qua khi nó **chồng lên** một tên được phép, không đòi
/// trùng khít.
fn vung_ten_cho_phep(van_ban: &str, ten_cho_phep: &HashSet<String>) -> Vec<Range<usize>> {
    let tu = tach_tu(van_ban);
    let mut out = Vec::new();
    for ten in ten_cho_phep {
        let am: Vec<&str> = ten.split(' ').collect();
        if am.is_empty() || am.len() > tu.len() {
            continue;
        }
        for dau in 0..=tu.len() - am.len() {
            if am.iter().enumerate().all(|(j, a)| tu[dau + j].1 == *a) {
                out.push(tu[dau].0.start..tu[dau + am.len() - 1].0.end);
            }
        }
    }
    out
}

/// Tách từ kèm khoảng byte trong chuỗi gốc; dấu thanh viết rời (dạng NFD) vẫn thuộc từ.
fn tach_tu(van_ban: &str) -> Vec<(Range<usize>, String)> {
    let mut out = Vec::new();
    let mut dau: Option<usize> = None;
    for (i, c) in van_ban.char_indices() {
        let thuoc_tu = c.is_alphanumeric() || ('\u{0300}'..='\u{036F}').contains(&c);
        match (thuoc_tu, dau) {
            (true, None) => dau = Some(i),
            (false, Some(d)) => {
                out.push((d..i, khoa_ten(&van_ban[d..i])));
                dau = None;
            }
            _ => {}
        }
    }
    if let Some(d) = dau {
        out.push((d..van_ban.len(), khoa_ten(&van_ban[d..])));
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Độ phủ
// ---------------------------------------------------------------------------------------------

/// Yêu cầu độ phủ của bộ đo (design D3, spec "Bộ đo phủ đủ các nhóm").
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YeuCauDoPhu {
    pub tong: usize,
    pub moi_muc: usize,
    pub moi_nhom: usize,
}

impl Default for YeuCauDoPhu {
    fn default() -> Self {
        Self { tong: 80, moi_muc: 15, moi_nhom: 8 }
    }
}

impl YeuCauDoPhu {
    /// Không đòi độ phủ: chỉ dùng trong test với bộ đo nhỏ.
    pub fn khong() -> Self {
        Self { tong: 0, moi_muc: 0, moi_nhom: 0 }
    }
}

/// Những chỗ bộ đo còn thiếu; rỗng là đủ.
pub fn kiem_do_phu(bai: &[BaiNhan], yc: &YeuCauDoPhu) -> Vec<String> {
    let mut thieu = Vec::new();
    if bai.len() < yc.tong {
        thieu.push(format!("còn thiếu {} bài hợp lệ (có {}, cần ít nhất {})", yc.tong - bai.len(), bai.len(), yc.tong));
    }
    for (ma, ten) in CAC_MUC {
        let co = bai.iter().filter(|b| b.muc == ma).count();
        if co < yc.moi_muc {
            thieu.push(format!("mức “{ten}” còn thiếu {} bài (có {co}, cần {})", yc.moi_muc - co, yc.moi_muc));
        }
    }
    for n in Nhom::TAT_CA {
        let co = bai.iter().filter(|b| b.nhom.contains(&n)).count();
        if co < yc.moi_nhom {
            thieu.push(format!("nhóm “{}” còn thiếu {} bài (có {co}, cần {})", n.ten(), yc.moi_nhom - co, yc.moi_nhom));
        }
    }
    thieu
}

/// Chế độ `--kiem`: in lỗi từng dòng và chỗ thiếu độ phủ. Mã thoát 0 khi sạch, 2 khi có lỗi.
/// Không gọi mô hình.
pub fn kiem(bo: &BoDo, yc: &YeuCauDoPhu) -> (String, i32) {
    let mut out = String::new();
    let thieu = kiem_do_phu(&bo.bai, yc);
    in_loi(&mut out, bo, &thieu);
    if bo.loi.is_empty() && thieu.is_empty() {
        out.push_str(&format!("Bộ đo hợp lệ: {} bài (không gọi mô hình).\n", bo.bai.len()));
        (out, 0)
    } else {
        out.push_str(&format!(
            "Bộ đo chưa hợp lệ: {} bài hợp lệ, {} dòng bị loại, {} chỗ thiếu độ phủ.\n",
            bo.bai.len(),
            bo.loi.len(),
            thieu.len()
        ));
        (out, 2)
    }
}

fn in_loi(out: &mut String, bo: &BoDo, thieu: &[String]) {
    if !bo.loi.is_empty() {
        out.push_str(&format!("Dòng bị loại ({}):\n", bo.loi.len()));
        for l in &bo.loi {
            out.push_str(&format!("  {l}\n"));
        }
    }
    if !thieu.is_empty() {
        out.push_str("Bộ đo chưa đủ độ phủ:\n");
        for t in thieu {
            out.push_str(&format!("  {t}\n"));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Máy chấm
// ---------------------------------------------------------------------------------------------

/// Kết quả máy chấm cho một bài: phán định từng ý và điểm 0–1.
#[derive(Debug, Clone, PartialEq)]
pub struct KetQuaMay {
    pub y: Vec<bool>,
    pub diem: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CachCham {
    TuKhoa,
    MoHinh,
}

impl CachCham {
    pub fn ma(self) -> &'static str {
        match self {
            CachCham::TuKhoa => "tu_khoa",
            CachCham::MoHinh => "model",
        }
    }
}

/// Máy chấm dùng để đo. Bản thật là [`DuongCham`]; test dùng máy chấm giả có kết quả biết trước.
pub trait MayCham {
    /// Tên ghi vào báo cáo (tên mô hình, hoặc "từ khoá").
    fn ten(&self) -> String;
    fn cach_cham(&self) -> CachCham;
    /// `Err` = lỗi mô hình (lỗi gateway, sai định dạng…). Bộ đo tính bài đó là không khớp.
    fn cham(&self, bai: &BaiNhan) -> impl Future<Output = Result<KetQuaMay, String>>;
}

/// Đường chấm thật của máy chủ.
pub enum DuongCham {
    /// Chỉ chấm theo từ khoá rubric (`--chi-tu-khoa`).
    TuKhoa,
    /// Chấm bằng mô hình qua `llm-gateway`, đúng chuỗi xử lý học sinh nhận khi AI chấm bật.
    MoHinh { gateway: Arc<Gateway>, ten_mo_hinh: String },
}

impl MayCham for DuongCham {
    fn ten(&self) -> String {
        match self {
            DuongCham::TuKhoa => "từ khoá".into(),
            DuongCham::MoHinh { ten_mo_hinh, .. } => ten_mo_hinh.clone(),
        }
    }

    fn cach_cham(&self) -> CachCham {
        match self {
            DuongCham::TuKhoa => CachCham::TuKhoa,
            DuongCham::MoHinh { .. } => CachCham::MoHinh,
        }
    }

    async fn cham(&self, bai: &BaiNhan) -> Result<KetQuaMay, String> {
        cham_bai(self, bai).await
    }
}

/// **CHỖ NỐI DUY NHẤT với hàm chấm của máy chủ.** Mọi bài trong bộ đo được chấm qua đây.
///
/// Hiện dùng hàm chấm có sẵn trên `main` (giống `routes::practice::grade_short`):
/// - từ khoá: `grading::rule_grade`;
/// - mô hình: `grading::grade_prompt` → `Gateway::send(Task::Grade)` → `grading::parse_model_grade`,
///   điểm = max(điểm mô hình, điểm từ khoá). Mô hình hiện chỉ trả điểm tổng nên phán định từng ý
///   của máy tạm lấy từ từ khoá. Câu bỏ trống đi đường từ khoá như máy chủ.
///
/// KHI T23 MERGE: thay thân hàm này bằng `grading::rule_items(...)` cho từ khoá và
/// lời nhắc của T23 + `grading::merge_model(...)` cho mô hình (`None` → `Err`), lấy
/// `ItemGrade.items[i].dat` làm phán định từng ý và `ItemGrade.diem` làm điểm.
pub async fn cham_bai(duong: &DuongCham, bai: &BaiNhan) -> Result<KetQuaMay, String> {
    let tu_khoa = grading::rule_grade(&bai.bai_lam, &bai.rubric);
    let gateway = match duong {
        DuongCham::MoHinh { gateway, .. } if !bai.bai_lam.trim().is_empty() => gateway,
        _ => return Ok(KetQuaMay { y: tu_khoa.matched, diem: tu_khoa.score }),
    };
    let prompt = grading::grade_prompt(&bai.body, &bai.prompt, &bai.rubric, &bai.bai_lam);
    let mut session = ShieldSession::new();
    let done = gateway.send(&mut session, Task::Grade, &prompt).await.map_err(|e| format!("gateway: {e}"))?;
    let model = grading::parse_model_grade(&done.text).ok_or("mô hình trả sai định dạng")?;
    Ok(KetQuaMay { y: tu_khoa.matched, diem: model.diem.max(tu_khoa.score) })
}

// ---------------------------------------------------------------------------------------------
// Chấm cả bộ và tính chỉ số
// ---------------------------------------------------------------------------------------------

/// Cấu hình một lần đo.
#[derive(Debug, Clone)]
pub struct CauHinhDo {
    /// Hạn cho mỗi lần chấm một bài.
    pub han: Duration,
    /// Thời gian chờ trước mỗi lần thử lại (mặc định 2 giây rồi 4 giây: thử lại tối đa 2 lần).
    pub thu_lai: Vec<Duration>,
    pub yeu_cau: YeuCauDoPhu,
}

impl Default for CauHinhDo {
    fn default() -> Self {
        Self { han: Duration::from_secs(20), thu_lai: vec![Duration::from_secs(2), Duration::from_secs(4)], yeu_cau: YeuCauDoPhu::default() }
    }
}

/// Kết quả một bài sau khi chấm.
#[derive(Debug, Clone)]
pub struct KetQuaBai {
    pub dong: usize,
    pub id: String,
    pub nhom: Vec<Nhom>,
    pub muc: String,
    pub gv_y: Vec<bool>,
    pub d_gv: f64,
    /// `None` = lỗi mô hình (sau mọi lần thử lại). Không bao giờ thay bằng chấm từ khoá.
    pub may: Option<KetQuaMay>,
}

impl KetQuaBai {
    pub fn dat_gv(&self) -> bool {
        self.d_gv >= PASS as f64 - EPS
    }

    pub fn dat_may(&self) -> Option<bool> {
        self.may.as_ref().map(|m| m.diem as f64 >= PASS as f64 - EPS)
    }

    /// Trùng kết luận đạt/không đạt. Lỗi mô hình là không khớp.
    pub fn khop(&self) -> bool {
        self.dat_may() == Some(self.dat_gv())
    }
}

/// Điểm giáo viên: tổng trọng số các ý giáo viên chấm đạt / tổng trọng số.
pub fn diem_gv(rubric: &[RubricPoint], gv_y: &[bool]) -> f64 {
    // `fold` từ 0,0 thay cho `sum` để tổng rỗng là 0 chứ không phải −0.
    let tong = rubric.iter().fold(0.0, |a, p| a + p.trong_so as f64);
    let dat = rubric.iter().zip(gv_y).filter(|(_, d)| **d).fold(0.0, |a, (p, _)| a + p.trong_so as f64);
    if tong > 0.0 { dat / tong } else { 0.0 }
}

/// Chấm tuần tự từng bài (mỗi bài một lời gọi, có hạn và thử lại). Lỗi sau lần thử cuối được
/// ghi là lỗi mô hình.
pub async fn cham_ca_bo<M: MayCham>(bai: &[BaiNhan], may: &M, cfg: &CauHinhDo) -> Vec<KetQuaBai> {
    let mut out = Vec::with_capacity(bai.len());
    for b in bai {
        let mut ket_qua = None;
        for lan in 0..=cfg.thu_lai.len() {
            if lan > 0 {
                tokio::time::sleep(cfg.thu_lai[lan - 1]).await;
            }
            match tokio::time::timeout(cfg.han, may.cham(b)).await {
                Ok(Ok(kq)) if kq.y.len() == b.rubric.len() && (0.0..=1.0).contains(&kq.diem) => {
                    ket_qua = Some(kq);
                    break;
                }
                Ok(Ok(_)) => tracing::warn!(id = %b.id, lan, "máy chấm trả sai số ý hoặc điểm ngoài 0–1"),
                Ok(Err(loi)) => tracing::warn!(id = %b.id, lan, %loi, "máy chấm lỗi"),
                Err(_) => tracing::warn!(id = %b.id, lan, "máy chấm quá hạn"),
            }
        }
        out.push(KetQuaBai {
            dong: b.dong,
            id: b.id.clone(),
            nhom: b.nhom.clone(),
            muc: b.muc.clone(),
            gv_y: b.gv_y.clone(),
            d_gv: diem_gv(&b.rubric, &b.gv_y),
            may: ket_qua,
        });
    }
    out
}

/// Các chỉ số của một tập bài (design D3).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChiSo {
    /// Số bài hợp lệ.
    pub n: usize,
    /// Số bài trùng kết luận đạt/không đạt (lỗi mô hình không tính).
    pub khop: usize,
    pub do_khop: f64,
    /// Số bài mô hình trả kết quả hợp lệ (mẫu của sai số).
    pub n_sai_so: usize,
    /// Trung bình |điểm GV − điểm máy| trên các bài không lỗi; `None` khi không còn bài nào.
    pub sai_so: Option<f64>,
    pub y_khop: usize,
    pub y_tong: usize,
    pub do_khop_y: Option<f64>,
    pub loi_mo_hinh: usize,
}

pub fn tinh_chi_so<'a>(ds: impl IntoIterator<Item = &'a KetQuaBai>) -> ChiSo {
    let (mut n, mut khop, mut loi, mut n_ss, mut tong_ss, mut y_khop, mut y_tong) = (0, 0, 0, 0, 0.0, 0, 0);
    for k in ds {
        n += 1;
        if k.khop() {
            khop += 1;
        }
        match &k.may {
            None => loi += 1,
            Some(m) => {
                n_ss += 1;
                tong_ss += (k.d_gv - m.diem as f64).abs();
                y_tong += k.gv_y.len();
                y_khop += k.gv_y.iter().zip(&m.y).filter(|(a, b)| a == b).count();
            }
        }
    }
    ChiSo {
        n,
        khop,
        do_khop: if n > 0 { khop as f64 / n as f64 } else { 0.0 },
        n_sai_so: n_ss,
        sai_so: (n_ss > 0).then(|| tong_ss / n_ss as f64),
        y_khop,
        y_tong,
        do_khop_y: (y_tong > 0).then(|| y_khop as f64 / y_tong as f64),
        loi_mo_hinh: loi,
    }
}

/// Đạt ngưỡng bật AI chấm: độ khớp ≥ 85% **và** sai số ≤ 0,2.
pub fn dat_nguong(cs: &ChiSo) -> bool {
    cs.do_khop >= NGUONG_KHOP - EPS && cs.sai_so.is_some_and(|s| s <= NGUONG_SAI_SO + EPS)
}

/// Kết quả cả lần đo.
#[derive(Debug, Clone)]
pub struct KetQuaDo {
    pub ten: String,
    pub cach_cham: CachCham,
    pub tong: ChiSo,
    pub theo_muc: Vec<(&'static str, &'static str, ChiSo)>,
    pub theo_nhom: Vec<(Nhom, ChiSo)>,
    pub bai: Vec<KetQuaBai>,
}

impl KetQuaDo {
    pub fn tu(ten: String, cach_cham: CachCham, bai: Vec<KetQuaBai>) -> Self {
        let tong = tinh_chi_so(&bai);
        let theo_muc = CAC_MUC.iter().map(|(ma, ten)| (*ma, *ten, tinh_chi_so(bai.iter().filter(|k| k.muc == *ma)))).collect();
        let theo_nhom = Nhom::TAT_CA.iter().map(|n| (*n, tinh_chi_so(bai.iter().filter(|k| k.nhom.contains(n))))).collect();
        Self { ten, cach_cham, tong, theo_muc, theo_nhom, bai }
    }

    /// `Some(true/false)` cho đường mô hình; `None` cho đường từ khoá (không kết luận ngưỡng).
    pub fn ket_luan(&self) -> Option<bool> {
        (self.cach_cham == CachCham::MoHinh).then(|| dat_nguong(&self.tong))
    }

    /// Mã thoát: 0 đạt (hoặc đường từ khoá), 1 chưa đạt.
    pub fn ma_thoat(&self) -> i32 {
        match self.ket_luan() {
            Some(false) => 1,
            _ => 0,
        }
    }

    pub fn bai_lech(&self) -> impl Iterator<Item = &KetQuaBai> {
        self.bai.iter().filter(|k| !k.khop())
    }

    /// Bảng in ra màn hình. Được in bài làm của bài lệch (bộ đo vốn công khai) để tìm lỗi rubric.
    pub fn in_bang(&self, bo: &[BaiNhan]) -> String {
        let mut out = String::new();
        let cach = match self.cach_cham {
            CachCham::TuKhoa => "từ khoá".to_string(),
            CachCham::MoHinh => format!("mô hình ({})", self.ten),
        };
        out.push_str(&format!("Cách chấm: {cach}\n"));
        out.push_str(&format!("Số bài hợp lệ: {}\n", self.tong.n));
        out.push_str(&format!("Độ khớp đạt/không đạt: {}\n", dong_khop(&self.tong)));
        out.push_str(&format!("Sai số tuyệt đối trung bình: {}\n", dong_sai_so(&self.tong)));
        out.push_str(&format!(
            "Độ khớp từng ý: {}\n",
            self.tong.do_khop_y.map_or("—".into(), |x| format!("{} ({}/{})", phan_tram(x), self.tong.y_khop, self.tong.y_tong))
        ));
        out.push_str(&format!("lỗi mô hình: {}\n", self.tong.loi_mo_hinh));
        out.push_str("\nTheo mức:\n");
        for (_, ten, cs) in &self.theo_muc {
            out.push_str(&dong_nhom(ten, cs));
        }
        out.push_str("Theo nhóm:\n");
        for (n, cs) in &self.theo_nhom {
            out.push_str(&dong_nhom(n.ten(), cs));
        }
        let lech: Vec<_> = self.bai_lech().collect();
        out.push_str(&format!("\nBài lệch ({}):\n", lech.len()));
        let theo_id: HashMap<&str, &BaiNhan> = bo.iter().map(|b| (b.id.as_str(), b)).collect();
        for k in lech.iter().take(TOI_DA_BAI_LECH_IN) {
            let nhom: Vec<&str> = k.nhom.iter().map(|n| n.ten()).collect();
            let may = match &k.may {
                None => "LỖI MÔ HÌNH".to_string(),
                Some(m) => format!("máy {} ({})", y_ngan(&m.y), so(m.diem as f64)),
            };
            out.push_str(&format!(
                "  {} [dòng {}{}{}] GV {} ({}) / {}\n",
                k.id,
                k.dong,
                if nhom.is_empty() { "" } else { "; " },
                nhom.join(", "),
                y_ngan(&k.gv_y),
                so(k.d_gv),
                may
            ));
            if let Some(b) = theo_id.get(k.id.as_str()) {
                out.push_str(&format!("      bài làm: {}\n", b.bai_lam));
            }
        }
        if lech.len() > TOI_DA_BAI_LECH_IN {
            out.push_str(&format!("  … và {} bài lệch nữa (xem báo cáo JSON)\n", lech.len() - TOI_DA_BAI_LECH_IN));
        }
        out.push('\n');
        match self.ket_luan() {
            None => out.push_str("Không kết luận ngưỡng bật AI chấm (cách chấm: từ khoá).\n"),
            Some(true) => out.push_str(&format!("Kết luận: ĐẠT NGƯỠNG BẬT AI CHẤM ({})\n", self.ten)),
            Some(false) => out.push_str(&format!(
                "Kết luận: CHƯA ĐẠT NGƯỠNG BẬT AI CHẤM ({}): cần khớp ≥ {} và sai số ≤ {}\n",
                self.ten,
                phan_tram(NGUONG_KHOP),
                so(NGUONG_SAI_SO)
            )),
        }
        out
    }

    /// Báo cáo JSON để commit làm bằng chứng. Chỉ gồm mã bài, nhóm, phán định từng ý và chỉ số:
    /// không chép bài làm, trích dẫn hay nhận xét.
    pub fn bao_cao_json(&self, sha_tep: &str, ngay_gio: &str) -> Value {
        let theo_muc: serde_json::Map<String, Value> = self.theo_muc.iter().map(|(ma, _, cs)| (ma.to_string(), json!(cs))).collect();
        let theo_nhom: serde_json::Map<String, Value> = self.theo_nhom.iter().map(|(n, cs)| (n.ma().to_string(), json!(cs))).collect();
        let lech: Vec<Value> = self
            .bai_lech()
            .map(|k| {
                json!({
                    "id": k.id,
                    "nhom": k.nhom.iter().map(|n| n.ma()).collect::<Vec<_>>(),
                    "gv_y": k.gv_y,
                    "may_y": k.may.as_ref().map(|m| m.y.clone()),
                    "cach_cham": self.cach_cham.ma(),
                    "loi_mo_hinh": k.may.is_none(),
                })
            })
            .collect();
        json!({
            "ngay_gio": ngay_gio,
            "mo_hinh": self.ten,
            "cach_cham": self.cach_cham.ma(),
            "tep_bo_do_sha256": sha_tep,
            "nguong": { "do_khop": NGUONG_KHOP, "sai_so": NGUONG_SAI_SO },
            "tong": self.tong,
            "theo_muc": theo_muc,
            "theo_nhom": theo_nhom,
            "ket_luan": self.ket_luan().map(|d| if d { "dat" } else { "chua_dat" }),
            "bai_lech": lech,
        })
    }
}

/// Cả lần đo: in lỗi dòng, chặn khi thiếu độ phủ (mã 2, không kết luận), chấm, in bảng, ghi
/// báo cáo nếu có đường dẫn. Trả về bản in và mã thoát.
pub async fn do_bo_do<M: MayCham>(noi_dung_tep: &str, bo: &BoDo, may: &M, cfg: &CauHinhDo, bao_cao: Option<&Path>) -> Result<(String, i32)> {
    let mut out = String::new();
    let thieu = kiem_do_phu(&bo.bai, &cfg.yeu_cau);
    in_loi(&mut out, bo, &thieu);
    if !thieu.is_empty() {
        out.push_str("Không kết luận ngưỡng vì bộ đo chưa đủ.\n");
        return Ok((out, 2));
    }
    let ket_qua = KetQuaDo::tu(may.ten(), may.cach_cham(), cham_ca_bo(&bo.bai, may, cfg).await);
    out.push_str(&ket_qua.in_bang(&bo.bai));
    if let Some(duong_dan) = bao_cao {
        let sha_tep = hex::encode(Sha256::digest(noi_dung_tep.as_bytes()));
        let ngay_gio = chrono::Utc::now().to_rfc3339();
        let json = serde_json::to_string_pretty(&ket_qua.bao_cao_json(&sha_tep, &ngay_gio))?;
        if let Some(cha) = duong_dan.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(cha).with_context(|| format!("tạo thư mục {}", cha.display()))?;
        }
        std::fs::write(duong_dan, json + "\n").with_context(|| format!("ghi báo cáo {}", duong_dan.display()))?;
        out.push_str(&format!("Đã ghi báo cáo: {}\n", duong_dan.display()));
    }
    Ok((out, ket_qua.ma_thoat()))
}

// ---------------------------------------------------------------------------------------------
// Định dạng số kiểu Việt Nam
// ---------------------------------------------------------------------------------------------

/// 0,875 → "87,5%"; 0,9 → "90%".
pub fn phan_tram(x: f64) -> String {
    let v = (x * 1000.0).round() / 10.0;
    if v.fract() == 0.0 { format!("{v:.0}%") } else { format!("{v:.1}%").replace('.', ",") }
}

/// 0,25 → "0,25".
pub fn so(x: f64) -> String {
    let x = if x == 0.0 { 0.0 } else { x }; // không in "−0,00"
    format!("{x:.2}").replace('.', ",")
}

fn dong_khop(cs: &ChiSo) -> String {
    format!("khớp {} ({}/{})", phan_tram(cs.do_khop), cs.khop, cs.n)
}

fn dong_sai_so(cs: &ChiSo) -> String {
    cs.sai_so.map_or("— (không còn bài nào mô hình trả kết quả)".into(), |s| format!("{} (trên {} bài)", so(s), cs.n_sai_so))
}

fn dong_nhom(ten: &str, cs: &ChiSo) -> String {
    if cs.n == 0 {
        return format!("  {ten:<16} (không có bài)\n");
    }
    format!("  {ten:<16} {}  sai số {}  lỗi mô hình {}\n", dong_khop(cs), dong_sai_so(cs), cs.loi_mo_hinh)
}

/// [true, false] → "[đ s]".
fn y_ngan(y: &[bool]) -> String {
    let ds: Vec<&str> = y.iter().map(|d| if *d { "đ" } else { "s" }).collect();
    format!("[{}]", ds.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    const VAN_BAN: &str = r#"{
      "slug": "ao-thu", "title": "Ao thu", "license": "original", "genre": "tho", "grade": 8,
      "body": "Ao thu lạnh lẽo nước trong veo,\nMột chiếc thuyền câu bé tẻo teo.",
      "questions": [
        {"kind": "mcq", "skill": "nhan_biet", "prompt": "Thể thơ?", "choices": ["A", "B"], "answer_index": 0},
        {"kind": "short", "skill": "thong_hieu", "prompt": "Không khí cảnh thu?",
         "rubric": [{"y": "Tĩnh lặng", "tu_khoa": ["tĩnh lặng", "yên tĩnh"]}, {"y": "Nhỏ bé", "tu_khoa": ["nhỏ bé"]}]},
        {"kind": "short", "skill": "nhan_biet", "prompt": "Ao thu thế nào?",
         "rubric": [{"y": "Lạnh lẽo", "tu_khoa": ["lạnh lẽo"]}]},
        {"kind": "short", "skill": "van_dung", "prompt": "Em cảm nhận gì?",
         "rubric": [{"y": "Buồn", "tu_khoa": ["buồn"]}]}
      ]}"#;

    fn kho() -> KhoCauHoi {
        let mut k = KhoCauHoi::default();
        k.them("seed", &serde_json::from_str(VAN_BAN).unwrap()).unwrap();
        k
    }

    fn sha(cau: usize) -> String {
        rubric_sha(&kho().tim("seed", "ao-thu", cau).unwrap().rubric)
    }

    /// Một dòng hợp lệ cho câu 1 (hai ý); `sua` chỉnh JSON trước khi in ra.
    fn dong(id: &str, sua: impl FnOnce(&mut Value)) -> String {
        let mut v = json!({
            "id": id, "nguon_cau_hoi": "seed", "van_ban": "ao-thu", "cau": 1, "rubric_sha": sha(1),
            "bai_lam": "Cảnh thu yên tĩnh và nhỏ bé", "nguon_bai": "gia_lap", "nhom": [],
            "gv": {"y": [true, true], "nguoi_gan": "GV1"}
        });
        sua(&mut v);
        v.to_string()
    }

    fn doc(dong: &[String]) -> BoDo {
        kiem_bo_do(&dong.join("\n"), &kho(), &HashSet::new())
    }

    fn mot_loi(dong: &[String]) -> LoiDong {
        let bo = doc(dong);
        assert_eq!(bo.loi.len(), 1, "{:?}", bo.loi);
        bo.loi[0].clone()
    }

    // ---- 1.1 tham chiếu câu hỏi, id trùng, số ý ----

    #[test]
    fn dong_hop_le_duoc_nhan() {
        let bo = doc(&[dong("a", |_| {})]);
        assert!(bo.loi.is_empty(), "{:?}", bo.loi);
        assert_eq!(bo.bai[0].muc, "thong_hieu");
        assert_eq!(bo.bai[0].dong, 1);
    }

    #[test]
    fn loai_dong_tro_cau_khong_ton_tai_hoac_trac_nghiem() {
        let l = mot_loi(&[dong("a", |_| {}), dong("b", |v| v["van_ban"] = json!("khong-co"))]);
        assert_eq!(l.dong, 2);
        assert!(l.loi.contains("không có văn bản"), "{l}");
        let l = mot_loi(&[dong("a", |v| v["cau"] = json!(9))]);
        assert!(l.loi.contains("không có câu 9"), "{l}");
        let l = mot_loi(&[dong("a", |v| v["cau"] = json!(0))]);
        assert!(l.loi.contains("không phải trả lời ngắn"), "{l}");
    }

    #[test]
    fn loai_id_trung_va_so_y_sai() {
        let l = mot_loi(&[dong("a", |_| {}), String::new(), dong("a", |_| {})]);
        assert_eq!(l.dong, 3);
        assert!(l.loi.contains("trùng với dòng 1"), "{l}");
        let l = mot_loi(&[dong("a", |v| v["gv"]["y"] = json!([true]))]);
        assert!(l.loi.contains("1 phần tử nhưng rubric có 2 ý"), "{l}");
    }

    // ---- 1.2 băm rubric và người gán nhãn ----

    #[test]
    fn rubric_them_y_thi_nhan_het_hieu_luc() {
        let line = dong("a", |_| {});
        let mut p: SeedPassage = serde_json::from_str(VAN_BAN).unwrap();
        p.questions[1].rubric.as_mut().unwrap().push(RubricPoint { y: "Buồn".into(), tu_khoa: vec!["buồn".into()], goi_y: String::new(), trong_so: 1.0 });
        let mut k = KhoCauHoi::default();
        k.them("seed", &p).unwrap();
        let bo = kiem_bo_do(&line, &k, &HashSet::new());
        assert!(bo.bai.is_empty());
        assert!(bo.loi[0].loi.contains("hết hiệu lực"), "{}", bo.loi[0]);
    }

    #[test]
    fn rubric_sha_la_8_ky_tu_hex_va_on_dinh() {
        assert_eq!(sha(1).len(), 8);
        assert!(sha(1).chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(sha(1), sha(1));
        assert_ne!(sha(1), sha(2));
    }

    #[test]
    fn nhan_do_mo_hinh_hoac_ho_ten_bi_loai() {
        for ma in ["model", "ai", "", "Nguyễn Văn An", "GV", "gv1"] {
            let l = mot_loi(&[dong("a", |v| v["gv"]["nguoi_gan"] = json!(ma))]);
            assert!(l.loi.contains("GV<số>"), "{ma}: {l}");
            if ma.len() > 2 {
                assert!(!l.loi.contains(ma), "không in lại giá trị: {l}");
            }
        }
        assert!(doc(&[dong("a", |v| v["gv"]["nguoi_gan"] = json!("GV12"))]).loi.is_empty());
    }

    #[test]
    fn thieu_diem_gv_va_sai_kieu_nhan() {
        let l = mot_loi(&[dong("a", |_| {}), dong("b", |v| {
            v["gv"].as_object_mut().unwrap().remove("y");
        })]);
        assert_eq!(l.dong, 2);
        assert!(l.loi.contains("thiếu `gv.y`"), "{l}");
        let l = mot_loi(&[dong("a", |v| v["gv"]["y"] = json!([true, "có"]))]);
        assert!(l.loi.contains("sai kiểu") && l.loi.contains("gv.y[1]") && l.loi.contains("\"có\""), "{l}");
    }

    #[test]
    fn bai_that_phai_co_dong_y() {
        let l = mot_loi(&[dong("a", |v| v["nguon_bai"] = json!("that_an_danh"))]);
        assert!(l.loi.contains("dong_y"), "{l}");
        let bo = doc(&[dong("a", |v| {
            v["nguon_bai"] = json!("that_an_danh");
            v["dong_y"] = json!(true);
        })]);
        assert!(bo.loi.is_empty(), "{:?}", bo.loi);
    }

    // ---- 1.4 định danh cá nhân ----

    #[test]
    fn so_dien_thoai_bi_loai_va_khong_in_lai() {
        let l = mot_loi(&[dong("a", |v| v["bai_lam"] = json!("Cảnh yên tĩnh, gọi em số 0912345678 nhé"))]);
        assert!(l.loi.contains("định danh cá nhân") && l.loi.contains("Số điện thoại"), "{l}");
        assert!(!l.loi.contains("0912345678"), "không in lại số: {l}");
        let l = mot_loi(&[dong("a", |v| v["gv"]["ghi_chu"] = json!("Bài của Nguyễn Văn An"))]);
        assert!(l.loi.contains("gv.ghi_chu") && !l.loi.contains("Nguyễn Văn An"), "{l}");
    }

    #[test]
    fn ten_lan_duoc_phep_thi_khong_bi_loai() {
        let line = dong("a", |v| v["bai_lam"] = json!("Cô bé tên là Lan rất yên tĩnh và hối hận"));
        let bo = kiem_bo_do(&line, &kho(), &HashSet::new());
        assert_eq!(bo.loi.len(), 1, "lớp che bắt \"là Lan\" khi chưa cho phép");
        let bo = kiem_bo_do(&line, &kho(), &doc_ten_cho_phep("Lan\n"));
        assert!(bo.loi.is_empty(), "{:?}", bo.loi);
        // Tên được phép không che chở cho số điện thoại trong cùng bài.
        let line = dong("a", |v| v["bai_lam"] = json!("Cô bé tên là Lan, số 0912345678"));
        assert_eq!(kiem_bo_do(&line, &kho(), &doc_ten_cho_phep("Lan\n")).loi.len(), 1);
    }

    #[test]
    fn ten_nhan_vat_duoc_phep_thi_khong_bi_loai() {
        let line = dong("a", |v| v["bai_lam"] = json!("Bạn Nguyễn Thị Lan gấp áo thật phẳng nên rất yên tĩnh"));
        let bo = kiem_bo_do(&line, &kho(), &HashSet::new());
        assert_eq!(bo.loi.len(), 1, "phải nhận ra tên khi chưa cho phép");
        let cho_phep = doc_ten_cho_phep("# tên nhân vật\nNguyễn Thị Lan\n");
        let bo = kiem_bo_do(&line, &kho(), &cho_phep);
        assert!(bo.loi.is_empty(), "{:?}", bo.loi);
    }

    // ---- 1.3 độ phủ ----

    fn bai_gia(n: usize, muc: &str, nhom: &[Nhom]) -> Vec<BaiNhan> {
        let q = kho().tim("seed", "ao-thu", 1).unwrap().clone();
        (0..n)
            .map(|i| BaiNhan {
                dong: i + 1,
                id: format!("{muc}-{i}"),
                nhom: nhom.to_vec(),
                muc: muc.into(),
                body: q.body.clone(),
                prompt: q.prompt.clone(),
                rubric: q.rubric.clone(),
                bai_lam: "x".into(),
                gv_y: vec![true, true],
            })
            .collect()
    }

    fn bo_du(so_khong_dau: usize, them: usize) -> Vec<BaiNhan> {
        let mut b = Vec::new();
        b.extend(bai_gia(8, "nhan_biet", &[Nhom::LacDe]));
        b.extend(bai_gia(8, "nhan_biet", &[Nhom::ChepNguyenVan]));
        b.extend(bai_gia(so_khong_dau, "thong_hieu", &[Nhom::KhongDau]));
        b.extend(bai_gia(15, "thong_hieu", &[]));
        b.extend(bai_gia(15 + them, "van_dung", &[]));
        b
    }

    #[test]
    fn bo_do_72_bai_bao_thieu_8() {
        let b = bo_du(8, 26); // 8+8+8+15+41 = 80
        assert_eq!(b.len(), 80);
        assert!(kiem_do_phu(&b, &YeuCauDoPhu::default()).is_empty());
        let thieu = kiem_do_phu(&b[..72], &YeuCauDoPhu::default());
        assert!(thieu.iter().any(|t| t.contains("còn thiếu 8 bài hợp lệ")), "{thieu:?}");
    }

    #[test]
    fn bo_do_90_bai_5_bai_khong_dau_bao_thieu_3() {
        let b = bo_du(5, 39);
        assert_eq!(b.len(), 90);
        let thieu = kiem_do_phu(&b, &YeuCauDoPhu::default());
        assert_eq!(thieu, vec!["nhóm “không dấu” còn thiếu 3 bài (có 5, cần 8)".to_string()]);
    }

    // ---- 2.1 chỉ số ----

    fn kq(id: &str, gv: &[bool], may: Option<(&[bool], f32)>) -> KetQuaBai {
        let rubric: Vec<RubricPoint> = gv.iter().map(|_| RubricPoint { y: "ý".into(), tu_khoa: vec!["x".into()], goi_y: String::new(), trong_so: 1.0 }).collect();
        KetQuaBai {
            dong: 1,
            id: id.into(),
            nhom: vec![],
            muc: "thong_hieu".into(),
            gv_y: gv.to_vec(),
            d_gv: diem_gv(&rubric, gv),
            may: may.map(|(y, diem)| KetQuaMay { y: y.to_vec(), diem }),
        }
    }

    #[test]
    fn khop_70_tren_80_la_87_5_phan_tram() {
        let mut ds: Vec<_> = (0..70).map(|i| kq(&i.to_string(), &[true], Some((&[true], 1.0)))).collect();
        ds.extend((70..80).map(|i| kq(&i.to_string(), &[true], Some((&[false], 0.0)))));
        let cs = tinh_chi_so(&ds);
        assert_eq!((cs.khop, cs.n), (70, 80));
        assert_eq!(phan_tram(cs.do_khop), "87,5%");
    }

    #[test]
    fn sai_so_hai_bai_la_0_25() {
        let ds = [kq("a", &[true, true], Some((&[true, false], 0.5))), kq("b", &[true, false], Some((&[true, false], 0.5)))];
        let cs = tinh_chi_so(&ds);
        assert!((cs.sai_so.unwrap() - 0.25).abs() < 1e-9);
        assert_eq!(so(cs.sai_so.unwrap()), "0,25");
        assert_eq!((cs.y_khop, cs.y_tong), (3, 4));
    }

    #[test]
    fn bon_loi_tren_80_sai_so_tinh_tren_76() {
        let mut ds: Vec<_> = (0..76).map(|i| kq(&i.to_string(), &[true], Some((&[true], 1.0)))).collect();
        ds.extend((76..80).map(|i| kq(&i.to_string(), &[true], None)));
        let cs = tinh_chi_so(&ds);
        assert_eq!(cs.loi_mo_hinh, 4);
        assert_eq!(cs.n_sai_so, 76);
        assert_eq!(cs.khop, 76, "lỗi mô hình tính là không khớp");
    }

    // ---- 2.2 ngưỡng và mã thoát ----

    fn chi_so(do_khop: f64, sai_so: f64) -> ChiSo {
        ChiSo { n: 100, khop: 0, do_khop, n_sai_so: 100, sai_so: Some(sai_so), y_khop: 0, y_tong: 0, do_khop_y: None, loi_mo_hinh: 0 }
    }

    #[test]
    fn nguong_hai_dieu_kien() {
        assert!(!dat_nguong(&chi_so(0.88, 0.24)));
        assert!(dat_nguong(&chi_so(0.86, 0.15)));
        assert!(dat_nguong(&chi_so(17.0 / 20.0, 0.2)));
        assert!(!dat_nguong(&chi_so(0.849, 0.1)));
        let ket_qua = |khop: f64| {
            let mut k = KetQuaDo::tu("m".into(), CachCham::MoHinh, vec![]);
            k.tong = chi_so(khop, if khop > 0.87 { 0.24 } else { 0.15 });
            k.ma_thoat()
        };
        assert_eq!(ket_qua(0.88), 1);
        assert_eq!(ket_qua(0.86), 0);
    }

    struct MayGia {
        ten: &'static str,
        diem: HashMap<String, Result<f32, String>>,
        goi: Cell<usize>,
    }

    impl MayCham for MayGia {
        fn ten(&self) -> String {
            self.ten.into()
        }
        fn cach_cham(&self) -> CachCham {
            CachCham::MoHinh
        }
        async fn cham(&self, bai: &BaiNhan) -> Result<KetQuaMay, String> {
            self.goi.set(self.goi.get() + 1);
            let d = self.diem.get(&bai.id).cloned().unwrap_or(Ok(1.0))?;
            Ok(KetQuaMay { y: vec![d >= 0.6; bai.rubric.len()], diem: d })
        }
    }

    #[tokio::test]
    async fn bo_do_thieu_nhom_tra_ma_2_va_khong_goi_may() {
        let bo = BoDo { bai: bo_du(5, 39), loi: vec![] };
        let may = MayGia { ten: "m", diem: HashMap::new(), goi: Cell::new(0) };
        let (out, ma) = do_bo_do("", &bo, &may, &CauHinhDo::default(), None).await.unwrap();
        assert_eq!(ma, 2);
        assert!(out.contains("không dấu") && !out.contains("Kết luận"), "{out}");
        assert_eq!(may.goi.get(), 0);
    }

    #[tokio::test]
    async fn loi_duoc_thu_lai_hai_lan_roi_tinh_khong_khop() {
        let bo = BoDo { bai: bai_gia(2, "thong_hieu", &[]), loi: vec![] };
        let may = MayGia { ten: "m", diem: HashMap::from([("thong_hieu-0".to_string(), Err("hỏng".to_string()))]), goi: Cell::new(0) };
        let cfg = CauHinhDo { thu_lai: vec![Duration::ZERO; 2], yeu_cau: YeuCauDoPhu::khong(), ..Default::default() };
        let ds = cham_ca_bo(&bo.bai, &may, &cfg).await;
        assert_eq!(may.goi.get(), 4, "bài lỗi: 1 lần + 2 lần thử lại; bài tốt: 1 lần");
        assert!(ds[0].may.is_none() && !ds[0].khop());
        assert!(ds[1].khop());
    }

    // ---- 2.4 báo cáo không chép bài làm ----

    #[tokio::test]
    async fn bao_cao_khong_chua_bai_lam() {
        let mut b = bai_gia(3, "thong_hieu", &[Nhom::LacDe]);
        b[0].bai_lam = "Câu trả lời mẫu rất riêng 4729".into();
        let bo = BoDo { bai: b, loi: vec![] };
        let may = MayGia { ten: "mo-hinh-x", diem: HashMap::from([("thong_hieu-0".to_string(), Ok(0.0))]), goi: Cell::new(0) };
        let cfg = CauHinhDo { yeu_cau: YeuCauDoPhu::khong(), ..Default::default() };
        let tep = std::env::temp_dir().join(format!("readclue-eval-{}.json", uuid::Uuid::new_v4().simple()));
        let (out, _) = do_bo_do("noi dung", &bo, &may, &cfg, Some(&tep)).await.unwrap();
        assert!(out.contains("Câu trả lời mẫu rất riêng 4729"), "màn hình được in bài lệch");
        let json = std::fs::read_to_string(&tep).unwrap();
        std::fs::remove_file(&tep).ok();
        assert!(!json.contains("Câu trả lời mẫu rất riêng") && !json.contains("4729"), "{json}");
        let v: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["mo_hinh"], "mo-hinh-x");
        assert_eq!(v["bai_lech"][0]["id"], "thong_hieu-0");
        assert_eq!(v["bai_lech"][0]["nhom"], json!(["lac_de"]));
        for khoa in ["bai_lam", "trich", "nhan_xet"] {
            assert!(!json.contains(khoa), "báo cáo không được có khoá {khoa}");
        }
    }

    #[test]
    fn dinh_dang_so() {
        assert_eq!(phan_tram(0.9), "90%");
        assert_eq!(phan_tram(0.875), "87,5%");
        assert_eq!(so(0.1), "0,10");
        assert_eq!(so(-0.0), "0,00");
        assert_eq!(diem_gv(&[RubricPoint { y: "a".into(), tu_khoa: vec![], goi_y: String::new(), trong_so: 1.0 }], &[false]).to_string(), "0");
    }
}
