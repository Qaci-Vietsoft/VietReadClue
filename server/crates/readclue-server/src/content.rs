//! Nạp ngữ liệu từ tệp JSON (`content/seed/*.json`) vào cơ sở dữ liệu.
//!
//! Mỗi tệp là một văn bản kèm câu hỏi. Căn cứ của câu hỏi ghi bằng **trích dẫn** chứ không
//! bằng số câu, để người soạn không phải đếm câu; trích dẫn không tìm thấy thì dừng nạp.

use anyhow::{anyhow, bail, Context, Result};
use serde::Deserialize;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::grading::RubricPoint;
use crate::text::{anchor_quote, features, split_sentences, Anchor};

#[derive(Debug, Clone, Deserialize)]
pub struct SeedPassage {
    pub slug: String,
    pub title: String,
    pub author: Option<String>,
    pub source: Option<String>,
    pub license: String,
    pub license_note: Option<String>,
    pub genre: String,
    pub grade: i16,
    pub body: String,
    /// Văn bản trong tệp đề thi thử (`content/exams`) không kèm câu luyện: câu nằm ở khoá `cau` của đề.
    #[serde(default)]
    pub questions: Vec<SeedQuestion>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SeedQuestion {
    pub kind: String,
    pub skill: String,
    pub prompt: String,
    pub choices: Option<Vec<String>>,
    pub answer_index: Option<i32>,
    pub rubric: Option<Vec<RubricPoint>>,
    #[serde(default)]
    pub evidence: Vec<String>,
    pub explanation: Option<String>,
}

/// Kiểm một văn bản mẫu và neo căn cứ. Lỗi nêu rõ tệp nào, câu hỏi nào.
pub fn check(p: &SeedPassage) -> Result<Vec<Vec<Anchor>>> {
    if !["public-domain", "original", "permission"].contains(&p.license.as_str()) {
        bail!("{}: giấy phép '{}' không hợp lệ", p.slug, p.license);
    }
    let sentences = split_sentences(&p.body, p.genre == "tho");
    p.questions
        .iter()
        .enumerate()
        .map(|(n, q)| {
            match q.kind.as_str() {
                "mcq" => {
                    let choices = q.choices.as_ref().ok_or_else(|| anyhow!("{} câu {}: trắc nghiệm thiếu lựa chọn", p.slug, n + 1))?;
                    let idx = q.answer_index.ok_or_else(|| anyhow!("{} câu {}: thiếu đáp án", p.slug, n + 1))?;
                    if idx < 0 || idx as usize >= choices.len() {
                        bail!("{} câu {}: đáp án ngoài khoảng", p.slug, n + 1);
                    }
                }
                "short" => {
                    let rubric = q.rubric.as_ref().ok_or_else(|| anyhow!("{} câu {}: trả lời ngắn thiếu rubric", p.slug, n + 1))?;
                    if rubric.is_empty() || rubric.iter().any(|r| r.tu_khoa.is_empty()) {
                        bail!("{} câu {}: mỗi ý rubric cần ít nhất một từ khoá", p.slug, n + 1);
                    }
                }
                other => bail!("{} câu {}: loại '{other}' không hợp lệ", p.slug, n + 1),
            }
            q.evidence
                .iter()
                .map(|quote| {
                    anchor_quote(&sentences, quote)
                        .ok_or_else(|| anyhow!("{} câu {}: không tìm thấy căn cứ \"{quote}\" trong văn bản", p.slug, n + 1))
                })
                .collect()
        })
        .collect()
}

/// Ghi một văn bản (theo `slug`) và thay toàn bộ câu hỏi nguồn `seed` của nó.
/// `approve` = đánh dấu đã duyệt để chạy thử; câu hỏi mẫu do AI soạn, giáo viên thật phải
/// duyệt lại trước khi dùng với học sinh.
pub async fn upsert(pool: &PgPool, p: &SeedPassage, approve: bool) -> Result<Uuid> {
    let anchors = check(p)?;
    let mut tx = pool.begin().await?;
    let id = write_passage(&mut tx, p).await?;

    sqlx::query("DELETE FROM questions WHERE passage_id = $1 AND origin = 'seed'")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for (n, (q, anchors)) in p.questions.iter().zip(anchors).enumerate() {
        sqlx::query(
            "INSERT INTO questions (passage_id, position, kind, skill, prompt, choices, answer_index, rubric, evidence, explanation, status, origin, reviewed_by, reviewed_at)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,'seed',$12, CASE WHEN $12::text IS NULL THEN NULL ELSE now() END)",
        )
        .bind(id)
        .bind(n as i32)
        .bind(&q.kind)
        .bind(&q.skill)
        .bind(&q.prompt)
        .bind(q.choices.as_ref().map(|c| json!(c)))
        .bind(q.answer_index)
        .bind(q.rubric.as_ref().map(serde_json::to_value).transpose()?)
        .bind(serde_json::to_value(&anchors)?)
        .bind(&q.explanation)
        .bind(if approve { "approved" } else { "draft" })
        .bind(approve.then_some("demo-seed"))
        .execute(&mut *tx)
        .await
        .with_context(|| format!("ghi câu hỏi {} của {}", n + 1, p.slug))?;
    }
    tx.commit().await?;
    Ok(id)
}

/// Ghi (hoặc cập nhật theo `slug`) dòng văn bản, tính lại độ khó; không đụng tới câu hỏi.
/// Dùng chung cho văn bản luyện tập và văn bản của đề thi thử (`exam::upsert_exam`).
pub(crate) async fn write_passage(conn: &mut sqlx::PgConnection, p: &SeedPassage) -> Result<Uuid> {
    let f = features(&p.body, p.genre == "tho");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO passages (slug, title, author, source, license, license_note, genre, grade, level, body, features)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)
         ON CONFLICT (slug) DO UPDATE SET title=EXCLUDED.title, author=EXCLUDED.author, source=EXCLUDED.source,
           license=EXCLUDED.license, license_note=EXCLUDED.license_note, genre=EXCLUDED.genre, grade=EXCLUDED.grade,
           level=EXCLUDED.level, body=EXCLUDED.body, features=EXCLUDED.features
         RETURNING id",
    )
    .bind(&p.slug)
    .bind(&p.title)
    .bind(&p.author)
    .bind(&p.source)
    .bind(&p.license)
    .bind(&p.license_note)
    .bind(&p.genre)
    .bind(p.grade)
    .bind(f.level as i16)
    .bind(&p.body)
    .bind(serde_json::to_value(&f)?)
    .fetch_one(&mut *conn)
    .await
    .with_context(|| format!("ghi văn bản {}", p.slug))?;
    Ok(id)
}
