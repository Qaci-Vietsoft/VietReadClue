//! Kho lời giải: lần đầu em xem đáp án thì nghe một lời trong kho, bấm "Chưa hiểu" thì nghe lời khác. Nghe hết mà vẫn chưa
//! hiểu thì AI sinh thêm một lời, lưu lại cho mọi học sinh sau (`giai_thich.rs`).
//!
//! Lời soạn sẵn (`giai_soan.rs`) nằm chờ tới khi người duyệt cho dùng. Sinh thêm tắt mặc định (`READCLUE_EXPLAIN=on` mới mở). Tắt thì kho vẫn chạy với những lời đang có. Lời nhắc gửi mô hình
//! chỉ có nội dung đã duyệt, không có chữ nào của học sinh; số đếm không gắn với ai.

use std::net::SocketAddr;
use std::time::Duration;

use axum::extract::ConnectInfo;

use super::*;
use crate::giai_thich::{self as kho, Facts, Stat, ADDED, FIRST, SECOND};
use crate::attempt::Attempt;
use crate::model_budget::{self, Caller, Sender};

/// Số lời ngoài hai lời gốc còn dùng được tối đa cho một câu, và tổng số từng có. Tới trần thì thôi sinh, để chi phí có giới hạn.
const MAX_ADDED: usize = 6;
const MAX_EVER: usize = 20;
const TIMEOUT: Duration = Duration::from_secs(15);

pub(super) fn facts<'a>(p: &PassageRow, q: &'a QuestionRow, sentences: &'a [Sentence]) -> Facts<'a> {
    let mut points = q.rubric();
    if q.kind == "mcq" {
        let right = q.choices.as_ref().zip(q.answer_index).and_then(|(c, i)| c.get(i as usize)?.as_str().map(String::from));
        points = right.map(|y| RubricPoint { y, tu_khoa: Vec::new(), goi_y: String::new(), trong_so: 1.0, so_can: None }).into_iter().collect();
    }
    let mut evidence = q.evidence_indices(sentences);
    evidence.sort_unstable();
    evidence.dedup();
    Facts { sentences, is_poem: p.genre == "tho", prompt: &q.prompt, points, explanation: q.explanation.as_deref(), evidence }
}

/// Lời giải `so`, không kèm câu dẫn. `None` khi kho không có (hoặc đã ẩn, đã cũ).
async fn body(state: &AppState, p: &PassageRow, q: &QuestionRow, st: &QuestionState, so: i16) -> Result<Option<Vec<Loi>>, ApiError> {
    let sentences = p.sentences();
    let f = facts(p, q, &sentences);
    Ok(match so {
        FIRST => Some(settled_script(p, q, st).into_iter().skip(1).collect()),
        SECOND => f.second(),
        _ => sqlx::query_scalar::<_, Value>("SELECT loi FROM explanation_variants WHERE question_id = $1 AND so = $2 AND trang_thai = 'dung' AND theo = $3")
            .bind(q.id)
            .bind(so)
            .bind(f.fingerprint())
            .fetch_optional(&state.pool)
            .await?
            .and_then(|v| serde_json::from_value(v).ok()),
    })
}

/// Lời giải `so` kèm câu dẫn hợp với việc em đã nghe mấy cách rồi.
pub(super) async fn spoken(state: &AppState, p: &PassageRow, q: &QuestionRow, st: &QuestionState, so: i16, lan: usize) -> Result<Option<Vec<Loi>>, ApiError> {
    if st.t == TrangThai::ChoSua || revision::is_full(st.r.unwrap_or(st.d)) && st.t != TrangThai::BoSua {
        return Ok((so == FIRST).then(|| settled_script(p, q, st)));
    }
    let lead = if lan == 0 { chua_bai::opening(st.t) } else { kho::again(lan) };
    Ok(body(state, p, q, st, so).await?.map(|b| std::iter::once(Loi { loi: lead.into(), cau: None }).chain(b).collect()))
}

/// Mọi lời đang dùng được của câu, kèm số đếm.
async fn pool(state: &AppState, q: &QuestionRow, f: &Facts<'_>) -> Result<Vec<Stat>, ApiError> {
    let rows: Vec<(i16, i32, i32)> = sqlx::query_as("SELECT so, hien, chua_hieu FROM explanation_variants WHERE question_id = $1 AND trang_thai = 'dung' AND (loi IS NULL OR theo = $2) ORDER BY so")
        .bind(q.id)
        .bind(f.fingerprint())
        .fetch_all(&state.pool)
        .await?;
    let mut out: Vec<Stat> = rows.into_iter().map(|(so, hien, chua_hieu)| Stat { so, hien, chua_hieu }).filter(|s| s.so != SECOND || f.second().is_some()).collect();
    for so in [FIRST].into_iter().chain(f.second().map(|_| SECOND)) {
        if !out.iter().any(|s| s.so == so) {
            out.push(Stat { so, hien: 0, chua_hieu: 0 });
        }
    }
    Ok(out)
}

