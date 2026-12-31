//! Kho lời giải của một câu hỏi: hai lời gốc ghép từ đáp án đã duyệt, cộng những lời soạn sẵn đã duyệt và lời AI sinh thêm
//! khi em nghe hết mà vẫn chưa hiểu. Ở đây là phần không chạm cơ sở dữ liệu: dựng lời gốc, chọn lời, soạn lời nhắc và kiểm lời của mô hình.
//! Đường gọi ở `routes/explain.rs`, phần nạp lời soạn sẵn ở `giai_soan.rs`.

use rand::Rng;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::chua_bai::{parts, quoted, Loi};
use crate::grading::{self, RubricPoint};
use crate::text::{anchor_quote, Sentence};

/// Số thứ tự hai lời gốc trong kho; lời soạn sẵn và lời AI sinh đánh số từ [`ADDED`].
pub const FIRST: i16 = 0;
pub const SECOND: i16 = 1;
pub const ADDED: i16 = 2;

/// Lời dẫn khi em đã nghe một cách mà chưa hiểu.
const AGAIN: [&str; 3] = ["Mình thử cách khác nhé.", "Không sao, mình đi chậm hơn nhé.", "Mình nhìn từ một phía khác nhé."];
pub fn again(lan: usize) -> &'static str {
    AGAIN[lan.saturating_sub(1) % AGAIN.len()]
}

/// Đường đi của lời AI sinh. Mỗi lần giao đúng một đường: để mô hình tự chọn thì lời nào cũng "em hãy tưởng tượng".
const WAYS: [&str; 6] = [
    "chia thành từng bước quan sát: nhìn chữ nào trước, chữ nào sau, rồi ghép lại",
    "thử bỏ hoặc thay một từ trong bài bằng từ khác, xem ý của câu đổi thế nào",
    "nêu một cách trả lời chưa đúng mà nhiều bạn hay viết, chỉ ra bài không nói thế ở chỗ nào, rồi tới cách đúng",
    "so với một chuyện rất quen ở lớp hoặc ở nhà, nói rõ đó là ví dụ, rồi quay lại câu văn trong bài",
    "hỏi ngắn từng câu ai, làm gì, vì sao; trả lời từng câu bằng chữ trong bài, rồi ghép lại",
    "bắt đầu từ câu trả lời, rồi chỉ ngược về từng chữ trong bài cho thấy điều đó",
];

/// Mọi thứ đã duyệt về một câu hỏi, để dựng và kiểm lời giải.
pub struct Facts<'a> {
    pub sentences: &'a [Sentence],
    pub is_poem: bool,
    pub prompt: &'a str,
    /// Ý cần có; trắc nghiệm thì là phương án đúng.
    pub points: Vec<RubricPoint>,
    pub explanation: Option<&'a str>,
    pub evidence: Vec<usize>,
}

