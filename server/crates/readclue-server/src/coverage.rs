//! Báo cáo độ phủ kho cho `seed --check`: số văn bản theo thể loại × lớp (không tính bài trong
//! SGK), số câu đã duyệt (theo bản ghi duyệt trong tệp) và số câu xếp mức ở từng mức 1–10.
//! Cảnh báo khi chưa đạt mục tiêu demo; cảnh báo không làm lệnh thất bại.

use std::collections::BTreeMap;
use std::fmt::Write;

use crate::content::{SeedPassage, GENRES};

pub const TARGET_PASSAGES: usize = 60;
pub const TARGET_PER_GENRE: usize = 15;
pub const TARGET_APPROVED: usize = 300;
/// Số câu xếp mức tối thiểu ở mỗi mức 2–9.
pub const TARGET_PLACEMENT: usize = 3;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Coverage {
    /// (thể loại, lớp) → số văn bản, không tính bài trong SGK.
    pub cells: BTreeMap<(String, i16), usize>,
    pub passages: usize,
    pub textbook: usize,
    pub questions: usize,
    pub approved: usize,
    /// Chỉ số 1–10: số câu tự luận nhận biết/thông hiểu đã duyệt của văn bản ở mức đó.
    pub placement: [usize; 11],
}

impl Coverage {
    /// Thêm một văn bản kèm mức độ khó đã tính.
    pub fn add(&mut self, p: &SeedPassage, level: u8) {
        self.questions += p.questions.len();
        let approved = p.questions.iter().filter(|q| q.review.is_some());
        self.approved += approved.clone().count();
        self.placement[level.clamp(1, 10) as usize] +=
            approved.filter(|q| q.kind == "short" && (q.skill == "nhan_biet" || q.skill == "thong_hieu")).count();
        if p.in_textbook {
            self.textbook += 1;
        } else {
            self.passages += 1;
            *self.cells.entry((p.genre.clone(), p.grade)).or_default() += 1;
        }
    }

    pub fn genre_total(&self, genre: &str) -> usize {
        self.cells.iter().filter(|((g, _), _)| g == genre).map(|(_, n)| n).sum()
    }

    pub fn warnings(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.passages < TARGET_PASSAGES {
            out.push(format!("kho có {}/{TARGET_PASSAGES} văn bản (không tính {} bài trong SGK)", self.passages, self.textbook));
        }
        for g in GENRES {
            let n = self.genre_total(g);
            if n < TARGET_PER_GENRE {
                out.push(format!("{}: {n}/{TARGET_PER_GENRE} văn bản", genre_name(g)));
            }
        }
        if self.approved < TARGET_APPROVED {
            out.push(format!("{}/{TARGET_APPROVED} câu đã duyệt", self.approved));
        }
        for (level, &n) in self.placement.iter().enumerate().take(10).skip(2) {
            if n < TARGET_PLACEMENT {
                out.push(format!("mức {level}: {n}/{TARGET_PLACEMENT} câu xếp mức"));
            }
        }
        out
    }

    pub fn render(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(s, "\nĐộ phủ kho (không tính {} bài trong SGK):", self.textbook);
        let _ = writeln!(s, "{:<12}{:>6}{:>6}{:>6}{:>6}{:>7}", "Thể loại", "lớp 6", "lớp 7", "lớp 8", "lớp 9", "Tổng");
        for g in GENRES {
            let _ = write!(s, "{:<12}", genre_name(g));
            for grade in 6..=9 {
                let _ = write!(s, "{:>6}", self.cells.get(&(g.to_string(), grade)).copied().unwrap_or(0));
            }
            let _ = writeln!(s, "{:>7}", self.genre_total(g));
        }
        let _ = write!(s, "{:<12}", "Tổng");
        for grade in 6..=9 {
            let n: usize = self.cells.iter().filter(|((_, gr), _)| *gr == grade).map(|(_, n)| n).sum();
            let _ = write!(s, "{n:>6}");
        }
        let _ = writeln!(s, "{:>7}", self.passages);
        let _ = writeln!(s, "Câu hỏi trong tệp: {}; đã duyệt (có bản ghi duyệt): {}/{TARGET_APPROVED}", self.questions, self.approved);
        let levels: Vec<String> = (1..=10).map(|l| format!("{l}:{}", self.placement[l])).collect();
        let _ = writeln!(s, "Câu xếp mức (tự luận NB/TH đã duyệt) theo mức: {}", levels.join("  "));
        let warnings = self.warnings();
        if warnings.is_empty() {
            let _ = writeln!(s, "Đạt mục tiêu kho.");
        } else {
            let _ = writeln!(s, "Cảnh báo (chưa đạt mục tiêu, không phải lỗi):");
            for w in warnings {
                let _ = writeln!(s, "  - {w}");
            }
        }
        s
    }
}

