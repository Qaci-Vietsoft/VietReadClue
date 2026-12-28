//! Vòng sửa một lần (change `add-revise-loop`, design D3, D4).
//!
//! - Sau lần nộp đầu, mỗi câu ở một trong bốn trạng thái: chốt ngay, chờ sửa, đã sửa, bỏ sửa.
//! - Câu chờ sửa không kèm đáp án đúng, giải thích chung hay câu căn cứ đúng. Các phần này chỉ
//!   hiện khi câu đã chốt, đã sửa hoặc bỏ sửa.
//! - Điểm lần đầu bị khoá. Điểm sau sửa của bài lấy điểm lần sửa cho câu đã sửa, điểm lần đầu
//!   cho các câu còn lại.
//!
//! Phần quyết định là hàm thuần ([`initial_state`], [`disclosure`], [`finalize`]), nên test được
//! không cần cơ sở dữ liệu. Phần lưu cho bài giao ([`save_revision`], [`save_skip`]) dùng chung cho
//! bài luyện và đề thi thử (T31).

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::grading::PASS;
use crate::text::SpanAnchor;

/// Trạng thái của một câu trong lần làm. Trùng giá trị `t` trong mã lần làm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrangThai {
    /// Đúng hoặc đủ ý ngay lần đầu.
    Chot,
    /// Chưa đúng ở lần đầu, còn được sửa một lần hoặc bỏ sửa.
    ChoSua,
    /// Đã nộp lần sửa.
    DaSua,
    /// Đã bỏ sửa để xem đáp án.
    BoSua,
}

/// Loại câu hỏi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Mcq,
    Short,
}

impl Kind {
    pub fn from_db(kind: &str) -> Self {
        if kind == "mcq" {
            Kind::Mcq
        } else {
            Kind::Short
        }
    }
}

/// Sai số khi so điểm với 1 (điểm trả lời ngắn là thương hai số thực).
const EPS: f32 = 1e-6;

/// Trạng thái sau lần nộp đầu. Trắc nghiệm sai hoặc bỏ trống có điểm 0; trả lời ngắn chưa đủ
/// mọi ý có điểm dưới 1. Cả hai đều chờ sửa. Còn lại là chốt ngay.
pub fn initial_state(score: f32) -> TrangThai {
    if score >= 1.0 - EPS {
        TrangThai::Chot
    } else {
        TrangThai::ChoSua
    }
}

/// Câu có tính là đúng/đạt với điểm này không (trắc nghiệm: đúng; trả lời ngắn: từ 0,6).
pub fn is_correct(kind: Kind, score: f32) -> bool {
    match kind {
        Kind::Mcq => score >= 1.0 - EPS,
        Kind::Short => score >= PASS,
    }
}

/// Những phần được phép trả cho học sinh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Disclosure {
    pub correct_index: bool,
    pub explanation: bool,
    pub expected_evidence: bool,
}

/// Quy tắc hiện đáp án (design D3).
///
/// - Chờ sửa: không hiện gì trong ba phần.
/// - Chốt, đã sửa, bỏ sửa: trắc nghiệm hiện đủ. Trả lời ngắn hiện căn cứ đúng, còn giải thích
///   chung chỉ hiện khi điểm cao hơn trong hai lần đạt từ 0,6 (không đưa đáp án mẫu cho bài yếu).
pub fn disclosure(kind: Kind, t: TrangThai, first: f32, revised: Option<f32>) -> Disclosure {
    if t == TrangThai::ChoSua {
        return Disclosure { correct_index: false, explanation: false, expected_evidence: false };
    }
    match kind {
        Kind::Mcq => Disclosure { correct_index: true, explanation: true, expected_evidence: true },
        Kind::Short => {
            let best = revised.map_or(first, |r| r.max(first));
            Disclosure { correct_index: false, explanation: best >= PASS, expected_evidence: true }
        }
    }
}

/// Kết quả một câu để tổng kết.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outcome {
    pub kind: Kind,
    pub t: TrangThai,
    /// Điểm lần đầu (khoá).
    pub first: f32,
    /// Điểm lần sửa, chỉ có khi đã sửa.
    pub revised: Option<f32>,
}

/// Tổng kết cả bài.
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub disclosures: Vec<Disclosure>,
    pub score_lan_dau: f32,
    pub score_sau_sua: f32,
}