impl Facts<'_> {
    /// Đổi khi giáo viên sửa đáp án hay lời giải.
    pub fn fingerprint(&self) -> String {
        let y: Vec<&str> = self.points.iter().map(|p| p.y.as_str()).collect();
        hex::encode(&Sha256::digest(format!("{}\n{}\n{}", self.prompt, y.join("\n"), self.explanation.unwrap_or_default()))[..6])
    }

    /// Lời gốc thứ hai, đi ngược với lời thứ nhất: từ câu hỏi gợi mở, tới chữ trong bài, rồi mới ra ý. `None` khi câu không
    /// có gợi ý nào để đi từ đó.
    pub fn second(&self) -> Option<Vec<Loi>> {
        let mut out = Vec::new();
        let mut shown = None;
        for (k, p) in self.points.iter().enumerate().filter(|(_, p)| !p.goi_y.trim().is_empty()).take(3) {
            let cau = self.evidence.get(k.min(self.evidence.len().saturating_sub(1))).copied();
            let ask = p.goi_y.trim();
            let ask = if ask.ends_with('?') { format!("Em thử tự hỏi: {ask}") } else { ask.to_string() };
            out.extend(parts(&ask).into_iter().map(|loi| Loi { loi, cau }));
            if let Some(i) = cau.filter(|i| shown != Some(*i)) {
                out.push(Loi { loi: format!("Trong bài viết: “{}”.", short_quote(&self.sentences[i].text)), cau });
                shown = cau;
            }
            // "Ghi đúng hai từ ngữ" là lời dặn người chấm, không phải đáp án: đáp án thật nằm ở lời giải.
            let y = self.explanation.filter(|_| p.so_can.is_some()).unwrap_or(&p.y);
            out.extend(parts(&format!("Vậy em cần nêu: {y}")).into_iter().map(|loi| Loi { loi, cau }));
        }
        (!out.is_empty()).then_some(out)
    }

    /// Lời nhắc cho mô hình. Chỉ có nội dung đã duyệt, không có chữ nào của học sinh. `turn`: lượt sinh thứ mấy, để đổi
    /// đường giải thích. `fault`: lời vừa sinh bị loại vì sao.
    pub fn ask(&self, told: &[String], turn: usize, fault: Option<&str>) -> String {
        let way = WAYS[(self.prompt.len() + turn) % WAYS.len()];
        let points: String = self.points.iter().map(|p| format!("- {}\n", p.y)).collect();
        let evidence: String = self.evidence.iter().filter_map(|i| self.sentences.get(*i)).map(|s| format!("- {}\n", s.text)).collect();
        let told: String = told.iter().enumerate().map(|(k, t)| format!("{}. {t}\n", k + 1)).collect();
        let fault = fault.map(|f| format!("\nLỜI VỪA RỒI BỊ LOẠI VÌ: {f}.\n")).unwrap_or_default();
        let body: String = self.sentences.iter().map(|s| format!("{}\n", s.text)).collect();
        let head = format!("CÂU HỎI: {}\n\nĐÁP ÁN ĐÃ DUYỆT:\n{points}\nLỜI GIẢI ĐÃ DUYỆT: {}\n\nCĂN CỨ:\n{evidence}\nNHỮNG CÁCH ĐÃ NÓI:\n{told}\nĐƯỜNG GIẢI THÍCH LẦN NÀY: {way}.\n{fault}\nVĂN BẢN:\n", self.prompt, self.explanation.unwrap_or("(không có)"));
        // Cổng cắt ở cuối khi quá dài, nên văn bản nằm cuối.
        head + &body
    }

    /// Kiểm lời của mô hình trước khi vào kho. Lỗi là lý do bị loại, để nhắc mô hình ở lần thử sau.
    pub fn check(&self, raw: &str, told: &[String]) -> Result<Vec<Loi>, &'static str> {
        #[derive(Deserialize)]
        struct Reply {
            loi: Vec<String>,
        }
        let json = raw.find('{').and_then(|a| raw.rfind('}').filter(|b| *b > a).map(|b| &raw[a..=b])).ok_or("không phải JSON")?;
        self.check_lines(&serde_json::from_str::<Reply>(json).map_err(|_| "không đúng khuôn JSON")?.loi, told)
    }

    /// Cùng phép kiểm cho lời đã tách sẵn: dùng cho cả lời của mô hình lẫn lời soạn sẵn trong tệp.
    pub fn check_lines(&self, said: &[String], told: &[String]) -> Result<Vec<Loi>, &'static str> {
        let said: Vec<String> = said.iter().map(|s| s.replace(['*', '#', '`', '_'], "").split_whitespace().collect::<Vec<_>>().join(" ")).filter(|s| !s.is_empty()).collect();
        let all = said.join(" ");
        if !(2..=8).contains(&said.len()) || all.chars().count() > 700 || all.contains('[') {
            return Err("quá dài, quá ngắn hoặc có ký hiệu lạ");
        }
        let approved: Vec<Sentence> = self.points.iter().map(|p| p.y.as_str()).chain(self.explanation).chain([self.prompt]).map(|t| Sentence { text: t.to_string(), para: 0 }).collect();
        let mut real = 0;
        for q in quotes(&all) {
            if in_text(self.sentences, q) {
                real += 1;
            } else if anchor_quote(&approved, q).is_none() {
                return Err("có chữ trong ngoặc kép không có thật trong văn bản");
            }
        }
        if real == 0 {
            return Err("chưa trích nguyên văn cụm nào trong văn bản");
        }
        if self.points.iter().any(|p| !grading::leaks_missing(&all, &[p])) {
            return Err("chưa nêu đủ các ý của đáp án đã duyệt");
        }
        let source = self.ask(&[], 0, None);
        if numbers(&all).any(|n| n.len() > 1 && !source.contains(n)) {
            return Err("có con số không có trong văn bản");
        }
        // Đáp án và chữ trích thì cách nào cũng phải nhắc, nên không tính là giống.
        let must: String = approved.iter().chain(self.evidence.iter().filter_map(|i| self.sentences.get(*i))).map(|s| format!("{}\n", s.text)).collect();
        if told.iter().any(|t| overlap(&all, t, &must) > 0.4) {
            return Err("còn giống một cách đã nói");
        }
        Ok(self.lines(&said))
    }

    /// Cắt thành từng lời vừa một bong bóng, mỗi lời kèm câu văn cô chỉ vào.
    pub fn lines(&self, said: &[String]) -> Vec<Loi> {
        said.iter()
            .flat_map(|s| parts(s))
            .enumerate()
            .map(|(k, loi)| {
                let cau = quoted(&loi, self.sentences, &self.evidence).or_else(|| self.evidence.get(k % self.evidence.len().max(1)).copied());
                Loi { loi, cau }
            })
            .collect()
    }
}