/// Mỗi lần làm chỉ được tính một lượt cho mỗi lời, để bấm đi bấm lại không làm lệch số đếm.
fn once(state: &AppState, attempt: &Attempt, q: Uuid, so: i16, what: &str) -> bool {
    let mark = Sha256::digest(format!("{what}|{q}|{so}"));
    let id = Uuid::from_slice(&mark[..16]).expect("16 byte");
    state.spent.claim(attempt, &[id], Utc::now().timestamp())
}

async fn count_shown(state: &AppState, attempt: &Attempt, q: Uuid, so: i16) -> Result<(), ApiError> {
    if once(state, attempt, q, so, "hien") {
        // Lời thêm đã có hàng từ lúc nạp hay lúc sinh; lời gốc thì hàng đầu tiên tạo ở đây.
        let sql = if so < ADDED {
            "INSERT INTO explanation_variants (question_id, so, hien) VALUES ($1, $2, 1) ON CONFLICT (question_id, so) DO UPDATE SET hien = explanation_variants.hien + 1"
        } else {
            "UPDATE explanation_variants SET hien = hien + 1 WHERE question_id = $1 AND so = $2"
        };
        sqlx::query(sql).bind(q).bind(so).execute(&state.pool).await?;
    }
    Ok(())
}

/// Lời đầu tiên em nghe khi câu vừa chốt mà chưa đúng hẳn: chọn trong kho theo trọng số. Trả (số của lời, các lời).
pub(super) async fn first_of(state: &AppState, attempt: &Attempt, p: &PassageRow, q: &QuestionRow, st: &QuestionState) -> Result<(i16, Vec<Loi>), ApiError> {
    let sentences = p.sentences();
    let pool = pool(state, q, &facts(p, q, &sentences)).await?;
    let so = kho::choose(&pool, &mut rand::thread_rng()).unwrap_or(FIRST);
    let (so, loi) = match spoken(state, p, q, st, so, 0).await? {
        Some(loi) => (so, loi),
        None => (FIRST, settled_script(p, q, st)),
    };
    count_shown(state, attempt, q.id, so).await?;
    Ok((so, loi))
}

/// Nhờ mô hình một cách giải thích khác mọi cách đang có, kiểm rồi lưu vào kho. Trả số của lời mới.
async fn grow(state: &AppState, sender: Sender, p: &PassageRow, q: &QuestionRow, st: &QuestionState, stats: &[Stat]) -> Result<i16, ApiError> {
    let sentences = p.sentences();
    let f = facts(p, q, &sentences);
    let mut told = Vec::new();
    for s in stats {
        if let Some(b) = body(state, p, q, st, s.so).await? {
            told.push(b.into_iter().map(|l| l.loi).collect::<Vec<_>>().join(" "));
        }
    }
    let caller = Caller::Tutor(sender);
    let mut fault = None;
    let made = stats.iter().filter(|s| s.so >= ADDED).count();
    for n in 0..3 {
        let raw = tutor::call(state, &caller, Task::Explain, &f.ask(&told, made + n, fault), TIMEOUT, |e| match e {
            model_budget::ModelCallError::TooFast => ApiError::coded(StatusCode::TOO_MANY_REQUESTS, "qua_nhanh", "Em đợi một phút rồi bấm lại nhé."),
            model_budget::ModelCallError::DailyCap => ApiError::coded(StatusCode::TOO_MANY_REQUESTS, "het_tran_ngay", "Hôm nay chưa có thêm cách giải thích mới. Em hỏi thầy cô ở lớp nhé."),
            _ => ApiError::unavailable("Chưa nghĩ ra cách khác. Em thử lại sau ít phút nhé."),
        })
        .await?;
        match f.check(&raw, &told) {
            Ok(loi) => {
                // Hai em cùng lúc sinh thì mỗi lời một số: đụng số thì lấy số kế tiếp.
                for _ in 0..3 {
                    let so: Option<i16> = sqlx::query_scalar(
                        "INSERT INTO explanation_variants (question_id, so, loi, theo)
                         SELECT $1, GREATEST(COALESCE(MAX(so), 1), 1) + 1, $2, $3 FROM explanation_variants WHERE question_id = $1
                         ON CONFLICT (question_id, so) DO NOTHING RETURNING so",
                    )
                    .bind(q.id)
                    .bind(json!(loi))
                    .bind(f.fingerprint())
                    .fetch_optional(&state.pool)
                    .await?;
                    if let Some(so) = so {
                        return Ok(so);
                    }
                }
                break;
            }
            Err(why) => {
                tracing::info!(cau = %q.id, why, "lời giải AI sinh bị loại");
                fault = Some(why);
            }
        }
    }
    Err(ApiError::unavailable("Chưa nghĩ ra cách khác. Em thử lại sau ít phút nhé."))
}

