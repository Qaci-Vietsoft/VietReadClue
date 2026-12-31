//! Duyệt kho câu hỏi dùng chung và nhờ AI soạn nháp.

use super::*;
use crate::content::{check_choice_explanations, stored_choice_explanations};
use crate::drafting::{parse_drafts, Draft};
use crate::model_budget::{self, Caller, ModelCallError};

// ---------- Duyệt câu hỏi ----------

#[derive(Deserialize)]
pub(super) struct ReviewFilter {
    status: Option<String>,
}

pub(super) async fn review_questions(State(state): State<AppState>, headers: HeaderMap, Query(f): Query<ReviewFilter>) -> ApiResult<Vec<Value>> {
    require_reviewer(&state, &headers).await?;
    let status = f.status.unwrap_or_else(|| "draft".into());
    let rows = sqlx::query_as::<_, QuestionRow>(&format!(
        "SELECT {} FROM questions q JOIN passages p ON p.id = q.passage_id WHERE q.status = $1 AND {PUBLIC_PASSAGE} AND (q.kind = 'short' OR q.exam_id IS NOT NULL OR q.status <> 'draft') ORDER BY p.level, p.title, q.position",
        QUESTION_COLS.split(", ").map(|c| format!("q.{c}")).collect::<Vec<_>>().join(", ")
    ))
    .bind(&status)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(editor_questions(&state, rows).await?))
}

/// Dữ liệu màn duyệt của từng câu (có đáp án, rubric, căn cứ): chỉ trả cho người duyệt hoặc chủ văn bản.
pub(super) async fn editor_questions(state: &AppState, rows: Vec<QuestionRow>) -> Result<Vec<Value>, ApiError> {
    let mut cache: BTreeMap<Uuid, PassageRow> = BTreeMap::new();
    let mut out = Vec::new();
    for q in rows {
        if let std::collections::btree_map::Entry::Vacant(e) = cache.entry(q.passage_id) {
            e.insert(load_passage(state, q.passage_id).await?);
        }
        let p = &cache[&q.passage_id];
        let sentences = p.sentences();
        out.push(json!({
            "id": q.id, "passage_id": p.id, "passage_title": p.title, "position": q.position,
            "kind": q.kind, "skill": q.skill, "prompt": q.prompt, "choices": q.choices, "answer_index": q.answer_index,
            "choice_explanations": q.choice_explanations,
            "rubric": q.rubric, "evidence": q.evidence_indices(&sentences), "explanation": q.explanation,
            "status": q.status, "origin": q.origin, "sentences": sentences,
        }));
    }
    Ok(out)
}

#[derive(Deserialize, Default)]
pub(super) struct QuestionPatch {
    prompt: Option<String>,
    choices: Option<Vec<String>>,
    answer_index: Option<i32>,
    rubric: Option<Vec<RubricPoint>>,
    /// Số thứ tự câu căn cứ; máy chủ tự ghi kèm trích dẫn để neo lại.
    evidence: Option<Vec<usize>>,
    explanation: Option<String>,
    /// Giải thích từng phương án (design D9). Không gửi khoá này thì giữ bản cũ; gửi `null` thì xoá.
    #[serde(default, deserialize_with = "present")]
    choice_explanations: Option<Option<Vec<Option<String>>>>,
    status: Option<String>,
}

/// Phân biệt "không gửi khoá" (`None`) với "gửi `null`" (`Some(None)`).
fn present<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<Option<T>>, D::Error> {
    Ok(Some(Option::deserialize(d)?))
}

/// Nội dung câu hỏi sau khi áp bản sửa và qua mọi luật kiểm, sẵn sàng ghi.
pub(super) struct Validated {
    pub prompt: String,
    pub choices: Option<Value>,
    pub answer_index: Option<i32>,
    pub choice_explanations: Option<Value>,
    pub rubric: Option<Value>,
    pub evidence: Value,
    pub explanation: Option<String>,
    pub status: String,
}