/// Các cụm trong ngoặc kép.
fn quotes(text: &str) -> impl Iterator<Item = &str> {
    text.split('“').skip(1).filter_map(|t| t.split_once('”').map(|(q, _)| q.trim())).filter(|q| !q.is_empty())
}

/// Cụm có thật trong bài, kể cả khi vắt qua hai, ba dòng thơ.
fn in_text(sentences: &[Sentence], quote: &str) -> bool {
    anchor_quote(sentences, quote).is_some()
        || (2..=3).any(|n| sentences.windows(n).any(|w| anchor_quote(&[Sentence { text: w.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join(" "), para: 0 }], quote).is_some()))
}

fn numbers(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_ascii_digit()).filter(|n| !n.is_empty())
}

/// Trích gọn một câu dài, dừng ở dấu phẩy hoặc hết từ.
fn short_quote(text: &str) -> String {
    let t = text.trim().trim_end_matches(['.', ',', ';', ':']);
    if t.chars().count() <= 90 {
        return t.replace(['“', '”'], "");
    }
    let cut: String = t.chars().take(90).collect();
    let end = cut.rfind([',', ';']).filter(|i| *i > 30).or_else(|| cut.rfind(' ')).unwrap_or(cut.len());
    cut[..end].replace(['“', '”'], "")
}

/// Phần cụm ba tiếng của `a` đã có trong `b`, 0–1, không kể những cụm có trong `must`.
fn overlap(a: &str, b: &str, must: &str) -> f64 {
    let grams = |t: &str| {
        let w: Vec<String> = t.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect();
        w.windows(3).map(|g| g.join(" ")).collect::<std::collections::HashSet<_>>()
    };
    let (must, b) = (grams(must), grams(b));
    let own: Vec<String> = grams(a).into_iter().filter(|g| !must.contains(g)).collect();
    if own.is_empty() { 0.0 } else { own.iter().filter(|g| b.contains(*g)).count() as f64 / own.len() as f64 }
}

/// Số đếm của một lời trong kho.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stat {
    pub so: i16,
    pub hien: i32,
    pub chua_hieu: i32,
}

impl Stat {
    /// Phần em nghe xong không bấm "Chưa hiểu". Cộng sẵn hai lượt tốt trong ba, để lời mới có cơ hội mà không vượt lời đã
    /// chứng tỏ là dễ hiểu.
    fn rate(&self) -> f64 {
        f64::from(self.hien - self.chua_hieu + 2) / f64::from(self.hien + 3)
    }

    /// Bình phương để lời tốt ra trước rõ rệt; không bao giờ bằng 0.
    pub fn weight(&self) -> f64 {
        self.rate().powi(2)
    }

    /// Đã thử đủ nhiều mà phần lớn vẫn chưa hiểu: không tính vào trần của kho, để còn chỗ sinh lời tốt hơn.
    pub fn is_poor(&self) -> bool {
        self.hien >= 10 && self.chua_hieu * 10 >= self.hien * 6
    }
}

