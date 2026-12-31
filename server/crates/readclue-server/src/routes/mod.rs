//! Các đường API. Kiểu dữ liệu và hàm dùng chung nằm ở đây; mỗi nhóm đường một module con:
//! `practice` (luyện tập ẩn danh, xếp mức), `classroom` (học sinh trong lớp, giáo viên),
//! `review` (duyệt kho câu hỏi), `exam` (đề thi thử), `exam_bank` (kho đề thật, luyện theo dạng), `attention` (thẻ "ai cần chú ý" đầu bảng điểm),
//! `consent` (phiếu đồng ý, xoá dữ liệu), `parent_report` (báo cáo tuần), `pilot` (lớp thử nghiệm),
//! `revise` (sửa một lần và bỏ sửa sau lần nộp đầu), `explain` (kho lời giải, "Chưa hiểu").

// Hàng SQL được đọc thẳng thành tuple ngay tại chỗ truy vấn; đặt tên kiểu cho từng truy vấn chỉ
// làm mã khó đọc hơn.
#![allow(clippy::type_complexity)]


mod attention;
mod classroom;
mod clips;
mod consent;
mod exam;
mod exam_bank;
mod explain;
mod gradebook;
mod hints;
mod parent_report;
mod pilot;
mod practice;
mod review;
mod revise;
mod teacher_content;
mod tutor;

use classroom::*;
use exam::*;
use exam_bank::*;
pub use clips::{clip_key, lines_to_record};
pub use tutor::Tutor;
pub(crate) use gradebook::save_items;
use gradebook::*;
use hints::*;
use practice::*;
use review::*;
use revise::*;
use teacher_content::*;

use std::collections::BTreeMap;

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{delete, get, patch, post, put};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use llm_gateway::Task;
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use uuid::Uuid;

use crate::attempt::{self, QuestionState};
use crate::chua_bai::{self, Loi};
use crate::grading::{self, ChamY, Fallback, ItemGrade, RubricPoint, PASS};
use crate::revision::{self, TrangThai};
use crate::text::{self, split_sentences, Anchor, Sentence, SpanAnchor};
use crate::{ApiError, AppState};

