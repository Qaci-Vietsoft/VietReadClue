//! Tách văn bản thành câu (đơn vị để học sinh tô căn cứ) và tính độ khó.
//!
//! Căn cứ được neo theo **số thứ tự câu + trích dẫn** (ý tưởng TextPositionSelector +
//! TextQuoteSelector của Hypothesis): nếu văn bản được sửa và số thứ tự lệch, trích dẫn vẫn
//! tìm lại được câu đúng.

use std::collections::HashSet;
use std::ops::Range;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

/// Một câu (văn xuôi) hoặc một dòng (thơ) của văn bản.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Sentence {
    pub text: String,
    /// Đoạn (văn xuôi) hoặc khổ (thơ) chứa câu này, để giao diện xuống dòng đúng chỗ.
    pub para: usize,
}

/// Tách văn bản. Thơ: mỗi dòng là một đơn vị, khổ ngăn bằng dòng trống. Văn xuôi: mỗi đoạn
/// (ngăn bằng xuống dòng) tách tiếp theo dấu kết câu `.`, `!`, `?`, `…`, giữ dấu ngoặc kép
/// đóng đi liền với câu.
pub fn split_sentences(body: &str, is_poem: bool) -> Vec<Sentence> {
    let body = vn_text::to_nfc(body);
    let mut out = Vec::new();
    let mut para = 0;
    let mut blank_run = true;
    for line in body.lines() {
        let line = line.trim();
        if line.is_empty() {
            if !blank_run {
                para += 1;
            }
            blank_run = true;
            continue;
        }
        if !is_poem && !blank_run {
            // Văn xuôi: mỗi dòng là một đoạn.
            para += 1;
        }
        blank_run = false;
        if is_poem {
            out.push(Sentence { text: line.to_string(), para });
        } else {
            for piece in split_prose_line(line) {
                out.push(Sentence { text: piece, para });
            }
        }
    }
    out
}

fn split_prose_line(line: &str) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
        if matches!(chars[i], '.' | '!' | '?' | '…') {
            let mut end = i + 1;
            while end < chars.len() && matches!(chars[end], '.' | '!' | '?' | '…' | '"' | '”' | '’' | ')' | '»') {
                end += 1;
            }
            // Chỉ cắt khi sau dấu là khoảng trắng rồi tới chữ hoa / ngoặc mở / gạch đầu dòng,
            // hoặc hết dòng. Tránh cắt "TP.HCM", "3.5".
            let at_end = end >= chars.len();
            let next_starts_sentence = end < chars.len()
                && chars[end].is_whitespace()
                && chars[end..]
                    .iter()
                    .find(|c| !c.is_whitespace())
                    .is_some_and(|c| c.is_uppercase() || matches!(c, '"' | '“' | '‘' | '(' | '-' | '–' | '«') || c.is_numeric());
            if at_end || next_starts_sentence {
                let piece: String = chars[start..end].iter().collect();
                let piece = piece.trim().to_string();
                if !piece.is_empty() {
                    out.push(piece);
                }
                start = end;
            }
            i = end;
        } else {
            i += 1;
        }
    }
    let rest: String = chars[start..].iter().collect();
    let rest = rest.trim();
    if !rest.is_empty() {
        out.push(rest.to_string());
    }
    out
}

/// Một mỏ neo căn cứ: số thứ tự câu và trích dẫn để neo lại.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Anchor {
    pub i: usize,
    pub quote: String,
}

/// Tìm câu chứa `quote` (so sánh đã bỏ dấu, không phân biệt hoa thường, bỏ dấu câu).
pub fn anchor_quote(sentences: &[Sentence], quote: &str) -> Option<Anchor> {
    let needle = squash(quote);
    if needle.is_empty() {
        return None;
    }
    sentences
        .iter()
        .position(|s| squash(&s.text).contains(&needle))
        .map(|i| Anchor { i, quote: quote.to_string() })
}

/// Neo lại: nếu câu ở `anchor.i` vẫn chứa trích dẫn thì giữ, không thì tìm lại theo trích dẫn.
pub fn reanchor(sentences: &[Sentence], anchor: &Anchor) -> Option<usize> {
    let needle = squash(&anchor.quote);
    if sentences.get(anchor.i).is_some_and(|s| squash(&s.text).contains(&needle)) {
        return Some(anchor.i);
    }
    anchor_quote(sentences, &anchor.quote).map(|a| a.i)
}

fn squash(text: &str) -> String {
    syllables(text).join(" ")
}

/// Âm tiết đã bỏ dấu, chữ thường.
pub fn syllables(text: &str) -> Vec<String> {
    syllable_spans(text).into_iter().map(|(word, _)| word).collect()
}

/// Như [`syllables`], kèm khoảng byte của từng âm tiết trong chính `text`, để sau khi khớp
/// trên dạng bỏ dấu còn cắt lại được đúng đoạn nguyên văn (ví dụ "yen tinh" học sinh gõ không
/// dấu). Dấu kết hợp rời (văn bản NFD) và ký tự vô hình thuộc về âm tiết đang dở.
pub fn syllable_spans(text: &str) -> Vec<(String, Range<usize>)> {
    let mut out = Vec::new();
    let mut current: Option<(String, Range<usize>)> = None;
    let mut buf = [0u8; 4];
    for (at, c) in text.char_indices() {
        let end = at + c.len_utf8();
        let folded = vn_text::fold_diacritics(c.encode_utf8(&mut buf));
        match folded.chars().next() {
            None => {
                if let Some((_, span)) = current.as_mut() {
                    span.end = end;
                }
            }
            Some(f) if f.is_alphanumeric() => match current.as_mut() {
                Some((word, span)) => {
                    word.push_str(&folded);
                    span.end = end;
                }
                None => current = Some((folded, at..end)),
            },
            Some(_) => out.extend(current.take()),
        }
    }
    out.extend(current);
    out
}

