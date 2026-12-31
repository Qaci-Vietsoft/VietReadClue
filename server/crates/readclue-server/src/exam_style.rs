//! Bộ kiểm phong cách ra đề (change `add-exam-style`): đề tự soạn phải theo đúng khung của đề thật
//! và không quá dễ. Chạy trong `seed` (kể cả `--check`, nên CI chặn) và sau khi `draft-content
//! --exam` soạn xong.
//!
//! Chỉ áp cho mẫu có khai dạng câu (`cau[].dang`). Cấu trúc (đủ câu, đúng mức, đúng loại) và neo
//! căn cứ do [`crate::exam::ExamFile::check`] kiểm.
//!
//! Lỗi kiến thức kiểm được bằng cách đếm chữ, so âm: tên thể thơ, từ láy ([`knowledge_problems`]).
//!
//! Hai dấu hiệu "quá dễ" đo được bằng máy:
//! - câu thông hiểu, vận dụng mà **chép lại văn bản đã được quá nửa số điểm**: hướng dẫn chấm đang
//!   hỏi điều có sẵn trong bài, là câu nhận biết đội lốt;
//! - câu thông hiểu hỏi chung chung, không chỉ vào khổ, dòng, hình ảnh hay chi tiết nào.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use crate::exam::{fmt_diem, to_hundredths, ExamFile, ExamFileQuestion, ExamTemplate, TemplatePart};
use crate::grading::{contains_seq, rule_items, RubricPoint};
use crate::text::syllables;

/// Phần điểm tối đa mà chép nguyên văn bản được hưởng ở câu thông hiểu, vận dụng.
const CHEP_TOI_DA: f32 = 0.5;

/// Chỗ cụ thể trong văn bản mà câu thông hiểu phải trỏ tới (âm tiết đã bỏ dấu).
const CHO_CU_THE: [&str; 14] =
    ["khổ", "dòng", "câu thơ", "câu văn", "câu kết", "đoạn", "hình ảnh", "chi tiết", "từ ngữ", "nhân vật", "nhan đề", "biện pháp", "lời", "cặp câu"];

/// Danh từ đếm được trong câu "ghi lại ba hình ảnh".
const THU_DEM: [&str; 8] = ["từ", "hình", "chi", "cụm", "dấu", "việc", "cặp", "tiếng"];

/// Số tiếng liền nhau giống một câu của đề thật thì coi là chép.
const CUM_CHEP: usize = 10;

/// Cụm có ở nhiều đề thật hơn số này là lời hỏi quen dùng ("chỉ ra và nêu tác dụng của…"), không phải chép.
const DE_CHUNG_TOI_DA: usize = 2;

/// Khuôn hỏi đề nào cũng dùng (đã bỏ dấu): cụm có khuôn này không tính là chép.
const CONG_THUC: [&str; 4] = ["tu tu", "bien phap diep", "phuong thuc bieu dat", "neu suy nghi cua em"];

/// Lời hỏi của đề thật trong `corpus/private/exams`: vài câu làm mẫu giọng cho mô hình, và để chặn đề
/// mới chép lại câu của đề thật.
#[derive(Debug, Default)]
pub struct RealPrompts {
    /// (dạng, thể loại văn bản, lời hỏi)
    cau: Vec<(String, String, String)>,
    /// Cụm [`CUM_CHEP`] tiếng → các đề có cụm đó.
    cum: HashMap<String, BTreeSet<usize>>,
}

