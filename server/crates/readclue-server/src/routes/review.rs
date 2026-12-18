//! Duyệt kho câu hỏi dùng chung và nhờ AI soạn nháp.

use super::*;

// ---------- Duyệt câu hỏi ----------

#[derive(Deserialize)]
pub(super) struct ReviewFilter {
    status: Option<String>,
}

pub(super) async fn review_questions(State(state): State<AppState>, headers: HeaderMap, Query(f): Query<ReviewFilter>) -> ApiResult<Vec<Value>> {
    require_reviewer(&headers)?;
    let status = f.status.unwrap_or_else(|| "draft".into());
    let rows = sqlx::query_as::<_, QuestionRow>(&format!(
        "SELECT {} FROM questions q JOIN passages p ON p.id = q.passage_id WHERE q.status = $1 ORDER BY p.level, p.title, q.position",
        QUESTION_COLS.split(", ").map(|c| format!("q.{c}")).collect::<Vec<_>>().join(", ")
    ))
    .bind(&status)
    .fetch_all(&state.pool)
    .await?;
    let mut cache: BTreeMap<Uuid, PassageRow> = BTreeMap::new();
    let mut out = Vec::new();
    for q in rows {
        if !cache.contains_key(&q.passage_id) {
            cache.insert(q.passage_id, load_passage(&state, q.passage_id).await?);
        }
        let p = &cache[&q.passage_id];
        let sentences = p.sentences();
        out.push(json!({
            "id": q.id, "passage_id": p.id, "passage_title": p.title, "position": q.position,
            "kind": q.kind, "skill": q.skill, "prompt": q.prompt, "choices": q.choices, "answer_index": q.answer_index,
            "rubric": q.rubric, "evidence": q.evidence_indices(&sentences), "explanation": q.explanation,
            "status": q.status, "origin": q.origin, "sentences": sentences,
        }));
    }
    Ok(Json(out))
}

#[derive(Deserialize)]
pub(super) struct QuestionPatch {
    prompt: Option<String>,
    choices: Option<Vec<String>>,
    answer_index: Option<i32>,
    rubric: Option<Vec<RubricPoint>>,
    /// Số thứ tự câu căn cứ; máy chủ tự ghi kèm trích dẫn để neo lại.
    evidence: Option<Vec<usize>>,
    explanation: Option<String>,
    status: Option<String>,
}

pub(super) async fn update_question(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>, Json(patch): Json<QuestionPatch>) -> ApiResult<Value> {
    let reviewer = require_reviewer(&headers)?;
    let q = sqlx::query_as::<_, QuestionRow>(&format!("SELECT {QUESTION_COLS} FROM questions WHERE id = $1"))
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("Không tìm thấy câu hỏi."))?;
    let p = load_passage(&state, q.passage_id).await?;
    let sentences = p.sentences();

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
    sqlx::query(
        "UPDATE questions SET prompt = $2, choices = $3, answer_index = $4, rubric = $5, evidence = $6, explanation = $7,
           status = $8, reviewed_by = $9, reviewed_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(patch.prompt.unwrap_or(q.prompt))
    .bind(choices)
    .bind(answer_index)
    .bind(rubric)
    .bind(evidence)
    .bind(patch.explanation.or(q.explanation))
    .bind(patch.status.unwrap_or(q.status))
    .bind(reviewer)
    .execute(&state.pool)
    .await?;
    Ok(Json(json!({ "ok": true })))
}

/// Nhờ mô hình soạn nháp câu hỏi cho một văn bản. Kết quả luôn ở trạng thái nháp.
pub(super) async fn draft_questions(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>) -> ApiResult<Value> {
    require_reviewer(&headers)?;
    let gateway = state
        .gateway
        .clone()
        .ok_or_else(|| ApiError(axum::http::StatusCode::SERVICE_UNAVAILABLE, "Máy chủ chưa cấu hình mô hình ngôn ngữ.".into()))?;
    let p = load_passage(&state, id).await?;
    let sentences = p.sentences();
    let numbered: Vec<String> = sentences.iter().enumerate().map(|(i, s)| format!("[{i}] {}", s.text)).collect();
    let mut session = ShieldSession::new();
    let done = gateway
        .send(&mut session, Task::DraftQuestions, &numbered.join("\n"))
        .await
        .map_err(|e| ApiError(axum::http::StatusCode::BAD_GATEWAY, e.to_string()))?;
    let drafts = parse_drafts(&done.text);
    let next: i32 = sqlx::query_scalar("SELECT coalesce(max(position) + 1, 0) FROM questions WHERE passage_id = $1")
        .bind(id)
        .fetch_one(&state.pool)
        .await?;
    let mut saved = 0;
    for (n, d) in drafts.into_iter().enumerate() {
        let anchors: Vec<Anchor> = d.evidence.iter().filter_map(|&i| sentences.get(i).map(|s| Anchor { i, quote: s.text.clone() })).collect();
        let ok = match d.kind.as_str() {
            "mcq" => d.choices.as_ref().is_some_and(|c| c.len() >= 2) && d.answer_index.is_some_and(|i| i >= 0 && (i as usize) < d.choices.as_ref().map_or(0, Vec::len)),
            "short" => d.rubric.as_ref().is_some_and(|r| !r.is_empty()),
            _ => false,
        } && ["nhan_biet", "thong_hieu", "van_dung"].contains(&d.skill.as_str());
        if !ok {
            continue;
        }
        let rubric = d.rubric.map(|r| {
            r.into_iter()
                .map(|p| RubricPoint { tu_khoa: if p.tu_khoa.is_empty() { vec![p.y.clone()] } else { p.tu_khoa }, ..p })
                .collect::<Vec<_>>()
        });
        sqlx::query(
            "INSERT INTO questions (passage_id, position, kind, skill, prompt, choices, answer_index, rubric, evidence, explanation, status, origin)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,'draft','ai')",
        )
        .bind(id)
        .bind(next + n as i32)
        .bind(&d.kind)
        .bind(&d.skill)
        .bind(&d.prompt)
        .bind(d.choices.map(|c| json!(c)))
        .bind(d.answer_index)
        .bind(rubric.map(serde_json::to_value).transpose()?)
        .bind(serde_json::to_value(anchors)?)
        .bind(&d.explanation)
        .execute(&state.pool)
        .await?;
        saved += 1;
    }
    Ok(Json(json!({ "drafted": saved })))
}

#[derive(Deserialize)]
pub(super) struct Draft {
    kind: String,
    skill: String,
    prompt: String,
    choices: Option<Vec<String>>,
    answer_index: Option<i32>,
    rubric: Option<Vec<RubricPoint>>,
    #[serde(default)]
    evidence: Vec<usize>,
    explanation: Option<String>,
}

pub(super) fn parse_drafts(reply: &str) -> Vec<Draft> {
    let (Some(start), Some(end)) = (reply.find('['), reply.rfind(']')) else {
        return Vec::new();
    };
    let Ok(items) = serde_json::from_str::<Vec<Value>>(&reply[start..=end]) else {
        return Vec::new();
    };
    items.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect()
}
