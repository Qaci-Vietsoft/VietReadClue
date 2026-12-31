//! Lời giải soạn sẵn: tệp `<slug bài>.json` có khoá `giai_thich`, mỗi câu vài cách giải thích. `seed --check` kiểm bằng đúng
//! phép kiểm của lời AI sinh (`giai_thich.rs`); `seed` nạp vào kho ở trạng thái chờ duyệt, học sinh chưa nghe được.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::chua_bai::Loi;
use crate::content::{check_with, SeedPassage, SeedQuestion};
use crate::giai_thich::{Facts, ADDED};
use crate::text::split_sentences;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pack {
    /// `slug` của văn bản.
    pub bai: String,
    pub giai_thich: Vec<PackQuestion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackQuestion {
    /// Đúng nguyên văn câu hỏi: câu hỏi đổi chữ thì lời soạn cho câu cũ không nạp nhầm.
    pub cau: String,
    /// Mỗi cách là một dãy dòng cô nói.
    pub loi: Vec<Vec<String>>,
}

/// Lời đã kiểm, sẵn sàng nạp.
pub struct Ready {
    bai: String,
    cau: String,
    /// Khoá trong tệp: "soan-1", "soan-2"… theo thứ tự trong câu.
    ma: String,
    theo: String,
    loi: Vec<Loi>,
}

/// Kiểm cả tệp với văn bản và đáp án trong tệp ngữ liệu. Trả lời dùng được, hoặc mọi lỗi tìm thấy.
pub fn check(pack: &Pack, p: &SeedPassage) -> Result<Vec<Ready>, Vec<String>> {
    let sentences = split_sentences(&p.body, p.genre == "tho");
    let anchors = check_with(p, true).map_err(|e| vec![e.to_string()])?;
    let (mut ready, mut errors) = (Vec::new(), Vec::new());
    for (k, c) in pack.giai_thich.iter().enumerate() {
        let at = format!("{} câu {}", pack.bai, k + 1);
        if pack.giai_thich[..k].iter().any(|b| b.cau == c.cau) {
            errors.push(format!("{at}: câu này có hai lần trong tệp"));
            continue;
        }
        let Some((q, a)) = p.questions.iter().zip(&anchors).find(|(q, _)| q.prompt == c.cau && q.kind == "short") else {
            errors.push(format!("{at}: không có câu hỏi tự luận nào đúng nguyên văn \"{}\"", c.cau));
            continue;
        };
        let f = facts(p, q, &sentences, a.iter().map(|a| a.i).collect());
        let mut told: Vec<String> = f.second().into_iter().map(|b| b.into_iter().map(|l| l.loi).collect::<Vec<_>>().join(" ")).collect();
        for (n, said) in c.loi.iter().enumerate() {
            match f.check_lines(said, &told) {
                Ok(loi) => ready.push(Ready { bai: pack.bai.clone(), cau: c.cau.clone(), ma: format!("soan-{}", n + 1), theo: f.fingerprint(), loi }),
                Err(why) => errors.push(format!("{at}, cách {}: {why}", n + 1)),
            }
            told.push(said.join(" "));
        }
    }
    if errors.is_empty() { Ok(ready) } else { Err(errors) }
}

fn facts<'a>(p: &SeedPassage, q: &'a SeedQuestion, sentences: &'a [crate::text::Sentence], mut evidence: Vec<usize>) -> Facts<'a> {
    evidence.sort_unstable();
    evidence.dedup();
    Facts { sentences, is_poem: p.genre == "tho", prompt: &q.prompt, points: q.rubric.clone().unwrap_or_default(), explanation: q.explanation.as_deref(), evidence }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Loaded {
    pub moi: usize,
    /// Lời đang chờ duyệt, nay thay bằng chữ mới trong tệp.
    pub sua: usize,
    /// Đã có người duyệt hoặc ẩn, hoặc tệp không đổi: giữ nguyên.
    pub giu: usize,
    /// Kho chưa có câu hỏi này.
    pub thieu: Vec<String>,
}

/// Nạp vào kho ở trạng thái chờ duyệt. Chạy lại không tạo bản thứ hai và không đè lên lời đã có người duyệt.
pub async fn load(pool: &PgPool, ready: &[Ready]) -> Result<Loaded> {
    let mut out = Loaded::default();
    let mut tx = pool.begin().await?;
    for r in ready {
        let q: Option<Uuid> = sqlx::query_scalar(
            "SELECT q.id FROM questions q JOIN passages p ON p.id = q.passage_id
             WHERE p.slug = $1 AND p.owner_teacher_id IS NULL AND q.prompt = $2 AND q.kind = 'short' AND q.status <> 'rejected' ORDER BY q.status, q.created_at LIMIT 1 FOR UPDATE OF q",
        )
        .bind(&r.bai)
        .bind(&r.cau)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(q) = q else {
            out.thieu.push(format!("{}: {}", r.bai, r.cau));
            continue;
        };
        let loi = json!(r.loi);
        let known: Option<(Uuid, bool)> = sqlx::query_as("SELECT id, trang_thai = 'cho_duyet' AND nguoi_duyet IS NULL AND loi <> $3 FROM explanation_variants WHERE question_id = $1 AND ma = $2")
            .bind(q)
            .bind(&r.ma)
            .bind(&loi)
            .fetch_optional(&mut *tx)
            .await?;
        match known {
            Some((_, false)) => out.giu += 1,
            Some((id, true)) => {
                sqlx::query("UPDATE explanation_variants SET loi = $2, theo = $3 WHERE id = $1").bind(id).bind(&loi).bind(&r.theo).execute(&mut *tx).await?;
                out.sua += 1;
            }
            None => {
                sqlx::query(
                    "INSERT INTO explanation_variants (question_id, so, loi, theo, ma, trang_thai)
                     SELECT $1, GREATEST(COALESCE(MAX(so) + 1, $5), $5), $2, $3, $4, 'cho_duyet' FROM explanation_variants WHERE question_id = $1",
                )
                .bind(q)
                .bind(&loi)
                .bind(&r.theo)
                .bind(&r.ma)
                .bind(ADDED)
                .execute(&mut *tx)
                .await
                .with_context(|| format!("nạp lời giải của {}: {}", r.bai, r.cau))?;
                out.moi += 1;
            }
        }
    }
    tx.commit().await?;
    Ok(out)
}
