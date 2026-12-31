//! Báo cáo tuần cho phụ huynh (T30, change `add-parent-report`): đọc bài làm của một học sinh trong
//! tuần, dựng báo cáo bằng [`crate::report`], chốt bản giáo viên đã kiểm và ghi lần gửi.

use chrono::{Datelike, Duration, NaiveDate};

use super::classroom::owned;
use super::*;
use crate::report::{self, ExamPart, ItemObs, NextTask, Obs, Report};

fn monday(d: NaiveDate) -> NaiveDate {
    d - Duration::days(i64::from(d.weekday().num_days_from_monday()))
}

#[derive(Deserialize)]
pub(super) struct ReportQuery {
    week: Option<NaiveDate>,
    next: Option<Uuid>,
}

struct Student {
    id: Uuid,
    class_id: Uuid,
    nickname: String,
    class_name: String,
    owner: Option<Uuid>,
}

async fn student(state: &AppState, headers: &HeaderMap, class: Uuid, member: Uuid) -> Result<(crate::auth::Teacher, Student), ApiError> {
    let (teacher, class) = owned(state, headers, class).await?;
    let (nickname, owner): (String, Option<Uuid>) = sqlx::query_as("SELECT m.nickname, c.teacher_id FROM class_members m JOIN classes c ON c.id = m.class_id WHERE m.id = $1 AND m.class_id = $2")
        .bind(member)
        .bind(class.id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("Không tìm thấy học sinh trong lớp."))?;
    Ok((teacher, Student { id: member, class_id: class.id, nickname, class_name: class.name, owner }))
}

/// Điều kiện SQL "bài nộp `s` của học sinh $1 trong tuần bắt đầu $2 (giờ Việt Nam)".
const IN_WEEK: &str = "s.member_id = $1 AND (s.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date BETWEEN $2 AND $2 + 6";

/// Các câu em làm trong tuần (mỗi câu lấy lần gặp đầu tiên), xếp từ cũ đến mới.
async fn observations(state: &AppState, member: Uuid, week: NaiveDate) -> Result<Vec<Obs>, ApiError> {
    let rows: Vec<(Uuid, Uuid, String, String, f32, Option<Value>, Option<Value>, Option<Value>)> = sqlx::query_as(&format!(
        "SELECT o.* FROM (
            SELECT DISTINCT ON (q.id) s.id AS sid, q.id AS qid, f.skill, p.genre, f.score, a1.items AS first_items, a2.items AS revised_items, q.rubric
              FROM submissions s
              JOIN effective_answer_scores f ON f.submission_id = s.id AND f.attempt = 1
              JOIN questions q ON q.id = f.question_id JOIN passages p ON p.id = q.passage_id
              JOIN answer_attempts a1 ON a1.submission_id = s.id AND a1.question_id = q.id AND a1.attempt = 1
              LEFT JOIN answer_attempts a2 ON a2.submission_id = s.id AND a2.question_id = q.id AND a2.attempt = 2
             WHERE {IN_WEEK} ORDER BY q.id, s.created_at) o
         JOIN submissions t ON t.id = o.sid ORDER BY t.created_at, o.qid"
    ))
    .bind(member)
    .bind(week)
    .fetch_all(&state.pool)
    .await?;
    let reviews: Vec<(Uuid, Uuid, i16, i32, bool)> = sqlx::query_as(&format!(
        "SELECT r.submission_id, r.question_id, r.attempt, r.item_index, r.teacher_dat FROM answer_item_reviews r JOIN submissions s ON s.id = r.submission_id WHERE {IN_WEEK}"
    ))
    .bind(member)
    .bind(week)
    .fetch_all(&state.pool)
    .await?;
    let verdict = |sid: Uuid, qid: Uuid, attempt: i16, v: &Value| {
        let i = v["i"].as_i64().unwrap_or(-1);
        reviews.iter().find(|r| r.0 == sid && r.1 == qid && r.2 == attempt && i64::from(r.3) == i).map_or(v["dat"] == true, |r| r.4)
    };
    Ok(rows
        .into_iter()
        .map(|(sid, qid, skill, genre, first, a1, a2, rubric)| {
            let list = |v: &Option<Value>| v.as_ref().and_then(|x| x["y"].as_array().cloned()).unwrap_or_default();
            let revised = list(&a2);
            let items = list(&a1)
                .iter()
                .map(|v| ItemObs {
                    first: verdict(sid, qid, 1, v),
                    revised: revised.iter().find(|r| r["i"] == v["i"]).map(|r| verdict(sid, qid, 2, r)),
                    // Bản lưu bài làm không có gợi ý; gợi ý nằm trong rubric của câu.
                    hint: rubric.as_ref().and_then(|r| r[v["i"].as_u64()? as usize]["goi_y"].as_str()).unwrap_or_default().to_string(),
                })
                .collect();
            Obs { skill, genre, first: f64::from(first), items }
        })
        .collect())
}

