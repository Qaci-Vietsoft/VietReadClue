//! Xuất câu hỏi đã duyệt từ kho về tệp ngữ liệu (`seed --export-approved`), để bản triển khai
//! nào cũng nạp lại được đúng các câu đã duyệt.
//!
//! Chỉ xuất văn bản đã có tệp (theo `slug`), nên văn bản riêng của giáo viên không bao giờ ra
//! repo. Chỉ ghi câu `approved` không phải nguồn `teacher`; câu nháp và câu bị loại không ghi.
//! Người duyệt ghi bằng nhãn ẩn danh `reviewer:xxxxxxxx` sẵn có trong kho, không bao giờ là khoá.
//! Câu chỉ được duyệt sẵn bằng `--approve-demo` được ghi kèm mã nhưng không có bản ghi duyệt.

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::content::{check, SeedPassage, SeedQuestion, SeedReview, DEMO_REVIEWER};
use crate::text::Anchor;

/// Kết quả xuất một văn bản.
#[derive(Debug)]
pub struct Exported {
    /// Tệp mới: siêu dữ liệu giữ nguyên như tệp cũ, câu hỏi là các câu đã duyệt trong kho.
    pub passage: SeedPassage,
    pub approved: usize,
    pub drafts: usize,
    pub rejected: usize,
}

#[derive(FromRow)]
struct Row {
    id: Uuid,
    kind: String,
    skill: String,
    prompt: String,
    choices: Option<Value>,
    answer_index: Option<i32>,
    rubric: Option<Value>,
    evidence: Value,
    explanation: Option<String>,
    status: String,
    origin: String,
    reviewed_by: Option<String>,
    reviewed_at: Option<DateTime<Utc>>,
    choice_explanations: Option<Value>,
}

/// Dựng lại tệp của một văn bản từ các câu đã duyệt trong kho. `None` khi kho chưa có văn bản
/// này. Tệp dựng ra đã qua [`check`]; lỗi thì trả lỗi, không ghi gì.
pub async fn export_approved(pool: &PgPool, file: &SeedPassage) -> Result<Option<Exported>> {
    let Some(passage_id): Option<Uuid> = sqlx::query_scalar("SELECT id FROM passages WHERE slug = $1")
        .bind(&file.slug)
        .fetch_optional(pool)
        .await?
    else {
        return Ok(None);
    };
    let rows = sqlx::query_as::<_, Row>(
        "SELECT id, kind, skill, prompt, choices, answer_index, rubric, evidence, explanation, status, origin, reviewed_by, reviewed_at, choice_explanations
         FROM questions WHERE passage_id = $1 AND origin <> 'teacher' AND kind = 'short' ORDER BY array_position(ARRAY['nhan_biet','thong_hieu','van_dung'], skill), origin = 'ai', position, created_at",
    )
    .bind(passage_id)
    .fetch_all(pool)
    .await?;

    // Theo mức như đề thật; cùng mức thì câu mẫu trước, câu AI sau. Câu trắc nghiệm cũ không xuất: bài
    // luyện chỉ còn câu tự luận.
    let mut out = Exported { passage: file.clone(), approved: 0, drafts: 0, rejected: 0 };
    out.passage.questions.clear();
    for r in rows {
        match r.status.as_str() {
            "approved" => out.approved += 1,
            "rejected" => {
                out.rejected += 1;
                continue;
            }
            _ => {
                out.drafts += 1;
                continue;
            }
        }
        let choices: Option<Vec<String>> = r.choices.map(serde_json::from_value).transpose().context("đọc lựa chọn")?;
        let choice_explanations = r.choice_explanations.map(serde_json::from_value).transpose().context("đọc giải thích phương án")?;
        let anchors: Vec<Anchor> = serde_json::from_value(r.evidence).context("đọc căn cứ")?;
        let review = match (r.reviewed_by, r.reviewed_at) {
            (Some(by), Some(at)) if by != DEMO_REVIEWER => Some(SeedReview { by, at }),
            _ => None,
        };
        out.passage.questions.push(SeedQuestion {
            id: Some(r.id),
            origin: Some(r.origin),
            kind: r.kind,
            skill: r.skill,
            prompt: r.prompt,
            choices,
            answer_index: r.answer_index,
            choice_explanations,
            rubric: r.rubric.map(serde_json::from_value).transpose().context("đọc rubric")?,
            evidence: anchors.into_iter().map(|a| a.quote).collect(),
            explanation: r.explanation,
            review,
        });
    }
    check(&out.passage).with_context(|| format!("{}: tệp xuất không qua bước kiểm, không ghi", file.slug))?;
    Ok(Some(out))
}

/// Số câu đã duyệt thật (không tính `demo-seed`, không tính nguồn `teacher`) của một văn bản
/// trong kho, để `seed --check --db` so với số trong tệp.
pub async fn approved_in_db(pool: &PgPool, slug: &str) -> Result<i64> {
    Ok(sqlx::query_scalar(
        "SELECT count(*) FROM questions q JOIN passages p ON p.id = q.passage_id
         WHERE p.slug = $1 AND q.status = 'approved' AND q.origin <> 'teacher' AND q.kind = 'short' AND coalesce(q.reviewed_by, '') <> $2",
    )
    .bind(slug)
    .bind(DEMO_REVIEWER)
    .fetch_one(pool)
    .await?)
}
