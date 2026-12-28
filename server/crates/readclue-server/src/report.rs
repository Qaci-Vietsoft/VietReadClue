//! Tính báo cáo tuần cho phụ huynh (T30, change `add-parent-report`). Hàm thuần: nhận các câu em đã
//! làm trong tuần và đề thi thử gần nhất, trả nội dung báo cáo. Câu chữ dựng theo mẫu cố định
//! (phụ lục C của `docs/use-cases.md`), không gọi mô hình, không hiện từ khoá hay đáp án.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use uuid::Uuid;

/// Ô kỹ năng × thể loại cần ít nhất chừng này câu trong tuần mới được nhận xét.
pub const MIN_OBS: usize = 3;
pub const NOT_ENOUGH: &str = "chưa đủ bài để nhận xét";
pub const DISCLAIMER: &str = "Điểm ước tính trên bài đã làm, không dự báo điểm thi thật.";

/// Một ý rubric của câu trả lời ngắn, phán định đã tính phần giáo viên sửa.
#[derive(Debug, Clone)]
pub struct ItemObs {
    pub first: bool,
    pub revised: Option<bool>,
    pub hint: String,
}

/// Một câu em đã làm trong tuần, xếp từ cũ đến mới.
#[derive(Debug, Clone)]
pub struct Obs {
    pub skill: String,
    pub genre: String,
    /// Điểm lần đầu 0–1.
    pub first: f64,
    /// Rỗng với câu trắc nghiệm.
    pub items: Vec<ItemObs>,
}

/// Đề thi thử nộp muộn nhất trong tuần; điểm theo thang của đề.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExamPart {
    pub mau: String,
    pub lan_dau: f64,
    pub sau_sua: Option<f64>,
    pub thang: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkillPart {
    pub skill: String,
    pub genre: String,
    pub so_cau: usize,
    /// Ô toàn câu trắc nghiệm thì đếm câu sai thay cho câu thiếu ý.
    pub trac_nghiem: bool,
    pub thieu: usize,
    pub tu_bo_sung: usize,
    pub vi_du: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NextTask {
    pub passage_id: Option<Uuid>,
    pub title: Option<String>,
    /// Bài lấy từ bài thầy cô đã giao mà em chưa làm.
    pub da_giao: bool,
    pub thao_tac: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub biet_danh: String,
    pub lop: String,
    /// "05/01" và "11/01".
    pub tu: String,
    pub den: String,
    pub tong_cau: usize,
    pub diem: Option<ExamPart>,
    pub ky_nang: Option<SkillPart>,
    pub viec: NextTask,
}

pub fn skill_name(s: &str) -> &str {
    match s {
        "nhan_biet" => "nhận biết",
        "thong_hieu" => "thông hiểu",
        _ => "vận dụng",
    }
}

pub fn genre_name(g: &str) -> &str {
    match g {
        "tho" => "thơ",
        "truyen" => "truyện",
        "nghi_luan" => "văn nghị luận",
        _ => "văn bản thông tin",
    }
}

/// Thao tác đọc gắn với kỹ năng cần luyện.
pub fn reading_move(skill: &str) -> &'static str {
    match skill {
        "nhan_biet" => "đọc lại đoạn có chi tiết và gạch chân trước khi trả lời",
        "thong_hieu" => "gạch chân câu làm bằng chứng trước khi trả lời",
        _ => "viết đủ 5–7 dòng, nêu ý kiến rồi lý do",
    }
}

/// 2.5 → "2,5"; tối đa hai chữ số, bỏ số 0 thừa.
pub fn points(x: f64) -> String {
    let s = format!("{:.2}", (x * 100.0).round() / 100.0);
    s.trim_end_matches('0').trim_end_matches('.').replace('.', ",")
}

