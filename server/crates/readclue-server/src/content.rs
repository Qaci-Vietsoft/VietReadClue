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

#[derive(Debug, Deserialize)]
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
    pub questions: Vec<SeedQuestion>,
}

#[derive(Debug, Deserialize)]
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
    let f = features(&p.body, p.genre == "tho");
    let mut tx = pool.begin().await?;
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
    .fetch_one(&mut *tx)
    .await
    .with_context(|| format!("ghi văn bản {}", p.slug))?;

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

#[cfg(test)]
mod tests {
    use super::*;

    fn passage(license: &str, questions: Vec<SeedQuestion>) -> SeedPassage {
        SeedPassage {
            slug: "thu".into(),
            title: "Thử".into(),
            author: None,
            source: None,
            license: license.into(),
            license_note: None,
            genre: "truyen".into(),
            grade: 7,
            body: "Mẹ đi chợ từ sáng sớm. Em ở nhà quét sân và tưới cây.".into(),
            questions,
        }
    }

    fn mcq(answer: i32, evidence: &[&str]) -> SeedQuestion {
        SeedQuestion {
            kind: "mcq".into(),
            skill: "nhan_biet".into(),
            prompt: "Mẹ đi đâu?".into(),
            choices: Some(vec!["Đi chợ".into(), "Đi làm".into()]),
            answer_index: Some(answer),
            rubric: None,
            evidence: evidence.iter().map(|s| s.to_string()).collect(),
            explanation: None,
        }
    }

    fn short(rubric: Vec<RubricPoint>) -> SeedQuestion {
        SeedQuestion {
            kind: "short".into(),
            skill: "thong_hieu".into(),
            prompt: "Em làm gì ở nhà?".into(),
            choices: None,
            answer_index: None,
            rubric: Some(rubric),
            evidence: vec![],
            explanation: None,
        }
    }

    fn point(tu_khoa: &[&str]) -> RubricPoint {
        serde_json::from_value(json!({"y": "Quét sân", "tu_khoa": tu_khoa, "goi_y": "Em làm việc gì ngoài sân?"})).unwrap()
    }

    fn err(p: &SeedPassage) -> String {
        check(p).unwrap_err().to_string()
    }

    #[test]
    fn hop_le_thi_neo_duoc_can_cu() {
        let anchors = check(&passage("public-domain", vec![mcq(0, &["Mẹ đi chợ từ sáng sớm"])])).unwrap();
        assert_eq!(anchors[0][0].i, 0);
    }

    #[test]
    fn giay_phep_la_bi_tu_choi() {
        assert!(err(&passage("cc-by-nc", vec![mcq(0, &[])])).contains("giấy phép"));
    }

    #[test]
    fn dap_an_ngoai_khoang_bi_tu_choi() {
        assert!(err(&passage("original", vec![mcq(2, &[])])).contains("ngoài khoảng"));
        assert!(err(&passage("original", vec![mcq(-1, &[])])).contains("ngoài khoảng"));
    }

    #[test]
    fn y_rubric_khong_co_tu_khoa_bi_tu_choi() {
        assert!(err(&passage("original", vec![short(vec![point(&[])])])).contains("từ khoá"));
        assert!(err(&passage("original", vec![short(vec![])])).contains("từ khoá"));
        assert!(check(&passage("original", vec![short(vec![point(&["quét sân"])])])).is_ok());
    }

    #[test]
    fn can_cu_khong_co_trong_van_ban_bi_tu_choi() {
        assert!(err(&passage("original", vec![mcq(0, &["Bố đi làm ruộng"])])).contains("không tìm thấy căn cứ"));
    }
}