type ApiResult<T> = Result<Json<T>, ApiError>;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/passages", get(list_passages))
        .route("/api/passages/:id", get(get_passage))
        .route("/api/passages/:id/grade", post(grade))
        .route("/api/passages/:id/revise", post(revise))
        .route("/api/passages/:id/reveal", post(reveal))
        .route("/api/placement/items", get(placement_items))
        .route("/api/questions/:id/check", post(check_answer))
        .route("/api/questions/:id/hint", post(hint))
        .route("/api/questions/:id/co-doc", post(read_aloud))
        .route("/api/questions/:id/giai-thich", post(explain::explain_again))
        .route("/api/join", post(join_class))
        .route("/api/me", get(me))
        .route("/api/auth/login", post(crate::auth::login))
        .route("/api/auth/me", get(crate::auth::me))
        .route("/api/auth/logout", post(crate::auth::logout))
        .route("/api/classes/lookup", get(lookup_class))
        // Giáo viên: mọi đường qua phiên tài khoản (`current_teacher`) và lớp phải thuộc giáo viên (`owned_class`).
        .route("/api/teacher/classes", get(list_owned_classes).post(create_owned_class))
        .route("/api/teacher/classes/:id", get(class_detail))
        .route("/api/teacher/classes/:id/assignments", post(create_assignment))
        .route("/api/teacher/classes/:id/exam-assignments", post(assign_exam))
        .route("/api/teacher/classes/:id/gradebook", get(gradebook))
        .route("/api/teacher/classes/:id/submissions/:sid", get(submission_detail))
        .route("/api/teacher/classes/:id/submissions/:sid/items", put(review_item))
        .route("/api/teacher/classes/:id/submissions/:sid/reviewed", post(mark_reviewed))
        .route("/api/teacher/classes/:id/assignments/:aid/done", post(assignment_done))
        .route("/api/teacher/classes/:id/export.csv", get(export_csv))
        .route("/api/teacher/classes/:id/ai-agreement", get(ai_agreement))
        .route("/api/teacher/classes/:id/members/:mid", delete(consent::delete_member))
        .route("/api/teacher/classes/:id/members/:mid/consent", post(consent::confirm))
        .route("/api/teacher/classes/:id/members/:mid/report", get(parent_report::get_report))
        .route("/api/teacher/classes/:id/members/:mid/report/review", post(parent_report::review_report))
        .route("/api/teacher/classes/:id/reports/:rid/sent", post(parent_report::mark_sent))
        .route("/api/teacher/classes/:id/deletion-requests/:rid", delete(consent::dismiss_request))
        .route("/api/teacher/classes/:id/assignments/:aid/time-adjust", put(pilot::time_adjust))
        .route("/api/teacher/pilot/baseline", put(pilot::baseline))
        .route("/api/teacher/account", get(consent::account_footprint).delete(consent::delete_account))
        .route("/api/teacher/classes/:id/rotate-code", post(rotate_code))
        .route("/api/teacher/claim", post(claim_class))
        // Văn bản riêng của giáo viên (T32).
        .route("/api/teacher/passages", get(my_passages).post(import_passage))
        .route("/api/teacher/passages/:id", delete(delete_passage))
        .route("/api/teacher/passages/:id/questions", get(my_questions).post(add_question))
        .route("/api/teacher/passages/:id/draft-questions", post(draft_mine))
        .route("/api/teacher/questions/:id", patch(update_mine))
        // Phụ huynh: chính sách, yêu cầu xoá, đặt trước (T29). Không cần tài khoản.
        .route("/api/policy", get(consent::policy))
        .route("/api/deletion-requests", post(consent::request_deletion))
        .route("/api/preorder/:code", get(pilot::preorder_view).post(pilot::preorder_answer))
        .route("/api/pilot/events", post(pilot::event))
        .route("/api/pilot/stats", get(pilot::stats))
        // Đường theo khoá giáo viên cũ đã bỏ (T27-2): trả 401 khi không có phiên để trang cũ về màn đăng nhập.
        .route("/api/classes", post(retired_teacher_route))
        .route("/api/teacher/class", get(retired_teacher_route))
        .route("/api/teacher/assignments", post(retired_teacher_route))
        .route("/api/teacher/gradebook", get(retired_teacher_route))
        .route("/api/teacher/submissions/:id", get(retired_teacher_route))
        .route("/api/review/questions", get(review_questions))
        .route("/api/review/questions/:id", patch(update_question))
        .route("/api/review/passages/:id/draft-questions", post(draft_questions))
        // Hỏi cô 1-1 và phần nói, nghe.
        .route("/api/hoi-co", post(tutor::ask))
        .route("/api/hoi-co/:id/tieng", get(tutor::speak))
        .route("/api/hoi-co/:id/bao-sai", post(tutor::report))
        .route("/api/nghe", post(tutor::listen))
        .route("/api/review/giai-thich", get(explain::variants).patch(explain::review_variants))
        .route("/api/review/tutor-reports", get(tutor::reports))
        .route("/api/review/tutor-reports/:id/done", post(tutor::report_done))
        .route("/api/exams", get(list_exams))
        .route("/api/exams/:id", get(get_exam))
        .route("/api/exams/:id/submit", post(submit_exam))
        .route("/api/exams/:id/revise", post(revise_exam))
        .route("/api/exams/:id/reveal", post(reveal_exam))
        .route("/api/exam-bank", get(bank_list))
        .route("/api/exam-bank/question-types", get(bank_question_types))
        .route("/api/exam-bank/questions", get(bank_questions))
        .route("/api/exam-bank/questions/:id/grade", post(bank_grade))
}

// ---------- Kiểu dữ liệu ----------

#[derive(Debug, FromRow)]
#[cfg_attr(test, derive(Default))]
struct PassageRow {
    id: Uuid,
    slug: String,
    title: String,
    author: Option<String>,
    source: Option<String>,
    license: String,
    genre: String,
    grade: i16,
    level: i16,
    body: String,
    /// Chủ của văn bản riêng; `None` = kho chung.
    owner_teacher_id: Option<Uuid>,
}

impl PassageRow {
    fn sentences(&self) -> Vec<Sentence> {
        split_sentences(&self.body, self.genre == "tho")
    }
}

const PASSAGE_COLS: &str = "id, slug, title, author, source, license, genre, grade, level, body, owner_teacher_id";

#[derive(Debug, FromRow, Clone)]
struct QuestionRow {
    id: Uuid,
    passage_id: Uuid,
    position: i32,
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
    /// Giải thích từng phương án (design D9). Không bao giờ có trong [`QuestionRow::public`].
    choice_explanations: Option<Value>,
    /// Dạng câu hỏi (câu đề thật trong kho đề, T38).
    question_type: Option<String>,
    /// Nhãn hướng dẫn chấm riêng của câu (kho đề); `None` thì theo nhãn của đề.
    answer_source: Option<String>,
    /// Số câu trong đề; `None` là câu của bài luyện.
    exam_part: Option<i16>,
}

const QUESTION_COLS: &str = "id, passage_id, position, kind, skill, prompt, choices, answer_index, rubric, evidence, explanation, status, origin, choice_explanations, question_type, answer_source, exam_part";