#[derive(Deserialize)]
pub(super) struct ExplainIn {
    #[serde(default)]
    lan_lam: Option<String>,
    /// Số của những lời em đã nghe, theo thứ tự; lời cuối là lời em vừa bấm "Chưa hiểu".
    da_nghe: Vec<i16>,
}

/// Em bấm "Chưa hiểu": ghi nhận cho lời vừa nghe rồi trả lời khác. Hết lời mà không sinh thêm được thì `het: true`.
pub(super) async fn explain_again(State(state): State<AppState>, Path(id): Path<Uuid>, connect: Option<ConnectInfo<SocketAddr>>, headers: HeaderMap, Json(input): Json<ExplainIn>) -> ApiResult<Value> {
    let (q, p, attempt, member) = settled_question(&state, &headers, id, input.lan_lam.as_deref()).await?;
    let st = attempt.question(q.id).expect("đã kiểm câu có trong lần làm");
    if st.t == TrangThai::ChoSua {
        return Err(ApiError::bad("Em sửa câu này hoặc xem đáp án trước nhé."));
    }
    if input.da_nghe.is_empty() || input.da_nghe.len() > MAX_EVER + 2 {
        return Err(ApiError::bad("Thiếu lời em vừa nghe."));
    }
    let sentences = p.sentences();
    let f = facts(&p, &q, &sentences);
    let stats = pool(&state, &q, &f).await?;
    let last = *input.da_nghe.last().expect("không rỗng");
    if stats.iter().any(|s| s.so == last) {
        count_shown(&state, &attempt, q.id, last).await?;
        if once(&state, &attempt, q.id, last, "chua_hieu") {
            sqlx::query("UPDATE explanation_variants SET chua_hieu = LEAST(hien, chua_hieu + 1) WHERE question_id = $1 AND so = $2").bind(q.id).bind(last).execute(&state.pool).await?;
        }
    }
    let fresh: Vec<Stat> = stats.iter().filter(|s| !input.da_nghe.contains(&s.so)).copied().collect();
    let picked = kho::choose(&fresh, &mut rand::thread_rng());
    let so = match picked {
        Some(so) => so,
        None => {
            let ever: i64 = sqlx::query_scalar("SELECT count(*) FROM explanation_variants WHERE question_id = $1 AND so >= $2").bind(q.id).bind(ADDED).fetch_one(&state.pool).await?;
            let usable = stats.iter().filter(|s| s.so >= ADDED && !s.is_poor()).count();
            if !state.tutor.explain || state.gateway.is_none() || usable >= MAX_ADDED || ever as usize >= MAX_EVER {
                return Ok(Json(json!({ "het": true })));
            }
            let sender = request_sender(&state, &headers, member.is_some(), connect.map(|c| c.0));
            grow(&state, sender, &p, &q, st, &stats).await?
        }
    };
    let loi = spoken(&state, &p, &q, st, so, input.da_nghe.len()).await?.ok_or_else(|| ApiError::not_found("Không có lời này."))?;
    count_shown(&state, &attempt, q.id, so).await?;
    Ok(Json(json!({ "het": false, "giai": so, "loi_co": loi })))
}

#[derive(FromRow)]
struct VariantRow {
    id: Uuid,
    question_id: Uuid,
    so: i16,
    loi: Value,
    theo: Option<String>,
    ma: Option<String>,
    hien: i32,
    chua_hieu: i32,
    trang_thai: String,
}