/// Tổng kết: phần được hiện của từng câu, điểm lần đầu và điểm sau sửa của bài (trung bình
/// theo câu; câu đã sửa lấy điểm lần sửa, câu khác lấy điểm lần đầu).
pub fn finalize(items: &[Outcome]) -> Summary {
    let mean = |values: Vec<f32>| if values.is_empty() { 0.0 } else { values.iter().sum::<f32>() / values.len() as f32 };
    Summary {
        disclosures: items.iter().map(|o| disclosure(o.kind, o.t, o.first, o.revised)).collect(),
        score_lan_dau: mean(items.iter().map(|o| o.first).collect()),
        score_sau_sua: mean(items.iter().map(|o| o.revised.unwrap_or(o.first)).collect()),
    }
}

// ---------- Lưu cho bài giao ----------

/// Bài làm và kết quả chấm của lần sửa một câu (cột `revised_*` của `submission_answers`).
#[derive(Debug, Clone)]
pub struct RevisionOutcome {
    pub choice: Option<i32>,
    pub text: Option<String>,
    /// Câu căn cứ sau khi quy cụm.
    pub evidence: Vec<usize>,
    pub highlights: Vec<SpanAnchor>,
    pub score: f32,
    pub evidence_ok: Option<bool>,
    /// Kết quả từng ý, cùng hình dạng `items` của T23. `None` với câu trắc nghiệm.
    pub items: Option<Value>,
    pub feedback: String,
    pub graded_by: String,
}

/// Ghi lần sửa của một câu. Trả `false` khi câu đã sửa hoặc đã bỏ sửa (không hàng nào được cập
/// nhật): người gọi trả 409. Điều kiện nằm trong câu `UPDATE`, nên hai yêu cầu đến cùng lúc chỉ
/// một yêu cầu thành công. Gọi [`refresh_revised_score`] trong cùng giao dịch sau đó.
pub async fn save_revision(tx: &mut PgConnection, submission_id: Uuid, question_id: Uuid, o: &RevisionOutcome) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "UPDATE submission_answers SET
            revised_choice = $3, revised_text = $4, revised_evidence = $5, revised_highlights = $6,
            revised_score = $7, revised_evidence_ok = $8, revised_items = $9, revised_feedback = $10,
            revised_graded_by = $11, revised_at = now()
         WHERE submission_id = $1 AND question_id = $2 AND revised_at IS NULL AND revision_skipped_at IS NULL",
    )
    .bind(submission_id)
    .bind(question_id)
    .bind(o.choice)
    .bind(&o.text)
    .bind(json!(o.evidence))
    .bind(json!(o.highlights))
    .bind(o.score)
    .bind(o.evidence_ok)
    .bind(&o.items)
    .bind(&o.feedback)
    .bind(&o.graded_by)
    .execute(&mut *tx)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Ghi bỏ sửa của một câu. Mọi cột `revised_*` giữ NULL. Trả `false` như [`save_revision`].
pub async fn save_skip(tx: &mut PgConnection, submission_id: Uuid, question_id: Uuid) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "UPDATE submission_answers SET revision_skipped_at = now()
         WHERE submission_id = $1 AND question_id = $2 AND revised_at IS NULL AND revision_skipped_at IS NULL",
    )
    .bind(submission_id)
    .bind(question_id)
    .execute(&mut *tx)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Tính lại điểm cả bài sau sửa (`submissions.revised_score`). Cột `score` (lần đầu) không đổi.