impl RealPrompts {
    /// Đọc mọi tệp đề thật; không có thư mục (máy CI, máy không có dữ liệu riêng) thì rỗng.
    pub fn read(dir: &Path) -> anyhow::Result<Self> {
        let mut out = Self::default();
        if !dir.is_dir() {
            return Ok(out);
        }
        for (n, f) in crate::exam_bank::json_files_recursive(dir)?.iter().enumerate() {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(f)?)?;
            let list = |k: &str| v[k].as_array().cloned().unwrap_or_default();
            for q in list("cau") {
                let the_loai = list("van_ban").iter().find(|t| t["so"] == q["van_ban"]).and_then(|t| t["the_loai"].as_str().map(String::from)).unwrap_or_default();
                let hoi = q["de_bai"].as_str().unwrap_or("").trim();
                out.add(n, if q["loai"] == "mcq" { "" } else { q["dang"].as_str().unwrap_or("") }, &the_loai, hoi);
            }
        }
        Ok(out)
    }

    fn add(&mut self, de: usize, dang: &str, the_loai: &str, hoi: &str) {
        for c in phrases(hoi) {
            self.cum.entry(c).or_default().insert(de);
        }
        self.cau.push((dang.into(), the_loai.into(), hoi.into()));
    }

    pub fn is_empty(&self) -> bool {
        self.cau.is_empty()
    }

    /// Mỗi dạng của khung một lời hỏi mẫu cùng thể loại, ngắn; `moc` (tên văn bản) đổi mẫu giữa các đề.
    pub fn samples(&self, t: &ExamTemplate, the_loai: &str, moc: &str) -> Vec<&str> {
        let moc = moc.bytes().map(usize::from).sum::<usize>();
        let mut out: Vec<&str> = Vec::new();
        for part in t.cau.iter().filter(|c| c.muc != "nhan_biet") {
            let hop: Vec<&str> = self
                .cau
                .iter()
                .filter(|(d, tl, h)| part.dang.contains(d) && tl == the_loai && (40..=220).contains(&h.chars().count()) && !out.contains(&h.as_str()))
                .map(|(_, _, h)| h.as_str())
                .collect();
            if !hop.is_empty() {
                out.push(hop[moc % hop.len()]);
            }
        }
        out.truncate(3);
        out
    }

    /// Cụm dài của lời hỏi trùng một, hai đề thật (đã bỏ phần trích trong ngoặc kép).
    pub fn copied(&self, hoi: &str) -> Option<String> {
        phrases(hoi).into_iter().find(|c| self.cum.get(c).is_some_and(|de| de.len() <= DE_CHUNG_TOI_DA))
    }

    /// Lỗi chép lời hỏi của cả đề, cùng dạng chữ với [`problems`].
    pub fn problems(&self, file: &ExamFile) -> Vec<String> {
        file.cau.iter().filter_map(|q| self.copied(&q.question.prompt).map(|c| format!("câu {} : lời hỏi chép của một đề thật (\"{c}\"), hãy hỏi cách khác", q.so))).collect()
    }
}

/// Mọi cụm [`CUM_CHEP`] tiếng liền nhau, bỏ dấu, không tính chữ trích trong ngoặc kép.
fn phrases(hoi: &str) -> Vec<String> {
    let mut trong = false;
    let ngoai: String = hoi
        .chars()
        .map(|c| match c {
            '“' => { trong = true; '\n' }
            '”' => { trong = false; '\n' }
            '"' => { trong = !trong; '\n' }
            _ if trong => ' ',
            c => c,
        })
        .collect();
    ngoai.split('\n').flat_map(|d| syllables(d).windows(CUM_CHEP).map(|w| w.join(" ")).collect::<Vec<_>>()).filter(|c| !CONG_THUC.iter().any(|k| c.contains(k))).collect()
}

/// Mẫu có dùng bộ kiểm phong cách không.
pub fn applies(t: &ExamTemplate) -> bool {
    t.cau.iter().any(|c| !c.dang.is_empty())
}

/// Mọi chỗ đề lệch khung hoặc quá dễ; rỗng = đạt.
pub fn problems(t: &ExamTemplate, file: &ExamFile) -> Vec<String> {
    if !applies(t) {
        return Vec::new();
    }
    let mut out = Vec::new();
    if let Some(k) = t.ky_thi.as_deref().filter(|k| *k != file.ky_thi()) {
        out.push(format!("kỳ thi '{}' khác khung ('{k}')", file.ky_thi()));
    }
    for v in &file.van_ban {
        let p = &v.passage;
        if let Some(k) = t.khoi.filter(|k| *k != p.grade) {
            out.push(format!("văn bản {}: lớp {} khác khung (lớp {k})", v.so, p.grade));
        }
        let Some(slot) = t.van_ban.iter().find(|s| s.so == v.so) else { continue };
        if !slot.goi_y_the_loai.is_empty() && !slot.goi_y_the_loai.contains(&p.genre) {
            out.push(format!("văn bản {}: thể loại '{}' khác khung ({})", v.so, p.genre, slot.goi_y_the_loai.join(", ")));
        }
        if let Some([min, max]) = slot.so_chu {
            let n = p.body.split_whitespace().count();
            if !(min..=max).contains(&n) {
                out.push(format!("văn bản {}: {n} chữ, khung cần {min}–{max} chữ", v.so));
            }
        }
    }
    for q in &file.cau {
        let Some(part) = t.part(q.so) else { continue };
        let body = file.van_ban.iter().find(|v| v.so == part.van_ban).map_or("", |v| v.passage.body.as_str());
        out.extend(question_problems(part, q, body).into_iter().map(|e| format!("câu {} ({} điểm): {e}", q.so, to_hundredths(part.diem).map_or_else(String::new, fmt_diem))));
    }
    out
}

