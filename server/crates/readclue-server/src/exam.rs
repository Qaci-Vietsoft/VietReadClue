//! Đề thi thử Đọc hiểu vào 10 theo mẫu tỉnh và năm.
//!
//! - **Mẫu đề** (`content/exams/templates/*.json`) là dữ liệu: tỉnh, năm, thời gian, các văn bản,
//!   từng câu với mức, loại và điểm. Thêm tỉnh (TP.HCM 2 văn bản 3 + 1, Thanh Hoá tổng 3...) chỉ cần
//!   thêm tệp, không đổi mã.
//! - **Tệp đề** (`content/exams/*.json`, nhận ra bằng khoá `mau`) gồm văn bản riêng của đề và câu
//!   hỏi cho từng câu của mẫu. Câu nạp theo mã (`id`), luôn là nháp trừ khi tệp có bản ghi duyệt.
//! - Đề **mở** cho học sinh khi mỗi câu của mẫu có đúng một câu hỏi đã duyệt cùng mức, loại và
//!   văn bản. Tính lúc đọc (`open_problems`), không lưu cờ, nên duyệt/loại câu tự phản ánh.
//!
//! Điểm cộng bằng số nguyên **phần trăm điểm** (0,5 điểm = 50) để tránh sai số dấu phẩy động.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use anyhow::{anyhow, bail, Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::content::{self, SeedPassage, SeedQuestion};
use crate::text::Anchor;

/// Các mức theo thứ tự hiển thị.
pub const MUC: [&str; 3] = ["nhan_biet", "thong_hieu", "van_dung"];
const LOAI: [&str; 2] = ["mcq", "short"];
const THE_LOAI: [&str; 4] = ["tho", "truyen", "nghi_luan", "thong_tin"];

// ---------- Mẫu đề ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamTemplate {
    pub code: String,
    pub tinh: String,
    pub nam_thi: i16,
    pub nam_hoc: String,
    /// Tên hiển thị, phải chứa tỉnh và năm thi của chính mẫu.
    pub ten: String,
    /// Thời gian làm phần Đọc hiểu.
    pub thoi_gian_phut: i32,
    pub tong: f64,
    pub van_ban: Vec<TemplateText>,
    pub cau: Vec<TemplatePart>,
    /// Dòng ghi đề thật còn phần Viết mà ReadClue chưa chấm.
    pub phan_viet: Option<String>,
    /// URL đề thật đã đối chiếu.
    pub nguon: Option<String>,
    /// Kỳ thi của khung (`vao_10`, `cuoi_ky`...). Đề theo khung phải khai cùng kỳ thi.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ky_thi: Option<String>,
    /// Khối lớp của khung: văn bản của đề phải đúng lớp này.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub khoi: Option<i16>,
    /// Điều đặt tạm, chờ giáo viên chốt (thời gian, phân mức...). Chỉ để người soạn đọc.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gia_dinh: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateText {
    pub so: i16,
    /// Thể loại nên chọn cho văn bản này (gợi ý cho người soạn, không bắt buộc).
    #[serde(default)]
    pub goi_y_the_loai: Vec<String>,
    /// Khoảng độ dài (số chữ) của văn bản, lấy theo đề thật cùng loại.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub so_chu: Option<[usize; 2]>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplatePart {
    pub so: i16,
    /// Số của văn bản (trong `van_ban`) mà câu này hỏi.
    pub van_ban: i16,
    pub muc: String,
    pub loai: String,
    pub diem: f64,
    /// Điểm đặt tạm vì tệp đề thật thiếu điểm của câu này (kho đề, T38): đề không mở tới khi
    /// tệp ghi đủ điểm.
    #[serde(default, skip_serializing_if = "is_false")]
    pub diem_tam: bool,
    /// Dạng câu được phép ở vị trí này (mã trong `content/taxonomy/question-types.json`). Có thì
    /// tệp đề phải qua bộ kiểm phong cách ([`crate::exam_style`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dang: Vec<String>,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// Đổi điểm ra phần trăm điểm; `None` nếu điểm lẻ hơn 0,01.
pub fn to_hundredths(diem: f64) -> Option<i64> {
    let h = (diem * 100.0).round();
    ((diem * 100.0 - h).abs() < 1e-6 && h.is_finite()).then_some(h as i64)
}

/// Phần trăm điểm → điểm.
pub fn from_hundredths(h: i64) -> f64 {
    h as f64 / 100.0
}

/// Hiển thị điểm kiểu Việt Nam: dấu phẩy, tối đa 2 chữ số, bỏ số 0 thừa ("4", "3,5", "0,67").
pub fn fmt_diem(h: i64) -> String {
    let sign = if h < 0 { "-" } else { "" };
    let (whole, frac) = (h.abs() / 100, h.abs() % 100);
    match frac {
        0 => format!("{sign}{whole}"),
        f if f % 10 == 0 => format!("{sign}{whole},{}", f / 10),
        f => format!("{sign}{whole},{f:02}"),
    }
}

impl ExamTemplate {
    /// Đọc và kiểm một mẫu từ JSON.
    pub fn parse(json: &str) -> Result<Self> {
        let t: Self = serde_json::from_str(json).context("đọc mẫu đề")?;
        t.validate()?;
        Ok(t)
    }

    /// Tổng điểm khai trong mẫu, theo phần trăm điểm.
    pub fn total(&self) -> i64 {
        to_hundredths(self.tong).unwrap_or(0)
    }

    pub fn part(&self, so: i16) -> Option<&TemplatePart> {
        self.cau.iter().find(|c| c.so == so)
    }

    /// Một dòng tóm tắt: "Hà Nội · tuyển sinh 10 năm 2026 · 5 câu · /4".
    pub fn summary(&self) -> String {
        format!("{} · {} câu · /{}", self.ten, self.cau.len(), fmt_diem(self.total()))
    }

