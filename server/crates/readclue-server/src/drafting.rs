//! Soạn nháp câu hỏi bằng mô hình: đọc câu trả lời của mô hình, kiểm đúng cấu trúc đề vào 10 và
//! dựng tệp nháp đúng định dạng `content/seed/` (lệnh `draft-content`).
//!
//! Cấu trúc 5 câu tự luận, đúng thứ tự: 2 nhận biết, 2 thông hiểu, 1 vận dụng viết 5–7 dòng. Rubric
//! của câu nhận biết có 1–3 ý, câu thông hiểu và vận dụng 2–4 ý; gợi ý không lộ từ khoá, và mỗi câu
//! qua cùng bộ kiểm quá dễ với đề luyện ([`exam_style::practice_problems`]). Mọi lời gọi mô hình đi qua `llm-gateway` (che định danh trước khi gửi). Câu soạn
//! ra luôn mang nguồn `ai` và không có bản ghi duyệt, nên luôn nạp ở trạng thái nháp.
//!
//! Đường `/api/review/passages/:id/draft-questions` dùng chung [`parse_drafts`] nhưng vẫn nhận
//! nháp thiếu cấu trúc như trước (không gọi [`validate_structure`]).

use std::fmt;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use llm_gateway::{Completion, Gateway, GatewayError, Task, MAX_INPUT_CHARS};
use pii_shield::ShieldSession;
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::content::{check, check_with, is_private, SeedPassage, SeedQuestion};
use crate::exam::{fmt_diem, ten_muc, to_hundredths, ExamFile, ExamFileQuestion, ExamFileText, ExamTemplate};
use crate::exam_bank::Taxonomy;
use crate::exam_style::{self, RealPrompts};
use crate::grading::{contains_seq, RubricPoint};
use crate::text::{split_sentences, syllables};

/// Một câu hỏi mô hình soạn, như nó trả về (căn cứ là số thứ tự câu).
#[derive(Debug, Clone, Deserialize)]
pub struct Draft {
    pub kind: String,
    pub skill: String,
    pub prompt: String,
    pub rubric: Option<Vec<RubricPoint>>,
    #[serde(default)]
    pub evidence: Vec<usize>,
    pub explanation: Option<String>,
}

/// Đọc các câu hỏi trong câu trả lời của mô hình. Nhận cả đối tượng `{"cau": [...]}` (dạng lời
/// nhắc yêu cầu, hợp với `response_format: json_object`) lẫn mảng trần (dạng cũ), kể cả khi có
/// chữ thừa hoặc rào ```json. Phần tử sai kiểu bị bỏ qua.
pub fn parse_drafts(reply: &str) -> Vec<Draft> {
    let items = match (reply.find('{'), reply.find('[')) {
        // Đối tượng bọc ngoài: lấy mảng `cau`.
        (Some(o), a) if a.is_none_or(|a| o < a) => reply
            .rfind('}')
            .and_then(|end| serde_json::from_str::<Value>(reply.get(o..=end)?).ok())
            .and_then(|v| v.get("cau").and_then(Value::as_array).cloned()),
        (_, Some(a)) => reply.rfind(']').and_then(|end| serde_json::from_str::<Vec<Value>>(reply.get(a..=end)?).ok()),
        _ => None,
    };
    items.unwrap_or_default().into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect()
}

/// Giải thích của một phương án sai có chứa trọn phương án đúng không (so theo dãy âm tiết đã bỏ
/// dấu, nên gõ không dấu vẫn bị bắt). Cùng quy tắc với bước kiểm T23 D9; khi T23 merge, hai
/// chỗ dùng chung một hàm.
pub fn leaks_answer(explanation: &str, correct: &str) -> bool {
    contains_seq(&syllables(explanation), &syllables(correct))
}

/// Năm ô của bài luyện, đúng thứ tự: (mức, tên ô khi báo thiếu). Ô nào cũng là câu tự luận.
pub const SLOTS: [(&str, &str); 5] =
    [("nhan_biet", "nhận biết"), ("nhan_biet", "nhận biết"), ("thong_hieu", "thông hiểu"), ("thong_hieu", "thông hiểu"), ("van_dung", "vận dụng")];

/// Kết quả kiểm sai cấu trúc: các ô còn thiếu và lỗi của từng câu mô hình trả.
#[derive(Debug, Clone, PartialEq)]
pub struct Missing {
    pub slots: Vec<&'static str>,
    pub problems: Vec<String>,
}

impl fmt::Display for Missing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "thiếu: {}", self.slots.join("; "))?;
        if !self.problems.is_empty() {
            write!(f, " (lỗi: {})", self.problems.join("; "))?;
        }
        Ok(())
    }
}

impl std::error::Error for Missing {}

