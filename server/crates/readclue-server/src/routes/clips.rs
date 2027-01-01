//! Mọi lời cô có thể nói khi chữa bài, để thu tiếng sẵn (`bin/thu_tieng.rs`). Máy chủ không có máy đọc thì chỉ phát
//! được những tiếng đã thu này; lời nào chưa thu thì em vẫn đọc được chữ.
//!
//! Lời ghép bằng đúng những hàm lúc học sinh học, nên khoá của tiếng khớp với lời máy chủ sẽ hỏi tới.

use std::collections::BTreeSet;

use sqlx::PgPool;

use super::*;
use crate::exam_bank::UNVERIFIED;
use crate::giai_thich as kho;

/// Khoá của tiếng trong `voice_clips`.
pub fn clip_key(giong: &str, loi: &str) -> String {
    tutor::clip_key(giong, loi)
}

/// Lời cần tiếng cho mọi câu tự luận trong kho chung. `drafts`: tính cả câu còn chờ duyệt của bài thư viện. Câu thuộc đề
/// thi chỉ tính khi đã duyệt và mọi văn bản của đề đã rõ quyền, tức là đề học sinh làm được.
pub async fn lines_to_record(pool: &PgPool, drafts: bool) -> anyhow::Result<BTreeSet<String>> {
    let questions: Vec<QuestionRow> = sqlx::query_as(&format!(
        "SELECT {QUESTION_COLS} FROM questions WHERE kind = 'short' AND (status = 'approved' OR $1 AND status = 'draft' AND exam_id IS NULL)
         AND NOT EXISTS (SELECT 1 FROM exam_passages ep JOIN passages p ON p.id = ep.passage_id WHERE ep.exam_id = questions.exam_id AND p.license = '{UNVERIFIED}')
         AND passage_id IN (SELECT id FROM passages WHERE owner_teacher_id IS NULL)"
    ))
    .bind(drafts)
    .fetch_all(pool)
    .await?;
    let ids: Vec<Uuid> = questions.iter().map(|q| q.passage_id).collect();
    let passages: Vec<PassageRow> = sqlx::query_as(&format!("SELECT {PASSAGE_COLS} FROM passages WHERE id = ANY($1)")).bind(&ids).fetch_all(pool).await?;
    let ids: Vec<Uuid> = questions.iter().map(|q| q.id).collect();
    let kept: Vec<(Uuid, Option<String>, Value)> =
        sqlx::query_as("SELECT question_id, theo, loi FROM explanation_variants WHERE trang_thai = 'dung' AND loi IS NOT NULL AND question_id = ANY($1)").bind(&ids).fetch_all(pool).await?;

    let mut out: BTreeSet<String> = chua_bai::common_lines().into_iter().collect();
    out.extend((1..=3).map(|n| kho::again(n).to_string()));
    for q in &questions {
        let Some(p) = passages.iter().find(|p| p.id == q.passage_id) else { continue };
        let (sentences, is_poem) = (p.sentences(), p.genre == "tho");
        let f = explain::facts(p, q, &sentences);
        for t in [TrangThai::Chot, TrangThai::DaSua, TrangThai::BoSua] {
            let points = if t == TrangThai::Chot { Vec::new() } else { spoken_points(q) };
            let said = chua_bai::script(t, false, is_poem, &sentences, &q.evidence_indices(&sentences), &points, q.explanation.as_deref());
            out.extend(said.into_iter().map(|l| l.loi));
        }
        out.extend(f.second().into_iter().flatten().map(|l| l.loi));
        let now = f.fingerprint();
        for (_, _, loi) in kept.iter().filter(|(id, theo, _)| *id == q.id && theo.as_deref() == Some(&now)) {
            out.extend(serde_json::from_value::<Vec<Loi>>(loi.clone())?.into_iter().map(|l| l.loi));
        }
        let hints: Vec<String> = q.rubric().into_iter().map(|r| r.goi_y).collect();
        let para = q.evidence_indices(&sentences).first().and_then(|i| sentences.get(*i)).map(|s| s.para + 1);
        out.extend(chua_bai::hint_lines(is_poem, para, hints.len(), &hints));
    }
    Ok(out)
}
