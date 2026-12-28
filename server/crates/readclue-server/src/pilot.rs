//! Lớp thử nghiệm (T29, change `prepare-pilot`): ghi danh, chia nhóm, mở giá, kết thúc và số liệu.
//! Các bước vận hành chạy bằng `cargo run --bin pilot`; số liệu đọc ở `/api/pilot/stats`. Không
//! hàm nào ở đây trả biệt danh.

use anyhow::{bail, ensure, Context, Result};
use chrono::{NaiveDate, Utc};
use rand::seq::SliceRandom;
use rand::Rng;
use serde_json::{json, Value};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

/// Đề sau mở vào ngày 14 (ngày 1 cộng 13).
pub const POST_DAY: i64 = 13;

/// Ngày hôm nay theo giờ Việt Nam.
pub fn today() -> NaiveDate {
    (Utc::now() + chrono::Duration::hours(7)).date_naive()
}

async fn class_id(tx: &mut PgConnection, code: &str) -> Result<Uuid> {
    sqlx::query_scalar("SELECT id FROM classes WHERE code = $1").bind(code.trim().to_uppercase()).fetch_optional(&mut *tx).await?.context("không có lớp nào mang mã này")
}

async fn active_class(tx: &mut PgConnection, code: &str) -> Result<Uuid> {
    let id = class_id(tx, code).await?;
    let active: Option<bool> = sqlx::query_scalar("SELECT ended_at IS NULL FROM pilot_classes WHERE class_id = $1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?;
    match active {
        Some(true) => Ok(id),
        Some(false) => bail!("thử nghiệm của lớp này đã kết thúc"),
        None => bail!("lớp này chưa ghi danh thử nghiệm"),
    }
}

/// Ghi danh lớp: từ chối khi còn học sinh chưa có hồ sơ đồng ý; một nửa làm đề A trước, nửa kia đề
/// B trước; giao sẵn hai đề cho lớp. Trả số học sinh.
pub async fn enroll(pool: &PgPool, code: &str, day1: NaiveDate, exam_a: Uuid, exam_b: Uuid, rng: &mut impl Rng) -> Result<usize> {
    let mut tx = pool.begin().await?;
    let class = class_id(&mut tx, code).await?;
    let mut members: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM class_members WHERE class_id = $1 ORDER BY id").bind(class).fetch_all(&mut *tx).await?;
    ensure!(!members.is_empty(), "lớp chưa có học sinh");
    let waiting: i64 = sqlx::query_scalar("SELECT count(*) FROM class_members m WHERE m.class_id = $1 AND NOT EXISTS (SELECT 1 FROM consent_records c WHERE c.member_id = m.id)")
        .bind(class)
        .fetch_one(&mut *tx)
        .await?;
    ensure!(waiting == 0, "còn {waiting} học sinh chưa có hồ sơ đồng ý");
    let done = sqlx::query("INSERT INTO pilot_classes (class_id, day1, exam_a, exam_b) VALUES ($1,$2,$3,$4) ON CONFLICT DO NOTHING")
        .bind(class)
        .bind(day1)
        .bind(exam_a)
        .bind(exam_b)
        .execute(&mut *tx)
        .await
        .context("ghi danh lớp (kiểm lại mã hai đề)")?;
    ensure!(done.rows_affected() == 1, "lớp này đã ghi danh rồi");
    members.shuffle(rng);
    let half = members.len().div_ceil(2);
    for (i, m) in members.iter().enumerate() {
        sqlx::query("INSERT INTO pilot_members (member_id, exam_order) VALUES ($1,$2)").bind(m).bind(if i < half { "AB" } else { "BA" }).execute(&mut *tx).await?;
    }
    sqlx::query("INSERT INTO pilot_teachers (teacher_id) SELECT teacher_id FROM classes WHERE id = $1 AND teacher_id IS NOT NULL ON CONFLICT DO NOTHING").bind(class).execute(&mut *tx).await?;
    for exam in [exam_a, exam_b] {
        let done = sqlx::query(
            "INSERT INTO assignments (class_id, passage_id, exam_id) SELECT $1, passage_id, exam_id FROM exam_passages WHERE exam_id = $2 ORDER BY slot LIMIT 1
             ON CONFLICT (class_id, passage_id) DO UPDATE SET due_at = assignments.due_at",
        )
        .bind(class)
        .bind(exam)
        .execute(&mut *tx)
        .await?;
        ensure!(done.rows_affected() == 1, "đề {exam} không có văn bản");
    }
    tx.commit().await?;
    Ok(members.len())
}

/// Học sinh được xác nhận khi lớp đang thử nghiệm: nhận mã giả, quá ngày 1 thì ghi là bắt đầu muộn.
pub async fn join_late(tx: &mut PgConnection, class: Uuid, member: Uuid) -> Result<(), sqlx::Error> {
    let order = if rand::thread_rng().gen() { "AB" } else { "BA" };
    sqlx::query(
        "INSERT INTO pilot_members (member_id, exam_order, late) SELECT $2, $3, $4 > day1 FROM pilot_classes WHERE class_id = $1 AND ended_at IS NULL
         ON CONFLICT DO NOTHING",
    )
    .bind(class)
    .bind(member)
    .bind(order)
    .bind(today())
    .execute(&mut *tx)
    .await?;
    Ok(())
}

/// Xếp học sinh (đã sắp theo điểm giảm dần) vào hai nhóm: chia hai nửa cao/thấp, xáo trộn trong mỗi
/// nửa rồi chia xen kẽ, nên mỗi nửa hai nhóm chênh nhau không quá 1 em.
fn split_groups<T: Copy>(sorted: &[T], rng: &mut impl Rng) -> Vec<(T, &'static str)> {
    let mut out = Vec::new();
    let (high, low) = sorted.split_at(sorted.len().div_ceil(2));
    let mut turn = rng.gen_range(0..2);
    for half in [high, low] {
        let mut half = half.to_vec();
        half.shuffle(rng);
        for m in half {
            out.push((m, ["gv_giao", "tu_chon"][turn % 2]));
            turn += 1;
        }
    }
    out
}

/// Chia nhóm sau khi đề trước đóng: chỉ em bắt đầu ngày 1 và đã nộp đề trước. Trả số em mỗi nhóm.
pub async fn group(pool: &PgPool, code: &str, rng: &mut impl Rng) -> Result<(usize, usize)> {
    let mut tx = pool.begin().await?;
    let class = active_class(&mut tx, code).await?;
    let grouped: bool = sqlx::query_scalar("SELECT grouped_at IS NOT NULL FROM pilot_classes WHERE class_id = $1").bind(class).fetch_one(&mut *tx).await?;
    ensure!(!grouped, "lớp này đã chia nhóm rồi");
    let sorted: Vec<Uuid> = sqlx::query_scalar(
        "SELECT pm.member_id FROM pilot_members pm JOIN class_members m ON m.id = pm.member_id JOIN pilot_classes pc ON pc.class_id = m.class_id
         JOIN submissions s ON s.member_id = pm.member_id AND s.exam_id = CASE pm.exam_order WHEN 'AB' THEN pc.exam_a ELSE pc.exam_b END
         JOIN effective_submission_scores e ON e.submission_id = s.id
         WHERE m.class_id = $1 AND NOT pm.late ORDER BY e.score DESC, pm.pseudo_id",
    )
    .bind(class)
    .fetch_all(&mut *tx)
    .await?;
    ensure!(!sorted.is_empty(), "chưa có học sinh nào nộp đề trước");
    let groups = split_groups(&sorted, rng);
    for (m, g) in &groups {
        sqlx::query("UPDATE pilot_members SET nhom = $2 WHERE member_id = $1").bind(m).bind(g).execute(&mut *tx).await?;
    }
    sqlx::query("UPDATE pilot_classes SET grouped_at = now() WHERE class_id = $1").bind(class).execute(&mut *tx).await?;
    tx.commit().await?;
    let a = groups.iter().filter(|g| g.1 == "gv_giao").count();
    Ok((a, groups.len() - a))
}

/// Mở giai đoạn gửi báo cáo kèm giá.
pub async fn open_price(pool: &PgPool, code: &str) -> Result<()> {
    let mut tx = pool.begin().await?;
    let class = active_class(&mut tx, code).await?;
    sqlx::query("UPDATE pilot_classes SET price_open_at = coalesce(price_open_at, now()) WHERE class_id = $1").bind(class).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

/// Kết thúc: chốt số liệu rồi xoá mọi đường nối mã giả với học sinh, giáo viên và liên kết đặt trước.
pub async fn end(pool: &PgPool, code: &str) -> Result<Value> {
    let mut tx = pool.begin().await?;
    let class = active_class(&mut tx, code).await?;
    let stats = class_stats(&mut tx, class).await?;
    sqlx::query("DELETE FROM pilot_members WHERE member_id IN (SELECT id FROM class_members WHERE class_id = $1)").bind(class).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM price_offers WHERE class_id = $1").bind(class).execute(&mut *tx).await?;
    sqlx::query("UPDATE pilot_classes SET ended_at = now(), final_stats = $2 WHERE class_id = $1").bind(class).bind(&stats).execute(&mut *tx).await?;
    sqlx::query(
        "DELETE FROM pilot_teachers t WHERE NOT EXISTS (SELECT 1 FROM classes c JOIN pilot_classes pc ON pc.class_id = c.id WHERE c.teacher_id = t.teacher_id AND pc.ended_at IS NULL)",
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(stats)
}

// ---------- Số liệu ----------

/// Tổng phút của hợp các khoảng [đầu, cuối] (khoảng trùng tính một lần).
fn union_minutes(mut spans: Vec<(i64, i64)>) -> i64 {
    spans.retain(|s| s.1 > s.0);
    spans.sort_unstable();
    let (mut total, mut end) = (0, i64::MIN);
    for (a, b) in spans {
        total += (b - a.max(end)).max(0);
        end = end.max(b);
    }
    (total + 30) / 60
}

pub fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    match n {
        0 => None,
        _ if n % 2 == 1 => Some(v[n / 2]),
        _ => Some((v[n / 2 - 1] + v[n / 2]) / 2.0),
    }
}

/// Một chỉ số: tử, mẫu, tỉ lệ, ngưỡng và số trường hợp thiếu dữ liệu.
fn metric(tu: i64, mau: i64, nguong: Option<f64>, thieu: i64) -> Value {
    let ty_le = (mau > 0).then(|| tu as f64 / mau as f64);
    json!({ "tu": tu, "mau": mau, "ty_le": ty_le, "nguong": nguong, "thieu": thieu })
}

/// Số liệu của một lớp thử nghiệm; lớp đã kết thúc trả bản đã chốt.
pub async fn class_stats(c: &mut PgConnection, class: Uuid) -> Result<Value> {
    let (day1, exam_a, exam_b, ended, code, teacher): (NaiveDate, Uuid, Uuid, Option<Value>, String, Option<Uuid>) = sqlx::query_as(
        "SELECT pc.day1, pc.exam_a, pc.exam_b, pc.final_stats, c.code, c.teacher_id FROM pilot_classes pc JOIN classes c ON c.id = pc.class_id WHERE pc.class_id = $1",
    )
    .bind(class)
    .fetch_one(&mut *c)
    .await?;
    if let Some(done) = ended {
        return Ok(done);
    }
    let (confirmed, total): (i64, i64) = sqlx::query_as("SELECT count(r.member_id), count(*) FROM class_members m LEFT JOIN consent_records r ON r.member_id = m.id WHERE m.class_id = $1")
        .bind(class)
        .fetch_one(&mut *c)
        .await?;

    // E3: quay lại ngày 7. (nhóm, bắt đầu muộn, nộp đề trước ngày 1, nộp bài luyện ngày 7)
    let back: Vec<(Option<String>, bool, bool, bool)> = sqlx::query_as(
        "SELECT pm.nhom, pm.late,
                EXISTS (SELECT 1 FROM events e WHERE e.pseudo_id = pm.pseudo_id AND e.kind = 'nop_de_truoc' AND (e.at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date = $2),
                EXISTS (SELECT 1 FROM events e WHERE e.pseudo_id = pm.pseudo_id AND e.kind = 'nop_bai_luyen' AND (e.at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date = $2 + 6)
         FROM pilot_members pm JOIN class_members m ON m.id = pm.member_id WHERE m.class_id = $1",
    )
    .bind(class)
    .bind(day1)
    .fetch_all(&mut *c)
    .await?;
    let day7 = |g: Option<&str>| {
        let base: Vec<_> = back.iter().filter(|b| !b.1 && b.2 && (g.is_none() || b.0.as_deref() == g)).collect();
        metric(base.iter().filter(|b| b.3).count() as i64, base.len() as i64, Some(0.4), 0)
    };
    let late = back.iter().filter(|b| b.1).count();

    // Đề trước/sau: điểm lần đầu 0–1 theo thứ tự đề của từng em.
    let pairs: Vec<(Option<f64>, Option<f64>)> = sqlx::query_as(
        "SELECT (SELECT max(e.score)::float8 FROM submissions s JOIN effective_submission_scores e ON e.submission_id = s.id WHERE s.member_id = pm.member_id AND s.exam_id = CASE pm.exam_order WHEN 'AB' THEN $2 ELSE $3 END),
                (SELECT max(e.score)::float8 FROM submissions s JOIN effective_submission_scores e ON e.submission_id = s.id WHERE s.member_id = pm.member_id AND s.exam_id = CASE pm.exam_order WHEN 'AB' THEN $3 ELSE $2 END)
         FROM pilot_members pm JOIN class_members m ON m.id = pm.member_id WHERE m.class_id = $1",
    )
    .bind(class)
    .bind(exam_a)
    .bind(exam_b)
    .fetch_all(&mut *c)
    .await?;
    let both: Vec<(f64, f64)> = pairs.iter().filter_map(|p| Some((p.0?, p.1?))).collect();
    let mean = |f: fn(&(f64, f64)) -> f64| (!both.is_empty()).then(|| both.iter().map(f).sum::<f64>() / both.len() as f64);
    let dropped = pairs.iter().filter(|p| p.0.is_some() && p.1.is_none()).count();

    // E2: ý mô hình chấm giáo viên đổi; chấm từ khoá báo riêng.
    let edits: Vec<(String, i64, i64)> = sqlx::query_as(
        "SELECT r.cach_cham, count(*), count(*) FILTER (WHERE r.teacher_dat <> r.ai_dat) FROM answer_item_reviews r
         JOIN submissions s ON s.id = r.submission_id JOIN class_members m ON m.id = s.member_id
         WHERE m.class_id = $1 AND (s.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date BETWEEN $2 AND $2 + 13 GROUP BY 1",
    )
    .bind(class)
    .bind(day1)
    .fetch_all(&mut *c)
    .await?;
    let graded: i64 = sqlx::query_scalar(
        "SELECT coalesce(sum(jsonb_array_length(a.items -> 'y')), 0)::bigint FROM answer_attempts a
         JOIN submissions s ON s.id = a.submission_id JOIN class_members m ON m.id = s.member_id
         WHERE m.class_id = $1 AND a.items ->> 'cach_cham' = 'model' AND (s.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date BETWEEN $2 AND $2 + 13",
    )
    .bind(class)
    .bind(day1)
    .fetch_one(&mut *c)
    .await?;
    let edit = |how: &str| edits.iter().find(|e| e.0 == how).map_or((0, 0), |e| (e.1, e.2));
    let ((mn, me), (rn, re)) = (edit("model"), edit("rule"));

    let (as_is, edited, rejected): (i64, i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE q.status = 'approved' AND NOT q.edited_before_review), count(*) FILTER (WHERE q.status = 'approved' AND q.edited_before_review),
                count(*) FILTER (WHERE q.status = 'rejected')
         FROM questions q JOIN passages p ON p.id = q.passage_id
         WHERE q.origin = 'ai' AND p.owner_teacher_id = $1 AND (q.reviewed_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date BETWEEN $2 AND $2 + 13",
    )
    .bind(teacher)
    .bind(day1)
    .fetch_one(&mut *c)
    .await?;
    let decided = as_is + edited + rejected;

    // E4: chỉ tính lựa chọn trong 72 giờ; lần gửi lỗi ra khỏi mẫu số.
    let (accepted, sent, failed, late_answers, views, preorders): (i64, i64, i64, i64, i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE response = 'chap_nhan' AND NOT late AND NOT send_failed), count(*) FILTER (WHERE NOT send_failed),
                count(*) FILTER (WHERE send_failed), count(*) FILTER (WHERE late), coalesce(sum(views), 0)::bigint, count(preordered_at)
         FROM price_offers WHERE class_id = $1 AND (sent_at IS NOT NULL OR send_failed)",
    )
    .bind(class)
    .fetch_one(&mut *c)
    .await?;

    Ok(json!({
        "lop": code, "day1": day1,
        "xac_nhan": metric(confirmed, total, Some(1.0), total - confirmed),
        "ngay7": { "chung": day7(None), "gv_giao": day7(Some("gv_giao")), "tu_chon": day7(Some("tu_chon")), "bat_dau_muon": late },
        "e1": teacher_time(c, class, teacher, day1).await?,
        "e2": { "sua": metric(me, mn, Some(0.15), 0), "do_phu": metric(mn, graded, None, graded - mn), "tu_khoa": metric(re, rn, None, 0) },
        "duyet_ai": { "nguyen": metric(as_is, decided, None, 0), "sua_roi_duyet": metric(edited, decided, None, 0), "loai": metric(rejected, decided, None, 0) },
        "truoc_sau": { "du_hai_de": both.len(), "bo_do": dropped, "truoc": mean(|p| p.0), "sau": mean(|p| p.1) },
        "gia": { "chap_nhan": metric(accepted, sent, Some(0.3), 0), "gui_loi": failed, "phan_hoi_muon": late_answers, "luot_xem": views, "dat_truoc": preorders },
    }))
}

/// E1: phút soạn (dán → giao lần đầu) và phút chấm (bài nộp đầu → duyệt xong) của giáo viên lớp này,
/// khoảng trùng tính một lần, trừ phút chờ và cộng việc ngoài ứng dụng, so với mốc tuần 0.
async fn teacher_time(c: &mut PgConnection, class: Uuid, teacher: Option<Uuid>, day1: NaiveDate) -> Result<Value> {
    let mut spans: Vec<(i64, i64)> = sqlx::query_as(
        "SELECT extract(epoch FROM pasted_at)::bigint, extract(epoch FROM first_assigned_at)::bigint FROM passages
         WHERE owner_teacher_id = $1 AND pasted_at IS NOT NULL AND first_assigned_at IS NOT NULL AND (pasted_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date BETWEEN $2 AND $2 + 13",
    )
    .bind(teacher)
    .bind(day1)
    .fetch_all(&mut *c)
    .await?;
    let graded: Vec<(Option<i64>, Option<i64>, i32, i32)> = sqlx::query_as(
        "SELECT extract(epoch FROM (SELECT min(created_at) FROM submissions s WHERE s.assignment_id = a.id))::bigint, extract(epoch FROM a.reviewed_at)::bigint,
                coalesce(t.wait_min, 0), coalesce(t.outside_min, 0)
         FROM assignments a LEFT JOIN teacher_time_adjust t ON t.assignment_id = a.id WHERE a.class_id = $1",
    )
    .bind(class)
    .fetch_all(&mut *c)
    .await?;
    let missing = graded.iter().filter(|g| g.0.is_some() && g.1.is_none()).count();
    spans.extend(graded.iter().filter_map(|g| Some((g.0?, g.1?))));
    let adjust: i64 = graded.iter().filter(|g| g.1.is_some()).map(|g| i64::from(g.3) - i64::from(g.2)).sum();
    let minutes = (union_minutes(spans) + adjust).max(0);
    let base: Option<(Option<i32>, Option<i32>)> = sqlx::query_as("SELECT prep_min, grading_min FROM pilot_teachers WHERE teacher_id = $1").bind(teacher).fetch_optional(&mut *c).await?;
    let before = base.map_or(0, |b| i64::from(b.0.unwrap_or(0)) + i64::from(b.1.unwrap_or(0)));
    let saved = (before > 0).then(|| (before - minutes) as f64 / before as f64);
    Ok(json!({ "phut_cu": before, "phut_moi": minutes, "tiet_kiem": saved, "nguong": 0.3, "chua_duyet_xong": missing, "can_do_lai": before == 0 }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    #[test]
    fn chia_nhom_can_bang_trong_moi_nua() {
        for seed in 0..20 {
            for n in [20usize, 19, 7, 1] {
                let ids: Vec<usize> = (0..n).collect();
                let g = split_groups(&ids, &mut StdRng::seed_from_u64(seed));
                let count = |f: &dyn Fn(usize) -> bool| {
                    let c = |name| g.iter().filter(|x| f(x.0) && x.1 == name).count() as i64;
                    (c("gv_giao") - c("tu_chon")).abs()
                };
                assert_eq!(g.len(), n);
                assert!(count(&|i| i < n.div_ceil(2)) <= 1 && count(&|i| i >= n.div_ceil(2)) <= 1 && count(&|_| true) <= 1, "n={n} seed={seed}");
            }
        }
    }

    #[test]
    fn khoang_trung_tinh_mot_lan_va_trung_vi() {
        assert_eq!(union_minutes(vec![(0, 3600), (1800, 5400), (7200, 7800), (9000, 8000)]), 100);
        assert_eq!(union_minutes(vec![(0, 3600), (600, 1200)]), 60);
        assert_eq!((median(vec![]), median(vec![0.3, 0.1, 0.2]), median(vec![1.0, 2.0])), (None, Some(0.2), Some(1.5)));
    }
}
