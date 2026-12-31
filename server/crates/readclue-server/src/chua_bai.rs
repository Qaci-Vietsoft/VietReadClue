//! Lời cô chữa một câu đã chốt: chỉ từng câu căn cứ trong bài, rồi đọc đáp án và lời giải đã duyệt.
//!
//! Không gọi mô hình. Lời ghép từ kho nên web hiện chữ và máy đọc đọc đúng cùng một bản.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::revision::TrangThai;
use crate::text::{anchor_quote, split_sentences, Sentence};

/// Một lời ngắn vừa một bong bóng, kèm câu trong bài mà cô chỉ vào lúc nói.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loi {
    pub loi: String,
    pub cau: Option<usize>,
}

/// Dài hơn mức này (ký tự) thì chia thành hai lời.
const MAX: usize = 110;
/// Ngắn hơn mức này thì đi liền lời sau.
const SHORT: usize = 25;
/// Chỉ riêng từng câu tối đa chừng này câu; nhiều hơn thì em nhìn vòng khoanh.
const POINTS: usize = 4;

fn halve(s: &str, out: &mut Vec<String>) {
    let n = s.chars().count();
    // Chỗ ngắt gần giữa nhất, không ngắt trong ngoặc kép.
    let (mut inside, mut best) = (false, None::<(usize, usize)>);
    for (k, (at, c)) in s.char_indices().enumerate() {
        match c {
            '“' => inside = true,
            '”' => inside = false,
            ',' | ';' | ':' if !inside && s[at + 1..].starts_with(' ') => {
                let far = k.abs_diff(n / 2);
                if best.is_none_or(|(d, _)| far < d) {
                    best = Some((far, at + 1));
                }
            }
            _ => {}
        }
    }
    match best.filter(|(far, _)| n > MAX && *far < n / 3) {
        Some((_, at)) => {
            halve(s[..at].trim(), out);
            halve(s[at..].trim(), out);
        }
        None => out.push(s.to_string()),
    }
}

/// Chia một đoạn văn thành các lời ngắn, giữ nguyên chữ.
pub(crate) fn parts(text: &str) -> Vec<String> {
    let mut cut = Vec::new();
    for s in split_sentences(text, false) {
        halve(&s.text, &mut cut);
    }
    let mut out: Vec<String> = Vec::new();
    for s in cut {
        match out.last_mut() {
            Some(last) if last.chars().count() < SHORT && last.chars().count() + s.chars().count() <= MAX => {
                last.push(' ');
                last.push_str(&s);
            }
            _ => out.push(s),
        }
    }
    out
}

/// Câu trong bài mà lời đang trích trong ngoặc kép; ưu tiên câu căn cứ khi chữ trích có ở nhiều câu.
pub(crate) fn quoted(loi: &str, sentences: &[Sentence], evidence: &[usize]) -> Option<usize> {
    let quote = loi.split_once('“')?.1.split_once('”')?.0;
    let one = |i: usize| sentences.get(i).is_some_and(|s| anchor_quote(std::slice::from_ref(s), quote).is_some());
    evidence.iter().copied().find(|i| one(*i)).or_else(|| (quote.split_whitespace().count() > 1).then(|| anchor_quote(sentences, quote).map(|a| a.i)).flatten())
}

/// Vài cách khen, để nhiều câu đúng liền nhau không nghe y hệt.
const PRAISE: [&str; 3] = ["Câu này em làm đúng rồi!", "Đúng rồi, em đọc kỹ lắm!", "Chính xác, giỏi lắm!"];
const PRAISE_FIXED: [&str; 2] = ["Em tự sửa được rồi, giỏi lắm!", "Lần này em làm đúng rồi, giỏi lắm!"];

/// Câu dẫn trước lời giải đầu tiên em nghe.
pub(crate) fn opening(t: TrangThai) -> &'static str {
    match t {
        TrangThai::DaSua => "Lần này vẫn còn thiếu ý. Mình xem lại nhé.",
        TrangThai::BoSua => "Mình cùng xem đáp án nhé.",
        TrangThai::Chot | TrangThai::ChoSua => "Mình cùng xem lời giải nhé.",
    }
}

