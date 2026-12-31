//! Lớp mẫu giả lập cho bản trình diễn (T28, change `deploy-demo`, design mục 6).
//!
//! Chỉ chạy trên cơ sở dữ liệu demo riêng (`READCLUE_DEMO_MODE=true`) và dừng khi gặp lớp của người
//! khác. Mỗi lần chạy xoá sạch lớp mẫu rồi dựng lại từ hạt giống cố định: cùng 25 biệt danh, cùng bài
//! làm, cùng điểm. Bài làm ghép từ `content/demo/answers.json` và được chấm thật bằng từ khoá.

use anyhow::{bail, ensure, Context, Result};
use chrono::{DateTime, Datelike, Duration, NaiveTime, Utc};
use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use serde::Deserialize;
use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::grading::{rule_items, RubricPoint};
use crate::text::features;

pub const TEACHER: Uuid = Uuid::from_u128(0x0d3e_0000_0000_4000_8000_0000_0000_0001);
pub const CLASS: Uuid = Uuid::from_u128(0x0d3e_0000_0000_4000_8000_0000_0000_0002);
/// `google_sub` của giáo viên mẫu cho tới khi người trình bày đăng nhập Google bằng đúng email.
pub const TEACHER_SUB: &str = "demo:readclue";
/// Nhân vật chính của kịch bản: đề thử 2,5/4 → 3/4, yếu thông hiểu văn nghị luận.
const HERO: usize = 0;
/// Em chưa có bài nào.
const EMPTY: usize = 24;
/// Bài giao, từ cũ đến mới (số ngày trước hôm nay).
const PLAN: [(&str, i64); 6] = [("chiec-ao-len", 13), ("dung-ngai-hoi", 11), ("thu-dieu", 9), ("la-cay-doi-mau", 7), ("doc-sach-moi-ngay", 5), ("tieng-viet-tren-mang", 3)];

#[derive(Deserialize)]
struct Script {
    biet_danh: Vec<String>,
    mo_dau: Vec<String>,
    noi_y: Vec<String>,
    lac_de: Vec<String>,
    van_ban_giao_vien: TeacherText,
}

#[derive(Deserialize)]
struct TeacherText {
    title: String,
    genre: String,
    grade: i16,
    source: String,
    body: String,
    cau_hoi: Vec<TeacherQuestion>,
}

#[derive(Deserialize)]
struct TeacherQuestion {
    skill: String,
    prompt: String,
    rubric: Value,
}

struct Question {
    id: Uuid,
    skill: String,
    answer: Option<i32>,
    rubric: Vec<RubricPoint>,
    points: f64,
}

async fn questions(tx: &mut PgConnection, filter: &str, id: Uuid) -> Result<Vec<Question>> {
    let rows: Vec<(Uuid, String, Option<i32>, Option<Value>, f64)> = sqlx::query_as(&format!(
        "SELECT id, skill, answer_index, rubric, question_points(id) FROM questions WHERE {filter} AND status = 'approved' ORDER BY coalesce(exam_part::int, position), id"
    ))
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, skill, answer, rubric, points)| Question { id, skill, answer, rubric: rubric.and_then(|r| serde_json::from_value(r).ok()).unwrap_or_default(), points })
        .collect())
}

/// Câu trả lời nêu đúng các ý trong `have`, viết bằng nội dung ý; ý nào từ khoá không nhận ra thì kèm
/// từ khoá đầu tiên.
fn write_answer(s: &Script, rng: &mut StdRng, rubric: &[RubricPoint], have: &[bool]) -> String {
    let parts: Vec<String> = rubric
        .iter()
        .zip(have)
        .filter(|(_, h)| **h)
        .map(|(p, _)| {
            let own = p.y.trim().trim_end_matches('.').to_string();
            if p.so_can.is_some() {
                p.tu_khoa.join(", ")
            } else if rule_items(&own, std::slice::from_ref(p)).items[0].dat {
                own
            } else {
                format!("{own} ({})", p.tu_khoa.first().map(String::as_str).unwrap_or_default())
            }
        })
        .collect();
    if parts.is_empty() {
        return s.lac_de.choose(rng).cloned().unwrap_or_default();
    }
    let mut text = s.mo_dau.choose(rng).cloned().unwrap_or_default();
    for (i, p) in parts.iter().enumerate() {
        if i > 0 {
            text.push_str(s.noi_y.choose(rng).map_or(". ", String::as_str));
        }
        text.push_str(p);
    }
    text.push('.');
    text
}

