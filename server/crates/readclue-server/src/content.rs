//! Nạp ngữ liệu từ tệp JSON (`content/seed/*.json`) vào cơ sở dữ liệu.
//!
//! Mỗi tệp là một văn bản kèm câu hỏi. Căn cứ của câu hỏi ghi bằng **trích dẫn** chứ không
//! bằng số câu, để người soạn không phải đếm câu; trích dẫn không tìm thấy thì dừng nạp.
//!
//! Câu hỏi có `id` (do `draft-content` cấp, hoặc do lệnh xuất ghi lại) được nạp **theo mã**:
//! chưa có thì thêm, đã có thì chỉ cập nhật khi tệp mang bản ghi duyệt mới hơn bản trong kho,
//! nên nạp lại không làm mất bản người duyệt đã sửa trên `/duyet`. Câu không có `id` nhận lại mã
//! của câu cùng đề bài trong kho. Câu không còn trong tệp được cất đi chứ không xoá ([`upsert`]).

use std::collections::HashSet;
use std::path::Path;

use anyhow::{anyhow, bail, Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::drafting::leaks_answer;
use crate::grading::RubricPoint;
use crate::text::{anchor_quote, features, split_sentences, Anchor};

/// Người duyệt ghi cho câu mẫu khi nạp bằng `--approve-demo`. Không phải bản ghi duyệt thật:
/// lệnh xuất không ghi nhãn này ra tệp.
pub const DEMO_REVIEWER: &str = "demo-seed";

/// Thể loại hợp lệ (khớp ràng buộc của bảng `passages`).
pub const GENRES: [&str; 4] = ["tho", "truyen", "nghi_luan", "thong_tin"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeedPassage {
    pub slug: String,
    pub title: String,
    pub author: Option<String>,
    pub source: Option<String>,
    pub license: String,
    pub license_note: Option<String>,
    /// Người hoặc nhóm chịu trách nhiệm biên tập, bắt buộc với văn bản `original` trong kho.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editor: Option<String>,
    pub genre: String,
    pub grade: i16,
    /// Văn bản có trong SGK: vẫn nạp được nhưng không tính vào mục tiêu kho (báo cáo độ phủ).
    #[serde(default, skip_serializing_if = "is_false")]
    pub in_textbook: bool,
    pub body: String,
    /// Văn bản trong tệp đề thi thử (`content/exams`) không kèm câu luyện: câu nằm ở khoá `cau` của đề.
    #[serde(default)]
    pub questions: Vec<SeedQuestion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeedQuestion {
    /// Mã cố định (uuid). Có mã thì nạp theo mã, không ghi đè bản người duyệt đã sửa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Uuid>,
    /// Nguồn soạn: `seed` (mặc định, người soạn) hoặc `ai` (`draft-content`). Câu `ai` không bao
    /// giờ được `--approve-demo` duyệt sẵn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    pub kind: String,
    pub skill: String,
    pub prompt: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choices: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer_index: Option<i32>,
    /// Giải thích từng phương án, cùng độ dài `choices`, `null` ở vị trí đáp án (T23 design D9).
    /// Có thì mỗi phương án sai cần một giải thích; ghi vào cột `questions.choice_explanations`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choice_explanations: Option<Vec<Option<String>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rubric: Option<Vec<RubricPoint>>,
    #[serde(default)]
    pub evidence: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
    /// Bản ghi duyệt: có thì câu nạp ở trạng thái `approved` với đúng người duyệt và thời điểm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<SeedReview>,
}

/// Ai duyệt, lúc nào. `by` là nhãn ẩn danh `reviewer:xxxxxxxx`, không bao giờ là khoá duyệt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeedReview {
    pub by: String,
    pub at: DateTime<Utc>,
}

impl SeedQuestion {
    pub fn origin(&self) -> &str {
        self.origin.as_deref().unwrap_or("seed")
    }
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// Chữ cái của phương án thứ `i` (A, B, C, D…).
pub fn letter(i: usize) -> char {
    (b'A' + i as u8) as char
}

/// Kiểm giải thích từng phương án của một câu trắc nghiệm (design D9): cùng độ dài `choices`,
/// mỗi phương án sai có giải thích khác rỗng, và không giải thích nào chứa trọn dãy âm tiết (bỏ
/// dấu) của phương án đúng. Phần tử ở vị trí đáp án bị bỏ qua. Lỗi nêu chữ cái phương án, không
/// kèm tên tệp, để nạp tệp (`check`) và người duyệt lưu (`/api/review`) dùng chung.
pub fn check_choice_explanations(choices: &[String], answer: usize, ex: &[Option<String>]) -> Result<(), String> {
    if ex.len() != choices.len() {
        return Err(format!("giải thích phương án có {} phần tử, lựa chọn có {}", ex.len(), choices.len()));
    }
    let Some(correct) = choices.get(answer) else {
        return Err("đáp án ngoài khoảng".into());
    };
    for (j, e) in ex.iter().enumerate().filter(|(j, _)| *j != answer) {
        match e.as_deref().map(str::trim) {
            None | Some("") => return Err(format!("thiếu giải thích phương án {}", letter(j))),
            Some(e) if leaks_answer(e, correct) => return Err(format!("giải thích phương án {} chứa nguyên văn đáp án", letter(j))),
            Some(_) => {}
        }
    }
    Ok(())
}

/// Bản lưu vào kho: vị trí đáp án để `null` (giải thích của đáp án đúng nằm ở `explanation`).
pub fn stored_choice_explanations(answer: usize, ex: &[Option<String>]) -> Vec<Option<String>> {
    ex.iter()
        .enumerate()
        .map(|(j, e)| if j == answer { None } else { e.as_deref().map(str::trim).map(String::from) })
        .collect()
}

/// Thư mục nội bộ (`corpus/private/`, không nằm trong git): nơi duy nhất được giữ văn bản chưa xin phép.
pub fn is_private(dir: &Path) -> bool {
    let full = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    let parts: Vec<_> = full.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    parts.windows(2).any(|w| w == ["corpus", "private"])
}

/// Kiểm một văn bản mẫu và neo căn cứ. Lỗi nêu rõ tệp nào, câu hỏi nào.
pub fn check(p: &SeedPassage) -> Result<Vec<Vec<Anchor>>> {
    check_with(p, false)
}

/// Như [`check`]; `noi_bo` (tệp dưới `corpus/private/`, xem [`is_private`]) thì nhận cả quyền
/// `unverified`. Máy chủ vẫn giấu các văn bản đó với học sinh.
pub fn check_with(p: &SeedPassage, noi_bo: bool) -> Result<Vec<Vec<Anchor>>> {
    let ok = ["public-domain", "original", "permission"].contains(&p.license.as_str()) || (noi_bo && p.license == crate::exam_bank::UNVERIFIED);
    if !ok {
        bail!("{}: giấy phép '{}' không hợp lệ", p.slug, p.license);
    }
    if !GENRES.contains(&p.genre.as_str()) {
        bail!("{}: thể loại '{}' không hợp lệ (tho, truyen, nghi_luan, thong_tin)", p.slug, p.genre);
    }
    if !(6..=9).contains(&p.grade) {
        bail!("{}: lớp {} ngoài khoảng 6–9", p.slug, p.grade);
    }
    let sentences = split_sentences(&p.body, p.genre == "tho");
    let mut ids = HashSet::new();
    p.questions
        .iter()
        .enumerate()
        .map(|(n, q)| {
            if !["seed", "ai"].contains(&q.origin()) {
                bail!("{} câu {}: nguồn soạn '{}' không hợp lệ (seed hoặc ai)", p.slug, n + 1, q.origin());
            }
            if let Some(id) = q.id {
                if !ids.insert(id) {
                    bail!("{} câu {}: mã câu {id} bị trùng", p.slug, n + 1);
                }
            }
            if let Some(r) = &q.review {
                if r.by.trim().is_empty() || r.by == DEMO_REVIEWER {
                    bail!("{} câu {}: bản ghi duyệt cần nhãn người duyệt thật", p.slug, n + 1);
                }
            }
            match q.kind.as_str() {
                "mcq" => {
                    let choices = q.choices.as_ref().ok_or_else(|| anyhow!("{} câu {}: trắc nghiệm thiếu lựa chọn", p.slug, n + 1))?;
                    let idx = q.answer_index.ok_or_else(|| anyhow!("{} câu {}: thiếu đáp án", p.slug, n + 1))?;
                    if idx < 0 || idx as usize >= choices.len() {
                        bail!("{} câu {}: đáp án ngoài khoảng", p.slug, n + 1);
                    }
                    if let Some(ex) = &q.choice_explanations {
                        check_choice_explanations(choices, idx as usize, ex).map_err(|e| anyhow!("{} câu {}: {e}", p.slug, n + 1))?;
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

/// Khung một bài luyện: hai câu nhận biết, hai câu thông hiểu, một câu vận dụng, đều tự luận.
pub const PRACTICE_SKILLS: [&str; 5] = ["nhan_biet", "nhan_biet", "thong_hieu", "thong_hieu", "van_dung"];

/// Mọi chỗ câu hỏi của một tệp bài luyện (`content/seed`, `content/drafts`) lệch quy định (change
/// `add-exam-style`): còn câu trắc nghiệm, sai khung năm câu, quá dễ, sai kiến thức kiểm được bằng máy.
/// Rỗng = đạt. Không gọi trong [`check`] vì đề thật giữ nguyên câu trắc nghiệm của đề.
pub fn practice_problems(p: &SeedPassage) -> Vec<String> {
    let mut out = Vec::new();
    let skills: Vec<&str> = p.questions.iter().map(|q| q.skill.as_str()).collect();
    // Tệp đã qua duyệt chỉ còn các câu giáo viên nhận nên có thể ít hơn năm câu, vẫn phải đúng thứ tự.
    let reviewed = p.questions.iter().any(|q| q.review.is_some());
    let ordered = skills.windows(2).all(|w| PRACTICE_SKILLS.iter().position(|s| *s == w[0]) <= PRACTICE_SKILLS.iter().position(|s| *s == w[1]));
    if !(if reviewed { ordered } else { skills == PRACTICE_SKILLS }) {
        out.push(format!("{}: cần đúng 5 câu theo thứ tự 2 nhận biết, 2 thông hiểu, 1 vận dụng; đang có: {}", p.slug, skills.join(", ")));
    }
    for (n, q) in p.questions.iter().enumerate() {
        let errs = if q.kind != "short" {
            vec!["bài luyện chỉ dùng câu tự luận, không dùng trắc nghiệm".to_string()]
        } else {
            crate::exam_style::practice_problems(&q.skill, &q.prompt, q.rubric.as_deref().unwrap_or_default(), q.explanation.as_deref(), &p.body)
        };
        out.extend(errs.into_iter().map(|e| format!("{} câu {}: {e}", p.slug, n + 1)));
    }
    out
}

/// Danh sách nguồn hợp lệ (`content/sources.json`) do người phụ trách nội dung xác nhận.
#[derive(Debug, Deserialize)]
pub struct Sources {
    pub tac_gia: Vec<SourceAuthor>,
    /// Nhãn tác giả của văn học dân gian.
    #[serde(default)]
    pub dan_gian: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct SourceAuthor {
    pub ten: String,
    pub nam_mat: i32,
}

impl Sources {
    /// Kiểm nguồn của một văn bản trong kho: tác giả hết bảo hộ phải có trong danh sách và đã mất hơn
    /// 50 năm; văn bản tự viết phải có người biên tập; mọi văn bản ghi nguồn hoặc ghi chú giấy phép.
    pub fn check(&self, p: &SeedPassage, year: i32) -> Result<()> {
        let blank = |s: &Option<String>| s.as_deref().is_none_or(|v| v.trim().is_empty());
        if blank(&p.source) && blank(&p.license_note) {
            bail!("{}: thiếu nguồn hoặc ghi chú giấy phép", p.slug);
        }
        match (p.license.as_str(), p.author.as_deref().map(str::trim)) {
            ("original", _) if blank(&p.editor) => bail!("{}: văn bản tự viết cần ghi người biên tập (editor)", p.slug),
            ("public-domain", Some(author)) if !self.dan_gian.iter().any(|d| author.starts_with(d.as_str())) => {
                let a = self.tac_gia.iter().find(|a| a.ten == author).ok_or_else(|| anyhow!("{}: tác giả '{author}' chưa có trong content/sources.json", p.slug))?;
                if a.nam_mat + 50 >= year {
                    bail!("{}: tác giả '{author}' mất năm {}, chưa hết thời hạn bảo hộ", p.slug, a.nam_mat);
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

/// Ghi một văn bản (theo `slug`) và câu hỏi của nó.
///
/// - Câu có `id`: thêm nếu chưa có; đã có thì chỉ cập nhật khi bản trong kho chưa có người duyệt
///   thật đụng tới (chưa duyệt, hoặc chỉ được `demo-seed` duyệt sẵn), hoặc khi tệp mang bản ghi
///   duyệt mới hơn.
/// - Câu không có `id`: nhận lại mã của câu cùng loại, cùng đề bài đang có trong kho, nên nạp lại không
///   làm mất bài học sinh đã làm (bài làm trỏ tới mã câu).
/// - Câu không còn trong tệp thì **cất đi** (`rejected`), không xoá, để bài đã nộp vẫn đọc lại được:
///   mọi câu trắc nghiệm của bài luyện, và khi tệp có câu nguồn `seed` thì cả câu `seed` cũ chưa có
///   người duyệt thật. Tệp nháp toàn câu `ai` không đụng tới câu mẫu sẵn có của cùng văn bản.
/// - Trạng thái: có `review` thì `approved` với đúng người duyệt và thời điểm; không thì `draft`,
///   trừ câu nguồn `seed` khi `approve` (`--approve-demo`, duyệt sẵn để chạy thử: giáo viên thật
///   phải duyệt lại trước khi dùng với học sinh). Câu `ai` không bao giờ được duyệt sẵn.
pub async fn upsert(pool: &PgPool, p: &SeedPassage, approve: bool) -> Result<Uuid> {
    let anchors = check(p)?;
    let mut tx = pool.begin().await?;
    let id = write_passage(&mut tx, p).await?;

    // Mã của từng câu: ghi trong tệp, hoặc mã câu cùng đề bài đang có trong kho.
    let known: Vec<(Uuid, String, String)> = sqlx::query_as("SELECT id, kind, prompt FROM questions WHERE passage_id = $1 AND origin = 'seed' AND exam_id IS NULL ORDER BY status = 'rejected', created_at, id")
        .bind(id)
        .fetch_all(&mut *tx)
        .await?;
    let ids: Vec<Uuid> = p
        .questions
        .iter()
        .map(|q| q.id.or_else(|| known.iter().find(|k| k.1 == q.kind && k.2 == q.prompt).map(|k| k.0)).unwrap_or_else(Uuid::new_v4))
        .collect();
    let file_ids: Vec<Uuid> = p.questions.iter().filter_map(|q| q.id).collect();
    let foreign: Option<Uuid> = sqlx::query_scalar("SELECT id FROM questions WHERE id = ANY($1) AND passage_id <> $2 LIMIT 1")
        .bind(&file_ids)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    if let Some(q) = foreign {
        bail!("{}: mã câu {q} đã thuộc một văn bản khác trong kho", p.slug);
    }
    if !p.questions.is_empty() {
        sqlx::query(
            "UPDATE questions SET status = 'rejected' WHERE passage_id = $1 AND exam_id IS NULL AND origin IN ('seed', 'ai') AND NOT (id = ANY($2)) AND status <> 'rejected'
               AND (kind = 'mcq' OR ($3 AND origin = 'seed' AND (reviewed_at IS NULL OR reviewed_by = 'demo-seed')))",
        )
        .bind(id)
        .bind(&ids)
        .bind(p.questions.iter().any(|q| q.origin() == "seed"))
        .execute(&mut *tx)
        .await?;
    }
    for (n, ((q, anchors), qid)) in p.questions.iter().zip(anchors).zip(&ids).enumerate() {
        let (status, by, at): (&str, Option<&str>, Option<DateTime<Utc>>) = match &q.review {
            Some(r) => ("approved", Some(&r.by), Some(r.at)),
            None if approve && q.origin() == "seed" => ("approved", Some(DEMO_REVIEWER), Some(Utc::now())),
            None => ("draft", None, None),
        };
        // Sửa trên /duyet đặt `reviewed_at = now()` và nhãn người duyệt, nên tệp nháp cũ (không có
        // `review`) không bao giờ ghi đè được bản đã sửa.
        sqlx::query(
            "INSERT INTO questions (id, passage_id, position, kind, skill, prompt, choices, answer_index, rubric, evidence, explanation, status, origin, reviewed_by, reviewed_at, choice_explanations)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16)
             ON CONFLICT (id) DO UPDATE SET position=EXCLUDED.position, kind=EXCLUDED.kind, skill=EXCLUDED.skill,
               prompt=EXCLUDED.prompt, choices=EXCLUDED.choices, answer_index=EXCLUDED.answer_index, rubric=EXCLUDED.rubric,
               choice_explanations=EXCLUDED.choice_explanations,
               evidence=EXCLUDED.evidence, explanation=EXCLUDED.explanation, status=EXCLUDED.status, origin=EXCLUDED.origin,
               reviewed_by=EXCLUDED.reviewed_by, reviewed_at=EXCLUDED.reviewed_at
             WHERE questions.reviewed_at IS NULL OR questions.reviewed_by = 'demo-seed'
               OR (EXCLUDED.reviewed_by <> 'demo-seed' AND EXCLUDED.reviewed_at > questions.reviewed_at)",
        )
        .bind(qid)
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
        .bind(status)
        .bind(q.origin())
        .bind(by)
        .bind(at)
        .bind(match (&q.choice_explanations, q.answer_index) {
            (Some(ex), Some(a)) if q.kind == "mcq" => Some(json!(stored_choice_explanations(a as usize, ex))),
            _ => None,
        })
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
            editor: None,
            genre: "truyen".into(),
            grade: 7,
            in_textbook: false,
            body: "Mẹ đi chợ từ sáng sớm. Em ở nhà quét sân và tưới cây.".into(),
            questions,
        }
    }

    fn mcq(answer: i32, evidence: &[&str]) -> SeedQuestion {
        SeedQuestion {
            id: None,
            origin: None,
            kind: "mcq".into(),
            skill: "nhan_biet".into(),
            prompt: "Mẹ đi đâu?".into(),
            choices: Some(vec!["Đi chợ".into(), "Đi làm".into()]),
            answer_index: Some(answer),
            choice_explanations: None,
            rubric: None,
            evidence: evidence.iter().map(|s| s.to_string()).collect(),
            explanation: None,
            review: None,
        }
    }

    fn short(rubric: Vec<RubricPoint>) -> SeedQuestion {
        SeedQuestion {
            id: None,
            origin: None,
            kind: "short".into(),
            skill: "thong_hieu".into(),
            prompt: "Em làm gì ở nhà?".into(),
            choices: None,
            answer_index: None,
            choice_explanations: None,
            rubric: Some(rubric),
            evidence: vec![],
            explanation: None,
            review: None,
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

    #[test]
    fn doc_duoc_tep_cu_va_tep_co_truong_moi() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content/seed");
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let p: SeedPassage = serde_json::from_str(&std::fs::read_to_string(entry.path()).unwrap()).unwrap();
            check(&p).unwrap();
            let loi = practice_problems(&p);
            assert!(loi.is_empty(), "{}", loi.join("\n"));
            // Câu mẫu do người soạn không có mã; câu AI soạn có mã cố định và chưa có bản ghi duyệt.
            assert!(p.questions.iter().all(|q| q.id.is_some() == (q.origin() == "ai")), "{}", p.slug);
        }
        let p: SeedPassage = serde_json::from_value(json!({
            "slug": "x", "title": "X", "author": null, "source": "S", "license": "original", "license_note": "n",
            "genre": "truyen", "grade": 7, "in_textbook": true, "body": "Câu một. Câu hai.",
            "questions": [{
                "id": "0b7f0c2e-8a1d-4c55-9d6e-2a6f3c1b9e10", "origin": "ai", "kind": "mcq", "skill": "nhan_biet",
                "prompt": "P?", "choices": ["Một", "Hai", "Ba", "Bốn"], "answer_index": 0,
                "choice_explanations": [null, "Sai vì b.", "Sai vì c.", "Sai vì d."], "evidence": ["Câu một"],
                "review": {"by": "reviewer:1234abcd", "at": "2026-12-20T08:00:00Z"}
            }]
        }))
        .unwrap();
        check(&p).unwrap();
        assert!(p.in_textbook);
        assert_eq!(p.questions[0].origin(), "ai");
        // Ghi ra rồi đọc lại không mất trường nào.
        let back: SeedPassage = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back.questions[0].review, p.questions[0].review);
        assert_eq!(back.questions[0].choice_explanations, p.questions[0].choice_explanations);
    }

    #[test]
    fn tu_choi_nguon_soan_la_ma_trung_va_giai_thich_lo_dap_an() {
        let base = json!({
            "slug": "x", "title": "X", "author": null, "source": "S", "license": "original", "license_note": "n",
            "genre": "truyen", "grade": 7, "body": "Câu một. Câu hai.",
            "questions": [{"kind": "mcq", "skill": "nhan_biet", "prompt": "P?", "choices": ["Mùa thu", "Hai", "Ba", "Bốn"], "answer_index": 0}]
        });
        let with = |patch: serde_json::Value| {
            let mut v = base.clone();
            for (k, val) in patch.as_object().unwrap() {
                v["questions"][0][k] = val.clone();
            }
            check(&serde_json::from_value::<SeedPassage>(v).unwrap()).map(|_| ()).unwrap_err().to_string()
        };
        assert!(with(json!({"origin": "teacher"})).contains("nguồn soạn"));
        assert!(with(json!({"choice_explanations": [null, "a"]})).contains("phần tử"));
        assert!(with(json!({"choice_explanations": [null, "Phải là mua thu mới đúng", "c", "d"]})).contains("phương án B"));
        // TC-014-3: thiếu giải thích một phương án sai thì báo đúng chữ cái phương án.
        assert!(with(json!({"choice_explanations": [null, "b", null, "d"]})).contains("thiếu giải thích phương án C"));
        assert!(with(json!({"choice_explanations": [null, "b", "  ", "d"]})).contains("thiếu giải thích phương án C"));
        assert!(with(json!({"review": {"by": "demo-seed", "at": "2026-12-20T08:00:00Z"}})).contains("người duyệt thật"));
        let mut dup = base.clone();
        let id = json!("0b7f0c2e-8a1d-4c55-9d6e-2a6f3c1b9e10");
        dup["questions"][0]["id"] = id;
        let q = dup["questions"][0].clone();
        dup["questions"].as_array_mut().unwrap().push(q);
        let err = check(&serde_json::from_value::<SeedPassage>(dup).unwrap()).unwrap_err().to_string();
        assert!(err.contains("bị trùng"), "{err}");
    }

    fn banh_troi() -> SeedPassage {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/trac-nghiem-cu/banh-troi-nuoc.json");
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn tc_014_1_seed_co_giai_thich_cho_ba_phuong_an_sai() {
        let p = banh_troi();
        let ex = p.questions[0].choice_explanations.as_ref().expect("câu 1 Bánh trôi nước có giải thích phương án");
        assert_eq!(p.questions[0].answer_index, Some(3));
        assert_eq!(ex.iter().filter(|e| e.is_some()).count(), 3);
        assert!(ex[2].as_deref().unwrap().starts_with("Lục bát"));
        check(&p).unwrap();
    }

    #[test]
    fn tc_014_2_giai_thich_chep_dap_an_dung_bi_bao_dung_cau() {
        let mut p = banh_troi();
        p.questions[0].choice_explanations.as_mut().unwrap()[2] = Some("Đáp án đúng là Thất ngôn tứ tuyệt".into());
        let e = err(&p);
        assert!(e.contains("banh-troi-nuoc câu 1") && e.contains("phương án C chứa nguyên văn đáp án"), "{e}");
        // Gõ không dấu vẫn bị bắt.
        p.questions[0].choice_explanations.as_mut().unwrap()[2] = Some("Phai la that ngon tu tuyet".into());
        assert!(err(&p).contains("phương án C"));
    }

    #[test]
    fn tc_014_3_thieu_giai_thich_bao_dung_cau_dung_phuong_an() {
        let mut p = banh_troi();
        p.questions[1].choice_explanations.as_mut().unwrap()[3] = None;
        let e = err(&p);
        assert!(e.contains("banh-troi-nuoc câu 2: thiếu giải thích phương án D"), "{e}");
    }

    #[test]
    fn giai_thich_o_vi_tri_dap_an_duoc_bo_qua_va_luu_null() {
        let choices: Vec<String> = ["Mùa thu", "Mùa hạ"].map(String::from).to_vec();
        let ex = vec![Some("Mùa thu là đáp án".into()), Some(" Bài không nói tới nắng. ".into())];
        check_choice_explanations(&choices, 0, &ex).unwrap();
        assert_eq!(stored_choice_explanations(0, &ex), vec![None, Some("Bài không nói tới nắng.".into())]);
        assert!(check_choice_explanations(&choices, 0, &ex[..1]).unwrap_err().contains("1 phần tử"));
    }

    #[test]
    fn nguon_hop_le() {
        let src: Sources = serde_json::from_value(json!({ "tac_gia": [{ "ten": "Tản Đà", "nam_mat": 1939 }, { "ten": "Nhà thơ X", "nam_mat": 1980 }], "dan_gian": ["Ca dao"] })).unwrap();
        let p = |license: &str, author: Option<&str>, editor: Option<&str>| -> SeedPassage {
            serde_json::from_value(json!({ "slug": "a", "title": "A", "author": author, "source": "sách", "license": license, "license_note": null, "editor": editor, "genre": "tho", "grade": 8, "body": "a" })).unwrap()
        };
        let ok = |p: SeedPassage| src.check(&p, 2027).map_err(|e| e.to_string());
        assert!(ok(p("public-domain", Some("Tản Đà"), None)).is_ok());
        assert!(ok(p("public-domain", Some("Ca dao"), None)).is_ok());
        assert!(ok(p("public-domain", Some("Nhà thơ X"), None)).unwrap_err().contains("chưa hết thời hạn"));
        assert!(ok(p("public-domain", Some("Ai đó"), None)).unwrap_err().contains("chưa có trong"));
        assert!(ok(p("original", Some("Nhóm"), None)).unwrap_err().contains("người biên tập"));
        assert!(ok(p("original", Some("Nhóm"), Some("Nhóm ReadClue"))).is_ok());
    }
}