/// Đề thi thử nộp muộn nhất trong tuần và số ý của bài đó giáo viên chưa kiểm.
async fn exam_part(state: &AppState, member: Uuid, week: NaiveDate) -> Result<(Option<ExamPart>, i64), ApiError> {
    let row: Option<(Uuid, String, f64, f32, Option<f32>)> = sqlx::query_as(&format!(
        "SELECT s.id, t.province || ' ' || t.exam_year, t.total_points::float8, e.score, e.revised_score
           FROM submissions s JOIN effective_submission_scores e ON e.submission_id = s.id JOIN exams x ON x.id = s.exam_id JOIN exam_templates t ON t.id = x.template_id
          WHERE {IN_WEEK} ORDER BY s.created_at DESC LIMIT 1"
    ))
    .bind(member)
    .bind(week)
    .fetch_optional(&state.pool)
    .await?;
    let Some((sid, mau, thang, first, revised)) = row else { return Ok((None, 0)) };
    let pending: i64 = sqlx::query_scalar(
        "SELECT (SELECT coalesce(sum(jsonb_array_length(items -> 'y')), 0) FROM answer_attempts WHERE submission_id = $1 AND jsonb_typeof(items -> 'y') = 'array')::bigint
              - (SELECT count(*) FROM answer_item_reviews WHERE submission_id = $1)",
    )
    .bind(sid)
    .fetch_one(&state.pool)
    .await?;
    let on = |x: f32| (f64::from(x) * thang * 100.0).round() / 100.0;
    Ok((Some(ExamPart { mau, lan_dau: on(first), sau_sua: revised.map(on), thang }), pending.max(0)))
}

#[derive(Serialize, FromRow)]
struct NextOption {
    id: Uuid,
    title: String,
    da_giao: bool,
}

/// Bài đã duyệt em chưa làm, cùng thể loại ô yếu nhất: bài đã giao trước, rồi bài gần mức em đang đọc.
/// Chưa đủ dữ liệu kỹ năng thì mọi thể loại, bài giao gần nhất trước.
async fn next_options(state: &AppState, s: &Student, week: NaiveDate, genre: Option<&str>) -> Result<Vec<NextOption>, ApiError> {
    Ok(sqlx::query_as(&format!(
        "WITH lv AS (SELECT avg(p.level) AS v FROM submissions s JOIN passages p ON p.id = s.passage_id WHERE {IN_WEEK})
         SELECT p.id, p.title, a.id IS NOT NULL AS da_giao
           FROM passages p LEFT JOIN assignments a ON a.passage_id = p.id AND a.class_id = $3
          WHERE ($4::text IS NULL OR p.genre = $4) AND (p.owner_teacher_id IS NULL OR (p.owner_teacher_id = $5 AND a.id IS NOT NULL)) AND {NOT_EXAM_PASSAGE}
            AND EXISTS (SELECT 1 FROM questions q WHERE q.passage_id = p.id AND q.status = 'approved' AND q.kind = 'short' AND q.exam_id IS NULL)
            AND NOT EXISTS (SELECT 1 FROM submissions s WHERE s.member_id = $1 AND s.passage_id = p.id)
          ORDER BY a.id IS NULL, a.created_at DESC, abs(p.level - coalesce((SELECT v FROM lv), p.level)), p.title LIMIT 40"
    ))
    .bind(s.id)
    .bind(week)
    .bind(s.class_id)
    .bind(genre)
    .bind(s.owner)
    .fetch_all(&state.pool)
    .await?)
}

struct Draft {
    report: Report,
    pending: i64,
    options: Vec<NextOption>,
}