/// Chọn ngẫu nhiên có trọng số.
pub fn choose(pool: &[Stat], rng: &mut impl Rng) -> Option<i16> {
    let total: f64 = pool.iter().map(Stat::weight).sum();
    let mut at = rng.gen::<f64>() * total;
    for s in pool {
        at -= s.weight();
        if at <= 0.0 {
            return Some(s.so);
        }
    }
    pool.last().map(|s| s.so)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::split_sentences;
    use rand::SeedableRng;
    use serde_json::json;

    fn point(y: &str, k: &str, goi_y: &str) -> RubricPoint {
        serde_json::from_value(json!({ "y": y, "tu_khoa": [k], "goi_y": goi_y })).unwrap()
    }

    fn facts(sentences: &[Sentence]) -> Facts<'_> {
        Facts { sentences, is_poem: false, prompt: "Vì sao Lan gấp áo thật phẳng?", points: vec![point("Trân trọng tình mẹ", "trân trọng", "Lan vừa hiểu ra điều gì về mẹ?")], explanation: Some("Lan hiểu mẹ đã nhường hơi ấm."), evidence: vec![1] }
    }

    fn passage() -> Vec<Sentence> {
        split_sentences("Mẹ gỡ áo của mẹ. Cô bé lấy chiếc áo len trong cặp ra, gấp lại thật phẳng.", false)
    }

    #[test]
    fn loi_goc_thu_hai_di_tu_cau_hoi_toi_bai_roi_moi_ra_y() {
        let p = passage();
        let s = facts(&p).second().unwrap();
        assert_eq!(s.iter().map(|l| l.loi.as_str()).collect::<Vec<_>>(), ["Em thử tự hỏi: Lan vừa hiểu ra điều gì về mẹ?", "Trong bài viết: “Cô bé lấy chiếc áo len trong cặp ra, gấp lại thật phẳng”.", "Vậy em cần nêu: Trân trọng tình mẹ"]);
        assert!(s.iter().all(|l| l.cau == Some(1)));
        assert!(Facts { points: vec![point("ý", "k", "")], ..facts(&p) }.second().is_none());
    }

    #[test]
    fn loi_mo_hinh_phai_co_trich_that_du_y_va_khac_cach_cu() {
        let p = passage();
        let f = facts(&p);
        let reply = |l: &[&str]| json!({ "loi": l }).to_string();
        let good = ["Em thử hình dung mình là Lan lúc ấy.", "Lan “gấp lại thật phẳng”, như ta cất một món quà quý.", "Vậy Lan trân trọng chiếc áo và tình mẹ."];
        let ok = f.check(&reply(&good), &["Lời cũ nói chuyện khác.".into()]).unwrap();
        assert_eq!(ok[1].cau, Some(1));
        for (bad, why) in [
            (vec!["Lan “ôm mẹ khóc”.", "Lan trân trọng áo."], "không có thật"),
            (vec!["Lan gấp áo rất cẩn thận.", "Lan trân trọng áo."], "nguyên văn"),
            (vec!["Lan “gấp lại thật phẳng”.", "Lan rất vui."], "đủ các ý"),
            (vec!["Truyện viết năm 1985, Lan “gấp lại thật phẳng”.", "Lan trân trọng áo."], "con số"),
            (vec!["Một lời thôi."], "quá ngắn"),
        ] {
            let e = f.check(&reply(&bad), &[]).unwrap_err();
            assert!(e.contains(why), "{e}");
        }
        assert!(f.check(&reply(&good), &[good.join(" ")]).unwrap_err().contains("giống"));
        assert!(f.check("không phải JSON", &[]).is_err());
        assert!(f.ask(&["Cách một.".into()], 0, None).contains("NHỮNG CÁCH ĐÃ NÓI:\n1. Cách một."));
    }

    #[test]
    fn loi_it_bi_chua_hieu_thi_ra_nhieu_hon_nhung_khong_loi_nao_mat_han() {
        let s = |so, hien, chua_hieu| Stat { so, hien, chua_hieu };
        let pool = [s(0, 100, 10), s(1, 100, 80), s(2, 0, 0)];
        let mut rng = rand::rngs::StdRng::seed_from_u64(7);
        let mut n = [0; 3];
        for _ in 0..3000 {
            n[choose(&pool, &mut rng).unwrap() as usize] += 1;
        }
        assert!(n[0] > n[2] && n[2] > n[1] && n[1] > 0, "{n:?}");
        assert!(choose(&[], &mut rng).is_none());
        assert!(s(2, 10, 6).is_poor() && !s(2, 9, 9).is_poor() && !s(2, 100, 30).is_poor());
    }
}