    /// Kiểm mẫu: tổng điểm bằng tổng các câu, mỗi câu trỏ văn bản có trong mẫu, mức/loại hợp lệ.
    pub fn validate(&self) -> Result<()> {
        let code = &self.code;
        if code.is_empty() || !code.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            bail!("mẫu '{code}': mã chỉ gồm chữ thường không dấu, số và gạch nối");
        }
        if self.tinh.trim().is_empty() {
            bail!("mẫu {code}: thiếu tỉnh");
        }
        if !self.ten.contains(self.tinh.trim()) || !self.ten.contains(&self.nam_thi.to_string()) {
            bail!("mẫu {code}: tên \"{}\" phải chứa tỉnh \"{}\" và năm thi {}", self.ten, self.tinh, self.nam_thi);
        }
        if self.thoi_gian_phut <= 0 {
            bail!("mẫu {code}: thời gian phải lớn hơn 0 phút");
        }
        if let Some(k) = self.ky_thi.as_deref().filter(|k| !crate::exam_bank::KY_THI.contains(k)) {
            bail!("mẫu {code}: kỳ thi '{k}' không hợp lệ");
        }
        if self.van_ban.is_empty() {
            bail!("mẫu {code}: cần ít nhất một văn bản");
        }
        for (n, v) in self.van_ban.iter().enumerate() {
            if v.so != n as i16 + 1 {
                bail!("mẫu {code}: văn bản phải đánh số 1, 2, ... theo thứ tự (gặp {} ở vị trí {})", v.so, n + 1);
            }
            if let Some(g) = v.goi_y_the_loai.iter().find(|g| !THE_LOAI.contains(&g.as_str())) {
                bail!("mẫu {code} văn bản {}: thể loại '{g}' không hợp lệ", v.so);
            }
            if let Some([min, max]) = v.so_chu.filter(|[min, max]| *min == 0 || min > max) {
                bail!("mẫu {code} văn bản {}: khoảng số chữ {min}–{max} không hợp lệ", v.so);
            }
        }
        if self.cau.is_empty() {
            bail!("mẫu {code}: cần ít nhất một câu");
        }
        let mut sum = 0;
        for (n, c) in self.cau.iter().enumerate() {
            if c.so != n as i16 + 1 {
                bail!("mẫu {code}: câu phải đánh số 1, 2, ... theo thứ tự (gặp {} ở vị trí {})", c.so, n + 1);
            }
            if !self.van_ban.iter().any(|v| v.so == c.van_ban) {
                bail!("mẫu {code} câu {}: trỏ văn bản {} không có trong mẫu", c.so, c.van_ban);
            }
            if !MUC.contains(&c.muc.as_str()) {
                bail!("mẫu {code} câu {}: mức '{}' không hợp lệ", c.so, c.muc);
            }
            if !LOAI.contains(&c.loai.as_str()) {
                bail!("mẫu {code} câu {}: loại '{}' không hợp lệ", c.so, c.loai);
            }
            let diem = to_hundredths(c.diem).filter(|&d| d > 0).ok_or_else(|| anyhow!("mẫu {code} câu {}: điểm {} phải dương, lẻ tối đa 0,01", c.so, c.diem))?;
            sum += diem;
        }
        if let Some(v) = self.van_ban.iter().find(|v| !self.cau.iter().any(|c| c.van_ban == v.so)) {
            bail!("mẫu {code}: văn bản {} không có câu nào", v.so);
        }
        let total = to_hundredths(self.tong).filter(|&t| t > 0).ok_or_else(|| anyhow!("mẫu {code}: tổng {} phải dương, lẻ tối đa 0,01", self.tong))?;
        if total != sum {
            bail!("mẫu {code}: khai tổng {} nhưng các câu cộng lại {}", fmt_diem(total), fmt_diem(sum));
        }
        Ok(())
    }
}

// ---------- Tính điểm theo thang của mẫu ----------

/// Kết quả chấm một câu trước khi quy đổi: tỉ lệ đạt 0–1 (tổng trọng số ý đạt / tổng trọng số
/// theo chấm từng ý; trắc nghiệm 1 hoặc 0).
#[derive(Debug, Clone, Copy)]
pub struct PartGrade {
    pub so: i16,
    pub ty_le: f64,
}

/// Điểm một câu theo thang của mẫu (phần trăm điểm).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PartScore {
    pub so: i16,
    pub muc: String,
    pub dat: i64,
    pub toi_da: i64,
}

/// Điểm một mức (phần trăm điểm). Chỉ có mức có câu trong mẫu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LevelScore {
    pub muc: String,
    pub dat: i64,
    pub toi_da: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExamScore {
    pub cau: Vec<PartScore>,
    pub tong: i64,
    pub thang: i64,
    pub theo_muc: Vec<LevelScore>,
}

/// Quy đổi kết quả chấm sang thang của mẫu: mỗi câu = tỉ lệ đạt × điểm câu, làm tròn tới 0,01
/// (không làm tròn bước 0,25); tổng = tổng các câu. Câu không có trong `graded` được 0 điểm.
pub fn score(template: &ExamTemplate, graded: &[PartGrade]) -> ExamScore {
    let cau: Vec<PartScore> = template
        .cau
        .iter()
        .map(|c| {
            let toi_da = to_hundredths(c.diem).unwrap_or(0);
            let ty_le = graded.iter().find(|g| g.so == c.so).map_or(0.0, |g| if g.ty_le.is_nan() { 0.0 } else { g.ty_le.clamp(0.0, 1.0) });
            PartScore { so: c.so, muc: c.muc.clone(), dat: (ty_le * toi_da as f64).round() as i64, toi_da }
        })
        .collect();
    let theo_muc = MUC
        .iter()
        .filter_map(|m| {
            let of_level: Vec<_> = cau.iter().filter(|c| c.muc == *m).collect();
            (!of_level.is_empty()).then(|| LevelScore {
                muc: m.to_string(),
                dat: of_level.iter().map(|c| c.dat).sum(),
                toi_da: of_level.iter().map(|c| c.toi_da).sum(),
            })
        })
        .collect();
    ExamScore { tong: cau.iter().map(|c| c.dat).sum(), thang: template.total(), cau, theo_muc }
}

// ---------- Cấu trúc đề: khi nào đề mở ----------