/// Ô yếu nhất: điểm lần đầu trung bình thấp nhất trong các ô đủ [`MIN_OBS`] câu; hoà thì ô nhiều câu
/// hơn, rồi vận dụng → thông hiểu → nhận biết.
pub fn weakest(obs: &[Obs]) -> Option<SkillPart> {
    let mut cells: Vec<(&str, &str, Vec<&Obs>)> = Vec::new();
    for o in obs {
        match cells.iter_mut().find(|c| c.0 == o.skill && c.1 == o.genre) {
            Some(c) => c.2.push(o),
            None => cells.push((&o.skill, &o.genre, vec![o])),
        }
    }
    let rank = |s: &str| ["van_dung", "thong_hieu", "nhan_biet"].iter().position(|x| *x == s);
    let avg = |c: &[&Obs]| c.iter().map(|o| o.first).sum::<f64>() / c.len() as f64;
    let (skill, genre, list) = cells
        .into_iter()
        .filter(|c| c.2.len() >= MIN_OBS)
        .min_by(|a, b| avg(&a.2).total_cmp(&avg(&b.2)).then(b.2.len().cmp(&a.2.len())).then(rank(a.0).cmp(&rank(b.0))).then(a.1.cmp(b.1)))?;
    let short: Vec<&&Obs> = list.iter().filter(|o| !o.items.is_empty()).collect();
    if short.is_empty() {
        let wrong = list.iter().filter(|o| o.first < 0.5).count();
        return Some(SkillPart { skill: skill.into(), genre: genre.into(), so_cau: list.len(), trac_nghiem: true, thieu: wrong, tu_bo_sung: 0, vi_du: None });
    }
    let missing: Vec<&&&Obs> = short.iter().filter(|o| o.items.iter().any(|i| !i.first)).collect();
    Some(SkillPart {
        skill: skill.into(),
        genre: genre.into(),
        so_cau: list.len(),
        trac_nghiem: false,
        thieu: missing.len(),
        tu_bo_sung: missing.iter().filter(|o| o.items.iter().any(|i| !i.first && i.revised == Some(true))).count(),
        vi_du: missing.iter().rev().flat_map(|o| &o.items).find(|i| !i.first && !i.hint.trim().is_empty()).map(|i| i.hint.trim().to_string()),
    })
}

impl Report {
    /// Câu "Điểm đề thử".
    pub fn score_text(&self) -> String {
        match &self.diem {
            None => format!("Điểm đề thử: {NOT_ENOUGH}."),
            Some(d) => {
                let after = d.sau_sua.map(|s| format!(" Sau khi sửa: {}/{}.", points(s), points(d.thang))).unwrap_or_default();
                format!("Tuần này con đạt {}/{} ở lần làm đầu đề thử {}.{after} {DISCLAIMER}", points(d.lan_dau), points(d.thang), d.mau)
            }
        }
    }

    pub fn skill_text(&self) -> String {
        let Some(k) = &self.ky_nang else { return format!("Kỹ năng cần luyện: {NOT_ENOUGH}.") };
        let head = format!("Kỹ năng con cần luyện nhất là {} trong {}. Trong {} câu thuộc nhóm này, ", skill_name(&k.skill), genre_name(&k.genre), k.so_cau);
        if k.trac_nghiem {
            return format!("{head}con sai {} câu.", k.thieu);
        }
        if k.thieu == 0 {
            return format!("{head}con đều nêu đủ ý.");
        }
        let fixed = if k.tu_bo_sung > 0 { format!(" Sau gợi ý, con tự bổ sung đúng {} câu.", k.tu_bo_sung) } else { String::new() };
        let example = k.vi_du.as_ref().map(|v| format!(" Gợi ý con từng nhận: “{v}”")).unwrap_or_default();
        format!("{head}con còn thiếu ý ở {} câu.{fixed}{example}", k.thieu)
    }

    pub fn next_text(&self) -> String {
        let how = self.viec.thao_tac.as_ref().map(|t| format!(" và {t}")).unwrap_or_default();
        match &self.viec.title {
            Some(t) => format!("Tuần tới, con làm bài “{t}”{}{how}.", if self.viec.da_giao { " thầy cô đã giao" } else { "" }),
            None => format!("Tuần tới, con làm bài thầy cô giao{how}."),
        }
    }

    /// Văn bản thuần để chép vào Zalo hay email.
    pub fn text(&self) -> String {
        format!(
            "Báo cáo đọc hiểu của {} · lớp {} · tuần {}–{}\n\n{}\n\n{}\n\n{}\n\nSố câu quan sát trong tuần: {}.",
            self.biet_danh, self.lop, self.tu, self.den, self.score_text(), self.skill_text(), self.next_text(), self.tong_cau
        )
    }