/// Một câu làm bài: chọn đúng/sai hoặc các ý đạt lần đầu, và lần sửa nếu có.
struct Play {
    have: Vec<bool>,
    right: bool,
    revised: Option<Vec<bool>>,
}

/// Ghi một bài nộp đã chấm; trả id bài và điểm lần đầu.
async fn submit(tx: &mut PgConnection, s: &Script, rng: &mut StdRng, member: Uuid, assignment: Uuid, at: DateTime<Utc>, elapsed: Option<i32>, qs: &[Question], plays: &[Play]) -> Result<Uuid> {
    let sid: Uuid = sqlx::query_scalar(
        "INSERT INTO submissions (member_id, assignment_id, passage_id, exam_id, score, created_at, elapsed_seconds) SELECT $1, id, passage_id, exam_id, 0, $3, $4 FROM assignments WHERE id = $2 RETURNING id",
    )
    .bind(member)
    .bind(assignment)
    .bind(at)
    .bind(elapsed)
    .fetch_one(&mut *tx)
    .await?;
    let (mut got, mut all, mut any_revised) = (0.0, 0.0, false);
    for (q, p) in qs.iter().zip(plays) {
        let grade = |text: &str| rule_items(text, &q.rubric);
        let (choice, text, score, items, feedback) = match q.answer {
            Some(a) => (Some(if p.right { a } else { (a + 1) % 4 }), None, if p.right { 1.0 } else { 0.0 }, None, String::new()),
            None => {
                let text = write_answer(s, rng, &q.rubric, &p.have);
                let g = grade(&text);
                (None, Some(text), g.diem, Some(g.snapshot(&q.rubric)), g.goi_y.clone())
            }
        };
        sqlx::query("INSERT INTO submission_answers (submission_id, question_id, skill, choice, text, score, items, feedback, graded_by) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,'rule')")
            .bind(sid)
            .bind(q.id)
            .bind(&q.skill)
            .bind(choice)
            .bind(text)
            .bind(score)
            .bind(items)
            .bind(feedback)
            .execute(&mut *tx)
            .await?;
        got += q.points * f64::from(score);
        all += q.points;
        if let (Some(have), None) = (&p.revised, q.answer) {
            let text = write_answer(s, rng, &q.rubric, have);
            let g = grade(&text);
            any_revised = true;
            sqlx::query("UPDATE submission_answers SET revised_text=$3, revised_score=$4, revised_items=$5, revised_graded_by='rule', revised_at=$6, hint_level=2 WHERE submission_id=$1 AND question_id=$2")
                .bind(sid)
                .bind(q.id)
                .bind(text)
                .bind(g.diem)
                .bind(g.snapshot(&q.rubric))
                .bind(at + Duration::minutes(6))
                .execute(&mut *tx)
                .await?;
        }
    }
    sqlx::query("UPDATE submissions SET score = $2 WHERE id = $1").bind(sid).bind(if all > 0.0 { (got / all) as f32 } else { 0.0 }).execute(&mut *tx).await?;
    if any_revised {
        crate::revision::refresh_revised_score(&mut *tx, sid).await?;
    }
    Ok(sid)
}

/// Bài đề thử của nhân vật chính: tổng 2,5 lần đầu và thêm đúng 0,5 sau khi sửa một câu.
fn hero_exam(qs: &[Question]) -> Option<Vec<Play>> {
    let score = |q: &Question, mask: usize| {
        let total: f64 = q.rubric.iter().map(|p| f64::from(p.trong_so)).sum();
        q.points * q.rubric.iter().enumerate().filter(|(i, _)| mask >> i & 1 == 1).map(|(_, p)| f64::from(p.trong_so)).sum::<f64>() / total
    };
    fn search(qs: &[Question], score: &dyn Fn(&Question, usize) -> f64, left: f64, acc: &mut Vec<usize>) -> bool {
        let Some((q, rest)) = qs.split_first() else { return left.abs() < 1e-6 };
        for mask in (0..1usize << q.rubric.len()).rev() {
            let s = score(q, mask);
            if s <= left + 1e-6 {
                acc.push(mask);
                if search(rest, score, left - s, acc) {
                    return true;
                }
                acc.pop();
            }
        }
        false
    }
    let mut first = Vec::with_capacity(qs.len());
    if qs.iter().any(|q| q.answer.is_some()) || !search(qs, &score, 2.5, &mut first) {
        return None;
    }
    let bits = |q: &Question, mask: usize| (0..q.rubric.len()).map(|i| mask >> i & 1 == 1).collect::<Vec<_>>();
    let (at, better) = qs.iter().enumerate().find_map(|(n, q)| {
        (0..1usize << q.rubric.len()).find(|m| m & first[n] == first[n] && (score(q, *m) - score(q, first[n]) - 0.5).abs() < 1e-6).map(|m| (n, m))
    })?;
    Some(qs.iter().enumerate().map(|(n, q)| Play { have: bits(q, first[n]), right: false, revised: (n == at).then(|| bits(q, better)) }).collect())
}