/// Một câu hỏi đã gắn vào đề, đủ thông tin để kiểm cấu trúc.
#[derive(Debug, Clone)]
pub struct PlacedQuestion {
    pub exam_part: i16,
    /// Số văn bản (slot) của văn bản câu hỏi gắn với; `None` nếu văn bản không thuộc đề.
    pub van_ban: Option<i16>,
    pub skill: String,
    pub kind: String,
    pub approved: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    ThieuVanBan(i16),
    VanBanNgoaiMau(i16),
    /// Tệp đề không có câu hỏi nào cho vị trí này.
    ThieuCau(i16),
    /// Vị trí chưa có câu hỏi đã duyệt (đề chưa mở).
    ChuaDuyet(i16),
    ThuaCauDaDuyet { so: i16, n: usize },
    LechMuc { so: i16, can: String, co: String },
    LechLoai { so: i16, can: String, co: String },
    SaiVanBan { so: i16, can: i16, co: Option<i16> },
    NgoaiMau(i16),
    /// Tệp đề thật không ghi điểm của câu này (mẫu đang đặt điểm tạm).
    ThieuDiem(i16),
}

pub fn ten_muc(m: &str) -> &str {
    match m {
        "nhan_biet" => "nhận biết",
        "thong_hieu" => "thông hiểu",
        "van_dung" => "vận dụng",
        other => other,
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Problem::ThieuVanBan(v) => write!(f, "thiếu văn bản {v}"),
            Problem::VanBanNgoaiMau(v) => write!(f, "văn bản {v} không có trong mẫu"),
            Problem::ThieuCau(so) => write!(f, "thiếu câu {so}"),
            Problem::ChuaDuyet(so) => write!(f, "câu {so} chưa có câu hỏi đã duyệt"),
            Problem::ThuaCauDaDuyet { so, n } => write!(f, "thừa câu đã duyệt ở câu {so} ({n} câu cùng vị trí)"),
            Problem::LechMuc { so, can, co } => write!(f, "lệch mức ở câu {so}: mẫu cần {}, câu hỏi là {}", ten_muc(can), ten_muc(co)),
            Problem::LechLoai { so, can, co } => write!(f, "lệch loại ở câu {so}: mẫu cần {can}, câu hỏi là {co}"),
            Problem::SaiVanBan { so, can, co: Some(co) } => write!(f, "câu {so} phải hỏi văn bản {can}, đang gắn văn bản {co}"),
            Problem::SaiVanBan { so, can, co: None } => write!(f, "câu {so} phải hỏi văn bản {can}, đang gắn văn bản ngoài đề"),
            Problem::NgoaiMau(so) => write!(f, "câu hỏi ở vị trí {so} không có trong mẫu"),
            Problem::ThieuDiem(so) => write!(f, "câu {so} chưa có điểm trong tệp đề"),
        }
    }
}

fn mismatch(part: &TemplatePart, q: &PlacedQuestion) -> Option<Problem> {
    if q.skill != part.muc {
        return Some(Problem::LechMuc { so: part.so, can: part.muc.clone(), co: q.skill.clone() });
    }
    if q.kind != part.loai {
        return Some(Problem::LechLoai { so: part.so, can: part.loai.clone(), co: q.kind.clone() });
    }
    if q.van_ban != Some(part.van_ban) {
        return Some(Problem::SaiVanBan { so: part.so, can: part.van_ban, co: q.van_ban });
    }
    None
}

fn slot_problems(t: &ExamTemplate, slots: &[i16]) -> Vec<Problem> {
    let mut out: Vec<Problem> = t.van_ban.iter().filter(|v| !slots.contains(&v.so)).map(|v| Problem::ThieuVanBan(v.so)).collect();
    out.extend(slots.iter().filter(|s| !t.van_ban.iter().any(|v| v.so == **s)).map(|s| Problem::VanBanNgoaiMau(*s)));
    out
}

/// Lý do đề chưa mở cho học sinh; rỗng = đề mở. Chỉ xét câu đã duyệt: mỗi câu của mẫu cần đúng
/// một câu đã duyệt cùng mức, loại và văn bản; đủ văn bản của mẫu.
pub fn open_problems(t: &ExamTemplate, slots: &[i16], questions: &[PlacedQuestion]) -> Vec<Problem> {
    let mut out = slot_problems(t, slots);
    out.extend(t.cau.iter().filter(|c| c.diem_tam).map(|c| Problem::ThieuDiem(c.so)));
    let approved: Vec<_> = questions.iter().filter(|q| q.approved).collect();
    for part in &t.cau {
        let here: Vec<_> = approved.iter().filter(|q| q.exam_part == part.so).collect();
        match here.as_slice() {
            [] => out.push(Problem::ChuaDuyet(part.so)),
            [q] => out.extend(mismatch(part, q)),
            many => out.push(Problem::ThuaCauDaDuyet { so: part.so, n: many.len() }),
        }
    }
    let parts: BTreeSet<i16> = approved.iter().map(|q| q.exam_part).filter(|so| t.part(*so).is_none()).collect();
    out.extend(parts.into_iter().map(Problem::NgoaiMau));
    out
}

pub fn is_open(t: &ExamTemplate, slots: &[i16], questions: &[PlacedQuestion]) -> bool {
    open_problems(t, slots, questions).is_empty()
}

/// Lỗi dữ liệu của tệp đề (làm `seed` thất bại): mọi câu hỏi, nháp hay đã duyệt, phải đúng mức,
/// loại của vị trí; mỗi câu của mẫu có ít nhất một câu hỏi; không có hai câu đã duyệt cùng vị trí.
pub fn file_problems(t: &ExamTemplate, slots: &[i16], questions: &[PlacedQuestion]) -> Vec<Problem> {
    let mut out = slot_problems(t, slots);
    for part in &t.cau {
        let here: Vec<_> = questions.iter().filter(|q| q.exam_part == part.so).collect();
        if here.is_empty() {
            out.push(Problem::ThieuCau(part.so));
        }
        let mut seen = BTreeSet::new();
        for q in &here {
            if let Some(p) = mismatch(part, q) {
                if seen.insert(p.to_string()) {
                    out.push(p);
                }
            }
        }
        let n = here.iter().filter(|q| q.approved).count();
        if n > 1 {
            out.push(Problem::ThuaCauDaDuyet { so: part.so, n });
        }
    }
    let parts: BTreeSet<i16> = questions.iter().map(|q| q.exam_part).filter(|so| t.part(*so).is_none()).collect();
    out.extend(parts.into_iter().map(Problem::NgoaiMau));
    out
}