async fn draft(state: &AppState, s: &Student, week: NaiveDate, next: Option<Uuid>) -> Result<Draft, ApiError> {
    let obs = observations(state, s.id, week).await?;
    let (diem, pending) = exam_part(state, s.id, week).await?;
    let ky_nang = report::weakest(&obs);
    let options = next_options(state, s, week, ky_nang.as_ref().map(|k| k.genre.as_str())).await?;
    let picked = match next {
        Some(id) => Some(options.iter().find(|o| o.id == id).ok_or_else(|| ApiError::bad("Bài này không có trong danh sách đề xuất cho em."))?),
        // Thiếu dữ liệu kỹ năng thì chỉ đề xuất bài thầy cô đã giao.
        None => options.first().filter(|o| o.da_giao || ky_nang.is_some()),
    };
    let viec = NextTask {
        passage_id: picked.map(|o| o.id),
        title: picked.map(|o| o.title.clone()),
        da_giao: picked.is_some_and(|o| o.da_giao),
        thao_tac: ky_nang.as_ref().map(|k| report::reading_move(&k.skill).to_string()),
    };
    let day = |d: NaiveDate| d.format("%d/%m").to_string();
    let report = Report {
        biet_danh: s.nickname.clone(),
        lop: s.class_name.clone(),
        tu: day(week),
        den: day(week + Duration::days(6)),
        tong_cau: obs.len(),
        diem,
        ky_nang,
        viec,
    };
    Ok(Draft { report, pending, options })
}

fn report_json(r: &Report) -> Value {
    json!({ "diem": r.score_text(), "ky_nang": r.skill_text(), "viec": r.next_text(), "tong_cau": r.tong_cau, "text": r.text(), "next_passage_id": r.viec.passage_id })
}

/// Kênh phụ huynh đã đồng ý nhận báo cáo, hoặc lý do chưa gửi được.
async fn consent_channel(state: &AppState, member: Uuid) -> Result<Result<String, &'static str>, ApiError> {
    if state.demo {
        return Ok(Err("Dữ liệu giả lập nên không gửi báo cáo."));
    }
    let channel: Option<String> = sqlx::query_scalar("SELECT report_channel FROM consent_records WHERE member_id = $1").bind(member).fetch_optional(&state.pool).await?;
    Ok(match channel {
        None => Err("Chưa có kênh phụ huynh đã đồng ý."),
        Some(c) if c == "khong" => Err("Phụ huynh chọn không nhận báo cáo."),
        Some(c) => Ok(c),
    })
}

/// Mã đặt trước của một hộ: suy từ khoá máy chủ nên không phải lưu mã thật.
fn offer_code(state: &AppState, member: Uuid) -> String {
    state.attempt_key.derive(&format!("dat-truoc:{member}"))
}

/// Liên kết đặt trước khi lớp thử nghiệm đang mở giá; `None` khi không mở.
async fn offer(state: &AppState, s: &Student) -> Result<Option<String>, ApiError> {
    let open: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pilot_classes WHERE class_id = $1 AND price_open_at IS NOT NULL AND ended_at IS NULL)")
        .bind(s.class_id)
        .fetch_one(&state.pool)
        .await?;
    if !open {
        return Ok(None);
    }
    let code = offer_code(state, s.id);
    let hash = hash_token(&code);
    let kept: String = sqlx::query_scalar(
        "INSERT INTO price_offers (member_id, class_id, code_hash) VALUES ($1,$2,$3)
         ON CONFLICT (member_id) DO UPDATE SET code_hash = CASE WHEN price_offers.sent_at IS NULL THEN EXCLUDED.code_hash ELSE price_offers.code_hash END
         RETURNING code_hash",
    )
    .bind(s.id)
    .bind(s.class_id)
    .bind(&hash)
    .fetch_one(&state.pool)
    .await?;
    // Khoá máy chủ đã đổi sau lần gửi: liên kết cũ vẫn dùng được nhưng không dựng lại được để hiện.
    Ok((kept == hash).then_some(code))
}