/// Kết quả dựng lớp mẫu, in ra cho người trình bày.
pub struct Built {
    pub code: String,
    pub submissions: usize,
    pub exam: Option<String>,
}

/// Dựng lại lớp mẫu. Dừng, không ghi gì, khi máy chủ không ở chế độ demo hoặc có lớp của người khác.
pub async fn build(pool: &PgPool, demo_mode: bool, email: &str, script: &str) -> Result<Built> {
    ensure!(demo_mode, "chỉ dựng lớp mẫu khi READCLUE_DEMO_MODE=true (cơ sở dữ liệu demo riêng)");
    let email = email.trim().to_lowercase();
    ensure!(!email.is_empty(), "thiếu email người trình bày (--teacher-email hoặc READCLUE_DEMO_TEACHER_EMAIL)");
    let s: Script = serde_json::from_str(script).context("đọc content/demo/answers.json")?;
    ensure!(s.biet_danh.len() == 25, "lớp mẫu cần đúng 25 biệt danh");
    let mut rng = StdRng::seed_from_u64(28);
    let mut tx = pool.begin().await?;
    let foreign: i64 = sqlx::query_scalar("SELECT count(*) FROM classes WHERE teacher_id IS DISTINCT FROM $1").bind(TEACHER).fetch_one(&mut *tx).await?;
    ensure!(foreign == 0, "cơ sở dữ liệu này có {foreign} lớp không phải lớp mẫu: dừng, không ghi gì");

    // Xoá lớp mẫu và mọi thứ người trình bày đã tạo; giữ tài khoản để phiên đăng nhập còn dùng được.
    sqlx::query("DELETE FROM classes WHERE teacher_id = $1").bind(TEACHER).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM passages WHERE owner_teacher_id = $1").bind(TEACHER).execute(&mut *tx).await?;
    // Tài khoản cùng email đã đăng nhập trước khi có lớp mẫu: nhường định danh Google cho giáo viên mẫu.
    let sub: Option<String> = sqlx::query_scalar("DELETE FROM teachers t WHERE t.id <> $1 AND lower(t.email) = $2 AND NOT EXISTS (SELECT 1 FROM passages WHERE owner_teacher_id = t.id) RETURNING google_sub")
        .bind(TEACHER)
        .bind(&email)
        .fetch_optional(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO teachers (id, google_sub, email, display_name) VALUES ($1, coalesce($3, $4), $2, 'Cô Lan (giả lập)')
         ON CONFLICT (id) DO UPDATE SET google_sub = CASE WHEN teachers.email = EXCLUDED.email AND $3 IS NULL THEN teachers.google_sub ELSE EXCLUDED.google_sub END, email = EXCLUDED.email",
    )
    .bind(TEACHER)
    .bind(&email)
    .bind(sub)
    .bind(TEACHER_SUB)
    .execute(&mut *tx)
    .await?;
    let now = Utc::now();
    let code = "DEMQ9A";
    sqlx::query("INSERT INTO classes (id, name, code, teacher_id, created_at) VALUES ($1, '9A (lớp mẫu)', $2, $3, $4)").bind(CLASS).bind(code).bind(TEACHER).bind(now - Duration::days(14)).execute(&mut *tx).await?;
    let mut members = Vec::new();
    for (i, name) in s.biet_danh.iter().enumerate() {
        let id = Uuid::from_u128(CLASS.as_u128() + 100 + i as u128);
        let token: [u8; 24] = rand::thread_rng().gen();
        sqlx::query("INSERT INTO class_members (id, class_id, nickname, token_hash, parent_consent_at, joined_at) VALUES ($1,$2,$3,$4,$5,$5)")
            .bind(id)
            .bind(CLASS)
            .bind(name)
            .bind(hex::encode(token))
            .bind(now - Duration::days(14))
            .execute(&mut *tx)
            .await?;
        members.push(id);
    }

    // Đầu tuần này theo giờ Việt Nam: mọi bài dùng trong báo cáo của nhân vật chính nằm sau mốc này.
    let local = now + Duration::hours(7);
    let monday = local.date_naive() - Duration::days(i64::from(local.weekday().num_days_from_monday()));
    let week_start = monday.and_time(NaiveTime::MIN).and_utc() - Duration::hours(7);
    let in_week = |part: f64| week_start + Duration::seconds(((now - week_start).num_seconds() as f64 * part) as i64);

    let mut done: Vec<(Uuid, usize)> = Vec::new();
    for (n, (slug, days)) in PLAN.iter().enumerate() {
        let passage: Option<(Uuid, String)> = sqlx::query_as("SELECT id, genre FROM passages WHERE slug = $1").bind(slug).fetch_optional(&mut *tx).await?;
        let (passage, genre) = passage.with_context(|| format!("kho chưa có văn bản {slug}: chạy `seed -- ../content/seed` trước"))?;
        let qs = questions(&mut tx, "passage_id = $1 AND exam_id IS NULL AND kind = 'short'", passage).await?;
        if qs.is_empty() {
            bail!("văn bản {slug} chưa có câu nào được duyệt");
        }
        let given = now - Duration::days(*days);
        let aid: Uuid = sqlx::query_scalar("INSERT INTO assignments (class_id, passage_id, due_at, created_at) VALUES ($1,$2,$3,$4) RETURNING id")
            .bind(CLASS)
            .bind(passage)
            .bind(given + Duration::days(2))
            .bind(given)
            .fetch_one(&mut *tx)
            .await?;
        // Nhân vật chính hụt câu thông hiểu của văn nghị luận; kho chưa có câu ấy được duyệt thì hụt câu vận dụng.
        let weak_skill = if qs.iter().any(|q| q.skill == "thong_hieu") { "thong_hieu" } else { "van_dung" };
        for (i, m) in members.iter().enumerate() {
            // Hai em chưa nộp bài giao gần nhất; một em chưa có bài nào.
            if i == EMPTY || (n == PLAN.len() - 1 && [7, 15].contains(&i)) {
                continue;
            }
            let hero = i == HERO;
            // Sức làm bài rải từ 0,35 đến 0,95; ba em tụt điểm ở hai bài cuối.
            let ability = match i {
                4 | 11 | 19 => if n >= PLAN.len() - 2 { 0.15 } else { 0.95 },
                _ => 0.35 + 0.6 * (i as f64 * 7.0 % 24.0) / 23.0,
            };
            let plays: Vec<Play> = qs
                .iter()
                .map(|q| {
                    // Hụt nghĩa là thiếu một ý, có bài tự bổ sung được.
                    let weak = genre == "nghi_luan" && q.skill == weak_skill;
                    let have: Vec<bool> = q.rubric.iter().enumerate().map(|(k, _)| if hero { !(weak && k + 1 == q.rubric.len()) } else { rng.gen_bool(ability) }).collect();
                    let revised = have.contains(&false).then(|| have.iter().map(|h| *h || (hero && n != 1) || (!hero && rng.gen_bool(0.5))).collect());
                    Play { right: hero || rng.gen_bool(ability), have, revised }
                })
                .collect();
            let at = if hero && genre == "nghi_luan" { in_week(0.2 + 0.1 * n as f64) } else { (given + Duration::minutes(60 + rng.gen_range(0..1800))).min(now - Duration::minutes(5)) };
            done.push((submit(&mut tx, &s, &mut rng, *m, aid, at, None, &qs, &plays).await?, i));
        }
        // Bốn bài đầu đã duyệt xong, để thấy phút chấm.
        if n < 4 {
            sqlx::query("UPDATE assignments SET reviewed_by = $2, reviewed_at = (SELECT least(max(created_at) + interval '40 minutes', now()) FROM submissions WHERE assignment_id = $1) WHERE id = $1")
                .bind(aid)
                .bind(TEACHER)
                .execute(&mut *tx)
                .await?;
        }
    }

    // Đề thử Hà Nội: chỉ khi kho có đề đủ câu đã được giáo viên duyệt.
    let exam: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT e.id, e.title FROM exams e JOIN exam_templates t ON t.id = e.template_id
          WHERE e.source_url IS NULL AND t.code LIKE 'ha-noi%' AND jsonb_array_length(t.parts) = (SELECT count(*) FROM questions q WHERE q.exam_id = e.id AND q.status = 'approved') ORDER BY e.slug LIMIT 1",
    )
    .fetch_optional(&mut *tx)
    .await?;
    if let Some((id, title)) = &exam {
        let qs = questions(&mut tx, "exam_id = $1", *id).await?;
        let hero = hero_exam(&qs).with_context(|| format!("đề {title} không dựng được bài 2,5 điểm rồi sửa thành 3 điểm"))?;
        let given = in_week(0.1);
        let aid: Uuid = sqlx::query_scalar("INSERT INTO assignments (class_id, passage_id, exam_id, due_at, created_at) SELECT $1, passage_id, exam_id, $3, $4 FROM exam_passages WHERE exam_id = $2 ORDER BY slot LIMIT 1 RETURNING id")
            .bind(CLASS)
            .bind(id)
            .bind(now + Duration::days(2))
            .bind(given)
            .fetch_one(&mut *tx)
            .await?;
        for (i, m) in members.iter().enumerate().filter(|(i, _)| *i != EMPTY && ![7, 15].contains(i)) {
            let plays;
            let chosen = if i == HERO {
                &hero
            } else {
                let ability = 0.35 + 0.6 * (i as f64 * 7.0 % 24.0) / 23.0;
                plays = qs.iter().map(|q| Play { have: q.rubric.iter().map(|_| rng.gen_bool(ability)).collect(), right: false, revised: None }).collect::<Vec<_>>();
                &plays
            };
            let minutes = rng.gen_range(35..70);
            done.push((submit(&mut tx, &s, &mut rng, *m, aid, in_week(0.2 + 0.03 * i as f64), Some(minutes * 60), &qs, chosen).await?, i));
        }
    }

    // Khoảng 70% bài đã kiểm, vài ý bị giáo viên đổi; bài của nhân vật chính kiểm hết và giữ nguyên.
    for (sid, i) in &done {
        if *i != HERO && !rng.gen_bool(0.7) {
            continue;
        }
        let answers: Vec<(Uuid, i16, i32)> = sqlx::query_as("SELECT question_id, attempt, jsonb_array_length(items -> 'y') FROM answer_attempts WHERE submission_id = $1 AND items IS NOT NULL ORDER BY question_id, attempt")
            .bind(sid)
            .fetch_all(&mut *tx)
            .await?;
        for (q, attempt, n) in answers {
            let flip: Option<(i32, bool)> = (*i != HERO && n > 0 && rng.gen_bool(0.08)).then(|| (rng.gen_range(0..n), rng.gen_bool(0.5)));
            for change in [flip.map(Some), Some(None)].into_iter().flatten() {
                crate::routes::save_items(&mut tx, *sid, q, attempt, TEACHER, change).await.map_err(|e| anyhow::anyhow!("{}", e.message))?;
            }
        }
        sqlx::query("UPDATE submissions SET reviewed_at = now(), reviewed_by = $2 WHERE id = $1").bind(sid).bind(TEACHER).execute(&mut *tx).await?;
    }

    // Một văn bản riêng vừa dán, câu hỏi còn nháp để trình diễn bước duyệt.
    let t = &s.van_ban_giao_vien;
    let f = features(&t.body, false);
    let pid: Uuid = sqlx::query_scalar(
        "INSERT INTO passages (slug, title, source, license, genre, grade, level, body, features, owner_teacher_id, pasted_at) VALUES ('demo-van-ban-giao-vien',$1,$2,'teacher-use',$3,$4,$5,$6,$7,$8,$9) RETURNING id",
    )
    .bind(&t.title)
    .bind(&t.source)
    .bind(&t.genre)
    .bind(t.grade)
    .bind(f.level as i16)
    .bind(&t.body)
    .bind(serde_json::to_value(&f)?)
    .bind(TEACHER)
    .bind(now - Duration::minutes(12))
    .fetch_one(&mut *tx)
    .await?;
    for (i, q) in t.cau_hoi.iter().enumerate() {
        sqlx::query("INSERT INTO questions (passage_id, position, kind, skill, prompt, rubric, status, origin) VALUES ($1,$2,'short',$3,$4,$5,'draft','ai')")
            .bind(pid)
            .bind(i as i32)
            .bind(&q.skill)
            .bind(&q.prompt)
            .bind(&q.rubric)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(Built { code: code.into(), submissions: done.len(), exam: exam.map(|e| e.1) })
}