// ---------- Tệp đề ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamFile {
    pub slug: String,
    /// Mã mẫu đề.
    pub mau: String,
    pub ten: String,
    /// Kỳ thi; không ghi thì `vao_10`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ky_thi: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ghi_chu: Option<String>,
    pub van_ban: Vec<ExamFileText>,
    pub cau: Vec<ExamFileQuestion>,
    /// Tệp nằm dưới `corpus/private/`: được chứa văn bản chưa xin phép. Do lệnh đọc tệp đặt theo chỗ
    /// để tệp, không đọc từ nội dung tệp.
    #[serde(skip)]
    pub noi_bo: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamFileText {
    pub so: i16,
    pub passage: SeedPassage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamFileQuestion {
    /// Số câu trong mẫu.
    pub so: i16,
    /// Mã câu do `draft-content` cấp; nạp theo mã để không ghi đè bản người duyệt đã sửa.
    pub id: Option<Uuid>,
    /// `ai` (mặc định) hoặc `seed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// Có bản ghi duyệt thì câu được nạp ở trạng thái đã duyệt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<Review>,
    /// Mã dạng câu hỏi (`content/taxonomy/question-types.json`), để luyện theo dạng.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dang: Option<String>,
    #[serde(flatten)]
    pub question: SeedQuestion,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Review {
    pub by: String,
    pub at: DateTime<Utc>,
}

impl ExamFileQuestion {
    fn origin(&self) -> &str {
        self.origin.as_deref().unwrap_or("ai")
    }
}

/// Kết quả kiểm một tệp đề.
#[derive(Debug)]
pub struct ExamCheck {
    /// Neo căn cứ của từng câu, cùng thứ tự `ExamFile::cau`.
    pub anchors: Vec<Vec<Anchor>>,
    pub approved: usize,
    /// Lý do đề chưa mở (rỗng = mở khi nạp).
    pub open_problems: Vec<Problem>,
}

impl ExamFile {
    pub fn ky_thi(&self) -> &str {
        self.ky_thi.as_deref().unwrap_or("vao_10")
    }

    fn placed(&self) -> Vec<PlacedQuestion> {
        self.cau
            .iter()
            .map(|q| PlacedQuestion {
                exam_part: q.so,
                // Câu trong tệp không ghi văn bản: văn bản suy ra từ mẫu.
                van_ban: None,
                skill: q.question.skill.clone(),
                kind: q.question.kind.clone(),
                approved: q.review.is_some(),
            })
            .collect()
    }

    /// Kiểm tệp đề theo mẫu: văn bản (giấy phép, neo căn cứ), mã câu, cấu trúc. Gộp mọi lỗi cấu
    /// trúc vào một thông báo để người soạn sửa một lần.
    pub fn check(&self, t: &ExamTemplate) -> Result<ExamCheck> {
        let slug = &self.slug;
        if slug.is_empty() || !slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            bail!("đề '{slug}': slug chỉ gồm chữ thường không dấu, số và gạch nối");
        }
        if self.mau != t.code {
            bail!("đề {slug}: mẫu '{}' khác mẫu đang kiểm '{}'", self.mau, t.code);
        }
        if !crate::exam_bank::KY_THI.contains(&self.ky_thi()) {
            bail!("đề {slug}: kỳ thi '{}' không hợp lệ", self.ky_thi());
        }
        let mut ids = BTreeSet::new();
        for q in &self.cau {
            let id = q.id.ok_or_else(|| anyhow!("đề {slug} câu {}: thiếu id (câu đề nạp theo mã)", q.so))?;
            if !ids.insert(id) {
                bail!("đề {slug}: id {id} lặp lại");
            }
            if !["ai", "seed"].contains(&q.origin()) {
                bail!("đề {slug} câu {}: nguồn '{}' không hợp lệ", q.so, q.origin());
            }
        }
        let slots: Vec<i16> = self.van_ban.iter().map(|v| v.so).collect();
        if slots.iter().collect::<BTreeSet<_>>().len() != slots.len() {
            bail!("đề {slug}: số văn bản lặp lại");
        }
        // Câu trong tệp gắn đúng văn bản của vị trí theo mẫu, nên bỏ qua kiểm văn bản ở đây.
        let placed: Vec<PlacedQuestion> = self
            .placed()
            .into_iter()
            .map(|mut q| {
                q.van_ban = t.part(q.exam_part).map(|p| p.van_ban);
                q
            })
            .collect();
        let problems = file_problems(t, &slots, &placed);
        if !problems.is_empty() {
            let list: Vec<String> = problems.iter().map(ToString::to_string).collect();
            bail!("đề {slug} (mẫu {}): {}", t.code, list.join("; "));
        }

        // Kiểm văn bản và neo căn cứ từng câu bằng bộ kiểm của bài luyện.
        let mut anchors: Vec<Option<Vec<Anchor>>> = vec![None; self.cau.len()];
        for v in &self.van_ban {
            if !v.passage.questions.is_empty() {
                bail!("đề {slug} văn bản {}: văn bản của đề không kèm câu luyện (`questions`), câu đề ghi ở `cau`", v.so);
            }
            let idx: Vec<usize> = (0..self.cau.len()).filter(|&i| t.part(self.cau[i].so).is_some_and(|p| p.van_ban == v.so)).collect();
            let mut p = v.passage.clone();
            p.questions = idx.iter().map(|&i| self.cau[i].question.clone()).collect();
            let found = content::check_with(&p, self.noi_bo).with_context(|| format!("đề {slug} văn bản {}", v.so))?;
            for (i, a) in idx.into_iter().zip(found) {
                anchors[i] = Some(a);
            }
        }
        Ok(ExamCheck {
            anchors: anchors.into_iter().map(Option::unwrap_or_default).collect(),
            approved: self.cau.iter().filter(|q| q.review.is_some()).count(),
            open_problems: open_problems(t, &slots, &placed),
        })
    }
}

/// Kiểm cả bộ nội dung: mã mẫu không trùng, đề trỏ mẫu có thật, slug đề không trùng, mỗi văn bản
/// thuộc tối đa một đề và không trùng văn bản luyện tập (`practice_slugs`). Trả kết quả từng đề.
pub fn check_set<'a>(templates: &'a [ExamTemplate], exams: &[ExamFile], practice_slugs: &[&str]) -> Result<Vec<(&'a ExamTemplate, ExamCheck)>> {
    let mut codes = BTreeSet::new();
    for t in templates {
        if !codes.insert(t.code.as_str()) {
            bail!("mẫu {} khai hai lần", t.code);
        }
    }
    let mut exam_slugs = BTreeSet::new();
    let mut owner: BTreeMap<&str, &str> = BTreeMap::new();
    let mut out = Vec::new();
    for e in exams {
        if !exam_slugs.insert(e.slug.as_str()) {
            bail!("đề {} khai hai lần", e.slug);
        }
        let t = templates.iter().find(|t| t.code == e.mau).ok_or_else(|| anyhow!("đề {}: không có mẫu '{}' trong templates/", e.slug, e.mau))?;
        for v in &e.van_ban {
            let ps = v.passage.slug.as_str();
            if practice_slugs.contains(&ps) {
                bail!("văn bản {ps} của đề {} đang là văn bản luyện tập: văn bản của đề phải riêng", e.slug);
            }
            if let Some(other) = owner.insert(ps, &e.slug) {
                bail!("văn bản {ps} thuộc hai đề: {other} và {}", e.slug);
            }
        }
        out.push((t, e.check(t)?));
    }
    Ok(out)
}