/// Xếp các câu mô hình trả vào 5 ô của đề và kiểm từng câu với văn bản `body` (đã tách thành
/// `sentences` câu). Câu hợp lệ được chuẩn hoá (câu vận dụng ghi rõ 5–7 dòng). Câu thừa (ô đã
/// đủ) bị bỏ. Thiếu ô nào thì trả [`Missing`] nêu ô đó và lỗi của các câu bị loại.
pub fn validate_structure(drafts: Vec<Draft>, body: &str, sentences: usize) -> Result<[Draft; 5], Missing> {
    let mut filled: [Option<Draft>; 5] = Default::default();
    let mut problems = Vec::new();
    for (n, mut d) in drafts.into_iter().enumerate() {
        let Some(label) = SLOTS.iter().find(|s| s.0 == d.skill && d.kind == "short").map(|s| s.1) else {
            problems.push(format!("câu {}: mức '{}' loại '{}' không thuộc cấu trúc đề (chỉ có câu tự luận short)", n + 1, d.skill, d.kind));
            continue;
        };
        let Some(slot) = (0..5).find(|&i| SLOTS[i].1 == label && filled[i].is_none()) else {
            continue; // thừa
        };
        match check_draft(&mut d, body, sentences) {
            Ok(()) => filled[slot] = Some(d),
            Err(errs) => problems.extend(errs.into_iter().map(|e| format!("câu {} ({label}): {e}", n + 1))),
        }
    }
    let slots: Vec<&'static str> = (0..5).filter(|&i| filled[i].is_none()).map(|i| SLOTS[i].1).collect();
    if !slots.is_empty() {
        return Err(Missing { slots, problems });
    }
    Ok(filled.map(|d| d.expect("đủ 5 ô")))
}

/// Kiểm (và chuẩn hoá) một câu đã biết thuộc ô nào. Trả mọi lỗi tìm được, để lần thử lại sửa
/// một lượt.
fn check_draft(d: &mut Draft, body: &str, sentences: usize) -> Result<(), Vec<String>> {
    let mut errs = Vec::new();
    if d.prompt.trim().is_empty() {
        errs.push("thiếu đề bài".to_string());
    }
    if d.evidence.is_empty() {
        errs.push("thiếu căn cứ".to_string());
    }
    for &i in &d.evidence {
        if i >= sentences {
            errs.push(format!("căn cứ câu {i} ngoài văn bản (văn bản có {sentences} câu, đánh số 0–{})", sentences.saturating_sub(1)));
        }
    }
    let rubric = d.rubric.clone().unwrap_or_default();
    let min = if d.skill == "nhan_biet" { 1 } else { 2 };
    if !(min..=4).contains(&rubric.len()) {
        errs.push(format!("rubric cần {min}–4 ý, có {}", rubric.len()));
    }
    for (k, p) in rubric.iter().enumerate() {
        let k = k + 1;
        if p.y.trim().is_empty() {
            errs.push(format!("ý {k}: thiếu nội dung ý"));
        }
        if p.tu_khoa.is_empty() || p.tu_khoa.iter().any(|t| syllables(t).is_empty()) {
            errs.push(format!("ý {k}: thiếu từ khoá"));
        }
        if !(p.trong_so.is_finite() && p.trong_so > 0.0) {
            errs.push(format!("ý {k}: trọng số phải dương"));
        }
    }
    if d.skill == "van_dung" && !asks_five_to_seven_lines(&d.prompt) {
        d.prompt = format!("{} (Viết 5–7 dòng.)", d.prompt.trim_end());
    }
    errs.extend(exam_style::practice_problems(&d.skill, &d.prompt, &rubric, d.explanation.as_deref(), body));
    if errs.is_empty() {
        Ok(())
    } else {
        Err(errs)
    }
}

/// Đề bài đã nêu độ dài "5–7 dòng" (hay "5 đến 7 dòng", gõ không dấu cũng được) chưa.
fn asks_five_to_seven_lines(prompt: &str) -> bool {
    let s = syllables(prompt);
    s.iter().any(|w| w == "dong") && s.iter().any(|w| w == "5") && s.iter().any(|w| w == "7")
}

// ---------- Tệp văn bản đầu vào ----------

/// Đọc tệp văn bản đầu vào: phần đầu kiểu front matter (`---` … `---`, mỗi dòng `khoá: giá trị`,
/// khoá trùng tên trường JSON), rồi tới thân văn bản. `slug` lấy từ tên tệp.
pub fn parse_source(slug: &str, raw: &str) -> Result<SeedPassage> {
    if slug.is_empty() || !slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        bail!("tên tệp '{slug}' không dùng làm slug được: chỉ dùng chữ thường không dấu, số và gạch ngang");
    }
    let raw = raw.replace("\r\n", "\n");
    let rest = raw.trim_start_matches('\u{feff}').strip_prefix("---\n").with_context(|| format!("{slug}: thiếu phần đầu (dòng đầu phải là ---)"))?;
    let (head, body) = rest.split_once("\n---\n").or_else(|| rest.strip_suffix("\n---").map(|h| (h, ""))).with_context(|| format!("{slug}: phần đầu chưa đóng bằng ---"))?;
    let mut p = SeedPassage {
        slug: slug.to_string(),
        title: String::new(),
        author: None,
        source: None,
        license: String::new(),
        license_note: None,
        editor: None,
        genre: String::new(),
        grade: 0,
        in_textbook: false,
        body: body.trim().to_string(),
        questions: Vec::new(),
    };
    for line in head.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let (key, value) = line.split_once(':').with_context(|| format!("{slug}: dòng \"{line}\" ở phần đầu không có dạng khoá: giá trị"))?;
        let value = value.trim().trim_matches('"').trim();
        let opt = (!value.is_empty()).then(|| value.to_string());
        match key.trim() {
            "title" => p.title = value.to_string(),
            "author" => p.author = opt,
            "source" => p.source = opt,
            "license" => p.license = value.to_string(),
            "license_note" => p.license_note = opt,
            "editor" => p.editor = opt,
            "genre" => p.genre = value.to_string(),
            "grade" => p.grade = value.parse().with_context(|| format!("{slug}: lớp '{value}' không phải số"))?,
            "in_textbook" => p.in_textbook = matches!(value, "true" | "có" | "co"),
            other => bail!("{slug}: khoá '{other}' ở phần đầu không được hỗ trợ"),
        }
    }
    for (name, empty) in [("title", p.title.is_empty()), ("license", p.license.is_empty()), ("genre", p.genre.is_empty()), ("grade", p.grade == 0)] {
        if empty {
            bail!("{slug}: phần đầu thiếu '{name}'");
        }
    }
    if p.body.is_empty() {
        bail!("{slug}: thân văn bản trống");
    }
    Ok(p)
}