/// Đặc trưng văn bản dùng tính độ khó.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Features {
    pub syllables: usize,
    pub sentences: usize,
    pub avg_sentence_syllables: f32,
    /// Tỉ lệ âm tiết không nằm trong danh sách âm tiết thông dụng.
    pub rare_ratio: f32,
    pub level: u8,
}

/// Độ khó 1–10. Công thức tạm, **chưa hiệu chỉnh**: T04 sẽ khớp hệ số với ViMMRC 2.0
/// (bài và câu hỏi theo lớp). Ba thành phần: câu dài, từ ít gặp, văn bản dài; thơ cộng
/// thêm vì nghĩa hàm ẩn.
pub fn features(body: &str, is_poem: bool) -> Features {
    let sentences = split_sentences(body, is_poem);
    let words = syllables(body);
    let common = common_syllables();
    let rare = words.iter().filter(|w| !common.contains(w.as_str()) && !w.chars().all(char::is_numeric)).count();
    let n = words.len().max(1) as f32;
    let avg = words.len() as f32 / sentences.len().max(1) as f32;
    let rare_ratio = rare as f32 / n;
    // Thơ: dòng ngắn nhưng khó hơn văn xuôi cùng độ dài câu.
    let sentence_part = if is_poem { 2.0 } else { (avg - 10.0).max(0.0) * 0.12 };
    let raw = 1.0 + sentence_part + rare_ratio * 9.0 + (n / 150.0).log2().max(0.0) * 0.8;
    let level = raw.round().clamp(1.0, 10.0) as u8;
    Features {
        syllables: words.len(),
        sentences: sentences.len(),
        avg_sentence_syllables: (avg * 10.0).round() / 10.0,
        rare_ratio: (rare_ratio * 1000.0).round() / 1000.0,
        level,
    }
}

/// Khoảng 400 âm tiết thông dụng (đã bỏ dấu). Danh sách tạm để ước lượng "từ ít gặp";
/// thay bằng bảng tần suất từ kho văn bản lớn khi làm T04.
fn common_syllables() -> &'static HashSet<&'static str> {
    static SET: OnceLock<HashSet<&'static str>> = OnceLock::new();
    SET.get_or_init(|| {
        include_str!("common_syllables.txt")
            .split_whitespace()
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tach_van_xuoi_theo_dau_ket_cau() {
        let s = split_sentences("Trời mưa. Em đi học! Có vui không?\nĐoạn hai ở TP.HCM rất đông.", false);
        let texts: Vec<&str> = s.iter().map(|x| x.text.as_str()).collect();
        assert_eq!(texts, ["Trời mưa.", "Em đi học!", "Có vui không?", "Đoạn hai ở TP.HCM rất đông."]);
        assert_eq!(s[3].para, 1);
        assert_eq!(s[0].para, 0);
    }

    #[test]
    fn giu_ngoac_kep_dong_voi_cau() {
        let s = split_sentences("Mẹ bảo: \"Con đi đi.\" Rồi mẹ cười.", false);
        assert_eq!(s[0].text, "Mẹ bảo: \"Con đi đi.\"");
        assert_eq!(s[1].text, "Rồi mẹ cười.");
    }

    #[test]
    fn tho_moi_dong_mot_don_vi_kho_ngan_bang_dong_trong() {
        let s = split_sentences("Dòng một\nDòng hai\n\nDòng ba", true);
        assert_eq!(s.len(), 3);
        assert_eq!((s[1].para, s[2].para), (0, 1));
    }

    #[test]
    fn neo_lai_theo_trich_dan_khi_so_thu_tu_lech() {
        let s = split_sentences("Câu mở đầu mới. Ao thu lạnh lẽo. Cuối.", false);
        let anchor = Anchor { i: 0, quote: "ao thu lanh leo".into() };
        assert_eq!(reanchor(&s, &anchor), Some(1));
        assert!(anchor_quote(&s, "không có").is_none());
    }

    #[test]
    fn am_tiet_giu_vi_tri_trong_chuoi_goc() {
        let text = "Cảnh thu rat yen tinh.";
        let spans = syllable_spans(text);
        let words: Vec<&str> = spans.iter().map(|(w, _)| w.as_str()).collect();
        assert_eq!(words, ["canh", "thu", "rat", "yen", "tinh"]);
        assert_eq!(&text[spans[0].1.clone()], "Cảnh");
        assert_eq!(&text[spans[3].1.start..spans[4].1.end], "yen tinh");
        // Văn bản NFD: dấu rời vẫn nằm trong âm tiết, và kết quả khớp `syllables`.
        let nfd = "Ca\u{0309}nh thu";
        assert_eq!(&nfd[syllable_spans(nfd)[0].1.clone()], "Ca\u{0309}nh");
        assert_eq!(syllables(nfd), ["canh", "thu"]);
    }

    #[test]
    fn do_kho_tang_theo_cau_dai_va_tu_hiem() {
        let easy = features("Em đi học. Mẹ đi chợ. Bố đi làm. Nhà em có con mèo.", false);
        let hard = features("Tính khả dụng của hệ sinh thái rừng ngập mặn phụ thuộc vào biên độ triều, độ mặn và trầm tích phù sa bồi lắng liên tục qua nhiều thập kỷ, khiến công tác bảo tồn đòi hỏi phối hợp liên ngành.", false);
        assert!(easy.level < hard.level, "{easy:?} {hard:?}");
        assert!((1..=10).contains(&easy.level));
    }
}