// ---------- Nạp vào cơ sở dữ liệu ----------

/// Ghi (hoặc cập nhật theo `code`) một mẫu đề.
pub async fn upsert_template(pool: &PgPool, t: &ExamTemplate) -> Result<Uuid> {
    t.validate()?;
    let id = sqlx::query_scalar(
        "INSERT INTO exam_templates (code, province, exam_year, school_year, title, duration_minutes, total_points, texts, parts, writing_note, source)
         VALUES ($1,$2,$3,$4,$5,$6,$7::float8::numeric(4,2),$8,$9,$10,$11)
         ON CONFLICT (code) DO UPDATE SET province=EXCLUDED.province, exam_year=EXCLUDED.exam_year, school_year=EXCLUDED.school_year,
           title=EXCLUDED.title, duration_minutes=EXCLUDED.duration_minutes, total_points=EXCLUDED.total_points,
           texts=EXCLUDED.texts, parts=EXCLUDED.parts, writing_note=EXCLUDED.writing_note, source=EXCLUDED.source
         RETURNING id",
    )
    .bind(&t.code)
    .bind(&t.tinh)
    .bind(t.nam_thi)
    .bind(&t.nam_hoc)
    .bind(&t.ten)
    .bind(t.thoi_gian_phut)
    .bind(t.tong)
    .bind(serde_json::to_value(&t.van_ban)?)
    .bind(serde_json::to_value(&t.cau)?)
    .bind(&t.phan_viet)
    .bind(&t.nguon)
    .fetch_one(pool)
    .await
    .with_context(|| format!("ghi mẫu {}", t.code))?;
    Ok(id)
}

/// Cột đọc mẫu từ `exam_templates`, theo thứ tự của `TemplateRow`.
pub const TEMPLATE_COLS: &str =
    "id, code, province, exam_year, school_year, title, duration_minutes, total_points::float8, texts, parts, writing_note, source";

pub type TemplateRow = (Uuid, String, String, i16, String, String, i32, f64, serde_json::Value, serde_json::Value, Option<String>, Option<String>);

/// Dựng lại mẫu từ một dòng `exam_templates` (đọc bằng `TEMPLATE_COLS`).
pub fn template_from_row(row: TemplateRow) -> Result<(Uuid, ExamTemplate)> {
    let (id, code, tinh, nam_thi, nam_hoc, ten, thoi_gian_phut, tong, texts, parts, phan_viet, nguon) = row;
    let t = ExamTemplate {
        van_ban: serde_json::from_value(texts).with_context(|| format!("mẫu {code}: văn bản hỏng"))?,
        cau: serde_json::from_value(parts).with_context(|| format!("mẫu {code}: câu hỏng"))?,
        code, tinh, nam_thi, nam_hoc, ten, thoi_gian_phut, tong, phan_viet, nguon,
        // Chỉ dùng khi kiểm tệp, không lưu trong kho.
        ky_thi: None,
        khoi: None,
        gia_dinh: Vec::new(),
    };
    Ok((id, t))
}