// ---------- Gọi mô hình ----------

/// Số ký tự chừa trong giới hạn đầu vào cho phần "lần trước còn thiếu" khi thử lại, để bộ cắt của
/// provider không cắt mất cuối văn bản hay cuối lời dặn.
pub const RETRY_NOTE_BUDGET: usize = 700;

/// Giới hạn độ dài văn bản (đã đánh số câu) gửi cho mô hình.
pub const fn input_limit() -> usize {
    MAX_INPUT_CHARS - RETRY_NOTE_BUDGET
}

/// Kết quả soạn một văn bản.
#[derive(Debug)]
pub struct Drafted {
    /// Văn bản kèm 5 câu nháp, đã qua [`check`].
    pub passage: SeedPassage,
    /// Số lần gọi mô hình (1 hoặc 2).
    pub attempts: usize,
    /// Đúng các chuỗi đã rời hệ thống (bản đã che), để kiểm toán.
    pub prompts_sent: Vec<String>,
}

fn genre_label(genre: &str) -> &str {
    match genre {
        "tho" => "thơ",
        "truyen" => "truyện",
        "nghi_luan" => "nghị luận",
        "thong_tin" => "thông tin",
        other => other,
    }
}

/// Văn bản gửi mô hình: một dòng thể loại, lớp, rồi từng câu kèm số thứ tự `[i]`.
fn numbered_input(p: &SeedPassage) -> (String, usize) {
    let sentences = split_sentences(&p.body, p.genre == "tho");
    let mut out = format!("Thể loại: {}. Lớp: {}.\n", genre_label(&p.genre), p.grade);
    for (i, s) in sentences.iter().enumerate() {
        out.push_str(&format!("[{i}] {}\n", s.text));
    }
    (out, sentences.len())
}

/// Từ chối trước khi gọi mô hình: giấy phép, thể loại, lớp không hợp lệ, hoặc văn bản dài quá
/// giới hạn đầu vào (không cắt bớt rồi soạn).
pub fn precheck(p: &SeedPassage) -> Result<()> {
    check(p)?;
    let (input, _) = numbered_input(p);
    let len = input.chars().count();
    if len > input_limit() {
        bail!(
            "{}: văn bản dài {len} ký tự (kể cả số thứ tự câu), quá giới hạn đầu vào của mô hình là {} ký tự; hãy chia văn bản, không cắt bớt rồi soạn",
            p.slug,
            input_limit()
        );
    }
    Ok(())
}

/// Gọi mô hình soạn 5 câu cho một văn bản (thử lại 1 lần kèm danh sách ô thiếu), rồi dựng các câu
/// nháp: căn cứ đổi thành trích dẫn, mỗi câu một mã uuid, nguồn `ai`, không có bản ghi duyệt.
pub async fn draft_passage(gateway: &Gateway, passage: &SeedPassage) -> Result<Drafted> {
    precheck(passage)?;
    let (input, n_sentences) = numbered_input(passage);
    let sentences = split_sentences(&passage.body, passage.genre == "tho");
    let mut session = ShieldSession::new();
    let mut prompts_sent = Vec::new();
    let mut last: Option<Missing> = None;
    for attempt in 1..=2 {
        let text = match &last {
            None => input.clone(),
            Some(m) => {
                let note: String = format!("\nLẦN TRƯỚC CÒN THIẾU HOẶC SAI (sửa đúng các chỗ này, vẫn trả đủ 5 câu): {m}").chars().take(RETRY_NOTE_BUDGET).collect();
                format!("{input}{note}")
            }
        };
        let done = gateway
            .send(&mut session, Task::DraftQuestions, &text)
            .await
            .with_context(|| format!("{}: gọi mô hình lần {attempt}", passage.slug))?;
        prompts_sent.push(done.prompt_sent);
        match validate_structure(parse_drafts(&done.text), &passage.body, n_sentences) {
            Ok(drafts) => {
                let mut out = passage.clone();
                out.questions = drafts.into_iter().map(|d| to_seed_question(d, &sentences)).collect();
                check(&out).with_context(|| format!("{}: tệp nháp không qua bước kiểm của lệnh nạp", passage.slug))?;
                return Ok(Drafted { passage: out, attempts: attempt, prompts_sent });
            }
            Err(m) => last = Some(m),
        }
    }
    let m = last.expect("đã thử 2 lần");
    bail!("{}: mô hình trả sai cấu trúc 2 lần, không ghi tệp. {m}", passage.slug)
}

fn to_seed_question(d: Draft, sentences: &[crate::text::Sentence]) -> SeedQuestion {
    let mut evidence: Vec<String> = Vec::new();
    for &i in &d.evidence {
        let quote = sentences[i].text.clone();
        if !evidence.contains(&quote) {
            evidence.push(quote);
        }
    }
    SeedQuestion {
        id: Some(Uuid::new_v4()),
        origin: Some("ai".into()),
        kind: d.kind,
        skill: d.skill,
        prompt: d.prompt.trim().to_string(),
        choices: None,
        answer_index: None,
        choice_explanations: None,
        rubric: d.rubric,
        evidence,
        explanation: d.explanation.filter(|e| !e.trim().is_empty()),
        review: None,
    }
}