/// Lời chữa câu ở trạng thái `t`. Câu em đã làm đúng thì cô chỉ khen một lời, không giảng lại. Câu còn được sửa thì không
/// có lời nào, để không lộ đáp án.
pub fn script(t: TrangThai, full: bool, is_poem: bool, sentences: &[Sentence], evidence: &[usize], points: &[String], explanation: Option<&str>) -> Vec<Loi> {
    // Chọn theo nội dung câu: lúc trả chữ và lúc đọc thành tiếng phải ra cùng một lời.
    let pick = evidence.iter().sum::<usize>() + explanation.map_or(0, |e| e.chars().count());
    let praise = |loi: &str| vec![Loi { loi: loi.into(), cau: None }];
    let opening = match t {
        TrangThai::ChoSua => return Vec::new(),
        TrangThai::DaSua if full => return praise(PRAISE_FIXED[pick % PRAISE_FIXED.len()]),
        TrangThai::Chot if full => return praise(PRAISE[pick % PRAISE.len()]),
        TrangThai::DaSua | TrangThai::BoSua | TrangThai::Chot => opening(t),
    };
    // Đi theo thứ tự đọc, dù kho ghi căn cứ theo thứ tự khác.
    let mut evidence = evidence.to_vec();
    evidence.sort_unstable();
    evidence.dedup();
    let unit = if is_poem { "dòng" } else { "câu" };
    let mut out = vec![Loi { loi: opening.into(), cau: None }];
    for (k, i) in evidence.iter().take(POINTS).enumerate() {
        let loi = match k {
            0 => format!("Em nhìn {unit} này, căn cứ nằm ở đây."),
            1 => format!("Cả {unit} này nữa."),
            _ => format!("Và {unit} này."),
        };
        out.push(Loi { loi, cau: Some(*i) });
    }
    let mut said = Vec::new();
    // Câu không có lượt sửa thì chỉ giảng vì sao, không đọc danh sách ý.
    if t != TrangThai::Chot {
        match points {
            [] => {}
            [one] => said.extend(parts(&format!("Câu trả lời cần nêu: {one}"))),
            many => {
                said.push(format!("Câu trả lời cần đủ {} ý.", many.len()));
                for (k, y) in many.iter().enumerate() {
                    said.extend(parts(&format!("Ý {}: {y}", k + 1)));
                }
            }
        }
    }
    said.extend(explanation.map(parts).unwrap_or_default());
    // Lời nào trích câu nào thì chỉ câu đó; không trích thì cô đi qua lại giữa các câu căn cứ.
    for (k, loi) in said.into_iter().enumerate() {
        let cau = quoted(&loi, sentences, &evidence).or_else(|| evidence.get(k % evidence.len().max(1)).copied());
        out.push(Loi { loi, cau });
    }
    out
}

