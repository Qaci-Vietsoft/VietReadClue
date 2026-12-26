//! Lưu tạm kết quả chấm bằng mô hình trong bộ nhớ (change `add-rubric-item-grading`, design D6).
//!
//! Nộp lại đúng bài cũ cho cùng câu hỏi thì dùng lại kết quả, không gọi mô hình, không tốn lượt
//! của trần ngày. Khoá gồm mã câu hỏi, băm rubric, băm lời câu hỏi, tên mô hình và bài làm đã
//! chuẩn hoá, nên sửa rubric hay đổi mô hình thì chấm lại. Chỉ lưu kết quả `cach_cham = model`.
//!
//! Không ghi bền: bài làm của học sinh tự luyện không được nằm lại trên máy chủ, nên đây chỉ là
//! một bảng LRU trong bộ nhớ (5.000 mục, hạn 24 giờ), mất khi khởi động lại.

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::grading::{rubric_sha, GradedBy, ItemGrade, RubricPoint};

pub const CAPACITY: usize = 5_000;
pub const TTL: Duration = Duration::from_secs(24 * 60 * 60);

pub type CacheKey = [u8; 32];

pub struct GradeCache {
    model: String,
    capacity: usize,
    ttl: Duration,
    inner: Mutex<Lru>,
}

struct Entry {
    grade: ItemGrade,
    stored: Instant,
    /// Lần dùng gần nhất, để bỏ các mục cũ trong hàng đợi.
    tick: u64,
}

#[derive(Default)]
struct Lru {
    map: HashMap<CacheKey, Entry>,
    /// Thứ tự dùng: đầu hàng là mục lâu chưa dùng nhất. Một khoá có thể nằm nhiều lần; chỉ lần có
    /// `tick` khớp với mục trong `map` là còn hiệu lực.
    order: VecDeque<(CacheKey, u64)>,
    tick: u64,
}

impl Lru {
    fn touch(&mut self, key: CacheKey) -> u64 {
        self.tick += 1;
        self.order.push_back((key, self.tick));
        // Hàng đợi chỉ dài quá nhiều khi một số khoá được dùng lại liên tục: dọn các lần cũ.
        if self.order.len() > 4 * self.map.len().max(16) {
            let map = &self.map;
            self.order.retain(|(k, t)| map.get(k).is_some_and(|e| e.tick == *t));
        }
        self.tick
    }
}

/// Bài làm sau NFC, gộp khoảng trắng, cắt đầu cuối.
fn normalize_answer(answer: &str) -> String {
    vn_text::to_nfc(answer).split_whitespace().collect::<Vec<_>>().join(" ")
}

impl GradeCache {
    pub fn new(model: &str) -> Self {
        Self::with_limits(model, CAPACITY, TTL)
    }

    pub fn with_limits(model: &str, capacity: usize, ttl: Duration) -> Self {
        Self { model: model.to_string(), capacity: capacity.max(1), ttl, inner: Mutex::new(Lru::default()) }
    }

    /// Khoá D6: SHA-256 trên các phần, mỗi phần kèm độ dài để không ghép nhầm.
    pub fn key(&self, question_id: Uuid, question_prompt: &str, rubric: &[RubricPoint], answer: &str) -> CacheKey {
        let mut h = Sha256::new();
        let prompt_hash = Sha256::digest(question_prompt.as_bytes());
        for part in [
            question_id.as_bytes().as_slice(),
            rubric_sha(rubric).as_bytes(),
            prompt_hash.as_slice(),
            self.model.as_bytes(),
            normalize_answer(answer).as_bytes(),
        ] {
            h.update((part.len() as u64).to_le_bytes());
            h.update(part);
        }
        h.finalize().into()
    }

    pub fn get(&self, key: &CacheKey, now: Instant) -> Option<ItemGrade> {
        let mut lru = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let fresh = lru.map.get(key).map(|e| now.saturating_duration_since(e.stored) < self.ttl)?;
        if !fresh {
            lru.map.remove(key);
            return None;
        }
        let tick = lru.touch(*key);
        let entry = lru.map.get_mut(key)?;
        entry.tick = tick;
        Some(entry.grade.clone())
    }