fn question_problems(part: &TemplatePart, q: &ExamFileQuestion, body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let dang = q.dang.as_deref().unwrap_or("");
    if !part.dang.is_empty() && !part.dang.iter().any(|d| d == dang) {
        let co = if dang.is_empty() { "chưa ghi dạng".to_string() } else { format!("dạng '{dang}'") };
        out.push(format!("{co}, khung cần {}", part.dang.join(" hoặc ")));
    }
    let prompt = syllables(&q.question.prompt);
    let has = |phrase: &str| contains_seq(&prompt, &syllables(phrase));
    let rubric = q.question.rubric.as_deref().unwrap_or(&[]);

    match part.muc.as_str() {
        "thong_hieu" if dang != "noi_dung_chu_de" => {
            let quoted = q.question.prompt.contains(['“', '"']);
            if !quoted && !CHO_CU_THE.iter().any(|c| has(c)) {
                out.push("câu thông hiểu hỏi chung chung: cần chỉ rõ khổ, dòng, hình ảnh hay chi tiết".into());
            }
        }
        "van_dung" => {
            if !has_length(&prompt) {
                out.push("câu vận dụng phải ghi độ dài đoạn viết (ví dụ \"5–7 dòng\")".into());
            }
        }
        _ => {}
    }
    if needs_two_points(part) && rubric.len() == 1 && rubric[0].so_can.is_none() {
        out.push("câu từ 1 điểm chỉ có một ý nên được hết hoặc mất hết: tách thành ít nhất hai ý (ví dụ chỉ ra và tác dụng)".into());
    }
    if [&q.question.prompt].into_iter().chain(rubric.iter().flat_map(|p| [&p.y, &p.goi_y])).chain(&q.question.explanation).any(|s| has_index(s)) {
        out.push("nhắc số thứ tự dạng [2] mà học sinh không thấy: trích nguyên văn dòng thơ hoặc ghi \"khổ thơ thứ hai\"".into());
    }
    out.extend(rubric_problems(&part.muc, &q.question.prompt, rubric, body));
    out.extend(knowledge_problems(&q.question.prompt, rubric, body));
    out
}

/// Câu thông hiểu, vận dụng từ 1 điểm cần từ hai ý, như hướng dẫn chấm của đề thật.
pub(crate) fn needs_two_points(part: &TemplatePart) -> bool {
    part.muc != "nhan_biet" && part.diem >= 1.0
}

/// Có số thứ tự câu trong ngoặc vuông ("dòng thơ [2]") không.
fn has_index(s: &str) -> bool {
    s.split('[').skip(1).any(|r| r.split_once(']').is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())))
}

/// Tên các thể thơ nhận ra trong từ khoá (âm tiết đã bỏ dấu) và số chữ mỗi dòng; 0 = tự do, 68 = lục bát.
const THE_THO: [(&str, usize); 15] = [
    ("tự do", 0), ("lục bát", 68), ("bốn chữ", 4), ("4 chữ", 4), ("bốn tiếng", 4), ("năm chữ", 5), ("5 chữ", 5), ("năm tiếng", 5), ("ngũ ngôn", 5),
    ("sáu chữ", 6), ("bảy chữ", 7), ("7 chữ", 7), ("thất ngôn", 7), ("tám chữ", 8), ("8 chữ", 8),
];

/// Các tên thể thơ đúng với văn bản, đếm từ số chữ mỗi dòng. Rỗng khi không chắc (song thất lục bát,
/// văn bản chỉ có một dòng): khi đó không kiểm. Bài gần đều chữ thì nhận cả "tự do" lẫn thể theo số chữ.
fn verse_forms(body: &str) -> Vec<usize> {
    let n: Vec<usize> = body.lines().map(|l| l.split_whitespace().filter(|w| w.chars().any(char::is_alphanumeric)).count()).filter(|n| *n > 0).collect();
    if n.len() < 2 {
        return Vec::new();
    }
    if n.chunks(2).all(|c| c[0] == 6 && c.get(1).is_none_or(|x| *x == 8)) {
        return vec![68];
    }
    if n.windows(4).any(|w| w == [7, 7, 6, 8]) {
        return Vec::new();
    }
    let top = *n.iter().max_by_key(|x| n.iter().filter(|y| y == x).count()).expect("có dòng");
    match n.iter().filter(|x| **x == top).count() {
        c if c == n.len() => vec![top],
        c if c * 5 >= n.len() * 4 => vec![top, 0],
        _ => vec![0],
    }
}

/// Tên thể thơ đếm được, để đưa sẵn cho mô hình soạn đề (mô hình nhỏ đếm chữ hay sai). `None` khi
/// không chắc.
pub(crate) fn verse_name(body: &str) -> Option<&'static str> {
    let [form] = verse_forms(body)[..] else { return None };
    Some(match form {
        0 => "tự do",
        68 => "lục bát",
        4 => "bốn chữ",
        5 => "năm chữ",
        6 => "sáu chữ",
        7 => "bảy chữ",
        8 => "tám chữ",
        _ => return None,
    })
}