/// Kiểm một bản sửa trên câu `q` (dùng chung cho hàng duyệt kho chung và văn bản riêng của giáo viên).
pub(super) fn validate_patch(q: &QuestionRow, patch: QuestionPatch, sentences: &[Sentence]) -> Result<Validated, ApiError> {
    if let Some(s) = &patch.status {
        if !["draft", "approved", "rejected"].contains(&s.as_str()) {
            return Err(ApiError::bad("Trạng thái không hợp lệ."));
        }
    }
    let choices = patch.choices.map(|c| json!(c)).or(q.choices.clone());
    let answer_index = patch.answer_index.or(q.answer_index);
    if q.kind == "mcq" {
        let n = choices.as_ref().and_then(Value::as_array).map_or(0, Vec::len);
        if !answer_index.is_some_and(|i| i >= 0 && (i as usize) < n) || n < 2 {
            return Err(ApiError::bad("Câu trắc nghiệm cần ít nhất 2 lựa chọn và một đáp án hợp lệ."));
        }
    }
    let choice_explanations = match (q.kind.as_str(), patch.choice_explanations) {
        ("mcq", given) => {
            let from_patch = given.is_some();
            let ex = match given {
                Some(ex) => ex,
                None => q.choice_explanations.clone().and_then(|v| serde_json::from_value(v).ok()),
            };
            match ex {
                // Đã kiểm ở trên: câu trắc nghiệm có `answer_index` hợp lệ và `choices` là mảng chuỗi.
                Some(ex) => {
                    let list: Vec<String> = choices.clone().and_then(|c| serde_json::from_value(c).ok()).unwrap_or_default();
                    let answer = answer_index.unwrap_or_default() as usize;
                    if let Err(e) = check_choice_explanations(&list, answer, &ex) {
                        let hint = if from_patch { "" } else { " Đổi lựa chọn hoặc đáp án thì cần sửa lại giải thích các phương án." };
                        return Err(ApiError::bad(format!("Giải thích chưa hợp lệ: {e}.{hint}")));
                    }
                    Some(json!(stored_choice_explanations(answer, &ex)))
                }
                None => None,
            }
        }
        (_, Some(Some(_))) => return Err(ApiError::bad("Chỉ câu trắc nghiệm mới có giải thích từng phương án.")),
        _ => None,
    };
    let rubric = match patch.rubric {
        Some(r) if q.kind == "short" && (r.is_empty() || r.iter().any(|p| p.tu_khoa.is_empty())) => {
            return Err(ApiError::bad("Mỗi ý trong rubric cần ít nhất một từ khoá."));
        }
        Some(r) => Some(serde_json::to_value(r)?),
        None => q.rubric.clone(),
    };
    let evidence = match patch.evidence {
        Some(idx) => {
            let anchors: Option<Vec<Anchor>> = idx.iter().map(|&i| sentences.get(i).map(|s| Anchor { i, quote: s.text.clone() })).collect();
            serde_json::to_value(anchors.ok_or_else(|| ApiError::bad("Số câu căn cứ ngoài văn bản."))?)?
        }
        None => q.evidence.clone(),
    };
    Ok(Validated {
        prompt: patch.prompt.unwrap_or_else(|| q.prompt.clone()),
        choices,
        answer_index,
        choice_explanations,
        rubric,
        evidence,
        explanation: patch.explanation.or_else(|| q.explanation.clone()),
        status: patch.status.unwrap_or_else(|| q.status.clone()),
    })
}

/// Nội dung có khác câu cũ không (đổi trạng thái không tính). Rubric so sau khi chuẩn hoá để
/// trường mặc định thêm vào không bị coi là sửa.
fn content_changed(q: &QuestionRow, v: &Validated) -> bool {
    let rubric = |r: &Option<Value>| r.clone().and_then(|r| serde_json::from_value::<Vec<RubricPoint>>(r).ok()).map(|r| json!(r));
    let anchors = |e: &Value| serde_json::from_value::<Vec<Anchor>>(e.clone()).map(|a| a.iter().map(|x| x.i).collect::<Vec<_>>()).unwrap_or_default();
    let text = |t: &Option<String>| t.as_deref().unwrap_or("").trim().to_string();
    q.prompt.trim() != v.prompt.trim()
        || q.choices != v.choices
        || q.answer_index != v.answer_index
        || q.choice_explanations != v.choice_explanations
        || rubric(&q.rubric) != rubric(&v.rubric)
        || anchors(&q.evidence) != anchors(&v.evidence)
        || text(&q.explanation) != text(&v.explanation)
}

/// Báo cho người duyệt và giáo viên khi thêm hoặc duyệt câu trắc nghiệm cho bài luyện.
pub(super) const NO_MCQ: &str = "Bài luyện chỉ dùng câu tự luận nên không thêm hay duyệt câu trắc nghiệm. Thầy cô chọn loại Tự luận.";

/// Kiểm và ghi bản sửa. Câu AI đang nháp mà nội dung bị đổi thì đánh dấu `edited_before_review`.
pub(super) async fn apply_patch(state: &AppState, q: &QuestionRow, p: &PassageRow, patch: QuestionPatch, reviewer: &str) -> Result<(), ApiError> {
    // Đề thật giữ nguyên câu trắc nghiệm của đề nên vẫn duyệt được.
    if q.kind == "mcq" && q.exam_part.is_none() && q.status != "approved" && patch.status.as_deref() == Some("approved") {
        return Err(ApiError::bad(NO_MCQ));
    }
    let v = validate_patch(q, patch, &p.sentences())?;
    let edited = q.origin == "ai" && q.status == "draft" && content_changed(q, &v);
    sqlx::query(
        "UPDATE questions SET prompt = $2, choices = $3, answer_index = $4, rubric = $5, evidence = $6, explanation = $7,
           status = $8, reviewed_by = $9, choice_explanations = $10, reviewed_at = now(),
           edited_before_review = edited_before_review OR $11 WHERE id = $1",
    )
    .bind(q.id)
    .bind(v.prompt)
    .bind(v.choices)
    .bind(v.answer_index)
    .bind(v.rubric)
    .bind(v.evidence)
    .bind(v.explanation)
    .bind(v.status)
    .bind(reviewer)
    .bind(v.choice_explanations)
    .bind(edited)
    .execute(&state.pool)
    .await?;
    Ok(())
}