/// Mọi lời ngoài hai lời gốc, cho người duyệt, xếp theo bài rồi theo câu. Lời đang dùng mà đáp án của câu đã đổi thì trở lại
/// hàng chờ duyệt (`doi_dap_an`): học sinh đã thôi nghe nó từ lúc đáp án đổi.
pub(super) async fn variants(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Vec<Value>> {
    require_reviewer(&state, &headers).await?;
    let rows: Vec<VariantRow> = sqlx::query_as("SELECT id, question_id, so, loi, theo, ma, hien, chua_hieu, trang_thai FROM explanation_variants WHERE loi IS NOT NULL ORDER BY question_id, so").fetch_all(&state.pool).await?;
    let ids: Vec<Uuid> = rows.iter().map(|r| r.question_id).collect();
    let questions: Vec<QuestionRow> = sqlx::query_as(&format!("SELECT {QUESTION_COLS} FROM questions WHERE id = ANY($1) AND status <> 'rejected'")).bind(&ids).fetch_all(&state.pool).await?;
    let ids: Vec<Uuid> = questions.iter().map(|q| q.passage_id).collect();
    let mut passages: Vec<PassageRow> = sqlx::query_as(&format!("SELECT {PASSAGE_COLS} FROM passages WHERE id = ANY($1)")).bind(&ids).fetch_all(&state.pool).await?;
    passages.sort_by(|a, b| (a.grade, &a.title, a.id).cmp(&(b.grade, &b.title, b.id)));
    let mut out = Vec::new();
    for p in &passages {
        let sentences = p.sentences();
        let mut of: Vec<&QuestionRow> = questions.iter().filter(|q| q.passage_id == p.id).collect();
        of.sort_by_key(|q| q.position);
        for q in of {
            let f = facts(p, q, &sentences);
            let now = f.fingerprint();
            let points: Vec<&str> = f.points.iter().map(|y| y.y.as_str()).collect();
            for r in rows.iter().filter(|r| r.question_id == q.id) {
                let changed = r.trang_thai == "dung" && r.theo.as_deref() != Some(&now);
                let loi: Vec<Loi> = serde_json::from_value(r.loi.clone()).unwrap_or_default();
                out.push(json!({
                    "id": r.id, "bai_id": p.id, "bai": p.title, "lop": p.grade, "cau_id": q.id, "cau_so": q.position + 1, "cau": q.prompt, "dap_an": points, "loi_giai": q.explanation,
                    "loi": loi.into_iter().map(|l| l.loi).collect::<Vec<_>>(), "ai_sinh": r.ma.is_none(), "hien": r.hien, "chua_hieu": r.chua_hieu,
                    "trang_thai": if changed { "cho_duyet" } else { &r.trang_thai }, "doi_dap_an": changed, "so": r.so,
                }));
            }
        }
    }
    Ok(Json(out))
}

#[derive(Deserialize)]
pub(super) struct ReviewIn {
    /// Các lời sẽ duyệt hay ẩn; "Duyệt cả câu" gửi nhiều lời một lượt.
    ids: Vec<Uuid>,
    /// `true`: cho học sinh nghe; `false`: ẩn đi.
    dung: bool,
    /// Lời đã sửa, mỗi phần tử một dòng. Chỉ khi `ids` có đúng một lời.
    #[serde(default)]
    loi: Option<Vec<String>>,
}

/// Người duyệt cho dùng, sửa rồi cho dùng, hoặc ẩn. Duyệt là khớp với đáp án hiện tại của câu, nên ghi lại băm lúc này.
pub(super) async fn review_variants(State(state): State<AppState>, headers: HeaderMap, Json(input): Json<ReviewIn>) -> ApiResult<Value> {
    let by = require_reviewer(&state, &headers).await?;
    if input.ids.is_empty() || input.ids.len() > 50 || input.loi.is_some() && (input.ids.len() != 1 || !input.dung) {
        return Err(ApiError::bad("Chọn lời cần duyệt."));
    }
    let said = match &input.loi {
        None => None,
        Some(l) => {
            let l: Vec<String> = l.iter().map(|s| s.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|s| !s.is_empty()).collect();
            if l.is_empty() || l.iter().map(|s| s.chars().count()).sum::<usize>() > 1000 {
                return Err(ApiError::bad("Lời giải cần có chữ và không quá 1000 ký tự."));
            }
            Some(l)
        }
    };
    let mut tx = state.pool.begin().await?;
    for id in &input.ids {
        let q: Uuid = sqlx::query_scalar("SELECT question_id FROM explanation_variants WHERE id = $1 AND loi IS NOT NULL FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?.ok_or_else(|| ApiError::not_found("Không có lời này."))?;
        let q: QuestionRow = sqlx::query_as(&format!("SELECT {QUESTION_COLS} FROM questions WHERE id = $1")).bind(q).fetch_one(&mut *tx).await?;
        let p: PassageRow = sqlx::query_as(&format!("SELECT {PASSAGE_COLS} FROM passages WHERE id = $1")).bind(q.passage_id).fetch_one(&mut *tx).await?;
        let sentences = p.sentences();
        let f = facts(&p, &q, &sentences);
        sqlx::query("UPDATE explanation_variants SET trang_thai = $2, theo = CASE WHEN $2 = 'dung' THEN $3 ELSE theo END, loi = COALESCE($4, loi), nguoi_duyet = $5, duyet_luc = now() WHERE id = $1")
            .bind(id)
            .bind(if input.dung { "dung" } else { "an" })
            .bind(f.fingerprint())
            .bind(said.as_ref().map(|l| json!(f.lines(l))))
            .bind(&by)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}