/// Hai âm tiết láy nhau: giống phụ âm đầu hoặc giống vần (so sau khi bỏ dấu, nên nới chứ không chặt).
fn reduplicates(a: &str, b: &str) -> bool {
    let split = |s: &str| {
        let at = s.find(|c: char| "aeiouy".contains(c)).unwrap_or(s.len());
        let (dau, van) = s.split_at(at);
        let dau = match dau {
            "k" | "q" => "c",
            "gh" => "g",
            "ngh" => "ng",
            d => d,
        };
        (dau.to_string(), van.to_string())
    };
    let (a, b) = (split(a), split(b));
    a.0 == b.0 || a.1 == b.1
}

/// Các đoạn trích từ ba tiếng trở lên trong đề bài; đoạn nhiều dòng thơ ngăn bằng `/` thì tách từng dòng.
/// Nhan đề không nằm trong văn bản nên bỏ qua khi ngay trước nó là "bài thơ", "nhan đề", "văn bản".
fn quotes(prompt: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = prompt;
    while let Some(at) = rest.find(['“', '"']) {
        let open = rest[at..].chars().next().expect("có ngoặc");
        let tail = &rest[at + open.len_utf8()..];
        let Some(end) = tail.find(['”', '"']) else { break };
        let before = syllables(&rest[..at]);
        let title = syllables(&tail[end..]).starts_with(&syllables("thuộc thể loại")) || ["bai tho", "nhan de", "van ban", "doan trich", "truyen"].iter().any(|t| before.ends_with(&syllables(t)));
        if !title {
            out.extend(tail[..end].split(['/', '…']).map(str::trim).filter(|l| syllables(l).len() >= 3).map(String::from));
        }
        rest = &tail[end + tail[end..].chars().next().map_or(1, char::len_utf8)..];
    }
    out
}

/// Khổ thơ duy nhất mà đề hỏi tới ("khổ thơ thứ hai", "khổ đầu", "khổ thơ cuối") và số thứ tự của nó.
/// `None` khi đề không nêu khổ hoặc nêu nhiều khổ.
fn stanza<'a>(hoi: &[String], body: &'a str) -> Option<(usize, &'a str)> {
    let kho: Vec<&str> = body.split("\n\n").map(str::trim).filter(|k| !k.is_empty()).collect();
    let at: Vec<usize> = (0..hoi.len()).filter(|&i| hoi[i] == "kho").collect();
    let [i] = at[..] else { return None };
    let sau: Vec<&str> = hoi[i + 1..].iter().map(String::as_str).filter(|w| !["tho", "thu"].contains(w)).take(2).collect();
    // "ba khổ thơ đầu", "khổ thứ hai và thứ ba" là nhiều khổ.
    if (i > 0 && ["hai", "ba", "bon", "cac", "nhung", "2", "3"].contains(&hoi[i - 1].as_str())) || sau.get(1) == Some(&"va") {
        return None;
    }
    let n = match *sau.first()? {
        "nhat" | "dau" | "1" => 1,
        "hai" | "2" => 2,
        "ba" | "3" => 3,
        "tu" | "bon" | "4" => 4,
        "nam" | "5" => 5,
        "sau" | "6" => 6,
        "cuoi" => kho.len(),
        _ => return None,
    };
    Some((n, *kho.get(n.checked_sub(1)?)?))
}

/// Đáp án sai kiến thức kiểm được bằng máy: tên thể thơ trái với số chữ mỗi dòng; "từ láy" chỉ có một
/// tiếng, không láy âm nào hoặc không có trong văn bản.
fn knowledge_problems(prompt: &str, rubric: &[RubricPoint], body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let hoi = syllables(prompt);
    // Ý đầu là đáp án; các ý sau là dấu hiệu ("dòng sáu chữ, dòng tám chữ") hay tác dụng.
    let keys = || rubric.first().into_iter().flat_map(|p| &p.tu_khoa);
    if contains_seq(&hoi, &syllables("thể thơ")) {
        let dung = verse_forms(body);
        let ten: Vec<(&String, usize)> = keys().filter_map(|k| THE_THO.iter().find(|(t, _)| contains_seq(&syllables(k), &syllables(t))).map(|(_, n)| (k, *n))).collect();
        if !dung.is_empty() {
            if let Some((k, _)) = ten.iter().find(|(_, n)| !dung.contains(n)) {
                out.push(format!("sai thể thơ: đáp án \"{k}\" trái với số chữ đếm được trong các dòng"));
            }
        }
    }
    out.extend(quotes(prompt).into_iter().filter(|q| !contains_seq(&syllables(body), &syllables(q))).map(|q| format!("câu trích \"{q}\" không đúng nguyên văn trong văn bản")));
    if let Some((n, kho)) = stanza(&hoi, body) {
        let (kho, ca_bai) = (syllables(kho), syllables(body));
        // Không từ khoá nào ở khổ được hỏi mà lại có ở khổ khác: đề chỉ nhầm khổ. Chỉ cần một từ khoá
        // nằm đúng khổ là được, vì từ khoá còn gồm cách nói khác tình cờ trùng khổ khác.
        if !keys().any(|k| contains_seq(&kho, &syllables(k))) {
            out.extend(keys().find(|k| contains_seq(&ca_bai, &syllables(k))).map(|k| format!("\"{k}\" không nằm ở khổ thơ thứ {n} mà đề hỏi")));
        }
    }
    if contains_seq(&hoi, &syllables("từ láy")) {
        let van_ban = syllables(body);
        for k in keys() {
            let am = syllables(k);
            if !contains_seq(&van_ban, &am) {
                out.push(format!("\"{k}\" không có trong văn bản"));
            } else if am.len() < 2 || !am.windows(2).any(|w| reduplicates(&w[0], &w[1])) {
                out.push(format!("\"{k}\" không phải từ láy"));
            }
        }
    }
    out
}

