//! Bộ kiểm phong cách ra đề (change `add-exam-style`): đề tự soạn phải theo đúng khung của đề thật
//! và không quá dễ. Chạy trong `seed` (kể cả `--check`, nên CI chặn) và sau khi `draft-content
//! --exam` soạn xong.
//!
//! Chỉ áp cho mẫu có khai dạng câu (`cau[].dang`). Cấu trúc (đủ câu, đúng mức, đúng loại) và neo
//! căn cứ do [`crate::exam::ExamFile::check`] kiểm.
//!
//! Hai dấu hiệu "quá dễ" đo được bằng máy:
//! - câu thông hiểu, vận dụng mà **chép lại văn bản đã được quá nửa số điểm**: hướng dẫn chấm đang
//!   hỏi điều có sẵn trong bài, là câu nhận biết đội lốt;
//! - câu thông hiểu hỏi chung chung, không chỉ vào khổ, dòng, hình ảnh hay chi tiết nào.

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
            let length = prompt.windows(2).any(|w| w[0].chars().all(|c| c.is_ascii_digit()) && ["dong", "cau"].contains(&w[1].as_str()));
            if !length {
                out.push("câu vận dụng phải ghi độ dài đoạn viết (ví dụ \"5–7 dòng\")".into());
            }
        }
        _ => {}
    }
    out.extend(rubric_problems(&part.muc, &q.question.prompt, rubric, body));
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
                  "rubric": [{ "y": "Mẹ nhường phần che chở cho con", "tu_khoa": ["nhường", "che chở", "hi sinh"], "goi_y": "Áo chỉ có một, mẹ dành cho ai?" }] },
                { "so": 3, "id": "25db27cb-2ad5-485d-9d07-c716adc43b3a", "dang": "cam_xuc_thai_do", "kind": "short", "skill": "van_dung",
                  "prompt": "Viết đoạn văn 5–7 câu nêu cảm xúc của em về bài thơ.",
                  "rubric": [{ "y": "Nêu cảm xúc", "tu_khoa": ["xúc động", "thương"], "goi_y": "Bài thơ khiến em thấy thế nào?" }] }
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
        let e = loi(|v| v["cau"][1]["rubric"][0]["tu_khoa"] = json!(["trùm con", "nhường"]));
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
    fn mau_khong_khai_dang_thi_khong_kiem() {
        let mut t = khung();
        t.cau.iter_mut().for_each(|c| c.dang.clear());
        assert!(problems(&t, &de(|v| v["cau"][1]["prompt"] = json!("Gì?"))).is_empty());
    }
}
