//! Kho đề thật có nguồn (T38, change `add-exam-bank`).
//!
//! - **Tệp đề chuẩn hoá** (`corpus/private/exams/<năm>/<mã>.json`, design mục 4) gồm thông tin
//!   nguồn, văn bản (kèm quyền sử dụng) và câu hỏi (mức, điểm, dạng, hướng dẫn chấm). Nhận ra bằng
//!   khoá `ma`. Toàn văn đề thật không vào repo công khai: chỉ nằm ở thư mục đó và cơ sở dữ liệu.
//! - Một đề thật là **một đề T31** (`exams`) có thêm cột nguồn; mẫu (`exam_templates`) dựng từ
//!   chính cấu trúc của đề và dùng chung khi cùng `mau` và cùng cấu trúc.
//! - **Bảng dạng câu hỏi** (`content/taxonomy/question-types.json`, design mục 5): mỗi câu có đúng
//!   một mã dạng có trong bảng; `seed` ghi bảng vào `question_types`.
//!
//! Trạng thái câu khi nạp:
//! - có bản ghi `review` (người duyệt thật) → đã duyệt;
//! - thiếu hướng dẫn chấm, thiếu điểm, ý chưa có từ khoá (chấm từ khoá không chấm được) hoặc câu
//!   trắc nghiệm thiếu đáp án → nháp;
//! - hướng dẫn chấm chính thức của Sở/Bộ → đã duyệt (nhãn [`OFFICIAL_REVIEWER`]);
//! - đáp án tham khảo → nháp tới khi giáo viên duyệt, trừ khi nạp bằng `--approve-demo`;
//! - barem AI soạn → luôn nháp tới khi giáo viên duyệt (bỏ qua `--approve-demo`).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::content::{self, SeedPassage, SeedReview, DEMO_REVIEWER, GENRES};
use crate::exam::{self, fmt_diem, to_hundredths, ExamTemplate, TemplatePart, TemplateRow, TemplateText, MUC, TEMPLATE_COLS};
use crate::grading::RubricPoint;
use crate::text::{anchor_quote, split_sentences, Anchor};

pub const KY_THI: [&str; 6] = ["vao_10", "tot_nghiep_thpt", "giua_ky", "cuoi_ky", "hsg", "luyen_tap"];
pub const LOAI_DE: [&str; 5] = ["chinh_thuc", "minh_hoa", "tham_khao", "thi_thu", "ai_tao"];
pub const DAP_AN_LOAI: [&str; 3] = ["chinh_thuc", "tham_khao", "ai_soan_da_duyet"];
pub const QUYEN: [&str; 5] = ["public-domain", "original", "permission", "educational-quote", "unverified"];
/// Quyền "chưa rõ": toàn văn không đến học sinh (trừ chế độ xem trước nội bộ).
pub const UNVERIFIED: &str = "unverified";
/// Người duyệt ghi cho câu có hướng dẫn chấm chính thức khi nạp. Như `demo-seed`, không phải bản
/// ghi duyệt của người: nạp lại tệp được phép cập nhật câu mang nhãn này.
pub const OFFICIAL_REVIEWER: &str = "exam-bank:chinh_thuc";
/// Góp ý mặc định của một ý hướng dẫn chấm không ghi gợi ý (không chứa đáp án).
const GOI_Y_MAC_DINH: &str = "Em đọc lại đề bài và văn bản, xem câu trả lời còn thiếu ý nào.";

pub fn ky_thi_ten(k: &str) -> &str {
    match k {
        "vao_10" => "Vào 10",
        "tot_nghiep_thpt" => "Tốt nghiệp THPT",
        "giua_ky" => "Giữa kỳ",
        "cuoi_ky" => "Cuối kỳ",
        "hsg" => "Học sinh giỏi",
        "luyen_tap" => "Luyện tập",
        other => other,
    }
}

pub fn loai_de_ten(l: &str) -> &str {
    match l {
        "chinh_thuc" => "Đề chính thức",
        "minh_hoa" => "Đề minh họa",
        "tham_khao" => "Đề tham khảo",
        "thi_thu" => "Đề thi thử",
        "ai_tao" => "Đề do AI tạo",
        other => other,
    }
}

/// Tên kỳ thi trong tên mẫu (mẫu T31: "Hà Nội · tuyển sinh 10 năm 2026").
fn ky_thi_trong_mau(k: &str) -> &str {
    match k {
        "vao_10" => "tuyển sinh 10",
        "tot_nghiep_thpt" => "tốt nghiệp THPT",
        "giua_ky" => "giữa kỳ",
        "cuoi_ky" => "cuối kỳ",
        "hsg" => "học sinh giỏi",
        _ => "luyện tập",
    }
}

/// Chữ thường không dấu, gạch nối giữa các từ: "Bà Rịa - Vũng Tàu" → "ba-ria-vung-tau".
pub fn slugify(s: &str) -> String {
    let folded = vn_text::fold_diacritics(s).to_lowercase();
    folded.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join("-")
}

fn is_code(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Mã câu cố định theo mã đề và số câu, để nạp lại không nhân đôi câu và lịch sử trên máy học
/// sinh (`bo_qua`) vẫn đúng.
pub fn stable_question_id(ma: &str, so: i16) -> Uuid {
    let h = Sha256::digest(format!("readclue:exam-bank:{ma}:{so}").as_bytes());
    let mut b = [0u8; 16];
    b.copy_from_slice(&h[..16]);
    uuid::Builder::from_random_bytes(b).into_uuid()
}

/// `null` đọc như giá trị mặc định (tệp do người/agent soạn hay ghi `null` cho mảng rỗng).
fn nullable<'de, D: Deserializer<'de>, T: Default + Deserialize<'de>>(d: D) -> Result<T, D::Error> {
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

/// Một chuỗi hoặc một mảng chuỗi.
fn one_or_many<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        One(String),
        Many(Vec<String>),
    }
    Ok(match Option::<OneOrMany>::deserialize(d)? {
        None => Vec::new(),
        Some(OneOrMany::One(s)) => vec![s],
        Some(OneOrMany::Many(v)) => v,
    })
}

// ---------- Bảng dạng câu hỏi ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionType {
    pub ma: String,
    pub ten: String,
    #[serde(default)]
    pub mo_ta: Option<String>,
    /// Mức thường gặp (nhận biết, thông hiểu, vận dụng).
    #[serde(default, alias = "muc", deserialize_with = "one_or_many")]
    pub muc_thuong_gap: Vec<String>,
    /// Thể loại áp dụng.
    #[serde(default, alias = "the_loai_ap_dung", deserialize_with = "one_or_many")]
    pub the_loai: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Taxonomy {
    pub types: Vec<QuestionType>,
}