/// Phần kiểm không phụ thuộc khung đề, dùng chung cho câu của đề và câu tự luận của bài luyện:
/// quá dễ, câu đếm số lượng thiếu `so_can`, gợi ý lộ từ khoá.
pub fn rubric_problems(muc: &str, prompt: &str, rubric: &[RubricPoint], body: &str) -> Vec<String> {
    let mut out = Vec::new();
    if muc != "nhan_biet" && !rubric.is_empty() {
        let copied = rule_items(body, rubric).diem;
        if copied > CHEP_TOI_DA {
            out.push(format!("quá dễ: chép lại văn bản đã được {:.0}% điểm, hướng dẫn chấm cần ý phải suy ra", copied * 100.0));
        }
    }
    if let Some(n) = counted(&syllables(prompt)) {
        if !rubric.iter().any(|p| p.so_can == Some(n)) {
            out.push(format!("đề hỏi {n} đáp án nhưng không ý nào có so_can = {n}: nêu một cũng được đủ điểm"));
        }
    }
    for (k, p) in rubric.iter().enumerate() {
        out.extend(point_problems(p).into_iter().map(|e| format!("ý {}: {e}", k + 1)));
    }
    out
}

/// Bộ kiểm cho câu tự luận của bài luyện (không có khung điểm): phần chung với đề, độ dài đoạn viết của
/// câu vận dụng, ít nhất hai ý ở câu thông hiểu và vận dụng.
pub fn practice_problems(muc: &str, prompt: &str, rubric: &[RubricPoint], explanation: Option<&str>, body: &str) -> Vec<String> {
    let mut out = Vec::new();
    if muc != "nhan_biet" && rubric.len() == 1 && rubric[0].so_can.is_none() {
        out.push("câu thông hiểu, vận dụng cần ít nhất hai ý".into());
    }
    if muc == "van_dung" && !has_length(&syllables(prompt)) {
        out.push("câu vận dụng phải ghi độ dài đoạn viết (ví dụ \"5–7 dòng\")".into());
    }
    if [prompt].into_iter().chain(rubric.iter().flat_map(|p| [p.y.as_str(), p.goi_y.as_str()])).chain(explanation).any(has_index) {
        out.push("nhắc số thứ tự dạng [2] mà học sinh không thấy".into());
    }
    out.extend(rubric_problems(muc, prompt, rubric, body));
    out.extend(knowledge_problems(prompt, rubric, body));
    out
}

/// Đề có ghi độ dài đoạn viết ("5–7 dòng", "5 đến 7 câu") không.
fn has_length(prompt: &[String]) -> bool {
    prompt.windows(2).any(|w| w[0].chars().all(|c| c.is_ascii_digit()) && ["dong", "cau"].contains(&w[1].as_str()))
}

fn point_problems(p: &RubricPoint) -> Vec<String> {
    let mut out = Vec::new();
    let hint = syllables(&p.goi_y);
    if hint.is_empty() {
        out.push("thiếu gợi ý".into());
    }
    if let Some(k) = p.tu_khoa.iter().find(|k| contains_seq(&hint, &syllables(k))) {
        out.push(format!("gợi ý lộ từ khoá \"{k}\""));
    }
    if let Some(n) = p.so_can.map(usize::from) {
        if p.tu_khoa.len() < n {
            out.push(format!("cần {n} đáp án nhưng chỉ liệt kê {}", p.tu_khoa.len()));
        }
        // Mỗi từ khoá là một đáp án: từ khoá nằm trong từ khoá khác thì một đáp án bị đếm hai lần.
        let keys: Vec<Vec<String>> = p.tu_khoa.iter().map(|k| syllables(k)).collect();
        for (i, a) in keys.iter().enumerate() {
            if let Some(j) = (0..keys.len()).find(|&j| j != i && contains_seq(&keys[j], a)) {
                out.push(format!("từ khoá \"{}\" nằm trong \"{}\": một đáp án bị đếm hai lần", p.tu_khoa[i], p.tu_khoa[j]));
            }
        }
    }
    out
}