/// Toàn bộ lệnh `draft-content` cho một tệp: đọc, kiểm trước, gọi mô hình, ghi
/// `<out_dir>/<slug>.json`. Không ghi gì khi có lỗi. Không ghi đè tệp nháp sẵn có trừ khi `force`
/// (tệp cũ có thể đã được nạp: mã câu mới sẽ thành câu trùng trong kho).
pub async fn draft_file(gateway: Option<&Gateway>, input: &Path, out_dir: &Path, force: bool) -> Result<(PathBuf, Drafted)> {
    let slug = input.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_string();
    let raw = std::fs::read_to_string(input).with_context(|| format!("đọc {}", input.display()))?;
    let passage = parse_source(&slug, &raw)?;
    precheck(&passage)?;
    let out = out_dir.join(format!("{slug}.json"));
    if out.exists() && !force {
        bail!("{}: đã có {}; thêm --force để soạn lại (câu mới sẽ mang mã mới)", slug, out.display());
    }
    let Some(gateway) = gateway else {
        bail!("chưa cấu hình mô hình ngôn ngữ (đặt READCLUE_LLM_URL, READCLUE_LLM_MODEL, READCLUE_LLM_API_KEY); không ghi tệp nào");
    };
    let drafted = draft_passage(gateway, &passage).await?;
    std::fs::create_dir_all(out_dir).with_context(|| format!("tạo thư mục {}", out_dir.display()))?;
    std::fs::write(&out, format!("{}\n", serde_json::to_string_pretty(&drafted.passage)?)).with_context(|| format!("ghi {}", out.display()))?;
    Ok((out, drafted))
}

// ---------- Soạn cả đề theo khung (`draft-content --exam`) ----------

/// Một câu tự luận mô hình soạn cho đề. Mức, loại và điểm lấy từ khung, không lấy từ mô hình.
#[derive(Debug, Clone, Deserialize)]
struct ExamDraft {
    so: i16,
    dang: String,
    prompt: String,
    rubric: Vec<RubricPoint>,
    #[serde(default)]
    evidence: Vec<usize>,
    #[serde(default)]
    explanation: Option<String>,
}

fn parse_exam_drafts(reply: &str) -> Vec<ExamDraft> {
    let body = reply.find('{').zip(reply.rfind('}')).and_then(|(a, b)| reply.get(a..=b));
    let items = body.and_then(|s| serde_json::from_str::<Value>(s).ok()).and_then(|v| v.get("cau").and_then(Value::as_array).cloned());
    items.unwrap_or_default().into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect()
}

/// Khung đề gửi mô hình: mỗi câu một dòng `câu 1 | nhận biết | 0,5 điểm | mã (tên) hoặc mã (tên)`.
fn exam_input(t: &ExamTemplate, p: &SeedPassage, tax: &Taxonomy, real: &RealPrompts) -> String {
    let mut out = String::from("KHUNG ĐỀ:\n");
    for c in &t.cau {
        let dang: Vec<String> = c.dang.iter().map(|d| format!("{d} ({})", tax.types.iter().find(|x| x.ma == *d).map_or("", |x| x.ten.as_str()))).collect();
        let so_y = if exam_style::needs_two_points(c) { "2–4 ý" } else { "1–2 ý" };
        out.push_str(&format!("câu {} | {} | {} điểm, {so_y} | {}\n", c.so, ten_muc(&c.muc), to_hundredths(c.diem).map_or_else(String::new, fmt_diem), dang.join(" hoặc ")));
    }
    if let Some(form) = Some(p).filter(|p| p.genre == "tho").and_then(|p| exam_style::verse_name(&p.body)) {
        out.push_str(&format!("\nTHỂ THƠ ĐÃ ĐẾM: {form} (dùng đúng tên này, không đếm lại)\n"));
    }
    let text = format!("\nVĂN BẢN: {}\n{}", p.title, numbered_input(p).0);
    // Lời hỏi mẫu chỉ để học giọng: văn bản dài gần hết giới hạn thì bớt mẫu, không bớt văn bản.
    let mut room = input_limit().saturating_sub(out.chars().count() + text.chars().count() + 120);
    let mut samples = String::new();
    for s in real.samples(t, &p.genre, &p.slug) {
        let line = format!("- {}\n", s.split_whitespace().collect::<Vec<_>>().join(" "));
        if let Some(left) = room.checked_sub(line.chars().count()) {
            room = left;
            samples.push_str(&line);
        }
    }
    if !samples.is_empty() {
        out.push_str(&format!("\nLỜI HỎI MẪU CỦA ĐỀ THẬT (về văn bản khác; chỉ học giọng, không chép lại):\n{samples}"));
    }
    out + &text
}