/// Câu hỏi cùng văn bản của nó (cho đường sửa câu).
pub(super) async fn question_with_passage(state: &AppState, id: Uuid) -> Result<(QuestionRow, PassageRow), ApiError> {
    let q = sqlx::query_as::<_, QuestionRow>(&format!("SELECT {QUESTION_COLS} FROM questions WHERE id = $1"))
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("Không tìm thấy câu hỏi."))?;
    let p = load_passage(state, q.passage_id).await?;
    Ok((q, p))
}

pub(super) async fn update_question(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>, Json(patch): Json<QuestionPatch>) -> ApiResult<Value> {
    let reviewer = require_reviewer(&state, &headers).await?;
    let (q, p) = question_with_passage(&state, id).await?;
    // Câu của văn bản riêng do giáo viên chủ duyệt, hàng duyệt chung không thấy.
    if p.owner_teacher_id.is_some() {
        return Err(ApiError::not_found("Không tìm thấy câu hỏi."));
    }
    apply_patch(&state, &q, &p, patch, &reviewer).await?;
    Ok(Json(json!({ "ok": true })))
}

/// Nhờ mô hình soạn nháp câu hỏi cho một văn bản. Kết quả luôn ở trạng thái nháp.
pub(super) async fn draft_questions(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>) -> ApiResult<Value> {
    require_reviewer(&state, &headers).await?;
    if state.gateway.is_none() {
        return Err(ModelCallError::NotConfigured.into_api_error());
    }
    let p = load_passage(&state, id).await?;
    if p.owner_teacher_id.is_some() {
        return Err(ApiError::not_found("Không tìm thấy văn bản."));
    }
    let saved = draft_for(&state, &p).await?.map_err(ModelCallError::into_api_error)?;
    Ok(Json(json!({ "drafted": saved })))
}

/// Gọi mô hình soạn câu cho một văn bản và lưu câu hợp lệ ở trạng thái nháp. Lỗi ngoài là lỗi cơ sở
/// dữ liệu; lỗi trong là mô hình không soạn được (nơi gọi tự quyết báo lỗi hay giữ văn bản).
pub(super) async fn draft_for(state: &AppState, p: &PassageRow) -> Result<Result<usize, ModelCallError>, ApiError> {
    let id = p.id;
    let sentences = p.sentences();
    let numbered: Vec<String> = sentences.iter().enumerate().map(|(i, s)| format!("[{i}] {}", s.text)).collect();
    // Không có đường dự phòng: hết trần hay mô hình lỗi đều trả lỗi có mã để giao diện báo đúng
    // lý do (design D7). Soạn nháp không phụ thuộc công tắc AI chấm.
    let done = match model_budget::call(state, &Caller::Staff, Task::DraftQuestions, &numbered.join("\n"), None).await {
        Ok(done) => done,
        Err(error) => return Ok(Err(error)),
    };
    // Bài luyện chỉ có câu tự luận: bỏ câu trắc nghiệm nếu mô hình vẫn trả, xếp theo mức như đề thật.
    let rank = |d: &Draft| ["nhan_biet", "thong_hieu", "van_dung"].iter().position(|m| *m == d.skill);
    let mut drafts: Vec<Draft> = parse_drafts(&done.text).into_iter().filter(|d| d.kind == "short" && rank(d).is_some() && d.rubric.as_ref().is_some_and(|r| !r.is_empty())).collect();
    drafts.sort_by_key(rank);
    if drafts.is_empty() {
        tracing::warn!("mô hình soạn nháp trả sai định dạng");
        return Ok(Err(ModelCallError::bad_format()));
    }
    let next: i32 = sqlx::query_scalar("SELECT coalesce(max(position) + 1, 0) FROM questions WHERE passage_id = $1")
        .bind(id)
        .fetch_one(&state.pool)
        .await?;
    let mut saved = 0;
    for (n, d) in drafts.into_iter().enumerate() {
        let anchors: Vec<Anchor> = d.evidence.iter().filter_map(|&i| sentences.get(i).map(|s| Anchor { i, quote: s.text.clone() })).collect();
        let rubric = d.rubric.map(|r| {
            r.into_iter()
                .map(|p| RubricPoint { tu_khoa: if p.tu_khoa.is_empty() { vec![p.y.clone()] } else { p.tu_khoa }, ..p })
                .collect::<Vec<_>>()
        });
        sqlx::query(
            "INSERT INTO questions (passage_id, position, kind, skill, prompt, rubric, evidence, explanation, status, origin)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,'draft','ai')",
        )
        .bind(id)
        .bind(next + n as i32)
        .bind(&d.kind)
        .bind(&d.skill)
        .bind(&d.prompt)
        .bind(rubric.map(serde_json::to_value).transpose()?)
        .bind(serde_json::to_value(anchors)?)
        .bind(&d.explanation)
        .execute(&state.pool)
        .await?;
        saved += 1;
    }
    Ok(Ok(saved))
}
