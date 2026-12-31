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

/// Lời mở đầu của văn bản: câu đầu của văn xuôi, hoặc hai dòng đầu của thơ ngăn bằng ` / `.
pub fn opening(body: &str, is_poem: bool) -> Option<String> {
    let lines: Vec<String> = split_sentences(body, is_poem).into_iter().take(if is_poem { 2 } else { 1 }).map(|s| s.text).collect();
    (!lines.is_empty()).then(|| lines.join(" / "))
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

/// Một cụm học sinh tô: số câu, vị trí ký tự `[start, end)` trong câu đó và trích dẫn.
///
/// `start`/`end` đếm theo ký tự Unicode (code point) của `sentences[i].text` (NFC, đúng như
/// API trả). Vị trí chỉ là gợi ý; máy chủ luôn kiểm lại bằng trích dẫn (xem [`resolve_span`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpanAnchor {
    pub i: usize,
    pub start: usize,
    pub end: usize,
    pub quote: String,
}

/// Quy một cụm tô về (các) câu chứa nó. Trả về các cụm đã chuẩn hoá: mỗi cụm nằm trọn trong
/// một câu, có vị trí đúng và trích dẫn lấy lại từ văn bản (có dấu). Danh sách rỗng nghĩa là
/// trích dẫn không có trong bài: cụm bị bỏ qua, không tính là căn cứ.
///
/// Thứ tự thử:
/// 1. `i` hợp lệ và đoạn `[start, end)` của câu `i` khớp trích dẫn (đã bỏ dấu, chữ thường,
///    bỏ dấu câu) thì giữ nguyên.
/// 2. Không thì tìm trích dẫn trong cả bài (cũng so sánh đã bỏ dấu), chọn chỗ xuất hiện có
///    câu đầu gần `i` nhất. Trích dẫn vắt qua nhiều câu được tách theo ranh giới câu.
pub fn resolve_span(sentences: &[Sentence], span: &SpanAnchor) -> Vec<SpanAnchor> {
    let needle: Vec<char> = squash(&span.quote).chars().collect();
    if needle.is_empty() {
        return Vec::new();
    }
    if let Some(s) = sentences.get(span.i) {
        let chars: Vec<char> = s.text.chars().collect();
        if span.start < span.end && span.end <= chars.len() {
            let piece: String = chars[span.start..span.end].iter().collect();
            if squash(&piece).chars().eq(needle.iter().copied()) {
                return vec![SpanAnchor { i: span.i, start: span.start, end: span.end, quote: piece }];
            }
        }
    }

    let index = FoldIndex::new(sentences);
    let best = index
        .find_all(&needle)
        .into_iter()
        .map(|range| index.split_by_sentence(sentences, range))
        .filter(|parts| !parts.is_empty())
        .min_by_key(|parts| parts[0].i.abs_diff(span.i));
    best.unwrap_or_default()
}

/// Dạng đối chiếu của cả bài (như [`squash`], các câu nối bằng một khoảng trắng), kèm vị trí
/// gốc của từng ký tự: `(câu, ký tự bắt đầu, ký tự kết thúc)` trong câu; khoảng trắng nối là
/// `None`. Nhờ đó một chỗ khớp trên dạng đối chiếu quy ngược được về vị trí trong từng câu.
struct FoldIndex {
    text: Vec<char>,
    origin: Vec<Option<(usize, usize, usize)>>,
}

impl FoldIndex {
    fn new(sentences: &[Sentence]) -> Self {
        let mut text = Vec::new();
        let mut origin: Vec<Option<(usize, usize, usize)>> = Vec::new();
        for (si, s) in sentences.iter().enumerate() {
            let mut gap = true;
            for (ci, c) in s.text.chars().enumerate() {
                let folded = vn_text::fold_diacritics(c.encode_utf8(&mut [0; 4]));
                match folded.chars().next() {
                    // Dấu kết hợp đứng riêng (văn bản chưa dựng NFC): thuộc về chữ đứng trước.
                    None => {
                        if let Some(Some(last)) = origin.last_mut().filter(|_| !gap) {
                            last.2 = ci + 1;
                        }
                    }
                    Some(f) if f.is_alphanumeric() => {
                        if gap && !text.is_empty() {
                            text.push(' ');
                            origin.push(None);
                        }
                        gap = false;
                        text.push(f);
                        origin.push(Some((si, ci, ci + 1)));
                    }
                    Some(_) => gap = true,
                }
            }
        }
        Self { text, origin }
    }

    /// Mọi chỗ xuất hiện của `needle` (khoảng chỉ số trong `text`).
    fn find_all(&self, needle: &[char]) -> Vec<std::ops::Range<usize>> {
        if needle.len() > self.text.len() {
            return Vec::new();
        }
        (0..=self.text.len() - needle.len())
            .filter(|&k| self.text[k..k + needle.len()] == *needle)
            .map(|k| k..k + needle.len())
            .collect()
    }