/// Kiểm khung và văn bản trước khi gọi mô hình: chỉ soạn cho khung tự luận, một văn bản, có khai dạng
/// câu; văn bản đúng lớp, thể loại, độ dài và không vượt giới hạn đầu vào.
fn precheck_exam(t: &ExamTemplate, p: &SeedPassage, input: &str, noi_bo: bool) -> Result<()> {
    check_with(p, noi_bo)?;
    if t.van_ban.len() != 1 {
        bail!("khung {}: mới soạn được đề một văn bản", t.code);
    }
    if let Some(c) = t.cau.iter().find(|c| c.loai != "short" || c.dang.is_empty()) {
        bail!("khung {} câu {}: cần là câu tự luận (short) và có khai dạng câu (dang)", t.code, c.so);
    }
    let empty = exam_file(t, p, "kiem-truoc", Vec::new(), noi_bo);
    let problems = exam_style::problems(t, &empty);
    if !problems.is_empty() {
        bail!("{}: văn bản không hợp khung {}: {}", p.slug, t.code, problems.join("; "));
    }
    let len = input.chars().count();
    if len > input_limit() {
        bail!("{}: khung và văn bản dài {len} ký tự, quá giới hạn đầu vào {} ký tự", p.slug, input_limit());
    }
    Ok(())
}

fn exam_file(t: &ExamTemplate, p: &SeedPassage, slug: &str, cau: Vec<ExamFileQuestion>, noi_bo: bool) -> ExamFile {
    ExamFile {
        slug: slug.to_string(),
        mau: t.code.clone(),
        ten: format!("{} · {}", t.ten, p.title),
        ky_thi: t.ky_thi.clone(),
        ghi_chu: Some("Đề nháp do AI soạn theo khung, chờ giáo viên Ngữ văn duyệt. Không phải đề thật.".into()),
        van_ban: vec![ExamFileText { so: 1, passage: p.clone() }],
        cau,
        noi_bo,
    }
}

/// Mọi lỗi của một lượt soạn, để lần thử lại sửa một lượt: thiếu câu, căn cứ ngoài văn bản, sai khung,
/// quá dễ.
fn build_exam(t: &ExamTemplate, p: &SeedPassage, drafts: Vec<ExamDraft>, real: &RealPrompts, noi_bo: bool) -> Result<ExamFile, Vec<String>> {
    let sentences = split_sentences(&p.body, p.genre == "tho");
    let mut errs = Vec::new();
    let mut cau = Vec::new();
    for part in &t.cau {
        let Some(d) = drafts.iter().find(|d| d.so == part.so) else {
            errs.push(format!("thiếu câu {} ({})", part.so, ten_muc(&part.muc)));
            continue;
        };
        if d.evidence.is_empty() || d.evidence.iter().any(|&i| i >= sentences.len()) {
            errs.push(format!("câu {}: căn cứ thiếu hoặc ngoài văn bản (đánh số 0–{})", part.so, sentences.len().saturating_sub(1)));
        }
        if d.rubric.is_empty() || d.rubric.iter().any(|r| r.y.trim().is_empty() || r.tu_khoa.is_empty() || !(r.trong_so.is_finite() && r.trong_so > 0.0)) {
            errs.push(format!("câu {}: rubric thiếu ý, thiếu từ khoá hoặc trọng số không dương", part.so));
        }
        let mut evidence: Vec<String> = Vec::new();
        for quote in d.evidence.iter().filter_map(|&i| sentences.get(i)).map(|s| s.text.clone()) {
            if !evidence.contains(&quote) {
                evidence.push(quote);
            }
        }
        let mut rubric = d.rubric.clone();
        for r in &mut rubric {
            drop_nested_keys(r);
            r.y = quote_indices(&r.y, &sentences);
            spell_out(r);
            r.goi_y = quote_indices(&r.goi_y, &sentences);
        }
        cau.push(ExamFileQuestion {
            so: part.so,
            id: Some(Uuid::new_v4()),
            origin: Some("ai".into()),
            review: None,
            dang: Some(d.dang.clone()),
            question: SeedQuestion {
                id: None,
                origin: None,
                kind: part.loai.clone(),
                skill: part.muc.clone(),
                prompt: quote_indices(d.prompt.trim(), &sentences),
                choices: None,
                answer_index: None,
                choice_explanations: None,
                rubric: Some(rubric),
                evidence,
                explanation: d.explanation.as_deref().filter(|e| !e.trim().is_empty()).map(|e| quote_indices(e, &sentences)),
                review: None,
            },
        });
    }
    let file = exam_file(t, p, &p.slug, cau, noi_bo);
    errs.extend(exam_style::problems(t, &file));
    errs.extend(real.problems(&file));
    if errs.is_empty() {
        if let Err(e) = file.check(t) {
            errs.push(format!("{e:#}"));
        }
    }
    if errs.is_empty() { Ok(file) } else { Err(errs) }
}

/// Số lượt soạn một đề: lượt đầu và hai lượt sửa theo danh sách lỗi.
const EXAM_ATTEMPTS: usize = 3;

/// Gọi mô hình soạn đề; dịch vụ báo hết hạn mức theo phút hay quá tải thì đợi rồi gọi lại (lệnh chạy
/// tay, không có học sinh chờ).
async fn send_waiting(gateway: &Gateway, session: &mut ShieldSession, text: &str) -> Result<Completion, GatewayError> {
    for wait in [20, 40] {
        match gateway.send(session, Task::DraftExam, text).await {
            Err(GatewayError::Provider(e)) if e.is_temporary() => tokio::time::sleep(std::time::Duration::from_secs(wait)).await,
            done => return done,
        }
    }
    gateway.send(session, Task::DraftExam, text).await
}