impl QuestionRow {
    fn rubric(&self) -> Vec<RubricPoint> {
        self.rubric.clone().and_then(|r| serde_json::from_value(r).ok()).unwrap_or_default()
    }
    /// Số thứ tự câu căn cứ, đã neo lại theo trích dẫn với văn bản hiện tại.
    fn evidence_indices(&self, sentences: &[Sentence]) -> Vec<usize> {
        let anchors: Vec<Anchor> = serde_json::from_value(self.evidence.clone()).unwrap_or_default();
        anchors.iter().filter_map(|a| crate::text::reanchor(sentences, a)).collect()
    }
    /// Giải thích riêng của phương án `choice` khi đó là phương án sai và có giải thích.
    fn choice_explanation(&self, choice: Option<i32>) -> Option<String> {
        let choice = choice.filter(|c| *c >= 0 && Some(*c) != self.answer_index)? as usize;
        let ex: Vec<Option<String>> = serde_json::from_value(self.choice_explanations.clone()?).ok()?;
        ex.into_iter().nth(choice).flatten().filter(|e| !e.trim().is_empty())
    }
    /// Dạng gửi cho học sinh: không có đáp án, rubric, căn cứ hay giải thích phương án.
    fn public(&self) -> Value {
        json!({ "id": self.id, "kind": self.kind, "skill": self.skill, "prompt": self.prompt, "choices": self.choices })
    }
}

#[derive(Serialize)]
struct PassageSummary {
    id: Uuid,
    slug: String,
    title: String,
    author: Option<String>,
    genre: String,
    grade: i16,
    level: i16,
    license: String,
    question_count: i64,
    /// Câu đầu của văn xuôi, hoặc hai dòng đầu của thơ ngăn bằng ` / `, để danh sách bài không phải
    /// tải từng văn bản.
    opening: Option<String>,
}

// ---------- Luyện tập ----------

/// Kiểm tra sức khoẻ (readiness probe của Container Apps, giao diện đọc `demo` để hiện biểu ngữ).
/// `SELECT 1` hạn 2 giây; cơ sở dữ liệu không trả lời thì 503. Chỉ trả cờ và mã phiên bản, không
/// bao giờ trả khoá, chuỗi kết nối, địa chỉ mô hình hay tên máy.
async fn health(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    let db = match tokio::time::timeout(std::time::Duration::from_secs(2), sqlx::query("SELECT 1").execute(&state.pool)).await {
        Ok(Ok(_)) => true,
        Ok(Err(error)) => {
            tracing::warn!(%error, "kiểm tra sức khoẻ: cơ sở dữ liệu lỗi");
            false
        }
        Err(_) => {
            tracing::warn!("kiểm tra sức khoẻ: cơ sở dữ liệu không trả lời trong 2 giây");
            false
        }
    };
    // Không có máy đọc thì cô vẫn đọc được những lời đã thu sẵn.
    let read = state.tutor.voice.is_some() || db && sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM voice_clips)").fetch_one(&state.pool).await.unwrap_or(false);
    let ai_grading = state.ai_grading && state.gateway.is_some();
    let auth = state.auth.as_deref().map(|a| a.kind());
    let status = if db { StatusCode::OK } else { StatusCode::SERVICE_UNAVAILABLE };
    let body = json!({
        "ok": db, "db": db, "model": state.gateway.is_some(), "ai_grading": ai_grading, "auth": auth,
        "demo": state.demo, "version": &*state.version,
        "tutor": state.tutor.on && state.gateway.is_some(), "voice": state.tutor.voice.is_some(), "doc_loi_chua": read,
    });
    (status, Json(body))
}

async fn load_passage(state: &AppState, id: Uuid) -> Result<PassageRow, ApiError> {
    sqlx::query_as::<_, PassageRow>(&format!("SELECT {PASSAGE_COLS} FROM passages WHERE id = $1"))
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("Không tìm thấy văn bản."))
}

/// Điều kiện SQL "văn bản `p` không thuộc đề thi thử nào": văn bản của đề không hiện ở thư viện,
/// bài luyện, xếp mức (học sinh chỉ gặp nó lần đầu khi làm đề).
const NOT_EXAM_PASSAGE: &str = "NOT EXISTS (SELECT 1 FROM exam_passages ep WHERE ep.passage_id = p.id)";

/// Điều kiện SQL "văn bản `p` thuộc kho chung" (không phải văn bản riêng của giáo viên): mọi danh
/// sách công khai và hàng duyệt chung đều lọc bằng điều kiện này.
const PUBLIC_PASSAGE: &str = "p.owner_teacher_id IS NULL";