    /// Băm các số liệu nguồn (điểm, kỹ năng, số câu), không gồm việc tuần tới.
    pub fn source_hash(&self) -> String {
        let v: Value = serde_json::json!([self.tong_cau, self.diem, self.ky_nang]);
        hex::encode(Sha256::digest(v.to_string().as_bytes()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn short(skill: &str, genre: &str, items: &[(bool, Option<bool>, &str)]) -> Obs {
        let n = items.iter().filter(|i| i.0).count() as f64 / items.len() as f64;
        Obs { skill: skill.into(), genre: genre.into(), first: n, items: items.iter().map(|(f, r, h)| ItemObs { first: *f, revised: *r, hint: h.to_string() }).collect() }
    }
    fn mcq(skill: &str, first: f64) -> Obs {
        Obs { skill: skill.into(), genre: "tho".into(), first, items: vec![] }
    }
    fn report(diem: Option<ExamPart>, obs: &[Obs]) -> Report {
        let ky_nang = weakest(obs);
        let thao_tac = ky_nang.as_ref().map(|k| reading_move(&k.skill).to_string());
        Report {
            biet_danh: "Mây".into(), lop: "9A".into(), tu: "04/01".into(), den: "10/01".into(), tong_cau: obs.len(), diem, ky_nang,
            viec: NextTask { passage_id: None, title: Some("Vì sao nên đọc".into()), da_giao: true, thao_tac },
        }
    }

    #[test]
    fn ky_nang_yeu_theo_mau_va_van_ban_day_du() {
        let obs = [
            short("thong_hieu", "nghi_luan", &[(true, None, "a"), (true, None, "b")]),
            short("thong_hieu", "nghi_luan", &[(true, None, "a"), (false, Some(true), "Tác giả đưa ví dụ nào?")]),
            short("thong_hieu", "nghi_luan", &[(true, None, "a"), (false, None, "Đọc lại câu hai.")]),
            mcq("nhan_biet", 0.0),
        ];
        let r = report(Some(ExamPart { mau: "Hà Nội".into(), lan_dau: 2.5, sau_sua: Some(3.0), thang: 4.0 }), &obs);
        assert_eq!(
            r.text(),
            "Báo cáo đọc hiểu của Mây · lớp 9A · tuần 04/01–10/01\n\n\
             Tuần này con đạt 2,5/4 ở lần làm đầu đề thử Hà Nội. Sau khi sửa: 3/4. Điểm ước tính trên bài đã làm, không dự báo điểm thi thật.\n\n\
             Kỹ năng con cần luyện nhất là thông hiểu trong văn nghị luận. Trong 3 câu thuộc nhóm này, con còn thiếu ý ở 2 câu. Sau gợi ý, con tự bổ sung đúng 1 câu. Gợi ý con từng nhận: “Đọc lại câu hai.”\n\n\
             Tuần tới, con làm bài “Vì sao nên đọc” thầy cô đã giao và gạch chân câu làm bằng chứng trước khi trả lời.\n\n\
             Số câu quan sát trong tuần: 4."
        );
    }

    #[test]
    fn thieu_du_lieu_thi_noi_ro() {
        let r = report(None, &[]);
        assert_eq!(r.score_text(), "Điểm đề thử: chưa đủ bài để nhận xét.");
        assert_eq!(r.skill_text(), "Kỹ năng cần luyện: chưa đủ bài để nhận xét.");
        assert!(r.text().ends_with("Số câu quan sát trong tuần: 0."));
        assert!(weakest(&[mcq("nhan_biet", 0.0), mcq("nhan_biet", 0.0)]).is_none(), "2 câu chưa đủ");
    }

    #[test]
    fn hoa_thi_uu_tien_nhieu_cau_roi_ky_nang_kho_hon() {
        let mut obs = vec![mcq("nhan_biet", 0.0); 3];
        obs.extend(vec![mcq("van_dung", 0.0); 3]);
        assert_eq!(weakest(&obs).unwrap().skill, "van_dung");
        obs.push(mcq("nhan_biet", 0.0));
        let w = weakest(&obs).unwrap();
        assert_eq!((w.skill.as_str(), w.trac_nghiem, w.thieu), ("nhan_biet", true, 4));
    }

    #[test]
    fn diem_theo_thang_cua_de() {
        assert_eq!([points(2.5), points(3.0), points(0.67), points(0.0), points(10.0)], ["2,5", "3", "0,67", "0", "10"]);
        let r = report(Some(ExamPart { mau: "Thanh Hoá".into(), lan_dau: 1.5, sau_sua: None, thang: 3.0 }), &[]);
        assert!(r.score_text().contains("1,5/3") && !r.score_text().contains("Sau khi sửa"));
    }

    #[test]
    fn bam_doi_khi_so_lieu_doi_khong_doi_theo_viec_tuan_toi() {
        let mut r = report(None, &[]);
        let h = r.source_hash();
        r.viec.title = Some("Bài khác".into());
        assert_eq!(r.source_hash(), h);
        r.tong_cau = 1;
        assert_ne!(r.source_hash(), h);
    }
}