/// Nạp một tệp đề: văn bản riêng, dòng `exams`, `exam_passages`, câu hỏi có `exam_id`/`exam_part`.
/// Câu nạp theo mã: câu người duyệt đã sửa trong kho không bị ghi đè trừ khi tệp có bản ghi duyệt
/// mới hơn. Câu có `review` là đã duyệt; nguồn `ai` luôn là nháp nếu chưa duyệt (bỏ qua
/// `approve_demo`), nguồn `seed` theo `approve_demo` như văn bản mẫu.
pub async fn upsert_exam(pool: &PgPool, file: &ExamFile, approve_demo: bool) -> Result<Uuid> {
    let row: Option<TemplateRow> = sqlx::query_as(&format!("SELECT {TEMPLATE_COLS} FROM exam_templates WHERE code = $1"))
        .bind(&file.mau)
        .fetch_optional(pool)
        .await?;
    let (template_id, t) = template_from_row(row.ok_or_else(|| anyhow!("đề {}: chưa nạp mẫu '{}'", file.slug, file.mau))?)?;
    let checked = file.check(&t)?;

    // Có câu AI soạn thì thẻ đề ghi rõ "Đề do AI tạo" (giáo viên duyệt rồi mới mở).
    let source = if file.cau.iter().any(|q| q.origin() == "ai") { "ai_tao" } else { "tham_khao" };
    let mut tx = pool.begin().await?;
    let exam_id: Uuid = sqlx::query_scalar(
        "INSERT INTO exams (slug, template_id, title, exam_kind, exam_source, grade) VALUES ($1,$2,$3,$4,$5,$6)
         ON CONFLICT (slug) DO UPDATE SET template_id=EXCLUDED.template_id, title=EXCLUDED.title, exam_kind=EXCLUDED.exam_kind,
           exam_source=EXCLUDED.exam_source, grade=EXCLUDED.grade RETURNING id",
    )
    .bind(&file.slug)
    .bind(template_id)
    .bind(&file.ten)
    .bind(file.ky_thi())
    .bind(source)
    .bind(file.van_ban.first().map(|v| v.passage.grade))
    .fetch_one(&mut *tx)
    .await
    .with_context(|| format!("ghi đề {}", file.slug))?;

    let mut passage_of_slot = BTreeMap::new();
    for v in &file.van_ban {
        let ps = &v.passage.slug;
        let other: Option<String> = sqlx::query_scalar(
            "SELECT e.slug FROM exam_passages ep JOIN exams e ON e.id = ep.exam_id JOIN passages p ON p.id = ep.passage_id
             WHERE p.slug = $1 AND ep.exam_id <> $2",
        )
        .bind(ps)
        .bind(exam_id)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(other) = other {
            bail!("văn bản {ps} thuộc hai đề: {other} và {}", file.slug);
        }
        let practice: i64 = sqlx::query_scalar("SELECT count(*) FROM questions q JOIN passages p ON p.id = q.passage_id WHERE p.slug = $1 AND q.exam_id IS NULL")
            .bind(ps)
            .fetch_one(&mut *tx)
            .await?;
        if practice > 0 {
            bail!("văn bản {ps} của đề {} đang có câu luyện tập: văn bản của đề phải riêng", file.slug);
        }
        let pid = content::write_passage(&mut tx, &v.passage).await?;
        sqlx::query("INSERT INTO exam_passages (exam_id, slot, passage_id) VALUES ($1,$2,$3) ON CONFLICT (exam_id, slot) DO UPDATE SET passage_id = EXCLUDED.passage_id")
            .bind(exam_id)
            .bind(v.so)
            .bind(pid)
            .execute(&mut *tx)
            .await
            .with_context(|| format!("gắn văn bản {ps} vào đề {}", file.slug))?;
        passage_of_slot.insert(v.so, pid);
    }

    let ids: Vec<Uuid> = file.cau.iter().filter_map(|q| q.id).collect();
    let foreign: Option<Uuid> = sqlx::query_scalar("SELECT id FROM questions WHERE id = ANY($1) AND exam_id IS DISTINCT FROM $2 LIMIT 1")
        .bind(&ids)
        .bind(exam_id)
        .fetch_optional(&mut *tx)
        .await?;
    if let Some(id) = foreign {
        bail!("đề {}: câu {id} đã có trong kho nhưng không thuộc đề này", file.slug);
    }
    for (q, anchors) in file.cau.iter().zip(&checked.anchors) {
        let part = t.part(q.so).expect("đã kiểm vị trí câu");
        let sq = &q.question;
        let demo = approve_demo && q.origin() == "seed";
        let (status, by, at) = match &q.review {
            Some(r) => ("approved", Some(r.by.clone()), Some(r.at)),
            None if demo => ("approved", Some("demo-seed".to_string()), Some(Utc::now())),
            None => ("draft", None, None),
        };
        sqlx::query(
            "INSERT INTO questions (id, passage_id, position, kind, skill, prompt, choices, answer_index, rubric, evidence, explanation,
                                    status, origin, reviewed_by, reviewed_at, exam_id, exam_part, question_type)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$3,$17)
             ON CONFLICT (id) DO UPDATE SET passage_id=EXCLUDED.passage_id, position=EXCLUDED.position, kind=EXCLUDED.kind,
               skill=EXCLUDED.skill, prompt=EXCLUDED.prompt, choices=EXCLUDED.choices, answer_index=EXCLUDED.answer_index,
               rubric=EXCLUDED.rubric, evidence=EXCLUDED.evidence, explanation=EXCLUDED.explanation, status=EXCLUDED.status,
               origin=EXCLUDED.origin, reviewed_by=EXCLUDED.reviewed_by, reviewed_at=EXCLUDED.reviewed_at,
               exam_id=EXCLUDED.exam_id, exam_part=EXCLUDED.exam_part, question_type=EXCLUDED.question_type
             WHERE questions.reviewed_at IS NULL OR (EXCLUDED.reviewed_at IS NOT NULL AND EXCLUDED.reviewed_at > questions.reviewed_at)",
        )
        .bind(q.id)
        .bind(passage_of_slot[&part.van_ban])
        .bind(q.so)
        .bind(&sq.kind)
        .bind(&sq.skill)
        .bind(&sq.prompt)
        .bind(sq.choices.as_ref().map(|c| json!(c)))
        .bind(sq.answer_index)
        .bind(sq.rubric.as_ref().map(serde_json::to_value).transpose()?)
        .bind(serde_json::to_value(anchors)?)
        .bind(&sq.explanation)
        .bind(status)
        .bind(q.origin())
        .bind(by)
        .bind(at)
        .bind(exam_id)
        .bind(&q.dang)
        .execute(&mut *tx)
        .await
        .with_context(|| format!("ghi câu {} của đề {}", q.so, file.slug))?;
    }
    tx.commit().await?;
    Ok(exam_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ha_noi() -> ExamTemplate {
        let json = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/exams/templates/ha-noi-2026.json")).unwrap();
        ExamTemplate::parse(&json).unwrap()
    }

    /// Mẫu dựng nhanh: mỗi câu (văn bản, mức, điểm), loại trả lời ngắn.
    fn mau(code: &str, tong: f64, van_ban: i16, cau: &[(i16, &str, f64)]) -> ExamTemplate {
        ExamTemplate {
            code: code.into(),
            tinh: "Tỉnh Thử".into(),
            nam_thi: 2026,
            nam_hoc: "2026–2027".into(),
            ten: "Tỉnh Thử · tuyển sinh 10 năm 2026".into(),
            thoi_gian_phut: 40,
            tong,
            van_ban: (1..=van_ban).map(|so| TemplateText { so, goi_y_the_loai: vec![], so_chu: None }).collect(),
            cau: cau
                .iter()
                .enumerate()
                .map(|(i, (v, m, d))| TemplatePart { so: i as i16 + 1, van_ban: *v, muc: m.to_string(), loai: "short".into(), diem: *d, diem_tam: false, dang: vec![] })
                .collect(),
            phan_viet: None,
            nguon: None,
            ky_thi: None,
            khoi: None,
            gia_dinh: vec![],
        }
    }

    fn grades(ty_le: &[f64]) -> Vec<PartGrade> {
        ty_le.iter().enumerate().map(|(i, &t)| PartGrade { so: i as i16 + 1, ty_le: t }).collect()
    }

    #[test]
    fn mau_ha_noi_0_5_0_5_1_1_1_bang_4() {
        let t = ha_noi();
        assert_eq!(t.total(), 400);
        assert_eq!(t.cau.iter().map(|c| to_hundredths(c.diem).unwrap()).collect::<Vec<_>>(), vec![50, 50, 100, 100, 100]);
        assert_eq!(t.van_ban.len(), 1);
        assert_eq!(t.summary(), "Hà Nội · tuyển sinh 10 năm 2026 · 5 câu · /4");
        assert!(!t.gia_dinh.is_empty(), "thời gian và phân mức là giả định, phải ghi chờ giáo viên chốt");
    }

    #[test]
    fn khai_tong_4_ma_cong_3_5_bi_tu_choi() {
        let t = mau("sai-tong", 4.0, 1, &[(1, "nhan_biet", 0.5), (1, "nhan_biet", 0.5), (1, "thong_hieu", 1.0), (1, "thong_hieu", 0.5), (1, "van_dung", 1.0)]);
        let err = t.validate().unwrap_err().to_string();
        assert!(err.contains("sai-tong") && err.contains("4") && err.contains("3,5"), "{err}");
    }

    #[test]
    fn mau_hai_van_ban_3_cong_1() {
        let t = mau("hai-van-ban", 4.0, 2, &[(1, "nhan_biet", 0.5), (1, "nhan_biet", 0.5), (1, "thong_hieu", 1.0), (1, "van_dung", 1.0), (2, "thong_hieu", 1.0)]);
        t.validate().unwrap();
        let by_text = |v: i16| t.cau.iter().filter(|c| c.van_ban == v).map(|c| to_hundredths(c.diem).unwrap()).sum::<i64>();
        assert_eq!((by_text(1), by_text(2), t.total()), (300, 100, 400));
        // Câu trỏ văn bản không có trong mẫu bị từ chối.
        let mut bad = t.clone();
        bad.cau[4].van_ban = 3;
        assert!(bad.validate().unwrap_err().to_string().contains("văn bản 3"));
    }

    #[test]
    fn mau_tong_3_dat_mot_nua_la_1_5_tren_3() {
        let t = mau("tong-ba", 3.0, 1, &[(1, "nhan_biet", 0.5), (1, "nhan_biet", 0.5), (1, "thong_hieu", 1.0), (1, "van_dung", 1.0)]);
        t.validate().unwrap();
        let s = score(&t, &grades(&[0.5, 0.5, 0.5, 0.5]));
        assert_eq!((s.tong, s.thang), (150, 300));
        assert_eq!(format!("{}/{}", fmt_diem(s.tong), fmt_diem(s.thang)), "1,5/3");
    }

    #[test]
    fn hai_tren_ba_y_cau_1_diem_la_0_67() {
        let s = score(&ha_noi(), &grades(&[0.0, 0.0, 2.0 / 3.0]));
        assert_eq!(s.cau[2].dat, 67);
        assert_eq!(fmt_diem(s.cau[2].dat), "0,67", "không làm tròn bước 0,25");
        assert_eq!(s.cau[3].dat, 0, "câu không có kết quả chấm được 0 điểm");
    }

    #[test]
    fn bang_theo_muc_nb_1_1_th_1_5_2_vd_0_1() {
        let s = score(&ha_noi(), &grades(&[1.0, 1.0, 1.0, 0.5, 0.0]));
        let rows: Vec<(String, String)> = s.theo_muc.iter().map(|l| (l.muc.clone(), format!("{}/{}", fmt_diem(l.dat), fmt_diem(l.toi_da)))).collect();
        assert_eq!(rows, vec![("nhan_biet".into(), "1/1".into()), ("thong_hieu".into(), "1,5/2".into()), ("van_dung".into(), "0/1".into())]);
        assert_eq!(s.tong, 250);
        // Mức không có câu trong mẫu không hiện.
        let t = mau("chi-nb", 1.0, 1, &[(1, "nhan_biet", 1.0)]);
        assert_eq!(score(&t, &grades(&[1.0])).theo_muc.len(), 1);
    }

    #[test]
    fn mau_kiem_muc_loai_ten() {
        let mut t = ha_noi();
        t.cau[0].muc = "kho".into();
        assert!(t.validate().is_err());
        let mut t = ha_noi();
        t.cau[0].loai = "essay".into();
        assert!(t.validate().is_err());
        let mut t = ha_noi();
        t.ten = "TP.HCM · tuyển sinh 10 năm 2026".into();
        assert!(t.validate().unwrap_err().to_string().contains("Hà Nội"), "không gọi mẫu bằng tên tỉnh khác");
        let mut t = ha_noi();
        t.cau[1].diem = 0.333;
        assert!(t.validate().is_err());
    }

    #[test]
    fn hien_thi_diem() {
        assert_eq!(fmt_diem(400), "4");
        assert_eq!(fmt_diem(350), "3,5");
        assert_eq!(fmt_diem(67), "0,67");
        assert_eq!(fmt_diem(5), "0,05");
        assert_eq!(to_hundredths(0.5), Some(50));
        assert_eq!(to_hundredths(0.333), None);
    }

    // ---------- Cấu trúc đề ----------

    fn q(so: i16, skill: &str, approved: bool) -> PlacedQuestion {
        PlacedQuestion { exam_part: so, van_ban: Some(1), skill: skill.into(), kind: "short".into(), approved }
    }

    fn du_5_cau() -> Vec<PlacedQuestion> {
        vec![q(1, "nhan_biet", true), q(2, "nhan_biet", true), q(3, "thong_hieu", true), q(4, "thong_hieu", true), q(5, "van_dung", true)]
    }

    #[test]
    fn de_du_cau_da_duyet_thi_mo() {
        assert!(is_open(&ha_noi(), &[1], &du_5_cau()));
    }

    #[test]
    fn con_mot_cau_nhap_thi_dong() {
        let mut qs = du_5_cau();
        qs[4].approved = false;
        assert_eq!(open_problems(&ha_noi(), &[1], &qs), vec![Problem::ChuaDuyet(5)]);
    }

    #[test]
    fn cau_duyet_lech_muc_thi_dong() {
        let mut qs = du_5_cau();
        qs[4].skill = "thong_hieu".into();
        let p = open_problems(&ha_noi(), &[1], &qs);
        assert_eq!(p.len(), 1);
        assert!(p[0].to_string().starts_with("lệch mức ở câu 5"), "{}", p[0]);
    }

    #[test]
    fn thua_cau_da_duyet_hoac_thieu_van_ban_thi_dong() {
        let mut qs = du_5_cau();
        qs.push(q(2, "nhan_biet", true));
        assert_eq!(open_problems(&ha_noi(), &[1], &qs), vec![Problem::ThuaCauDaDuyet { so: 2, n: 2 }]);
        assert_eq!(open_problems(&ha_noi(), &[], &du_5_cau()), vec![Problem::ThieuVanBan(1)]);
        // Câu nháp thừa ở cùng vị trí không làm đề đóng.
        let mut qs = du_5_cau();
        qs.push(q(2, "nhan_biet", false));
        assert!(is_open(&ha_noi(), &[1], &qs));
    }

    #[test]
    fn cau_gan_sai_van_ban_thi_dong() {
        let t = mau("hai-van-ban", 2.0, 2, &[(1, "nhan_biet", 1.0), (2, "thong_hieu", 1.0)]);
        let qs = vec![q(1, "nhan_biet", true), q(2, "thong_hieu", true)];
        assert_eq!(open_problems(&t, &[1, 2], &qs), vec![Problem::SaiVanBan { so: 2, can: 2, co: Some(1) }]);
    }

    // ---------- Kiểm tệp đề ----------

    fn tep_de() -> ExamFile {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/exams/ha-noi-2026-de-thu.json");
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn tep_de_thu_hop_le_va_chua_mo_khi_chua_duyet() {
        let c = tep_de().check(&ha_noi()).unwrap();
        assert_eq!(c.approved, 0);
        assert_eq!(c.open_problems.len(), 5);
        assert!(c.anchors.iter().all(|a| !a.is_empty()), "mọi câu có căn cứ neo được");
    }

    #[test]
    fn kiem_tep_bao_thieu_cau() {
        let mut f = tep_de();
        f.cau.retain(|q| q.so != 4);
        let err = f.check(&ha_noi()).unwrap_err().to_string();
        assert!(err.contains("thiếu câu 4"), "{err}");
    }

    #[test]
    fn kiem_tep_bao_lech_muc_o_cau_5() {
        let mut f = tep_de();
        f.cau.iter_mut().find(|q| q.so == 5).unwrap().question.skill = "thong_hieu".into();
        let err = f.check(&ha_noi()).unwrap_err().to_string();
        assert!(err.contains("lệch mức ở câu 5"), "{err}");
    }

    #[test]
    fn kiem_tep_bao_lech_loai() {
        let mut f = tep_de();
        let c = f.cau.iter_mut().find(|q| q.so == 1).unwrap();
        c.question.kind = "mcq".into();
        c.question.choices = Some(vec!["a".into(), "b".into()]);
        c.question.answer_index = Some(0);
        let err = f.check(&ha_noi()).unwrap_err().to_string();
        assert!(err.contains("lệch loại ở câu 1"), "{err}");
    }

    #[test]
    fn kiem_tep_bao_thua_cau_da_duyet_cung_vi_tri() {
        let mut f = tep_de();
        let review = Review { by: "reviewer:test".into(), at: Utc::now() };
        let mut extra = f.cau[1].clone();
        extra.id = Some(Uuid::new_v4());
        extra.review = Some(review.clone());
        f.cau[1].review = Some(review);
        f.cau.push(extra);
        let err = f.check(&ha_noi()).unwrap_err().to_string();
        assert!(err.contains("thừa câu đã duyệt ở câu 2"), "{err}");
    }

    #[test]
    fn kiem_tep_bao_cau_ngoai_mau_va_thieu_id() {
        let mut f = tep_de();
        let mut extra = f.cau[0].clone();
        extra.so = 6;
        extra.id = Some(Uuid::new_v4());
        f.cau.push(extra);
        assert!(f.check(&ha_noi()).unwrap_err().to_string().contains("vị trí 6"));
        let mut f = tep_de();
        f.cau[0].id = None;
        assert!(f.check(&ha_noi()).unwrap_err().to_string().contains("thiếu id"));
    }

    #[test]
    fn kiem_bo_bao_van_ban_thuoc_hai_de() {
        let a = tep_de();
        let mut b = tep_de();
        b.slug = "ha-noi-2026-de-thu-2".into();
        for q in &mut b.cau {
            q.id = Some(Uuid::new_v4());
        }
        let templates = [ha_noi()];
        let err = check_set(&templates, &[a.clone(), b], &[]).unwrap_err().to_string();
        assert!(err.contains("thuộc hai đề"), "{err}");
        // Văn bản của đề trùng văn bản luyện tập cũng bị từ chối.
        let slug = a.van_ban[0].passage.slug.clone();
        let err = check_set(&templates, &[a], &[slug.as_str()]).unwrap_err().to_string();
        assert!(err.contains("luyện tập"), "{err}");
    }

    #[test]
    fn kiem_bo_bao_de_tro_mau_khong_co() {
        let mut f = tep_de();
        f.mau = "khong-co".into();
        assert!(check_set(&[ha_noi()], &[f], &[]).unwrap_err().to_string().contains("khong-co"));
    }
}