/// Đổi số thứ tự `[2]` mô hình lỡ viết vào lời văn thành dòng thơ, câu văn được trích: học sinh không
/// thấy các số này. Lời văn đã trích sẵn dòng đó thì chỉ bỏ số.
fn quote_indices(text: &str, sentences: &[crate::text::Sentence]) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('[') {
        let (before, tail) = rest.split_at(at);
        out.push_str(before);
        let found = tail[1..].split_once(']').and_then(|(n, after)| Some((sentences.get(n.parse::<usize>().ok()?)?, after)));
        match found {
            Some((s, after)) => {
                let quote = s.text.trim().trim_end_matches(['.', ',', ';', ':']);
                if text.contains(quote) {
                    out.truncate(out.trim_end().len());
                    // "hai dòng thơ [4] và [5]: “…”" → "hai dòng thơ: “…”".
                    if let Some(at) = out.strip_suffix("và").map(|o| o.trim_end().len()) {
                        out.truncate(at);
                    }
                } else {
                    out.push_str(&format!("“{quote}”"));
                }
                rest = after;
            }
            None => {
                out.push('[');
                rest = &tail[1..];
            }
        }
    }
    out + rest
}

/// Ý ghi cụt ("Tác dụng", "Lí giải") thì thêm vài từ khoá vào nội dung ý: người duyệt và mô hình chấm chỉ
/// đọc `y`, không thấy từ khoá.
fn spell_out(p: &mut RubricPoint) {
    let y = syllables(&p.y);
    if !p.tu_khoa.iter().any(|k| contains_seq(&y, &syllables(k))) {
        let vi_du: Vec<&str> = p.tu_khoa.iter().take(4).map(String::as_str).collect();
        p.y = format!("{} (ví dụ: {})", p.y.trim().trim_end_matches(['.', ':']), vi_du.join("; "));
    }
}

/// Ý đếm số lượng: bỏ từ khoá chứa trọn một từ khoá ngắn hơn ("tà áo bạc" khi đã có "áo bạc"). Bản
/// ngắn khớp cả hai cách viết, giữ cả hai thì một đáp án bị đếm hai lần.
fn drop_nested_keys(p: &mut RubricPoint) {
    if p.so_can.is_none() {
        return;
    }
    let keys: Vec<Vec<String>> = p.tu_khoa.iter().map(|k| syllables(k)).collect();
    let mut i = 0;
    p.tu_khoa.retain(|_| {
        let nested = (0..keys.len()).any(|j| j != i && contains_seq(&keys[i], &keys[j]) && (keys[j].len() < keys[i].len() || j < i));
        i += 1;
        !nested
    });
}

/// Soạn một đề tự luận theo khung cho một văn bản (thử lại 2 lần kèm danh sách lỗi). Trả tệp đề nháp
/// và số lần gọi mô hình.
pub async fn draft_exam(gateway: &Gateway, t: &ExamTemplate, passage: &SeedPassage, tax: &Taxonomy, real: &RealPrompts, noi_bo: bool) -> Result<(ExamFile, usize)> {
    let input = exam_input(t, passage, tax, real);
    precheck_exam(t, passage, &input, noi_bo)?;
    let mut session = ShieldSession::new();
    let mut last: Vec<String> = Vec::new();
    // Câu đã đạt ở lượt trước được giữ, để lượt sửa không làm hỏng câu đang đúng.
    let mut kept: Vec<ExamDraft> = Vec::new();
    for attempt in 1..=EXAM_ATTEMPTS {
        let text = if last.is_empty() {
            input.clone()
        } else {
            let note: String = format!("\nLẦN TRƯỚC CÒN SAI (sửa các chỗ này, vẫn trả đủ {} câu): {}", t.cau.len(), last.join("; ")).chars().take(RETRY_NOTE_BUDGET).collect();
            format!("{input}{note}")
        };
        let done = send_waiting(gateway, &mut session, &text).await.with_context(|| format!("{}: gọi mô hình lần {attempt}", passage.slug))?;
        let fresh = parse_exam_drafts(&done.text).into_iter().filter(|d| kept.iter().all(|k| k.so != d.so)).collect::<Vec<_>>();
        let drafts: Vec<ExamDraft> = kept.drain(..).chain(fresh).collect();
        match build_exam(t, passage, drafts.clone(), real, noi_bo) {
            Ok(file) => return Ok((file, attempt)),
            Err(errs) => {
                let bad = |so: i16| errs.iter().any(|e| [format!("câu {so} "), format!("câu {so}:"), format!("thiếu câu {so} ")].iter().any(|p| e.starts_with(p.as_str())));
                // Lỗi không gắn với câu nào thì không biết câu nào đúng: soạn lại hết.
                if errs.iter().all(|e| e.starts_with("câu ") || e.starts_with("thiếu câu ")) {
                    kept = drafts.into_iter().filter(|d| !bad(d.so)).collect();
                }
                last = errs;
            }
        }
    }
    bail!("{}: đề soạn {EXAM_ATTEMPTS} lần vẫn chưa đạt khung {}, không ghi tệp:\n  {}", passage.slug, t.code, last.join("\n  "))
}