impl Taxonomy {
    /// Đọc bảng: một mảng dạng, hoặc một đối tượng có mảng ở khoá `dang`/`types`/`question_types`/`items`.
    pub fn parse(json: &str) -> Result<Self> {
        let v: Value = serde_json::from_str(json).context("đọc bảng dạng câu hỏi")?;
        let list = match v {
            Value::Array(_) => v,
            Value::Object(m) => ["dang", "types", "question_types", "items"]
                .iter()
                .find_map(|k| m.get(*k).filter(|x| x.is_array()).cloned())
                .ok_or_else(|| anyhow!("bảng dạng câu hỏi: cần một mảng dạng (hoặc khoá `dang`)"))?,
            _ => bail!("bảng dạng câu hỏi: cần một mảng dạng"),
        };
        let types: Vec<QuestionType> = serde_json::from_value(list).context("đọc bảng dạng câu hỏi")?;
        if types.is_empty() {
            bail!("bảng dạng câu hỏi rỗng");
        }
        let mut seen = BTreeSet::new();
        for t in &types {
            if t.ma.is_empty() || !t.ma.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
                bail!("bảng dạng câu hỏi: mã '{}' chỉ gồm chữ thường không dấu, số và gạch dưới", t.ma);
            }
            if !seen.insert(t.ma.as_str()) {
                bail!("bảng dạng câu hỏi: mã {} khai hai lần", t.ma);
            }
            if t.ten.trim().is_empty() {
                bail!("bảng dạng câu hỏi: dạng {} thiếu tên", t.ma);
            }
        }
        Ok(Self { types })
    }

    pub fn read(path: &Path) -> Result<Self> {
        Self::parse(&std::fs::read_to_string(path).with_context(|| format!("đọc {}", path.display()))?).with_context(|| format!("đọc {}", path.display()))
    }

    pub fn contains(&self, ma: &str) -> bool {
        self.types.iter().any(|t| t.ma == ma)
    }

    /// Ghi bảng vào `question_types` (theo mã; thứ tự theo tệp).
    pub async fn upsert(&self, pool: &PgPool) -> Result<()> {
        let mut tx = pool.begin().await?;
        for (i, t) in self.types.iter().enumerate() {
            sqlx::query(
                "INSERT INTO question_types (code, name, description, levels, genres, position) VALUES ($1,$2,$3,$4,$5,$6)
                 ON CONFLICT (code) DO UPDATE SET name=EXCLUDED.name, description=EXCLUDED.description, levels=EXCLUDED.levels,
                   genres=EXCLUDED.genres, position=EXCLUDED.position",
            )
            .bind(&t.ma)
            .bind(&t.ten)
            .bind(&t.mo_ta)
            .bind(&t.muc_thuong_gap)
            .bind(&t.the_loai)
            .bind(i as i32)
            .execute(&mut *tx)
            .await
            .with_context(|| format!("ghi dạng {}", t.ma))?;
        }
        tx.commit().await?;
        Ok(())
    }
}

// ---------- Tệp đề chuẩn hoá ----------

#[derive(Debug, Clone, Deserialize)]
pub struct BankFile {
    pub ma: String,
    pub ky_thi: String,
    pub loai: String,
    pub nam: i16,
    pub dia_phuong: String,
    #[serde(default)]
    pub don_vi: Option<String>,
    #[serde(default)]
    pub khoi: Option<i16>,
    #[serde(default)]
    pub nguon_url: Option<String>,
    #[serde(default)]
    pub doi_chieu_url: Option<String>,
    /// `da_doi_chieu` | `mot_nguon` (| `chua_tim_thay`: không nạp). Không ghi thì suy ra từ
    /// `doi_chieu_url`.
    #[serde(default)]
    pub xac_minh: Option<String>,
    #[serde(default)]
    pub dap_an: Option<BankAnswer>,
    /// Mã mẫu (ví dụ `ha-noi-2026`). Không ghi thì `<địa-phương>-<năm>`.
    #[serde(default)]
    pub mau: Option<String>,
    /// Tên hiển thị; không ghi thì "Đề chính thức · Vào 10 · Hà Nội 2026".
    #[serde(default)]
    pub ten: Option<String>,
    /// Thời gian phần Đọc hiểu; không ghi thì đặt tạm 10 phút mỗi điểm.
    #[serde(default)]
    pub thoi_gian_phut: Option<i32>,
    #[serde(default)]
    pub phan_viet: Option<String>,
    #[serde(default)]
    pub ghi_chu: Option<String>,
    pub van_ban: Vec<BankText>,
    pub cau: Vec<BankQuestion>,
}

fn null_as_empty<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(d)?.unwrap_or_default())
}

#[derive(Debug, Clone, Deserialize)]
pub struct BankAnswer {
    /// `chinh_thuc` | `tham_khao` | `ai_soan_da_duyet`. Tệp ghi `null` (chưa có đáp án) thì
    /// [`BankFile::parse`] bỏ cả khối `dap_an`: câu chờ barem AI soạn và giáo viên duyệt.
    #[serde(default, deserialize_with = "null_as_empty")]
    pub loai: String,
    #[serde(default)]
    pub url: Option<String>,
    /// Tên nguồn đáp án; không ghi thì lấy `ghi_chu`.
    #[serde(default)]
    pub nguon: Option<String>,
    #[serde(default)]
    pub ghi_chu: Option<String>,
}