/// "Ghi lại ba hình ảnh…", "Tìm 02 từ láy…" → số đáp án đề yêu cầu (từ 2 trở lên).
fn counted(prompt: &[String]) -> Option<u8> {
    let verbs = ["ghi", "tim", "chi", "neu", "liet"];
    let nouns: Vec<String> = THU_DEM.iter().flat_map(|n| syllables(n)).collect();
    let start = prompt.iter().position(|w| verbs.contains(&w.as_str()))?;
    prompt[start..].windows(2).take(4).find_map(|w| {
        let n = match w[0].as_str() {
            "hai" | "2" | "02" => 2,
            "ba" | "3" | "03" => 3,
            "bon" | "4" | "04" => 4,
            _ => return None,
        };
        nouns.contains(&w[1]).then_some(n)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    const THO: &str = "Chiều tan trường mưa đổ,\nMẹ đứng nép hàng cây.\nChiếc áo mưa một mảnh,\nMẹ trùm con thật dày.";

    fn khung() -> ExamTemplate {
        ExamTemplate::parse(
            &json!({
                "code": "thu-7", "tinh": "Tỉnh Thử", "nam_thi": 2026, "nam_hoc": "2026–2027", "ten": "Tỉnh Thử · cuối kì I năm 2026",
                "thoi_gian_phut": 40, "tong": 3, "phan_viet": null, "nguon": null, "ky_thi": "cuoi_ky", "khoi": 7,
                "van_ban": [{ "so": 1, "goi_y_the_loai": ["tho"], "so_chu": [15, 40] }],
                "cau": [
                    { "so": 1, "van_ban": 1, "muc": "nhan_biet", "loai": "short", "diem": 0.5, "dang": ["chi_tiet_hinh_anh"] },
                    { "so": 2, "van_ban": 1, "muc": "thong_hieu", "loai": "short", "diem": 1, "dang": ["nghia_tu_cau"] },
                    { "so": 3, "van_ban": 1, "muc": "van_dung", "loai": "short", "diem": 1.5, "dang": ["cam_xuc_thai_do"] }
                ]
            })
            .to_string(),
        )
        .unwrap()
    }

    fn de(sua: impl FnOnce(&mut Value)) -> ExamFile {
        let mut v = json!({
            "slug": "de-thu", "mau": "thu-7", "ten": "Đề thử", "ky_thi": "cuoi_ky",
            "van_ban": [{ "so": 1, "passage": { "slug": "ao-mua", "title": "Áo mưa", "license": "original", "genre": "tho", "grade": 7, "body": THO } }],
            "cau": [
                { "so": 1, "id": "33a48a40-f131-430c-b613-98b34cdc0b38", "dang": "chi_tiet_hinh_anh", "kind": "short", "skill": "nhan_biet",
                  "prompt": "Ghi lại hai hình ảnh nói về mẹ.",
                  "rubric": [{ "y": "Hai hình ảnh", "tu_khoa": ["nép hàng cây", "trùm con"], "goi_y": "Đọc dòng 2 và dòng 4.", "so_can": 2 }] },
                { "so": 2, "id": "1d745915-8be5-4bd3-bc6f-b2a522f1cae0", "dang": "nghia_tu_cau", "kind": "short", "skill": "thong_hieu",
                  "prompt": "Dòng thơ “Mẹ trùm con thật dày” cho em hiểu điều gì về mẹ?",
                  "rubric": [{ "y": "Mẹ nhường phần che chở cho con", "tu_khoa": ["nhường", "che chở", "hi sinh"], "goi_y": "Áo chỉ có một, mẹ dành cho ai?" }, { "y": "Tình thương thầm lặng", "tu_khoa": ["thương con", "thầm lặng"], "goi_y": "Mẹ có nói ra điều đó không?" }] },
                { "so": 3, "id": "25db27cb-2ad5-485d-9d07-c716adc43b3a", "dang": "cam_xuc_thai_do", "kind": "short", "skill": "van_dung",
                  "prompt": "Viết đoạn văn 5–7 câu nêu cảm xúc của em về bài thơ.",
                  "rubric": [{ "y": "Nêu cảm xúc", "tu_khoa": ["xúc động", "thương"], "goi_y": "Bài thơ khiến em thấy thế nào?" }, { "y": "Lí giải", "tu_khoa": ["vì mẹ", "bởi vì"], "goi_y": "Điều gì khiến em nghĩ vậy?" }] }
            ]
        });
        sua(&mut v);
        serde_json::from_value(v).unwrap()
    }

    fn loi(sua: impl FnOnce(&mut Value)) -> String {
        problems(&khung(), &de(sua)).join("\n")
    }

    #[test]
    fn de_dung_khung_thi_dat() {
        assert_eq!(loi(|_| {}), "");
    }

    #[test]
    fn van_ban_qua_ngan_sai_lop_sai_the_loai() {
        let e = loi(|v| {
            v["van_ban"][0]["passage"]["body"] = json!("Chiều mưa đổ.");
            v["van_ban"][0]["passage"]["grade"] = json!(9);
            v["van_ban"][0]["passage"]["genre"] = json!("truyen");
        });
        assert!(e.contains("3 chữ, khung cần 15–40 chữ") && e.contains("lớp 9 khác khung") && e.contains("thể loại 'truyen'"), "{e}");
    }

    #[test]
    fn sai_dang_hoac_thieu_dang() {
        assert!(loi(|v| v["cau"][1]["dang"] = json!("tieng_viet")).contains("câu 2 (1 điểm): dạng 'tieng_viet', khung cần nghia_tu_cau"));
        assert!(loi(|v| v["cau"][1]["dang"] = Value::Null).contains("chưa ghi dạng"));
    }

    #[test]
    fn chep_van_ban_la_duoc_diem_thi_qua_de() {
        let e = loi(|v| {
            v["cau"][1]["rubric"][0]["tu_khoa"] = json!(["trùm con", "nhường"]);
            v["cau"][1]["rubric"][1]["tu_khoa"] = json!(["thật dày"]);
        });
        assert!(e.contains("câu 2 (1 điểm): quá dễ: chép lại văn bản đã được 100% điểm"), "{e}");
        // Một nửa số điểm cho việc chỉ ra từ ngữ, nửa còn lại phải suy ra: chấp nhận.
        let e = loi(|v| {
            v["cau"][1]["rubric"] = json!([
                { "y": "Chỉ ra", "tu_khoa": ["trùm con"], "goi_y": "Đọc dòng 4." },
                { "y": "Tác dụng", "tu_khoa": ["hi sinh"], "goi_y": "Mẹ dành gì cho con?" }
            ])
        });
        assert_eq!(e, "");
        // Câu nhận biết thì chép là đúng cách làm.
        assert!(!loi(|_| {}).contains("câu 1"));
    }

    #[test]
    fn thong_hieu_chung_chung_va_van_dung_thieu_do_dai() {
        assert!(loi(|v| v["cau"][1]["prompt"] = json!("Bài này nói lên điều gì?")).contains("hỏi chung chung"));
        assert!(loi(|v| v["cau"][2]["prompt"] = json!("Nêu cảm xúc của em về bài thơ.")).contains("độ dài đoạn viết"));
    }

    #[test]
    fn hoi_hai_dap_an_phai_dem_du_hai() {
        assert!(loi(|v| v["cau"][0]["rubric"][0]["so_can"] = Value::Null).contains("đề hỏi 2 đáp án"));
        assert!(loi(|v| v["cau"][0]["rubric"][0]["tu_khoa"] = json!(["trùm con", "trùm con thật dày"])).contains("đếm hai lần"));
        for (cau, n) in [("Tìm 02 từ láy được sử dụng", Some(2)), ("Ghi lại ba từ ngữ, hình ảnh", Some(3)), ("Bài thơ viết theo thể thơ nào?", None), ("Chỉ ra biện pháp tu từ ở khổ ba", None)] {
            assert_eq!(counted(&syllables(cau)), n, "{cau}");
        }
    }

    #[test]
    fn goi_y_lo_tu_khoa() {
        assert!(loi(|v| v["cau"][1]["rubric"][0]["goi_y"] = json!("Mẹ hi sinh gì cho con?")).contains("gợi ý lộ từ khoá \"hi sinh\""));
    }

    #[test]
    fn dap_an_sai_the_tho_hoac_tu_lay_bi_chan() {
        let hoi = |prompt: &str, keys: &[&str], body: &str| {
            let r: Vec<RubricPoint> = serde_json::from_value(json!([{ "y": "Đáp án", "tu_khoa": keys, "goi_y": "Đếm lại." }])).unwrap();
            knowledge_problems(prompt, &r, body).join("; ")
        };
        // Lỗi thật của mô hình ngày 30/12/2026: thơ bốn chữ mà đáp án là năm chữ.
        let bon = "Cô lên bản nhỏ\nKhi núi còn mơ\nSương giăng trắng cửa\nSuối ngân như thơ.";
        assert!(hoi("Xác định thể thơ của văn bản.", &["thơ năm chữ"], bon).contains("sai thể thơ"));
        assert_eq!(hoi("Xác định thể thơ của văn bản.", &["bốn chữ", "4 chữ"], bon), "");
        assert_eq!(hoi("Bài thơ viết theo thể thơ nào?", &["lục bát"], "Sáng ra sương đọng bờ ao,\nBà đi cắt cải, hái vào rổ tre."), "");
        assert!(hoi("Bài thơ viết theo thể thơ nào?", &["tự do"], "Sáng ra sương đọng bờ ao,\nBà đi cắt cải, hái vào rổ tre.").contains("sai thể thơ"));
        assert_eq!(hoi("Xác định thể thơ.", &["tự do"], "Con viết thư này\nKhi biển vừa lặng sóng ngoài kia\nMẹ ơi"), "");
        // Câu không hỏi thể thơ thì không kiểm.
        assert_eq!(hoi("Chỉ ra cách ngắt nhịp.", &["2/2"], bon), "");

        let bai = "Nắng lên rón rén vàng hoe, bàn tay nhỏ, cỏ mênh mông, êm ả.";
        assert_eq!(hoi("Tìm một từ láy.", &["rón rén", "mênh mông", "êm ả"], bai), "");
        assert!(hoi("Tìm một từ láy.", &["rón rén", "vàng hoe"], bai).contains("\"vàng hoe\" không phải từ láy"));
        assert!(hoi("Tìm một từ láy.", &["nhỏ"], bai).contains("không phải từ láy"));
        assert!(hoi("Tìm một từ láy.", &["lấp lánh"], bai).contains("không có trong văn bản"));
    }

    #[test]
    fn trich_sai_va_chi_nham_kho_bi_chan() {
        let bai = "Con ngồi sau lưng mẹ\nNghe mưa gõ trên đầu\n\nCon đường về lầy lội\nNgọn đèn phố ngủ quên";
        let hoi = |prompt: &str, key: &str| {
            let r: Vec<RubricPoint> = serde_json::from_value(json!([{ "y": "Đáp án", "tu_khoa": [key], "goi_y": "Đọc lại." }])).unwrap();
            knowledge_problems(prompt, &r, bai).join("; ")
        };
        assert!(hoi("Tìm một từ láy trong khổ thơ thứ nhất.", "lầy lội").contains("không nằm ở khổ thơ thứ 1"));
        assert_eq!(hoi("Tìm một từ láy trong khổ thơ thứ hai.", "lầy lội"), "");
        assert_eq!(hoi("Tìm một từ láy trong khổ thơ cuối.", "lầy lội"), "");
        assert_eq!(hoi("Tìm một từ láy trong hai khổ thơ đầu.", "lầy lội"), "");
        assert_eq!(hoi("Dòng thơ “Ngọn đèn phố ngủ quên / Con đường về lầy lội” gợi gì?", "vắng"), "");
        assert!(hoi("Dòng thơ “Ngọn đèn phố thức mãi” gợi gì?", "vắng").contains("không đúng nguyên văn"));
        assert_eq!(hoi("Nhan đề “Áo mưa của mẹ” gợi gì?", "vắng"), "");
    }

    #[test]
    fn lo_so_thu_tu_va_cau_mot_diem_mot_y() {
        assert!(loi(|v| v["cau"][1]["prompt"] = json!("Dòng thơ [2] cho em hiểu điều gì?")).contains("số thứ tự"));
        assert!(!has_index("Bài [trích] có [HO_TEN_1]") && has_index("ở câu [12]."));
        assert!(loi(|v| v["cau"][1]["rubric"].as_array_mut().unwrap().truncate(1)).contains("câu từ 1 điểm chỉ có một ý"));
    }

    #[test]
    fn mau_khong_khai_dang_thi_khong_kiem() {
        let mut t = khung();
        t.cau.iter_mut().for_each(|c| c.dang.clear());
        assert!(problems(&t, &de(|v| v["cau"][1]["prompt"] = json!("Gì?"))).is_empty());
    }

    #[test]
    fn chep_loi_hoi_cua_de_that() {
        let mut r = RealPrompts::default();
        let quen = "Chỉ ra và nêu tác dụng của biện pháp tu từ so sánh trong hai dòng thơ sau.";
        (0..3).for_each(|n| r.add(n, "bien_phap_tu_tu", "tho", quen));
        r.add(3, "lien_he_ban_than", "tho", "Từ lời dặn của người cha, em rút ra cho mình bài học gì khi chọn một nghề nghiệp?");
        assert!(r.copied("Từ lời dặn của người cha, em rút ra cho mình bài học gì về tình bạn?").is_some());
        assert_eq!(r.copied(quen), None, "lời hỏi quen dùng ở nhiều đề không phải chép");
        assert_eq!(r.copied("Câu “Từ lời dặn của người cha, em rút ra cho mình bài học gì” gợi điều gì?"), None, "chữ trích trong ngoặc không tính");
        assert_eq!(r.copied("Em rút ra bài học gì?"), None);
    }
}
