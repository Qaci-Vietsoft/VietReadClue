//! Chấm bài: trắc nghiệm, trả lời ngắn theo rubric, và kiểm câu căn cứ học sinh tô.
//!
//! Hai lớp chấm trả lời ngắn:
//! 1. **Theo từ khoá rubric** (luôn chạy, không cần mạng): mỗi ý trong rubric có danh sách
//!    từ khoá thay thế nhau; khớp sau khi bỏ dấu để học sinh gõ không dấu vẫn được nhận.
//! 2. **Theo mô hình** (khi có cấu hình): mô hình chấm theo rubric, chấp nhận diễn đạt khác.
//!    Lời gọi đi qua `llm-gateway`, nên câu trả lời của học sinh được che định danh trước.
//!
//! Góp ý luôn **gợi mở** (lấy từ `goi_y` của ý còn thiếu), không đưa đáp án mẫu
//! (ý tưởng phản hồi theo lỗi sai của Oppia).

use serde::{Deserialize, Serialize};

use crate::text::syllables;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RubricPoint {
    /// Ý cần có (chỉ giáo viên thấy).
    pub y: String,
    /// Từ khoá thay thế nhau: khớp một trong số này là đạt ý.
    #[serde(default)]
    pub tu_khoa: Vec<String>,
    /// Gợi ý cho học sinh khi thiếu ý này. Không được chứa đáp án.
    #[serde(default)]
    pub goi_y: String,
    #[serde(default = "one")]
    pub trong_so: f32,
}

fn one() -> f32 {
    1.0
}

/// Ngưỡng coi là đạt cho trả lời ngắn.
pub const PASS: f32 = 0.6;

#[derive(Debug, Clone, PartialEq)]
pub struct RuleGrade {
    pub score: f32,
    pub matched: Vec<bool>,
}

/// Chấm theo từ khoá. Khớp theo dãy âm tiết đã bỏ dấu, nên "lanh leo" khớp "lạnh lẽo" và
/// "thu" không khớp nhầm vào "thuyền".
pub fn rule_grade(answer: &str, rubric: &[RubricPoint]) -> RuleGrade {
    let words = syllables(answer);
    let matched: Vec<bool> = rubric
        .iter()
        .map(|point| point.tu_khoa.iter().any(|k| contains_seq(&words, &syllables(k))))
        .collect();
    let total: f32 = rubric.iter().map(|p| p.trong_so).sum();
    let got: f32 = rubric.iter().zip(&matched).filter(|(_, m)| **m).map(|(p, _)| p.trong_so).sum();
    let score = if total > 0.0 { got / total } else { 0.0 };
    RuleGrade { score, matched }
}

pub(crate) fn contains_seq(hay: &[String], needle: &[String]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

/// Góp ý gợi mở cho các ý còn thiếu (tối đa hai, để không dồn dập).
pub fn hints_for_missing(rubric: &[RubricPoint], matched: &[bool]) -> Vec<String> {
    rubric
        .iter()
        .zip(matched)
        .filter(|(_, m)| !**m)
        .map(|(p, _)| p.goi_y.clone())
        .take(2)
        .collect()
}

/// Kết quả chấm của mô hình, đọc từ JSON nó trả về.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ModelGrade {
    pub diem: f32,
    #[serde(default)]
    pub nhan_xet: String,
    #[serde(default)]
    pub goi_y: String,
}

/// Lấy đối tượng JSON đầu tiên trong câu trả lời của mô hình (mô hình nhỏ hay thêm chữ thừa
/// hoặc rào ```json). Điểm ngoài 0–1 bị coi là hỏng.
pub fn parse_model_grade(reply: &str) -> Option<ModelGrade> {
    let start = reply.find('{')?;
    let end = reply.rfind('}')?;
    let grade: ModelGrade = serde_json::from_str(reply.get(start..=end)?).ok()?;
    (0.0..=1.0).contains(&grade.diem).then_some(grade)
}

/// Lời nhắc gửi mô hình chấm. Không kèm đáp án mẫu: chỉ rubric.
pub fn grade_prompt(body: &str, question: &str, rubric: &[RubricPoint], answer: &str) -> String {
    let points: Vec<String> = rubric.iter().map(|p| format!("- {}", p.y)).collect();
    format!(
        "VĂN BẢN:\n{body}\n\nCÂU HỎI: {question}\n\nRUBRIC (các ý cần có):\n{}\n\nTRẢ LỜI CỦA HỌC SINH:\n{answer}",
        points.join("\n")
    )
}

/// Câu căn cứ học sinh tô có trúng ít nhất một câu căn cứ mong đợi không.
/// `None` khi câu hỏi không gắn căn cứ hoặc học sinh không tô gì.
pub fn evidence_ok(selected: &[usize], expected: &[usize]) -> Option<bool> {
    if expected.is_empty() || selected.is_empty() {
        return None;
    }
    Some(selected.iter().any(|s| expected.contains(s)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rubric() -> Vec<RubricPoint> {
        vec![
            RubricPoint { y: "Mùa thu".into(), tu_khoa: vec!["mùa thu".into(), "trời thu".into()], goi_y: "Cảnh trong bài thuộc mùa nào?".into(), trong_so: 1.0 },
            RubricPoint { y: "Tĩnh lặng".into(), tu_khoa: vec!["tĩnh lặng".into(), "yên tĩnh".into(), "vắng".into()], goi_y: "Âm thanh trong bài thế nào?".into(), trong_so: 1.0 },
        ]
    }

    #[test]
    fn khop_khong_dau_va_khong_khop_nham_am_tiet() {
        let g = rule_grade("Canh mua thu rat yen tinh", &rubric());
        assert_eq!(g.matched, vec![true, true]);
        assert_eq!(g.score, 1.0);
        let g = rule_grade("Con thuyền nhỏ", &rubric());
        assert_eq!(g.score, 0.0, "'thuyền' không được khớp 'thu'");
    }

    #[test]
    fn goi_y_chi_cho_y_con_thieu() {
        let r = rubric();
        let g = rule_grade("Đó là mùa thu.", &r);
        assert_eq!(hints_for_missing(&r, &g.matched), vec!["Âm thanh trong bài thế nào?".to_string()]);
    }

    #[test]
    fn doc_json_cua_mo_hinh_ke_ca_khi_co_chu_thua() {
        let g = parse_model_grade("```json\n{\"diem\": 0.75, \"nhan_xet\": \"Tốt\", \"goi_y\": \"Thêm dẫn chứng\"}\n```").unwrap();
        assert_eq!(g.diem, 0.75);
        assert!(parse_model_grade("{\"diem\": 7}").is_none());
        assert!(parse_model_grade("không có json").is_none());
    }

    #[test]
    fn kiem_can_cu() {
        assert_eq!(evidence_ok(&[2, 5], &[5]), Some(true));
        assert_eq!(evidence_ok(&[1], &[5]), Some(false));
        assert_eq!(evidence_ok(&[], &[5]), None);
    }
}