/// Lời cô lúc em còn được sửa: mở đầu và ba bậc gợi ý. Web ghép chữ từ chính tệp này (`web/src/chuaBai.ts`).
static HINT_LINES: LazyLock<Vec<String>> = LazyLock::new(|| {
    fn walk(v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::String(s) => out.push(s.clone()),
            serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            serde_json::Value::Object(o) => o.values().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(&serde_json::from_str(include_str!("loi_goi_y.json")).expect("loi_goi_y.json hợp lệ"), &mut out);
    out
});

/// `loi` có đúng là `mau` đã điền chỗ trống không. Mỗi chỗ trống chỉ nhận vài từ định sẵn hoặc số có một, hai chữ số.
fn fits(mau: &str, loi: &str) -> bool {
    let Some((before, rest)) = mau.split_once('{') else { return mau == loi };
    let Some(loi) = loi.strip_prefix(before) else { return false };
    let Some((slot, after)) = rest.split_once('}') else { return false };
    let words: &[&str] = match slot {
        "cô" => &["cô", "thầy"],
        "Cô" => &["Cô", "Thầy"],
        "phan" => &["đoạn", "khổ"],
        "dong" => &["câu", "dòng"],
        _ => {
            let n = loi.bytes().take_while(u8::is_ascii_digit).count();
            return (1..=2).contains(&n) && fits(after, &loi[n..]);
        }
    };
    words.iter().any(|w| loi.strip_prefix(w).is_some_and(|l| fits(after, l)))
}

/// Máy đọc có được đọc `loi` do trình duyệt gửi lên cho câu còn chờ sửa không: chỉ lời soạn sẵn, hoặc một phần gợi ý
/// `goi_y` của chính câu đó. Chữ khác thì không, để không ai mượn giọng cô nói điều tuỳ ý.
pub fn may_say(loi: &str, goi_y: &[String]) -> bool {
    loi.chars().count() > 3 && (HINT_LINES.iter().any(|m| fits(m, loi)) || goi_y.iter().any(|g| g.contains(loi)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poem() -> Vec<Sentence> {
        split_sentences("Công cha như núi ngất trời\nNghĩa mẹ như nước ở ngoài biển Đông\nNúi cao biển rộng mênh mông\nCù lao chín chữ ghi lòng con ơi", true)
    }

    #[test]
    fn cau_con_duoc_sua_thi_khong_noi_gi() {
        assert!(script(TrangThai::ChoSua, false, true, &poem(), &[0, 1], &["so sánh".into()], Some("Lời giải.")).is_empty());
    }

    #[test]
    fn chi_tung_dong_roi_doc_dap_an() {
        let s = script(TrangThai::BoSua, false, true, &poem(), &[0, 1], &["Công cha được so sánh với núi".into()], Some("Tác giả so sánh “nghĩa mẹ” với nước biển Đông để nói tình mẹ mênh mông."));
        assert_eq!(s[1], Loi { loi: "Em nhìn dòng này, căn cứ nằm ở đây.".into(), cau: Some(0) });
        assert_eq!(s[2], Loi { loi: "Cả dòng này nữa.".into(), cau: Some(1) });
        assert_eq!(s[3].loi, "Câu trả lời cần nêu: Công cha được so sánh với núi");
        // Lời trích “nghĩa mẹ” thì cô chỉ đúng dòng có chữ đó.
        assert_eq!(s.last().unwrap().cau, Some(1));
    }

    #[test]
    fn cau_dung_thi_chi_khen_mot_loi() {
        for (t, khen) in [(TrangThai::Chot, &PRAISE[..]), (TrangThai::DaSua, &PRAISE_FIXED[..])] {
            for giai in [None, Some("Vì bài nói vậy."), Some("Vì bài nói rõ ở dòng đầu.")] {
                let s = script(t, true, false, &poem(), &[0, 1], &["ý một".into()], giai);
                assert!(matches!(&s[..], [Loi { loi, cau: None }] if khen.contains(&loi.as_str())), "{s:?}");
            }
        }
        // Chưa đúng hẳn thì vẫn chữa đủ.
        assert!(script(TrangThai::DaSua, false, false, &poem(), &[0], &["ý một".into()], Some("Vì bài nói vậy.")).len() > 2);
    }

    #[test]
    fn loi_dai_duoc_chia_nho_va_giu_nguyen_chu() {
        let long = "Hai dòng thơ dùng phép so sánh, đặt công cha bên núi cao và nghĩa mẹ bên nước biển Đông, là những thứ lớn lao không đo đếm được, nên người đọc thấy ơn cha mẹ rất lớn.";
        let p = parts(long);
        assert!(p.len() > 1 && p.iter().all(|x| x.chars().count() <= MAX + 20), "{p:?}");
        assert_eq!(p.join(" "), long);
    }

    #[test]
    fn chi_doc_loi_soan_san_hoac_goi_y_cua_cau() {
        let goi_y = ["Người kể có mặt trong truyện không? Em tìm từ xưng hô.".to_string()];
        for loi in ["Cô khoanh đoạn 2 trong bài rồi.", "Thầy khoanh khổ 11 trong bài rồi.", "Em nêu được 1 trong 3 ý rồi.", "Cả dòng này nữa.", "Người kể có mặt trong truyện không?"] {
            assert!(may_say(loi, &goi_y), "{loi}");
        }
        for loi in ["Cô khoanh đoạn 123 trong bài rồi.", "Cô khoanh nhà 2 trong bài rồi.", "Cả dòng này nữa. Thêm chữ lạ.", "chữ em tự gửi", "từ", ""] {
            assert!(!may_say(loi, &goi_y), "{loi}");
        }
        assert!(HINT_LINES.iter().any(|m| m == "Em thử thêm một dẫn chứng từ văn bản."), "gợi ý chung của hints.rs");
    }
}