impl BankAnswer {
    fn source_name(&self) -> Option<String> {
        self.nguon.clone().or_else(|| self.ghi_chu.clone()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct BankText {
    pub so: i16,
    pub ten: String,
    #[serde(default)]
    pub tac_gia: Option<String>,
    #[serde(default)]
    pub nam_sang_tac: Option<i16>,
    /// Dòng xuất xứ như in trong đề.
    #[serde(default)]
    pub xuat_xu: Option<String>,
    pub the_loai: String,
    #[serde(default, deserialize_with = "one_or_many")]
    pub chu_de: Vec<String>,
    /// Quyền sử dụng; không ghi thì `unverified`.
    #[serde(default)]
    pub quyen: Option<String>,
    /// Người xác nhận quyền (bắt buộc khi quyền khác `unverified`).
    #[serde(default)]
    pub xac_nhan_quyen: Option<Confirmation>,
    #[serde(default)]
    pub quyen_ghi_chu: Option<String>,
    pub noi_dung: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Confirmation {
    #[serde(default)]
    pub nguoi: String,
    #[serde(default)]
    pub ngay: String,
}

impl BankText {
    pub fn quyen(&self) -> &str {
        self.quyen.as_deref().map(str::trim).filter(|q| !q.is_empty()).unwrap_or(UNVERIFIED)
    }
}

/// Một ý hướng dẫn chấm: chuỗi (chỉ nội dung ý) hoặc ý rubric đầy đủ (`y`, `tu_khoa`, `goi_y`,
/// `trong_so`/`diem`).
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum GuideItem {
    Text(String),
    Point(RubricPoint),
}

#[derive(Debug, Clone, Deserialize)]
pub struct BankQuestion {
    pub so: i16,
    /// Số văn bản; không ghi thì 1.
    #[serde(default)]
    pub van_ban: Option<i16>,
    #[serde(default)]
    pub diem: Option<f64>,
    pub muc: String,
    /// Mã dạng câu hỏi trong bảng dùng chung.
    pub dang: String,
    pub de_bai: String,
    /// `short` (mặc định) hoặc `mcq`.
    #[serde(default)]
    pub loai: Option<String>,
    #[serde(default, deserialize_with = "nullable")]
    pub lua_chon: Vec<String>,
    /// Vị trí đáp án đúng (từ 0) của câu trắc nghiệm.
    #[serde(default)]
    pub dap_an_dung: Option<i32>,
    #[serde(default, deserialize_with = "nullable")]
    pub huong_dan_cham: Vec<GuideItem>,
    /// Trích dẫn ngắn trong văn bản làm căn cứ.
    #[serde(default, deserialize_with = "nullable")]
    pub can_cu: Vec<String>,
    #[serde(default)]
    pub giai_thich: Option<String>,
    /// `exam` (mặc định, câu của đề thật) hoặc `ai`.
    #[serde(default)]
    pub origin: Option<String>,
    /// Nhãn hướng dẫn chấm riêng của câu (ví dụ câu thiếu trong đáp án được AI soạn barem).
    #[serde(default)]
    pub dap_an_loai: Option<String>,
    #[serde(default)]
    pub id: Option<Uuid>,
    #[serde(default)]
    pub review: Option<SeedReview>,
}

impl BankQuestion {
    pub fn kind(&self) -> &str {
        self.loai.as_deref().unwrap_or(if self.lua_chon.is_empty() { "short" } else { "mcq" })
    }
    pub fn origin(&self) -> &str {
        self.origin.as_deref().unwrap_or("exam")
    }
    pub fn van_ban(&self) -> i16 {
        self.van_ban.unwrap_or(1)
    }
    fn rubric(&self) -> Vec<RubricPoint> {
        self.huong_dan_cham
            .iter()
            .map(|g| match g {
                GuideItem::Text(s) => RubricPoint { y: s.trim().to_string(), tu_khoa: Vec::new(), goi_y: String::new(), trong_so: 1.0, so_can: None },
                GuideItem::Point(p) => p.clone(),
            })
            .filter(|p| !p.y.trim().is_empty())
            .map(|mut p| {
                p.tu_khoa.retain(|k| !k.trim().is_empty());
                if p.goi_y.trim().is_empty() {
                    p.goi_y = GOI_Y_MAC_DINH.into();
                }
                p
            })
            .collect()
    }
}

/// Câu nạp ở trạng thái nào và vì sao.
#[derive(Debug, Clone)]
pub struct QuestionPlan {
    pub id: Uuid,
    /// `Some((người duyệt, lúc))` = đã duyệt.
    pub approved: Option<(String, DateTime<Utc>)>,
    /// Lý do câu nạp ở nháp (rỗng khi đã duyệt).
    pub nhap: Vec<String>,
    pub answer_source: String,
    pub rubric: Vec<RubricPoint>,
    pub anchors: Vec<Anchor>,
}

#[derive(Debug, Clone)]
pub struct BankCheck {
    /// Mẫu dựng từ cấu trúc đề (mã = `mau`; khi nạp có thể đổi sang mã có đuôi băm nếu trùng mã
    /// mà khác cấu trúc).
    pub template: ExamTemplate,
    /// Cùng thứ tự `BankFile::cau`.
    pub plans: Vec<QuestionPlan>,
    pub verification: String,
    pub answer_source: String,
    /// Điều đặt tạm (thời gian, điểm thiếu), chỉ để người soạn đọc.
    pub ghi_chu: Vec<String>,
}

impl BankCheck {
    pub fn approved(&self) -> usize {
        self.plans.iter().filter(|p| p.approved.is_some()).count()
    }
}

impl BankFile {
    pub fn parse(json: &str) -> Result<Self> {
        let mut f: Self = serde_json::from_str(json).context("đọc tệp đề")?;
        if f.dap_an.as_ref().is_some_and(|d| d.loai.trim().is_empty()) {
            f.dap_an = None;
        }
        Ok(f)
    }

    /// Tệp ghi đề chưa tìm thấy toàn văn: không nạp.
    pub fn not_found(&self) -> bool {
        self.xac_minh.as_deref() == Some("chua_tim_thay")
    }

    pub fn answer_source(&self) -> &str {
        self.dap_an.as_ref().map_or("ai_soan_da_duyet", |d| d.loai.as_str())
    }

    pub fn title(&self) -> String {
        self.ten.clone().filter(|t| !t.trim().is_empty()).unwrap_or_else(|| {
            format!("{} · {} · {} {}", loai_de_ten(&self.loai), ky_thi_ten(&self.ky_thi), self.dia_phuong.trim(), self.nam)
        })
    }

    pub fn passage_slug(&self, so: i16) -> String {
        format!("{}-van-ban-{so}", self.ma)
    }

    fn grade(&self) -> i16 {
        self.khoi.unwrap_or(9)
    }

    /// Kiểm tệp và lập kế hoạch nạp. Gộp mọi lỗi vào một thông báo (mỗi lỗi nêu mã đề và số
    /// câu/văn bản) để người soạn sửa một lần. `approve_demo` như `seed --approve-demo`.
    pub fn check(&self, taxonomy: &Taxonomy, approve_demo: bool) -> Result<BankCheck> {
        let ma = self.ma.as_str();
        let mut errs: Vec<String> = Vec::new();
        if !is_code(ma) {
            bail!("đề '{ma}': mã chỉ gồm chữ thường không dấu, số và gạch nối (ví dụ vao-10-ha-noi-2026-chinh-thuc)");
        }
        if self.nguon_url.as_deref().is_none_or(|u| u.trim().is_empty()) {
            errs.push(format!("đề {ma}: thiếu đường dẫn gốc (nguon_url)"));
        }
        if !KY_THI.contains(&self.ky_thi.as_str()) {
            errs.push(format!("đề {ma}: kỳ thi '{}' không hợp lệ ({})", self.ky_thi, KY_THI.join(", ")));
        }
        if !LOAI_DE.contains(&self.loai.as_str()) {
            errs.push(format!("đề {ma}: loại đề '{}' không hợp lệ ({})", self.loai, LOAI_DE.join(", ")));
        }
        if !(2000..=2100).contains(&self.nam) {
            errs.push(format!("đề {ma}: năm {} ngoài khoảng", self.nam));
        }
        if self.dia_phuong.trim().is_empty() {
            errs.push(format!("đề {ma}: thiếu địa phương"));
        }
        if !(6..=9).contains(&self.grade()) {
            errs.push(format!("đề {ma}: khối {} ngoài khoảng 6–9", self.grade()));
        }
        let has_cross = self.doi_chieu_url.as_deref().is_some_and(|u| !u.trim().is_empty());
        let verification = match self.xac_minh.as_deref() {
            None => if has_cross { "da_doi_chieu" } else { "mot_nguon" }.to_string(),
            Some("da_doi_chieu") if !has_cross => {
                errs.push(format!("đề {ma}: trạng thái \"đã đối chiếu\" cần đường dẫn đối chiếu (doi_chieu_url)"));
                String::new()
            }
            Some(v @ ("da_doi_chieu" | "mot_nguon")) => v.to_string(),
            Some(v) => {
                errs.push(format!("đề {ma}: trạng thái xác minh '{v}' không hợp lệ (da_doi_chieu, mot_nguon)"));
                String::new()
            }
        };
        if let Some(d) = &self.dap_an {
            if !DAP_AN_LOAI.contains(&d.loai.as_str()) {
                errs.push(format!("đề {ma}: loại đáp án '{}' không hợp lệ ({})", d.loai, DAP_AN_LOAI.join(", ")));
            } else if d.loai == "tham_khao" && d.source_name().is_none() {
                errs.push(format!("đề {ma}: đáp án tham khảo cần tên nguồn (dap_an.nguon hoặc dap_an.ghi_chu)"));
            }
        }
        if let Some(m) = &self.mau {
            if !is_code(m) {
                errs.push(format!("đề {ma}: mã mẫu '{m}' chỉ gồm chữ thường không dấu, số và gạch nối"));
            }
        }

        // Văn bản.
        let mut sentences = Vec::new();
        if self.van_ban.is_empty() {
            errs.push(format!("đề {ma}: cần ít nhất một văn bản"));
        }
        for (n, v) in self.van_ban.iter().enumerate() {
            let at = format!("đề {ma} văn bản {} ({})", v.so, v.ten.trim());
            if v.so != n as i16 + 1 {
                errs.push(format!("đề {ma}: văn bản phải đánh số 1, 2, ... theo thứ tự (gặp {} ở vị trí {})", v.so, n + 1));
            }
            if v.ten.trim().is_empty() {
                errs.push(format!("đề {ma} văn bản {}: thiếu tên (ghi \"Không nhan đề\" nếu đề không ghi)", v.so));
            }
            if !GENRES.contains(&v.the_loai.as_str()) {
                errs.push(format!("{at}: thể loại '{}' không hợp lệ ({})", v.the_loai, GENRES.join(", ")));
            }
            if v.noi_dung.trim().is_empty() {
                errs.push(format!("{at}: thiếu nội dung"));
            }
            let q = v.quyen();
            if !QUYEN.contains(&q) {
                errs.push(format!("{at}: quyền sử dụng '{q}' không hợp lệ ({})", QUYEN.join(", ")));
            } else if q != UNVERIFIED {
                let ok = v.xac_nhan_quyen.as_ref().is_some_and(|c| !c.nguoi.trim().is_empty() && NaiveDate::parse_from_str(c.ngay.trim(), "%Y-%m-%d").is_ok());
                if !ok {
                    errs.push(format!("{at}: quyền \"{q}\" cần người xác nhận và ngày (xac_nhan_quyen: {{nguoi, ngay YYYY-MM-DD}})"));
                }
            }
            sentences.push((v.so, split_sentences(&v.noi_dung, v.the_loai == "tho")));
        }

        // Câu hỏi.
        let file_source = self.answer_source().to_string();
        let mut plans = Vec::new();
        let mut parts = Vec::new();
        let mut ghi_chu = Vec::new();
        let mut ids = BTreeSet::new();
        if self.cau.is_empty() {
            errs.push(format!("đề {ma}: cần ít nhất một câu"));
        }
        for (n, q) in self.cau.iter().enumerate() {
            let at = format!("đề {ma} câu {}", q.so);
            if q.so != n as i16 + 1 {
                errs.push(format!("đề {ma}: câu phải đánh số 1, 2, ... theo thứ tự (gặp {} ở vị trí {})", q.so, n + 1));
            }
            let vb = q.van_ban();
            let text = sentences.iter().find(|(so, _)| *so == vb).map(|(_, s)| s);
            if text.is_none() {
                errs.push(format!("{at}: trỏ văn bản {vb} không có trong đề"));
            }
            if !MUC.contains(&q.muc.as_str()) {
                errs.push(format!("{at}: mức '{}' không hợp lệ ({})", q.muc, MUC.join(", ")));
            }
            if !taxonomy.contains(&q.dang) {
                errs.push(format!("{at}: dạng '{}' không có trong bảng dạng câu hỏi", q.dang));
            }
            if q.de_bai.trim().is_empty() {
                errs.push(format!("{at}: thiếu đề bài"));
            }
            match q.origin() {
                "exam" => {}
                "ai" if ["chinh_thuc", "minh_hoa"].contains(&self.loai.as_str()) => {
                    errs.push(format!("{at}: câu do AI tạo (origin = ai) không được nằm trong đề {}", loai_de_ten(&self.loai).to_lowercase()));
                }
                "ai" => {}
                other => errs.push(format!("{at}: nguồn gốc '{other}' không hợp lệ (exam, ai)")),
            }
            let answer_source = q.dap_an_loai.clone().unwrap_or_else(|| file_source.clone());
            if !DAP_AN_LOAI.contains(&answer_source.as_str()) {
                errs.push(format!("{at}: loại đáp án '{answer_source}' không hợp lệ ({})", DAP_AN_LOAI.join(", ")));
            }
            let id = q.id.unwrap_or_else(|| stable_question_id(ma, q.so));
            if !ids.insert(id) {
                errs.push(format!("{at}: mã câu {id} lặp lại"));
            }
            if let Some(r) = &q.review {
                if r.by.trim().is_empty() || r.by == DEMO_REVIEWER || r.by == OFFICIAL_REVIEWER {
                    errs.push(format!("{at}: bản ghi duyệt cần nhãn người duyệt thật"));
                }
            }

            let mut nhap = Vec::new();
            let diem = match q.diem {
                None => {
                    nhap.push("thiếu điểm".to_string());
                    None
                }
                Some(d) => match to_hundredths(d).filter(|&h| h > 0) {
                    Some(_) => Some(d),
                    None => {
                        errs.push(format!("{at}: điểm {d} phải dương, lẻ tối đa 0,01"));
                        None
                    }
                },
            };
            let kind = q.kind();
            let rubric = q.rubric();
            match kind {
                "short" => {
                    if rubric.is_empty() {
                        nhap.push("thiếu hướng dẫn chấm".into());
                    } else if let Some(i) = rubric.iter().position(|p| p.tu_khoa.is_empty()) {
                        nhap.push(format!("ý {} của hướng dẫn chấm chưa có từ khoá", i + 1));
                    }
                }
                "mcq" => {
                    if q.lua_chon.len() < 2 {
                        errs.push(format!("{at}: câu trắc nghiệm cần ít nhất 2 lựa chọn"));
                    }
                    match q.dap_an_dung {
                        Some(i) if i >= 0 && (i as usize) < q.lua_chon.len() => {}
                        Some(_) => errs.push(format!("{at}: đáp án ngoài khoảng")),
                        None => errs.push(format!("{at}: câu trắc nghiệm thiếu đáp án đúng (dap_an_dung)")),
                    }
                }
                other => errs.push(format!("{at}: loại câu '{other}' không hợp lệ (short, mcq)")),
            }
            let mut anchors = Vec::new();
            if let Some(s) = text {
                for quote in &q.can_cu {
                    match anchor_quote(s, quote) {
                        Some(a) => anchors.push(a),
                        None => errs.push(format!("{at}: không tìm thấy căn cứ \"{quote}\" trong văn bản {vb}")),
                    }
                }
            }

            let approved = match &q.review {
                Some(r) => Some((r.by.clone(), r.at)),
                None if !nhap.is_empty() => None,
                None => match answer_source.as_str() {
                    "chinh_thuc" => Some((OFFICIAL_REVIEWER.to_string(), Utc::now())),
                    "tham_khao" if approve_demo => Some((DEMO_REVIEWER.to_string(), Utc::now())),
                    "tham_khao" => {
                        nhap.push("đáp án tham khảo, chờ giáo viên duyệt barem".into());
                        None
                    }
                    _ => {
                        nhap.push("barem AI soạn, chờ giáo viên duyệt".into());
                        None
                    }
                },
            };
            if approved.is_some() {
                nhap.clear();
            }
            if diem.is_none() && q.diem.is_none() {
                ghi_chu.push(format!("câu {}: thiếu điểm, mẫu đặt tạm 1 điểm (đề không mở tới khi tệp ghi đủ điểm)", q.so));
            }
            parts.push(TemplatePart {
                so: q.so,
                van_ban: vb,
                muc: q.muc.clone(),
                loai: kind.to_string(),
                diem: diem.unwrap_or(1.0),
                diem_tam: diem.is_none(),
                dang: Vec::new(),
            });
            plans.push(QuestionPlan { id, approved, nhap, answer_source, rubric, anchors });
        }
        for v in &self.van_ban {
            if !self.cau.iter().any(|q| q.van_ban() == v.so) {
                errs.push(format!("đề {ma}: văn bản {} không có câu nào", v.so));
            }
        }
        if !errs.is_empty() {
            bail!("{}", errs.join("\n"));
        }

        let total: i64 = parts.iter().filter_map(|p| to_hundredths(p.diem)).sum();
        let minutes = match self.thoi_gian_phut {
            Some(m) => m,
            None => {
                let m = ((total * 10 + 99) / 100).max(10) as i32;
                ghi_chu.push(format!("thời gian Đọc hiểu đặt tạm {m} phút (10 phút mỗi điểm)"));
                m
            }
        };
        let dia_phuong = self.dia_phuong.trim().to_string();
        let template = ExamTemplate {
            code: self.mau.clone().unwrap_or_else(|| format!("{}-{}", slugify(&dia_phuong), self.nam)),
            ten: format!("{dia_phuong} · {} năm {}", ky_thi_trong_mau(&self.ky_thi), self.nam),
            tinh: dia_phuong,
            nam_thi: self.nam,
            nam_hoc: format!("{}–{}", self.nam, self.nam + 1),
            thoi_gian_phut: minutes,
            tong: exam::from_hundredths(total),
            van_ban: self.van_ban.iter().map(|v| TemplateText { so: v.so, goi_y_the_loai: vec![v.the_loai.clone()], so_chu: None }).collect(),
            cau: parts,
            phan_viet: Some("Đề thật còn phần Viết, ReadClue chưa chấm phần này.".into()),
            nguon: self.nguon_url.clone(),
            ky_thi: None,
            khoi: None,
            gia_dinh: ghi_chu.clone(),
        };
        template.validate().with_context(|| format!("đề {ma}: cấu trúc"))?;
        Ok(BankCheck { template, plans, verification, answer_source: file_source, ghi_chu })
    }

    /// Một dòng báo cáo cho `seed --check`.
    pub fn report(&self, c: &BankCheck) -> String {
        let quyen: BTreeSet<&str> = self.van_ban.iter().map(BankText::quyen).collect();
        let nhap: Vec<String> = self
            .cau
            .iter()
            .zip(&c.plans)
            .filter(|(_, p)| p.approved.is_none())
            .map(|(q, p)| format!("câu {} ({})", q.so, p.nhap.join(", ")))
            .collect();
        let mut line = format!(
            "đề {} · {} · {} {} · {} văn bản (quyền: {}) · {}/{} câu đã duyệt · /{} · đáp án {}",
            self.ma,
            loai_de_ten(&self.loai),
            self.dia_phuong.trim(),
            self.nam,
            self.van_ban.len(),
            quyen.into_iter().collect::<Vec<_>>().join(", "),
            c.approved(),
            self.cau.len(),
            fmt_diem(c.template.total()),
            c.answer_source,
        );
        if !nhap.is_empty() {
            line.push_str(&format!("\n    nháp: {}", nhap.join("; ")));
        }
        for g in &c.ghi_chu {
            line.push_str(&format!("\n    tạm: {g}"));
        }
        line
    }
}

/// Mọi tệp `.json` trong thư mục và thư mục con (theo năm), bỏ thư mục `templates`, sắp theo đường dẫn.
pub fn json_files_recursive(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).with_context(|| format!("đọc thư mục {}", d.display()))? {
            let path = entry?.path();
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n != "templates") {
                    stack.push(path);
                }
            } else if path.extension().is_some_and(|x| x == "json") {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}

/// Kiểm cả bộ: tên tệp đúng mã (`<ma>.json`), mã không trùng. Trả lỗi gộp.
pub fn check_set(files: &[(PathBuf, BankFile)]) -> Result<()> {
    let mut errs = Vec::new();
    let mut seen = BTreeSet::new();
    for (path, f) in files {
        if path.file_stem().and_then(|s| s.to_str()) != Some(f.ma.as_str()) {
            errs.push(format!("{}: tên tệp phải là {}.json", path.display(), f.ma));
        }
        if !seen.insert(f.ma.as_str()) {
            errs.push(format!("đề {} khai hai lần", f.ma));
        }
    }
    if errs.is_empty() {
        Ok(())
    } else {
        bail!("{}", errs.join("\n"))
    }
}

// ---------- Nạp vào cơ sở dữ liệu ----------

/// Cùng cấu trúc: cùng số văn bản, cùng từng câu (văn bản, mức, loại, điểm).
pub fn same_structure(a: &ExamTemplate, b: &ExamTemplate) -> bool {
    let key = |t: &ExamTemplate| -> Vec<(i16, i16, String, String, Option<i64>, bool)> {
        t.cau.iter().map(|c| (c.so, c.van_ban, c.muc.clone(), c.loai.clone(), to_hundredths(c.diem), c.diem_tam)).collect()
    };
    a.van_ban.len() == b.van_ban.len() && key(a) == key(b)
}

fn structure_hash(t: &ExamTemplate) -> String {
    let parts: Vec<String> = t.cau.iter().map(|c| format!("{}:{}:{}:{}:{:?}:{}", c.so, c.van_ban, c.muc, c.loai, to_hundredths(c.diem), c.diem_tam)).collect();
    let h = Sha256::digest(format!("{}|{}", t.van_ban.len(), parts.join(",")).as_bytes());
    hex::encode(&h[..4])
}

/// Mẫu cho đề: dùng chung mẫu đã có cùng mã nếu cùng cấu trúc; mã đã có mà khác cấu trúc thì
/// dùng mã `<mau>-<băm cấu trúc>`; chưa có thì tạo.
async fn resolve_template(pool: &PgPool, t: &ExamTemplate) -> Result<Uuid> {
    let find = |code: String| async move {
        let row: Option<TemplateRow> = sqlx::query_as(&format!("SELECT {TEMPLATE_COLS} FROM exam_templates WHERE code = $1")).bind(code).fetch_optional(pool).await?;
        row.map(exam::template_from_row).transpose()
    };
    match find(t.code.clone()).await? {
        None => exam::upsert_template(pool, t).await,
        Some((id, existing)) if same_structure(&existing, t) => Ok(id),
        Some(_) => {
            let mut other = t.clone();
            other.code = format!("{}-{}", t.code, structure_hash(t));
            match find(other.code.clone()).await? {
                Some((id, _)) => Ok(id),
                None => exam::upsert_template(pool, &other).await,
            }
        }
    }
}

/// Nạp một tệp đề: mẫu, dòng `exams` có nguồn, văn bản (quyền mặc định `unverified`), câu
/// (`origin = exam`, `question_type`, `answer_source`, rubric từ `huong_dan_cham`). Câu nạp theo
/// mã: câu người duyệt đã sửa trên `/duyet` không bị ghi đè trừ khi tệp có bản ghi duyệt mới hơn.
pub async fn upsert(pool: &PgPool, file: &BankFile, taxonomy: &Taxonomy, approve_demo: bool) -> Result<Uuid> {
    let checked = file.check(taxonomy, approve_demo)?;
    let template_id = resolve_template(pool, &checked.template).await?;
    let d = file.dap_an.as_ref();

    let mut tx = pool.begin().await?;
    let exam_id: Uuid = sqlx::query_scalar(
        "INSERT INTO exams (slug, template_id, title, exam_kind, exam_source, exam_year, region, issuer, grade, source_url, cross_check_url,
                            verification, answer_source, answer_url, answer_note, writing_note, notes)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17)
         ON CONFLICT (slug) DO UPDATE SET template_id=EXCLUDED.template_id, title=EXCLUDED.title, exam_kind=EXCLUDED.exam_kind,
           exam_source=EXCLUDED.exam_source, exam_year=EXCLUDED.exam_year, region=EXCLUDED.region, issuer=EXCLUDED.issuer,
           grade=EXCLUDED.grade, source_url=EXCLUDED.source_url, cross_check_url=EXCLUDED.cross_check_url,
           verification=EXCLUDED.verification, answer_source=EXCLUDED.answer_source, answer_url=EXCLUDED.answer_url,
           answer_note=EXCLUDED.answer_note, writing_note=EXCLUDED.writing_note, notes=EXCLUDED.notes
         RETURNING id",
    )
    .bind(&file.ma)
    .bind(template_id)
    .bind(file.title())
    .bind(&file.ky_thi)
    .bind(&file.loai)
    .bind(file.nam)
    .bind(file.dia_phuong.trim())
    .bind(&file.don_vi)
    .bind(file.grade())
    .bind(&file.nguon_url)
    .bind(&file.doi_chieu_url)
    .bind(&checked.verification)
    .bind(&checked.answer_source)
    .bind(d.and_then(|d| d.url.clone()))
    .bind(d.and_then(BankAnswer::source_name))
    .bind(&file.phan_viet)
    .bind(&file.ghi_chu)
    .fetch_one(&mut *tx)
    .await
    .with_context(|| format!("ghi đề {}", file.ma))?;

    let mut passage_of_slot = std::collections::BTreeMap::new();
    for v in &file.van_ban {
        let slug = file.passage_slug(v.so);
        let other: Option<String> = sqlx::query_scalar(
            "SELECT e.slug FROM exam_passages ep JOIN exams e ON e.id = ep.exam_id JOIN passages p ON p.id = ep.passage_id
             WHERE p.slug = $1 AND ep.exam_id <> $2",
        )
        .bind(&slug)
        .bind(exam_id)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(other) = other {
            bail!("văn bản {slug} thuộc hai đề: {other} và {}", file.ma);
        }
        let quyen = v.quyen();
        let note = match (&v.xac_nhan_quyen, quyen) {
            (Some(c), q) if q != UNVERIFIED => {
                let mut n = format!("Xác nhận: {}, {}", c.nguoi.trim(), c.ngay.trim());
                if let Some(g) = v.quyen_ghi_chu.as_deref().filter(|g| !g.trim().is_empty()) {
                    n.push_str(&format!(". {}", g.trim()));
                }
                Some(n)
            }
            _ => v.quyen_ghi_chu.clone(),
        };
        let sp = SeedPassage {
            slug: slug.clone(),
            title: v.ten.trim().to_string(),
            author: v.tac_gia.clone().filter(|a| !a.trim().is_empty()),
            source: v.xuat_xu.clone().filter(|s| !s.trim().is_empty()),
            license: quyen.to_string(),
            license_note: note,
            editor: None,
            genre: v.the_loai.clone(),
            grade: file.grade(),
            in_textbook: false,
            body: v.noi_dung.clone(),
            questions: Vec::new(),
        };
        let pid = content::write_passage(&mut tx, &sp).await?;
        sqlx::query("UPDATE passages SET work_year = $2, topics = $3 WHERE id = $1")
            .bind(pid)
            .bind(v.nam_sang_tac)
            .bind(&v.chu_de)
            .execute(&mut *tx)
            .await?;
        sqlx::query("INSERT INTO exam_passages (exam_id, slot, passage_id) VALUES ($1,$2,$3) ON CONFLICT (exam_id, slot) DO UPDATE SET passage_id = EXCLUDED.passage_id")
            .bind(exam_id)
            .bind(v.so)
            .bind(pid)
            .execute(&mut *tx)
            .await
            .with_context(|| format!("gắn văn bản {slug} vào đề {}", file.ma))?;
        passage_of_slot.insert(v.so, pid);
    }

    let ids: Vec<Uuid> = checked.plans.iter().map(|p| p.id).collect();
    let foreign: Option<Uuid> = sqlx::query_scalar("SELECT id FROM questions WHERE id = ANY($1) AND exam_id IS DISTINCT FROM $2 LIMIT 1")
        .bind(&ids)
        .bind(exam_id)
        .fetch_optional(&mut *tx)
        .await?;
    if let Some(id) = foreign {
        bail!("đề {}: câu {id} đã có trong kho nhưng không thuộc đề này", file.ma);
    }
    for (q, plan) in file.cau.iter().zip(&checked.plans) {
        let (status, by, at) = match &plan.approved {
            Some((by, at)) => ("approved", Some(by.clone()), Some(*at)),
            None => ("draft", None, None),
        };
        let kind = q.kind();
        sqlx::query(
            "INSERT INTO questions (id, passage_id, position, kind, skill, prompt, choices, answer_index, rubric, evidence, explanation,
                                    status, origin, reviewed_by, reviewed_at, exam_id, exam_part, question_type, answer_source)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$3,$17,$18)
             ON CONFLICT (id) DO UPDATE SET passage_id=EXCLUDED.passage_id, position=EXCLUDED.position, kind=EXCLUDED.kind,
               skill=EXCLUDED.skill, prompt=EXCLUDED.prompt, choices=EXCLUDED.choices, answer_index=EXCLUDED.answer_index,
               rubric=EXCLUDED.rubric, evidence=EXCLUDED.evidence, explanation=EXCLUDED.explanation, status=EXCLUDED.status,
               origin=EXCLUDED.origin, reviewed_by=EXCLUDED.reviewed_by, reviewed_at=EXCLUDED.reviewed_at,
               exam_id=EXCLUDED.exam_id, exam_part=EXCLUDED.exam_part, question_type=EXCLUDED.question_type,
               answer_source=EXCLUDED.answer_source
             WHERE questions.reviewed_at IS NULL OR questions.reviewed_by IN ('demo-seed', 'exam-bank:chinh_thuc')
               OR (EXCLUDED.reviewed_by NOT IN ('demo-seed', 'exam-bank:chinh_thuc') AND EXCLUDED.reviewed_at > questions.reviewed_at)",
        )
        .bind(plan.id)
        .bind(passage_of_slot[&q.van_ban()])
        .bind(q.so)
        .bind(kind)
        .bind(&q.muc)
        .bind(q.de_bai.trim())
        .bind((kind == "mcq").then(|| json!(q.lua_chon)))
        .bind(if kind == "mcq" { q.dap_an_dung } else { None })
        .bind(serde_json::to_value(&plan.rubric)?)
        .bind(serde_json::to_value(&plan.anchors)?)
        .bind(&q.giai_thich)
        .bind(status)
        .bind(q.origin())
        .bind(by)
        .bind(at)
        .bind(exam_id)
        .bind(&q.dang)
        .bind(&plan.answer_source)
        .execute(&mut *tx)
        .await
        .with_context(|| format!("ghi câu {} của đề {}", q.so, file.ma))?;
    }
    tx.commit().await?;
    Ok(exam_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn taxonomy() -> Taxonomy {
        Taxonomy::read(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/taxonomy/question-types.json"))).unwrap()
    }

    fn fixture(name: &str) -> BankFile {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/exam-bank");
        let path = json_files_recursive(Path::new(dir)).unwrap().into_iter().find(|p| p.file_stem().unwrap() == name).unwrap();
        BankFile::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    fn ha_noi() -> BankFile {
        fixture("vao-10-ha-noi-2026-chinh-thuc")
    }

    fn err(f: &BankFile) -> String {
        f.check(&taxonomy(), false).unwrap_err().to_string()
    }

    #[test]
    fn bang_dang_co_13_ma_cua_design() {
        let t = taxonomy();
        let codes: Vec<&str> = t.types.iter().map(|t| t.ma.as_str()).collect();
        assert_eq!(codes.len(), 13);
        for c in ["the_loai_the_tho", "bien_phap_tu_tu", "lien_he_ban_than", "thong_tin_trinh_bay", "tieng_viet"] {
            assert!(codes.contains(&c), "{c}");
        }
        // Đọc được cả dạng bọc trong đối tượng và mức ghi một chuỗi.
        let t = Taxonomy::parse(r#"{"dang": [{"ma": "x", "ten": "X", "muc_thuong_gap": "nhan_biet"}]}"#).unwrap();
        assert_eq!(t.types[0].muc_thuong_gap, vec!["nhan_biet"]);
        assert!(Taxonomy::parse(r#"[{"ma": "x", "ten": "X"}, {"ma": "x", "ten": "Y"}]"#).is_err());
    }

    #[test]
    fn de_ha_noi_2026_hop_le_da_doi_chieu() {
        let f = ha_noi();
        let c = f.check(&taxonomy(), false).unwrap();
        assert_eq!((f.loai.as_str(), f.nam, f.dia_phuong.as_str(), c.verification.as_str()), ("chinh_thuc", 2026, "Hà Nội", "da_doi_chieu"));
        assert_eq!(c.template.code, "ha-noi-2026");
        assert_eq!(c.template.ten, "Hà Nội · tuyển sinh 10 năm 2026");
        assert_eq!(c.template.total(), 400);
        assert_eq!(f.title(), "Đề chính thức · Vào 10 · Hà Nội 2026");
        // Câu 3 hỏi tác dụng của phép điệp, gắn dạng biện pháp tu từ.
        assert_eq!(f.cau[2].dang, "bien_phap_tu_tu");
        // Văn bản không ghi quyền: chưa rõ.
        assert_eq!(f.van_ban[0].quyen(), UNVERIFIED);
        // Đáp án tham khảo: nháp nếu không duyệt sẵn, đã duyệt (demo) với --approve-demo.
        assert_eq!(c.approved(), 0);
        assert!(c.plans[0].nhap.iter().any(|n| n.contains("tham khảo")), "{:?}", c.plans[0].nhap);
        let demo = f.check(&taxonomy(), true).unwrap();
        assert_eq!(demo.approved(), 5);
        assert!(demo.plans.iter().all(|p| p.approved.as_ref().unwrap().0 == DEMO_REVIEWER));
        // Mã câu cố định theo mã đề và số câu.
        assert_eq!(c.plans[0].id, stable_question_id("vao-10-ha-noi-2026-chinh-thuc", 1));
        assert_eq!(c.plans[0].id, f.check(&taxonomy(), false).unwrap().plans[0].id);
    }

    #[test]
    fn thieu_duong_dan_goc_bi_tu_choi_va_neu_ma_de() {
        let mut f = ha_noi();
        f.nguon_url = None;
        let e = err(&f);
        assert!(e.contains("đề vao-10-ha-noi-2026-chinh-thuc: thiếu đường dẫn gốc"), "{e}");
        f.nguon_url = Some("  ".into());
        assert!(err(&f).contains("thiếu đường dẫn gốc"));
    }

    #[test]
    fn dang_la_bao_ma_de_so_cau_va_ma_dang() {
        let mut f = ha_noi();
        f.cau[2].dang = "tu_tu".into();
        let e = err(&f);
        assert!(e.contains("đề vao-10-ha-noi-2026-chinh-thuc câu 3: dạng 'tu_tu' không có trong bảng dạng câu hỏi"), "{e}");
    }

    #[test]
    fn trich_dan_giang_day_thieu_nguoi_xac_nhan_bi_tu_choi() {
        let mut f = ha_noi();
        f.van_ban[0].quyen = Some("educational-quote".into());
        let e = err(&f);
        assert!(e.contains("văn bản 1 (") && e.contains("cần người xác nhận và ngày"), "{e}");
        // Có người nhưng thiếu ngày cũng bị từ chối.
        f.van_ban[0].xac_nhan_quyen = Some(Confirmation { nguoi: "Cô Lan".into(), ngay: String::new() });
        assert!(err(&f).contains("cần người xác nhận"));
        f.van_ban[0].xac_nhan_quyen = Some(Confirmation { nguoi: "Cô Lan".into(), ngay: "2026-12-20".into() });
        f.check(&taxonomy(), false).unwrap();
        // Quyền lạ bị từ chối.
        f.van_ban[0].quyen = Some("cc-by".into());
        assert!(err(&f).contains("quyền sử dụng 'cc-by' không hợp lệ"));
    }

    #[test]
    fn cau_ai_trong_de_chinh_thuc_hoac_minh_hoa_bi_tu_choi() {
        let mut f = ha_noi();
        f.cau[3].origin = Some("ai".into());
        let e = err(&f);
        assert!(e.contains("câu 4: câu do AI tạo") && e.contains("đề chính thức"), "{e}");
        f.loai = "minh_hoa".into();
        assert!(err(&f).contains("câu 4: câu do AI tạo"));
        // Đề thi thử được có câu AI tạo.
        f.loai = "thi_thu".into();
        f.check(&taxonomy(), false).unwrap();
    }

    #[test]
    fn cau_thieu_huong_dan_cham_hoac_diem_nap_o_nhap() {
        let mut f = fixture("vao-10-ninh-binh-2026-chinh-thuc");
        let c = f.check(&taxonomy(), false).unwrap();
        assert_eq!(c.approved(), f.cau.len(), "hướng dẫn chấm chính thức đủ từ khoá: duyệt khi nạp");
        assert!(c.plans.iter().all(|p| p.approved.as_ref().unwrap().0 == OFFICIAL_REVIEWER));
        f.cau[4].huong_dan_cham.clear();
        f.cau[1].diem = None;
        let c = f.check(&taxonomy(), true).unwrap();
        assert!(c.plans[4].approved.is_none() && c.plans[4].nhap == ["thiếu hướng dẫn chấm"], "{:?}", c.plans[4].nhap);
        assert!(c.plans[1].approved.is_none() && c.plans[1].nhap.contains(&"thiếu điểm".to_string()));
        assert!(c.template.cau[1].diem_tam);
        let open = exam::open_problems(&c.template, &[1], &[]);
        assert!(open.contains(&exam::Problem::ThieuDiem(2)), "{open:?}");
        // Hướng dẫn chấm chỉ có chuỗi: chấm từ khoá không chấm được, nạp ở nháp.
        let mut f = fixture("vao-10-ninh-binh-2026-chinh-thuc");
        f.cau[0].huong_dan_cham = vec![GuideItem::Text("Thể thơ lục bát".into())];
        let c = f.check(&taxonomy(), false).unwrap();
        assert_eq!(c.plans[0].nhap, ["ý 1 của hướng dẫn chấm chưa có từ khoá"]);
        assert_eq!(c.plans[0].rubric[0].goi_y, GOI_Y_MAC_DINH);
    }

    #[test]
    fn barem_ai_soan_luon_nhap_ke_ca_duyet_san() {
        let f = fixture("vao-10-hue-2026-minh-hoa");
        let c = f.check(&taxonomy(), true).unwrap();
        let q5 = &c.plans[4];
        assert_eq!(q5.answer_source, "ai_soan_da_duyet");
        assert!(q5.approved.is_none() && q5.nhap.iter().any(|n| n.contains("AI soạn")), "{:?}", q5.nhap);
        assert_eq!(c.approved(), 4);
    }

    #[test]
    fn tham_khao_can_ten_nguon_va_da_doi_chieu_can_link() {
        let mut f = ha_noi();
        f.dap_an.as_mut().unwrap().nguon = None;
        f.dap_an.as_mut().unwrap().ghi_chu = None;
        assert!(err(&f).contains("đáp án tham khảo cần tên nguồn"));
        let mut f = ha_noi();
        f.doi_chieu_url = None;
        f.xac_minh = Some("da_doi_chieu".into());
        assert!(err(&f).contains("cần đường dẫn đối chiếu"));
        f.xac_minh = None;
        assert_eq!(f.check(&taxonomy(), false).unwrap().verification, "mot_nguon");
    }

    #[test]
    fn can_cu_khong_co_trong_van_ban_va_loi_gop() {
        let mut f = ha_noi();
        f.cau[0].can_cu = vec!["một câu không hề có".into()];
        f.cau[1].muc = "kho".into();
        let e = err(&f);
        assert!(e.contains("câu 1: không tìm thấy căn cứ") && e.contains("câu 2: mức 'kho'"), "gộp mọi lỗi: {e}");
    }

    #[test]
    fn mau_dung_chung_khi_cung_cau_truc() {
        let a = ha_noi().check(&taxonomy(), false).unwrap().template;
        let mut b = a.clone();
        b.thoi_gian_phut = 90;
        assert!(same_structure(&a, &b), "thời gian, tên không làm khác cấu trúc");
        b.cau[0].diem = 1.0;
        assert!(!same_structure(&a, &b));
        assert_ne!(structure_hash(&a), structure_hash(&b));
    }

    #[test]
    fn slug_dia_phuong() {
        assert_eq!(slugify("Bà Rịa - Vũng Tàu"), "ba-ria-vung-tau");
        assert_eq!(slugify("Đắk Lắk"), "dak-lak");
        assert_eq!(slugify("TP. Hồ Chí Minh"), "tp-ho-chi-minh");
    }
}