/// Quyền đọc văn bản (T32, design D2). Kho chung thì ai cũng đọc được. Văn bản riêng chỉ mở cho chủ
/// của nó và học sinh thuộc lớp được giao; người khác nhận 404 như văn bản không tồn tại.
async fn passage_access(state: &AppState, headers: &HeaderMap, p: &PassageRow) -> Result<(), ApiError> {
    let Some(owner) = p.owner_teacher_id else { return Ok(()) };
    if headers.contains_key("x-member-token") {
        if let Some(m) = request_member(state, headers).await? {
            let assigned: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM assignments WHERE class_id = $1 AND passage_id = $2)")
                .bind(m.class_id)
                .bind(p.id)
                .fetch_one(&state.pool)
                .await?;
            if assigned {
                return Ok(());
            }
        }
    } else if headers.contains_key(axum::http::header::AUTHORIZATION) && crate::auth::current_teacher(state, headers).await?.id == owner {
        return Ok(());
    }
    Err(ApiError::not_found("Không tìm thấy văn bản."))
}

/// Văn bản cho bài luyện: văn bản của đề thi thử coi như không có (404).
async fn load_practice_passage(state: &AppState, id: Uuid) -> Result<PassageRow, ApiError> {
    sqlx::query_as::<_, PassageRow>(&format!("SELECT {PASSAGE_COLS} FROM passages p WHERE id = $1 AND {NOT_EXAM_PASSAGE}"))
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("Không tìm thấy văn bản."))
}

/// Câu đã duyệt của bài luyện. Câu của đề thi thử (`exam_id`) không bao giờ vào bài luyện, nên
/// đường chấm bài luyện từ chối chúng (400 "không thuộc văn bản này").
async fn approved_questions(state: &AppState, passage: Uuid) -> Result<Vec<QuestionRow>, ApiError> {
    Ok(sqlx::query_as::<_, QuestionRow>(&format!(
        "SELECT {QUESTION_COLS} FROM questions WHERE passage_id = $1 AND status = 'approved' AND exam_id IS NULL ORDER BY position"
    ))
    .bind(passage)
    .fetch_all(&state.pool)
    .await?)
}

fn passage_json(p: &PassageRow) -> Value {
    json!({
        "id": p.id, "slug": p.slug, "title": p.title, "author": p.author, "source": p.source,
        "license": p.license, "genre": p.genre, "grade": p.grade, "level": p.level,
        "sentences": p.sentences(),
    })
}


// ---------- Lớp học: mã truy cập ----------

fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.trim().as_bytes()))
}

fn new_token() -> String {
    let bytes: [u8; 24] = rand::thread_rng().gen();
    hex::encode(bytes)
}

/// Mã lớp 6 ký tự, bỏ các ký tự dễ nhầm (0/O, 1/I/L).
fn new_class_code() -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    (0..6).map(|_| ALPHABET[rng.gen_range(0..ALPHABET.len())] as char).collect()
}

#[derive(FromRow)]
struct Member {
    id: Uuid,
    class_id: Uuid,
    nickname: String,
}

async fn member_by_token(state: &AppState, token: &str) -> Result<Member, ApiError> {
    sqlx::query_as::<_, Member>("SELECT id, class_id, nickname FROM class_members WHERE token_hash = $1")
        .bind(hash_token(token))
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(ApiError::unauthorized)
}

/// Quyền duyệt kho câu hỏi dùng chung: tách khỏi khoá lớp, vì ai cũng tự tạo được lớp.
/// Hai cách vào: khoá `READCLUE_REVIEWER_KEY` (header `x-reviewer-key`), hoặc phiên giáo viên
/// là quản trị (`READCLUE_ADMIN_EMAILS`) khi không gửi khoá.
async fn require_reviewer(state: &AppState, headers: &HeaderMap) -> Result<String, ApiError> {
    if !headers.contains_key("x-reviewer-key") && headers.contains_key(axum::http::header::AUTHORIZATION) {
        let teacher = crate::auth::current_teacher(state, headers).await?;
        if !teacher.is_admin {
            return Err(ApiError(axum::http::StatusCode::FORBIDDEN, "Tài khoản này không có quyền duyệt câu hỏi.".into()));
        }
        return Ok(format!("admin:{}", &teacher.id.simple().to_string()[..8]));
    }
    reviewer_key(headers)
}

/// Khoá duyệt; chưa đặt `READCLUE_REVIEWER_KEY` thì không ai vào bằng khoá được.
fn reviewer_key(headers: &HeaderMap) -> Result<String, ApiError> {
    let expected = std::env::var("READCLUE_REVIEWER_KEY").unwrap_or_default();
    let given = headers.get("x-reviewer-key").and_then(|v| v.to_str().ok()).unwrap_or_default();
    if expected.trim().len() < 12 {
        return Err(ApiError(axum::http::StatusCode::FORBIDDEN, "Máy chủ chưa bật quyền duyệt câu hỏi (READCLUE_REVIEWER_KEY).".into()));
    }
    // So sánh băm để thời gian so sánh không phụ thuộc nội dung khoá.
    if hash_token(given) != hash_token(&expected) {
        return Err(ApiError::unauthorized());
    }
    Ok(format!("reviewer:{}", &hash_token(given)[..8]))
}