pub fn genre_name(genre: &str) -> &str {
    match genre {
        "tho" => "Thơ",
        "truyen" => "Truyện",
        "nghi_luan" => "Nghị luận",
        "thong_tin" => "Thông tin",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::SeedQuestion;
    use crate::text::features;
    use serde_json::json;

    fn passage(genre: &str, grade: i16, in_textbook: bool, placement_questions: usize) -> SeedPassage {
        let q: SeedQuestion = serde_json::from_value(json!({
            "kind": "short", "skill": "nhan_biet", "prompt": "P?", "rubric": [{ "y": "Ý", "tu_khoa": ["a"], "goi_y": "?" }],
            "review": {"by": "reviewer:1234abcd", "at": "2026-12-20T08:00:00Z"}
        }))
        .unwrap();
        SeedPassage {
            slug: "x".into(), title: "X".into(), author: None, source: None, license: "original".into(), license_note: None,
            editor: None,
            genre: genre.into(), grade, in_textbook, body: "Câu.".into(), questions: vec![q; placement_questions],
        }
    }

    #[test]
    fn thieu_cau_xep_muc_o_muc_8() {
        let mut c = Coverage::default();
        c.add(&passage("tho", 9, false, 2), 8);
        c.add(&passage("tho", 6, false, 3), 2);
        assert!(c.warnings().contains(&"mức 8: 2/3 câu xếp mức".to_string()), "{:?}", c.warnings());
        assert!(!c.warnings().iter().any(|w| w.starts_with("mức 2:")));
        assert!(c.render().contains("mức 8: 2/3 câu xếp mức"));
    }

    #[test]
    fn bai_trong_sgk_khong_duoc_tinh() {
        let mut c = Coverage::default();
        for i in 0..61 {
            c.add(&passage(GENRES[i % 4], 6 + (i % 4) as i16, i < 2, 0), 5);
        }
        assert_eq!(c.passages, 59);
        assert!(c.warnings().contains(&"kho có 59/60 văn bản (không tính 2 bài trong SGK)".to_string()), "{:?}", c.warnings());
    }

    #[test]
    fn bang_the_loai_lop_khop_voi_kho_that() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/seed");
        let mut c = Coverage::default();
        let mut expected: BTreeMap<(String, i16), usize> = BTreeMap::new();
        // Đếm theo tệp thật trong content/seed: bài trong SGK không tính vào bảng độ phủ.
        let (mut counted, mut textbook, mut questions, mut approved, mut tho) = (0, 0, 0, 0, 0);
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let p: SeedPassage = serde_json::from_str(&std::fs::read_to_string(entry.path()).unwrap()).unwrap();
            questions += p.questions.len();
            approved += p.questions.iter().filter(|q| q.review.is_some()).count();
            if p.in_textbook {
                textbook += 1;
            } else {
                *expected.entry((p.genre.clone(), p.grade)).or_default() += 1;
                counted += 1;
                tho += usize::from(p.genre == "tho");
            }
            c.add(&p, features(&p.body, p.genre == "tho").level);
        }
        assert!(counted >= 9, "kho mẫu có ít nhất 9 văn bản ngoài SGK");
        assert_eq!((c.passages, c.textbook, c.questions, c.approved), (counted, textbook, questions, approved));
        assert_eq!(c.cells, expected);
        assert_eq!(c.genre_total("tho"), tho);
        let table = c.render();
        assert!(table.lines().any(|l| l.starts_with("Tổng") && l.trim_end().ends_with(&format!(" {counted}"))), "{table}");
    }
}