    fn split_by_sentence(&self, sentences: &[Sentence], range: std::ops::Range<usize>) -> Vec<SpanAnchor> {
        let mut parts: Vec<SpanAnchor> = Vec::new();
        for &(si, start, end) in self.origin[range].iter().flatten() {
            match parts.last_mut() {
                Some(last) if last.i == si => last.end = end,
                _ => parts.push(SpanAnchor { i: si, start, end, quote: String::new() }),
            }
        }
        for part in &mut parts {
            part.quote = sentences[part.i].text.chars().skip(part.start).take(part.end - part.start).collect();
        }
        parts
    }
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
    fn loi_mo_dau_mot_cau_van_hoac_hai_dong_tho() {
        assert_eq!(opening("\nTrời mưa. Em đi học!\nĐoạn hai.", false).as_deref(), Some("Trời mưa."));
        assert_eq!(opening("Ao thu lạnh lẽo nước trong veo,\nMột chiếc thuyền câu bé tẻo teo.\n\nSóng biếc", true).as_deref(), Some("Ao thu lạnh lẽo nước trong veo, / Một chiếc thuyền câu bé tẻo teo."));
        assert_eq!(opening("Một dòng", true).as_deref(), Some("Một dòng"));
        assert_eq!(opening(" \n", false), None);
    }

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

    fn span(i: usize, start: usize, end: usize, quote: &str) -> SpanAnchor {
        SpanAnchor { i, start, end, quote: quote.into() }
    }

    const BANH_TROI: &str = "Thân em vừa trắng lại vừa tròn,\nBảy nổi ba chìm với nước non.\nRắn nát mặc dầu tay kẻ nặn,\nMà em vẫn giữ tấm lòng son.";

    #[test]
    fn cum_khong_dau_quy_ve_cau_chua_no() {
        let s = split_sentences("Áo thu lạnh lẽo.", false);
        let got = resolve_span(&s, &span(0, 0, 0, "ao thu lanh leo"));
        assert_eq!(got, [span(0, 0, 15, "Áo thu lạnh lẽo")]);
    }

    #[test]
    fn vi_tri_dung_thi_giu_nguyen() {
        let s = split_sentences(BANH_TROI, true);
        // "tấm lòng son" ở ký tự 14..26 của "Mà em vẫn giữ tấm lòng son."
        let got = resolve_span(&s, &span(3, 14, 26, "tấm lòng son"));
        assert_eq!(got, [span(3, 14, 26, "tấm lòng son")]);
    }

    #[test]
    fn vi_tri_lech_thi_tin_trich_dan() {
        let s = split_sentences(BANH_TROI, true);
        // Ghi câu 2 (chỉ số 2) nhưng trích dẫn nằm ở câu chỉ số 3.
        let got = resolve_span(&s, &span(2, 0, 5, "tam long son"));
        assert_eq!(got, [span(3, 14, 26, "tấm lòng son")]);
    }

    #[test]
    fn cum_vat_hai_cau_tach_theo_ranh_gioi_cau() {
        let s = split_sentences(BANH_TROI, true);
        let got = resolve_span(&s, &span(1, 21, 21, "nước non. Rắn nát"));
        assert_eq!(got, [span(1, 20, 28, "nước non"), span(2, 0, 7, "Rắn nát")]);
    }

    #[test]
    fn trich_dan_khong_co_trong_bai_thi_bo() {
        let s = split_sentences(BANH_TROI, true);
        assert!(resolve_span(&s, &span(3, 0, 5, "lòng vàng")).is_empty());
        assert!(resolve_span(&s, &span(3, 0, 5, " ,. ")).is_empty());
    }

    #[test]
    fn chon_cho_xuat_hien_gan_vi_tri_nhat() {
        let s = split_sentences("Em đi học. Mẹ đi chợ. Em đi chơi.", false);
        assert_eq!(resolve_span(&s, &span(2, 0, 0, "em di"))[0].i, 2);
        assert_eq!(resolve_span(&s, &span(0, 0, 0, "em di"))[0].i, 0);
    }

    #[test]
    fn cau_nfd_van_khop_va_giu_dau_ket_hop() {
        // Câu chưa dựng NFC: "lòng" viết thành "lo" + dấu huyền rời + "ng".
        let s = vec![Sentence { text: "tấm lo\u{300}ng son".into(), para: 0 }];
        let got = resolve_span(&s, &span(0, 0, 0, "long"));
        assert_eq!(got, [span(0, 4, 9, "lo\u{300}ng")]);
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