pub async fn refresh_revised_score(tx: &mut PgConnection, submission_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE submissions SET revised_score =
            (SELECT (sum(question_points(question_id) * coalesce(revised_score, score)) / nullif(sum(question_points(question_id)), 0))::real
               FROM submission_answers WHERE submission_id = $1)
         WHERE id = $1",
    )
    .bind(submission_id)
    .execute(&mut *tx)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Disclosure = Disclosure { correct_index: false, explanation: false, expected_evidence: false };

    // Scenario "Câu nào được sửa": trả lời ngắn 1/2 ý thì chờ sửa; trắc nghiệm đúng thì chốt ngay.
    #[test]
    fn cau_nao_duoc_sua() {
        assert_eq!(initial_state(0.5), TrangThai::ChoSua, "trả lời ngắn đạt 1 trong 2 ý");
        assert_eq!(initial_state(0.0), TrangThai::ChoSua, "trắc nghiệm sai hoặc bỏ trống");
        assert_eq!(initial_state(1.0), TrangThai::Chot, "trắc nghiệm đúng");
        assert_eq!(initial_state(2.0 / 3.0), TrangThai::ChoSua, "đạt 0,67 vẫn còn thiếu ý");
        let all: f32 = (0..3).map(|_| 1.0f32 / 3.0).sum::<f32>();
        assert_eq!(initial_state(all), TrangThai::Chot, "đủ ý dù cộng số thực bị lệch nhỏ");
    }

    // Scenario "Câu đúng ngay": chốt ngay và hiện đáp án cùng giải thích.
    #[test]
    fn cau_dung_ngay_hien_dap_an() {
        let d = disclosure(Kind::Mcq, TrangThai::Chot, 1.0, None);
        assert_eq!(d, Disclosure { correct_index: true, explanation: true, expected_evidence: true });
    }

    // Scenario "Dữ liệu câu chờ sửa" và "Sửa xong thì hiện đáp án".
    #[test]
    fn cau_cho_sua_giu_lai_dap_an_sua_xong_thi_hien() {
        assert_eq!(disclosure(Kind::Mcq, TrangThai::ChoSua, 0.0, None), NONE);
        assert_eq!(disclosure(Kind::Short, TrangThai::ChoSua, 0.5, None), NONE);
        let mcq = disclosure(Kind::Mcq, TrangThai::DaSua, 0.0, Some(0.0));
        assert!(mcq.correct_index && mcq.explanation && mcq.expected_evidence, "sửa vẫn sai cũng hiện đáp án");
        let skip = disclosure(Kind::Mcq, TrangThai::BoSua, 0.0, None);
        assert!(skip.correct_index && skip.explanation && skip.expected_evidence);
    }

    // Scenario "Trả lời ngắn vẫn dưới ngưỡng sau khi sửa": 0,3 rồi 0,5 thì thấy căn cứ, không
    // thấy giải thích chung.
    #[test]
    fn tra_loi_ngan_van_duoi_nguong_sau_khi_sua() {
        let d = disclosure(Kind::Short, TrangThai::DaSua, 0.3, Some(0.5));
        assert_eq!(d, Disclosure { correct_index: false, explanation: false, expected_evidence: true });
        // Điểm cao hơn trong hai lần quyết định, kể cả khi lần sửa thấp hơn lần đầu.
        assert!(disclosure(Kind::Short, TrangThai::DaSua, 0.3, Some(0.6)).explanation);
        assert!(disclosure(Kind::Short, TrangThai::DaSua, 0.8, Some(0.5)).explanation);
        assert!(!disclosure(Kind::Short, TrangThai::BoSua, 0.5, None).explanation);
        assert!(disclosure(Kind::Short, TrangThai::BoSua, 0.75, None).explanation);
        assert!(disclosure(Kind::Short, TrangThai::Chot, 1.0, None).explanation);
    }

    // Scenario "Tổng kết sau khi sửa": 1; 0; 0,5; 1, sửa câu 2 thành 1, bỏ sửa câu 3.
    #[test]
    fn tong_ket_sau_khi_sua() {
        let items = [
            Outcome { kind: Kind::Mcq, t: TrangThai::Chot, first: 1.0, revised: None },
            Outcome { kind: Kind::Mcq, t: TrangThai::DaSua, first: 0.0, revised: Some(1.0) },
            Outcome { kind: Kind::Short, t: TrangThai::BoSua, first: 0.5, revised: None },
            Outcome { kind: Kind::Short, t: TrangThai::Chot, first: 1.0, revised: None },
        ];
        let s = finalize(&items);
        assert_eq!(s.score_lan_dau, 0.625);
        assert_eq!(s.score_sau_sua, 0.875);
        assert!(s.disclosures[1].correct_index);
        assert!(!s.disclosures[2].explanation, "bỏ sửa với 0,5 không thấy giải thích chung");
        assert_eq!(finalize(&[]).score_sau_sua, 0.0);
    }

    // Scenario "Sửa đúng không đổi điểm lần đầu": 0,5 rồi 1 thì lần đầu vẫn 0,5.
    #[test]
    fn sua_dung_khong_doi_diem_lan_dau() {
        let s = finalize(&[Outcome { kind: Kind::Short, t: TrangThai::DaSua, first: 0.5, revised: Some(1.0) }]);
        assert_eq!(s.score_lan_dau, 0.5);
        assert_eq!(s.score_sau_sua, 1.0);
        assert!(!is_correct(Kind::Short, 0.5));
        assert!(is_correct(Kind::Short, 0.6));
        assert!(!is_correct(Kind::Mcq, 0.0));
    }

    #[test]
    fn trang_thai_doc_ghi_dung_ten() {
        assert_eq!(serde_json::to_value(TrangThai::ChoSua).unwrap(), "cho_sua");
        assert_eq!(serde_json::to_value(TrangThai::BoSua).unwrap(), "bo_sua");
        assert_eq!(serde_json::from_value::<TrangThai>(json!("da_sua")).unwrap(), TrangThai::DaSua);
    }
}