/// Lệnh `draft-content --exam` cho một tệp văn bản: ghi `<out_dir>/<slug>.json`. Không ghi gì khi có
/// lỗi; không ghi đè trừ khi `force`. Văn bản chưa xin phép (`unverified`) chỉ soạn được khi cả tệp vào
/// lẫn thư mục ra đều nằm dưới `corpus/private/`.
pub async fn draft_exam_file(gateway: Option<&Gateway>, t: &ExamTemplate, tax: &Taxonomy, real: &RealPrompts, input: &Path, out_dir: &Path, force: bool) -> Result<(PathBuf, usize)> {
    let slug = input.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_string();
    let raw = std::fs::read_to_string(input).with_context(|| format!("đọc {}", input.display()))?;
    let passage = parse_source(&slug, &raw)?;
    std::fs::create_dir_all(out_dir).with_context(|| format!("tạo thư mục {}", out_dir.display()))?;
    let noi_bo = is_private(input) && is_private(out_dir);
    precheck_exam(t, &passage, &exam_input(t, &passage, tax, real), noi_bo)?;
    let out = out_dir.join(format!("{slug}.json"));
    if out.exists() && !force {
        bail!("{slug}: đã có {}; thêm --force để soạn lại (câu mới sẽ mang mã mới)", out.display());
    }
    let Some(gateway) = gateway else {
        bail!("chưa cấu hình mô hình ngôn ngữ (đặt READCLUE_LLM_URL, READCLUE_LLM_MODEL, READCLUE_LLM_API_KEY); không ghi tệp nào");
    };
    let (file, attempts) = draft_exam(gateway, t, &passage, tax, real, noi_bo).await?;
    std::fs::write(&out, format!("{}\n", serde_json::to_string_pretty(&file)?)).with_context(|| format!("ghi {}", out.display()))?;
    Ok((out, attempts))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const BAI: &str = "Rừng mọc ven biển. Nước dâng mỗi ngày hai lần. Trời se lạnh, lá rụng đầy sân.";

    /// 5 câu đúng cấu trúc cho một văn bản 12 câu.
    fn good() -> Vec<Value> {
        let find = |prompt: &str, key: &str| {
            json!({"kind": "short", "skill": "nhan_biet", "prompt": prompt, "evidence": [0], "explanation": "Câu đầu nêu rõ.",
                   "rubric": [{"y": "Ghi đúng chi tiết", "tu_khoa": [key], "goi_y": "Em đọc lại câu mở đầu.", "trong_so": 1}]})
        };
        let short = |skill: &str, prompt: &str| {
            json!({"kind": "short", "skill": skill, "prompt": prompt, "evidence": [3, 4], "rubric": [
                {"y": "Cảnh mùa thu", "tu_khoa": ["mùa thu", "trời thu"], "goi_y": "Cảnh trong bài vào lúc nào trong năm?", "trong_so": 1},
                {"y": "Không khí tĩnh lặng", "tu_khoa": ["tĩnh lặng", "yên tĩnh"], "goi_y": "Âm thanh trong bài thế nào?", "trong_so": 1}
            ]})
        };
        vec![
            find("Rừng trong văn bản mọc ở đâu?", "ven biển"),
            find("Nước dâng mấy lần mỗi ngày?", "hai lần"),
            short("thong_hieu", "Cảnh trong bài có gì đặc biệt?"),
            short("thong_hieu", "Chi tiết lá rụng gợi điều gì?"),
            short("van_dung", "Em hãy viết đoạn văn 5–7 dòng nêu cảm nhận."),
        ]
    }

    fn drafts(items: Vec<Value>) -> Vec<Draft> {
        parse_drafts(&json!({ "cau": items }).to_string())
    }

    fn err(items: Vec<Value>) -> Missing {
        validate_structure(drafts(items), BAI, 12).unwrap_err()
    }

    #[test]
    fn du_5_cau_dung_thu_tu_ke_ca_khi_mo_hinh_tron_thu_tu() {
        let mut items = good();
        items.reverse();
        let ok = validate_structure(drafts(items), BAI, 12).unwrap();
        let got: Vec<(&str, &str)> = ok.iter().map(|d| (d.skill.as_str(), d.kind.as_str())).collect();
        assert_eq!(got, SLOTS.map(|s| (s.0, "short")));
        assert!(ok[4].prompt.contains("5–7 dòng"));
    }

    #[test]
    fn doc_ca_mang_tran_lan_doi_tuong_cau_va_chu_thua() {
        assert_eq!(parse_drafts(&format!("```json\n{}\n```", Value::Array(good()))).len(), 5);
        assert_eq!(parse_drafts(&format!("Đây là đề:\n{}", json!({"cau": good()}))).len(), 5);
        assert!(parse_drafts("không có json").is_empty());
    }

    #[test]
    fn thieu_mot_cau_thong_hieu() {
        // Mô hình trả 2 câu vận dụng, chỉ có một câu thông hiểu.
        let mut items = good();
        items[3]["skill"] = json!("van_dung");
        let m = err(items);
        assert_eq!(m.slots, vec!["thông hiểu"]);
        assert!(m.to_string().starts_with("thiếu: thông hiểu"), "{m}");
    }

    #[test]
    fn chi_tra_4_cau_hoac_tra_trac_nghiem() {
        let mut items = good();
        items.remove(1);
        assert_eq!(err(items).slots, vec!["nhận biết"]);
        let mut items = good();
        items[0] = json!({"kind": "mcq", "skill": "nhan_biet", "prompt": "Rừng mọc ở đâu?", "choices": ["Ven biển", "Trên núi"], "answer_index": 0, "evidence": [0]});
        let m = err(items);
        assert_eq!(m.slots, vec!["nhận biết"]);
        assert!(m.to_string().contains("chỉ có câu tự luận"), "{m}");
    }

    #[test]
    fn chep_van_ban_la_du_diem_thi_bi_loai() {
        let mut items = good();
        items[2]["rubric"][0]["tu_khoa"] = json!(["se lạnh"]);
        items[2]["rubric"][1]["tu_khoa"] = json!(["lá rụng"]);
        assert!(err(items).to_string().contains("quá dễ"));
    }

    #[test]
    fn goi_y_lo_tu_khoa() {
        let mut items = good();
        items[3]["rubric"][1]["goi_y"] = json!("Cảnh trong bài tĩnh lặng thế nào?");
        let m = err(items);
        assert!(m.to_string().contains("gợi ý lộ từ khoá \"tĩnh lặng\""), "{m}");
    }

    #[test]
    fn goi_y_khong_dau_van_bi_bat() {
        let mut items = good();
        items[3]["rubric"][0]["goi_y"] = json!("Bai tho ta canh mua thu o dau?");
        let m = err(items);
        assert!(m.to_string().contains("gợi ý lộ từ khoá \"mùa thu\""), "{m}");
    }

    #[test]
    fn can_cu_ngoai_van_ban() {
        let mut items = good();
        items[2]["evidence"] = json!([40]);
        let m = err(items);
        assert_eq!(m.slots, vec!["thông hiểu"]);
        assert!(m.to_string().contains("căn cứ câu 40 ngoài văn bản (văn bản có 12 câu"), "{m}");
    }

    #[test]
    fn so_y_cua_rubric_theo_muc_va_trong_so_duong() {
        let mut items = good();
        items[3]["rubric"].as_array_mut().unwrap().truncate(1);
        assert!(err(items).to_string().contains("rubric cần 2–4 ý, có 1"));
        let mut items = good();
        items[0]["rubric"] = json!([]);
        assert!(err(items).to_string().contains("rubric cần 1–4 ý, có 0"));
        let mut items = good();
        items[4]["rubric"][0]["trong_so"] = json!(0);
        assert!(err(items).to_string().contains("ý 1: trọng số phải dương"));
    }

    #[test]
    fn cau_van_dung_luon_ghi_5_7_dong() {
        let mut items = good();
        items[4]["prompt"] = json!("Em rút ra bài học gì?");
        let ok = validate_structure(drafts(items), BAI, 12).unwrap();
        assert_eq!(ok[4].prompt, "Em rút ra bài học gì? (Viết 5–7 dòng.)");
        assert!(asks_five_to_seven_lines("Viết đoạn văn 5 - 7 dong"));
    }

    #[test]
    fn doc_phan_dau_tep_van_ban() {
        let p = parse_source("rung-ngap-man", "---\ntitle: Rừng ngập mặn\nauthor: Nhóm ReadClue\nsource: Nhóm tự viết\nlicense: original\nlicense_note: \"Nhóm tự viết.\"\ngenre: thong_tin\ngrade: 9\n---\nCâu một. Câu hai.\n").unwrap();
        assert_eq!((p.title.as_str(), p.genre.as_str(), p.grade, p.license_note.as_deref()), ("Rừng ngập mặn", "thong_tin", 9, Some("Nhóm tự viết.")));
        assert_eq!(p.body, "Câu một. Câu hai.");
        assert!(parse_source("x", "không có phần đầu").is_err());
        assert!(parse_source("x", "---\ntitle: X\nlicense: original\ngenre: tho\n---\nA").unwrap_err().to_string().contains("'grade'"));
        assert!(parse_source("x", "---\ntitel: X\n---\nA").unwrap_err().to_string().contains("titel"));
        assert!(parse_source("Có Dấu", "---\n---\nA").is_err());
    }

    #[test]
    fn dap_an_long_nhau_chi_giu_ban_ngan() {
        let mut p: RubricPoint = serde_json::from_value(json!({ "y": "Ba hình ảnh", "tu_khoa": ["áo bạc", "tà áo bạc", "tay chai sạn", "nụ cười", "nụ cười"], "goi_y": "Đọc khổ ba.", "so_can": 3 })).unwrap();
        drop_nested_keys(&mut p);
        assert_eq!(p.tu_khoa, ["áo bạc", "tay chai sạn", "nụ cười"]);
    }

    #[test]
    fn so_thu_tu_trong_loi_van_doi_thanh_trich_dan() {
        let s = split_sentences("Lúa nghiêng bông trĩu,\nLiềm đưa xoèn xoẹt nhịp mau,", true);
        assert_eq!(quote_indices("Tìm từ láy trong dòng thơ [1].", &s), "Tìm từ láy trong dòng thơ “Liềm đưa xoèn xoẹt nhịp mau”.");
        assert_eq!(quote_indices("Dòng thơ [0] “Lúa nghiêng bông trĩu” gợi gì?", &s), "Dòng thơ “Lúa nghiêng bông trĩu” gợi gì?");
        assert_eq!(quote_indices("Hai dòng thơ [0] và [1]: “Lúa nghiêng bông trĩu, / Liềm đưa xoèn xoẹt nhịp mau” có gì hay?", &s), "Hai dòng thơ: “Lúa nghiêng bông trĩu, / Liềm đưa xoèn xoẹt nhịp mau” có gì hay?");
        assert_eq!(quote_indices("Dòng [9] và [HO_TEN_1]", &s), "Dòng [9] và [HO_TEN_1]");
    }

    #[test]
    fn y_ghi_cut_duoc_them_vi_du() {
        let y = |y: &str| {
            let mut p: RubricPoint = serde_json::from_value(json!({ "y": y, "tu_khoa": ["sinh động", "gần gũi"], "goi_y": "?" })).unwrap();
            spell_out(&mut p);
            p.y
        };
        assert_eq!(y("Tác dụng."), "Tác dụng (ví dụ: sinh động; gần gũi)");
        assert_eq!(y("Làm câu thơ sinh động"), "Làm câu thơ sinh động");
    }
}