    /// Lưu kết quả chấm bằng mô hình. Kết quả từ khoá hay dự phòng không được lưu.
    pub fn put(&self, key: CacheKey, grade: &ItemGrade, now: Instant) {
        if grade.cach_cham != GradedBy::Model || grade.du_phong.is_some() {
            return;
        }
        let mut lru = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let tick = lru.touch(key);
        lru.map.insert(key, Entry { grade: grade.clone(), stored: now, tick });
        while lru.map.len() > self.capacity {
            let Some((old, t)) = lru.order.pop_front() else { break };
            if lru.map.get(&old).is_some_and(|e| e.tick == t) {
                lru.map.remove(&old);
            }
        }
    }

    pub fn len(&self) -> usize {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grading::{merge_model, rule_items};

    fn rubric() -> Vec<RubricPoint> {
        vec![RubricPoint { y: "Mùa thu".into(), tu_khoa: vec!["mùa thu".into()], goi_y: "Mùa nào?".into(), trong_so: 1.0, so_can: None }]
    }

    fn model_grade(answer: &str) -> ItemGrade {
        merge_model(answer, &rubric(), r#"{"y": [{"dat": true, "trich": "mùa thu"}], "nhan_xet": "Tốt.", "goi_y": ""}"#).unwrap()
    }

    #[test]
    fn khoa_doi_khi_rubric_cau_hoi_mo_hinh_hay_bai_lam_doi() {
        let c = GradeCache::new("gemini");
        let q = Uuid::new_v4();
        let base = c.key(q, "Câu hỏi?", &rubric(), "Đó là mùa thu");
        assert_eq!(base, c.key(q, "Câu hỏi?", &rubric(), "  Đó   là\nmùa thu "), "gộp khoảng trắng");
        assert_eq!(base, c.key(q, "Câu hỏi?", &rubric(), "Đo\u{301} là mùa thu"), "NFC");
        let mut sua = rubric();
        sua[0].tu_khoa.push("trời thu".into());
        assert_ne!(base, c.key(q, "Câu hỏi?", &sua, "Đó là mùa thu"), "sửa rubric");
        assert_ne!(base, c.key(q, "Câu hỏi khác?", &rubric(), "Đó là mùa thu"));
        assert_ne!(base, c.key(Uuid::new_v4(), "Câu hỏi?", &rubric(), "Đó là mùa thu"));
        assert_ne!(base, c.key(q, "Câu hỏi?", &rubric(), "Đó là mùa thu."));
        assert_ne!(base, GradeCache::new("gemma").key(q, "Câu hỏi?", &rubric(), "Đó là mùa thu"), "đổi mô hình");
    }

    #[test]
    fn chi_luu_ket_qua_mo_hinh_va_het_han() {
        let c = GradeCache::new("m");
        let t = Instant::now();
        let k = c.key(Uuid::new_v4(), "?", &rubric(), "mùa thu");
        c.put(k, &rule_items("mùa thu", &rubric()), t);
        assert!(c.get(&k, t).is_none(), "không lưu kết quả từ khoá");
        let g = model_grade("mùa thu");
        c.put(k, &g, t);
        assert_eq!(c.get(&k, t + Duration::from_secs(3600)), Some(g));
        assert!(c.get(&k, t + TTL).is_none(), "hết hạn 24 giờ");
        assert!(c.is_empty());
    }

    #[test]
    fn bo_muc_lau_chua_dung_nhat() {
        let c = GradeCache::with_limits("m", 3, TTL);
        let t = Instant::now();
        let keys: Vec<CacheKey> = (0..4).map(|n| c.key(Uuid::new_v4(), "?", &rubric(), &format!("bài {n}"))).collect();
        let g = model_grade("mùa thu");
        for k in &keys[..3] {
            c.put(*k, &g, t);
        }
        assert!(c.get(&keys[0], t).is_some(), "dùng lại khoá 0");
        c.put(keys[3], &g, t);
        assert_eq!(c.len(), 3);
        assert!(c.get(&keys[1], t).is_none(), "khoá 1 lâu chưa dùng nhất bị bỏ");
        assert!(c.get(&keys[0], t).is_some());
        assert!(c.get(&keys[3], t).is_some());
        // Dùng lại liên tục không làm hàng đợi phình mãi.
        for _ in 0..1_000 {
            c.get(&keys[0], t);
        }
        assert!(c.inner.lock().unwrap().order.len() <= 4 * 16 + 1);
    }
}