pub(super) async fn get_report(State(state): State<AppState>, headers: HeaderMap, Path((class, member)): Path<(Uuid, Uuid)>, Query(q): Query<ReportQuery>) -> ApiResult<Value> {
    let (_, s) = student(&state, &headers, class, member).await?;
    let week = monday(q.week.unwrap_or_else(crate::pilot::today));
    let d = draft(&state, &s, week, q.next).await?;
    let saved: Vec<(Uuid, i16, Value, String, DateTime<Utc>, Option<String>, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT id, version, content, source_hash, reviewed_at, sent_channel, sent_at FROM parent_reports WHERE member_id = $1 AND week_start = $2 ORDER BY version DESC",
    )
    .bind(s.id)
    .bind(week)
    .fetch_all(&state.pool)
    .await?;
    let channel = consent_channel(&state, s.id).await?;
    let offer = offer(&state, &s).await?;
    let send_failed: Option<bool> = sqlx::query_scalar("SELECT send_failed FROM price_offers WHERE member_id = $1").bind(s.id).fetch_optional(&state.pool).await?;
    Ok(Json(json!({
        "nickname": s.nickname, "class_name": s.class_name, "week": week, "demo": state.demo,
        "draft": report_json(&d.report),
        "options": d.options,
        "pending_items": d.pending, "can_review": d.pending == 0,
        "has_new_data": saved.first().is_some_and(|v| v.3 != d.report.source_hash()),
        "versions": saved.into_iter().map(|(id, version, content, _, at, ch, sent)| json!({
            "id": id, "version": version, "content": content, "reviewed_at": at, "sent_channel": ch, "sent_at": sent })).collect::<Vec<_>>(),
        "channel": channel.as_ref().ok(), "send_block_reason": channel.as_ref().err(),
        "offer_code": offer, "send_failed": send_failed.unwrap_or(false),
    })))
}

#[derive(Deserialize)]
pub(super) struct ReviewReportIn {
    week: NaiveDate,
    next_passage_id: Option<Uuid>,
}

/// "Đã kiểm": chốt bản đang tính thành một bản mới. Từ chối khi đề thi thử còn ý chưa kiểm.
pub(super) async fn review_report(State(state): State<AppState>, headers: HeaderMap, Path((class, member)): Path<(Uuid, Uuid)>, Json(r): Json<ReviewReportIn>) -> ApiResult<Value> {
    let (teacher, s) = student(&state, &headers, class, member).await?;
    let week = monday(r.week);
    let d = draft(&state, &s, week, r.next_passage_id).await?;
    if d.pending > 0 {
        return Err(ApiError::conflict(format!("Đề thi thử trong báo cáo còn {} ý thầy cô chưa kiểm.", d.pending)));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO parent_reports (member_id, week_start, version, content, source_hash, next_passage_id, reviewed_by)
         SELECT $1, $2, coalesce(max(version), 0) + 1, $3, $4, $5, $6 FROM parent_reports WHERE member_id = $1 AND week_start = $2 RETURNING id",
    )
    .bind(s.id)
    .bind(week)
    .bind(report_json(&d.report))
    .bind(d.report.source_hash())
    .bind(d.report.viec.passage_id)
    .bind(teacher.id)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
pub(super) struct SentIn {
    /// `true`: lần gửi không tới phụ huynh (ra khỏi mẫu số chấp nhận giá).
    #[serde(default)]
    loi: bool,
}

/// Đánh dấu đã gửi (qua kênh phụ huynh đồng ý) hoặc gửi lỗi. Ứng dụng không tự gửi gì.
pub(super) async fn mark_sent(State(state): State<AppState>, headers: HeaderMap, Path((class, id)): Path<(Uuid, Uuid)>, Json(b): Json<SentIn>) -> ApiResult<Value> {
    let class = owned(&state, &headers, class).await?.1;
    let member: Uuid = sqlx::query_scalar("SELECT r.member_id FROM parent_reports r JOIN class_members m ON m.id = r.member_id WHERE r.id = $1 AND m.class_id = $2")
        .bind(id)
        .bind(class.id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("Không tìm thấy báo cáo."))?;
    let channel = consent_channel(&state, member).await?.map_err(|why| ApiError(StatusCode::FORBIDDEN, why.into()))?;
    let mut tx = state.pool.begin().await?;
    sqlx::query("UPDATE parent_reports SET sent_channel = CASE WHEN $3 THEN NULL ELSE $2 END, sent_at = CASE WHEN $3 THEN NULL ELSE coalesce(sent_at, now()) END WHERE id = $1")
        .bind(id)
        .bind(&channel)
        .bind(b.loi)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE price_offers SET send_failed = $2, sent_at = CASE WHEN $2 THEN sent_at ELSE coalesce(sent_at, now()) END WHERE member_id = $1")
        .bind(member)
        .bind(b.loi)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(json!({ "sent_channel": if b.loi { None } else { Some(channel) } })))
}
