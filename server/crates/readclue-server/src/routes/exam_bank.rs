//! Kho đề thật cho học sinh (T38, design mục 2 và 6): thẻ đề có lọc và tìm, bảng dạng câu hỏi,
//! luyện theo dạng gom câu thật từ nhiều đề, chấm một câu. Tự luyện không ghi gì lên máy chủ.
//!
//! Đề có văn bản chưa rõ quyền chỉ hiện thẻ thông tin (`co_the_lam = false`, không `exam_id`), câu
//! của nó không vào luyện theo dạng và không chấm được, trừ khi máy chủ bật xem trước.

use std::collections::BTreeSet;

use super::*;

use crate::exam::{from_hundredths, to_hundredths};
use crate::exam_bank::{KY_THI, LOAI_DE};

/// Chữ thường không dấu, gộp khoảng trắng (tìm "thanh thao" khớp "Thanh Thảo").
fn fold(s: &str) -> String {
    vn_text::fold_diacritics(s).to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Tham số rỗng coi như không lọc.
fn given(v: &Option<String>) -> Option<&str> {
    v.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

fn rank(list: &[&str], v: &str) -> usize {
    list.iter().position(|x| *x == v).unwrap_or(list.len())
}

/// Bảng dạng câu hỏi trong kho: (mã, tên, mô tả) theo thứ tự của tệp.
async fn question_types(state: &AppState) -> Result<Vec<(String, String, Option<String>)>, ApiError> {
    Ok(sqlx::query_as("SELECT code, name, description FROM question_types ORDER BY position, code").fetch_all(&state.pool).await?)
}

pub(super) async fn bank_question_types(State(state): State<AppState>) -> ApiResult<Vec<Value>> {
    Ok(Json(question_types(&state).await?.into_iter().map(|(ma, ten, mo_ta)| json!({ "ma": ma, "ten": ten, "mo_ta": mo_ta })).collect()))
}

#[derive(Deserialize)]
pub(super) struct BankFilter {
    nam: Option<String>,
    dia_phuong: Option<String>,
    ky_thi: Option<String>,
    loai: Option<String>,
    the_loai: Option<String>,
    dang: Option<String>,
    q: Option<String>,
}

/// Một thẻ đề cùng các trường dùng để lọc.
struct Card {
    json: Value,
    nam: i16,
    dia_phuong: String,
    ky_thi: String,
    loai: String,
    genres: Vec<String>,
    dang: Vec<String>,
    search: String,
}

pub(super) async fn bank_list(State(state): State<AppState>, Query(f): Query<BankFilter>) -> ApiResult<Value> {
    let preview = state.exam_bank_preview;
    let exams = load_exams(&state, None).await?;
    let texts: Vec<(Uuid, i16, String, Option<String>, String)> = sqlx::query_as(
        "SELECT ep.exam_id, ep.slot, p.title, p.author, p.genre FROM exam_passages ep JOIN passages p ON p.id = ep.passage_id ORDER BY ep.exam_id, ep.slot",
    )
    .fetch_all(&state.pool)
    .await?;
    let kinds: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT DISTINCT exam_id, question_type FROM questions WHERE exam_id IS NOT NULL AND question_type IS NOT NULL AND status <> 'rejected'",
    )
    .fetch_all(&state.pool)
    .await?;
    let types = question_types(&state).await?;
    let type_rank = |code: &str| types.iter().position(|t| t.0 == code).unwrap_or(types.len());

    let mut cards: Vec<Card> = exams
        .iter()
        // Đề T31 chưa mở không phải đề của kho; đề thật luôn có thẻ (thông tin và link gốc).
        .filter(|e| e.is_bank() || e.problems.is_empty())
        .map(|e| {
            let id = e.id();
            let van_ban: Vec<&(Uuid, i16, String, Option<String>, String)> = texts.iter().filter(|t| t.0 == id).collect();
            let mut dang: Vec<String> = kinds.iter().filter(|k| k.0 == id).map(|k| k.1.clone()).collect();
            dang.sort_by_key(|d| (type_rank(d), d.clone()));
            let playable = e.playable(preview);
            let ly_do = if playable {
                None
            } else if e.row.unverified && !preview {
                Some("Chưa xác nhận quyền sử dụng ngữ liệu: em xem đề ở trang gốc.")
            } else {
                Some("Đề đang chờ giáo viên duyệt hướng dẫn chấm.")
            };
            let tong: i64 = e.template.cau.iter().filter(|c| !c.diem_tam).filter_map(|c| to_hundredths(c.diem)).sum();
            let json = json!({
                "ma": e.row.slug,
                "exam_id": playable.then_some(id),
                "ten": e.row.title,
                "ky_thi": e.row.exam_kind,
                "loai": e.row.exam_source,
                "nam": e.nam(),
                "khoi": e.row.grade,
                "dia_phuong": e.dia_phuong(),
                "don_vi": e.row.issuer,
                "nguon_url": e.row.source_url,
                "doi_chieu_url": e.row.cross_check_url,
                "xac_minh": e.row.verification,
                "dap_an_loai": e.row.answer_source,
                "dap_an_nguon": e.dap_an_nguon(),
                "van_ban": van_ban.iter().map(|t| json!({ "ten": t.2, "tac_gia": t.3, "the_loai": t.4 })).collect::<Vec<_>>(),
                "so_cau": e.template.cau.len(),
                "tong_diem": from_hundredths(tong),
                "thoi_gian_phut": e.template.thoi_gian_phut,
                "dang": dang,
                "co_the_lam": playable,
                "ly_do": ly_do,
            });
            let search = fold(&van_ban.iter().map(|t| format!("{} {}", t.2, t.3.as_deref().unwrap_or(""))).collect::<Vec<_>>().join(" "));
            Card {
                json,
                nam: e.nam(),
                dia_phuong: e.dia_phuong(),
                ky_thi: e.row.exam_kind.clone(),
                loai: e.row.exam_source.clone(),
                genres: van_ban.iter().map(|t| t.4.clone()).collect(),
                dang,
                search,
            }
        })
        .collect();
    cards.sort_by(|a, b| b.nam.cmp(&a.nam).then(rank(&LOAI_DE, &a.loai).cmp(&rank(&LOAI_DE, &b.loai))).then(fold(&a.dia_phuong).cmp(&fold(&b.dia_phuong))));

    // Bộ lọc: các giá trị có trong kho (trước khi lọc).
    let nam: BTreeSet<i16> = cards.iter().map(|c| c.nam).collect();
    let mut dia_phuong: Vec<String> = cards.iter().map(|c| c.dia_phuong.clone()).collect::<BTreeSet<_>>().into_iter().collect();
    dia_phuong.sort_by_key(|d| fold(d));
    let present = |list: &[&str], values: &BTreeSet<&str>| -> Vec<String> { list.iter().filter(|v| values.contains(*v)).map(|v| v.to_string()).collect() };
    let ky_thi = present(&KY_THI, &cards.iter().map(|c| c.ky_thi.as_str()).collect());
    let loai = present(&LOAI_DE, &cards.iter().map(|c| c.loai.as_str()).collect());
    let the_loai = present(&crate::content::GENRES, &cards.iter().flat_map(|c| c.genres.iter().map(String::as_str)).collect());
    let used: BTreeSet<&str> = cards.iter().flat_map(|c| c.dang.iter().map(String::as_str)).collect();
    let mut dang: Vec<Value> = types.iter().filter(|t| used.contains(t.0.as_str())).map(|t| json!({ "ma": t.0, "ten": t.1 })).collect();
    dang.extend(used.iter().filter(|u| !types.iter().any(|t| t.0 == **u)).map(|u| json!({ "ma": u, "ten": u })));
    let bo_loc = json!({
        "nam": nam.into_iter().rev().collect::<Vec<_>>(), "dia_phuong": dia_phuong, "ky_thi": ky_thi,
        "loai": loai, "the_loai": the_loai, "dang": dang,
    });

    let want_nam = given(&f.nam).map(|n| n.parse::<i16>().map_err(|_| ApiError::bad("Năm không hợp lệ."))).transpose()?;
    let want_dia = given(&f.dia_phuong).map(fold);
    let want_q = given(&f.q).map(fold);
    let de: Vec<Value> = cards
        .into_iter()
        .filter(|c| want_nam.is_none_or(|n| c.nam == n))
        .filter(|c| want_dia.as_ref().is_none_or(|d| fold(&c.dia_phuong) == *d))
        .filter(|c| given(&f.ky_thi).is_none_or(|k| c.ky_thi == k))
        .filter(|c| given(&f.loai).is_none_or(|l| c.loai == l))
        .filter(|c| given(&f.the_loai).is_none_or(|g| c.genres.iter().any(|x| x == g)))
        .filter(|c| given(&f.dang).is_none_or(|d| c.dang.iter().any(|x| x == d)))
        .filter(|c| want_q.as_ref().is_none_or(|q| c.search.contains(q.as_str())))
        .map(|c| c.json)
        .collect();
    Ok(Json(json!({ "de": de, "bo_loc": bo_loc })))
}

#[derive(Deserialize)]
pub(super) struct BankQuestionFilter {
    dang: Option<String>,
    the_loai: Option<String>,
    limit: Option<String>,
    /// Mã câu đã làm trên máy, cách nhau bằng dấu phẩy.
    bo_qua: Option<String>,
}

/// Ngày theo giờ Việt Nam, làm hạt giống thứ tự câu (cùng ngày cùng thứ tự).
fn today_vn() -> chrono::NaiveDate {
    (Utc::now() + chrono::Duration::hours(7)).date_naive()
}

fn sentences_json(p: &PassageRow) -> Vec<Value> {
    p.sentences().iter().enumerate().map(|(i, s)| json!({ "i": i, "text": s.text, "para": s.para })).collect()
}

/// Luyện theo dạng: câu đã duyệt của đề học sinh làm được, mỗi câu kèm văn bản và nguồn; không có
/// rubric, đáp án hay căn cứ. `het_cau_that` = không còn câu nào ngoài `bo_qua`.
pub(super) async fn bank_questions(State(state): State<AppState>, Query(f): Query<BankQuestionFilter>) -> ApiResult<Value> {
    let limit = match given(&f.limit) {
        Some(l) => l.parse::<usize>().map_err(|_| ApiError::bad("Số câu không hợp lệ."))?.clamp(1, 50),
        None => 10,
    };
    let skip: BTreeSet<Uuid> = given(&f.bo_qua).map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default();
    let exams: BTreeMap<Uuid, ExamState> = load_exams(&state, None).await?.into_iter().filter(|e| e.playable(state.exam_bank_preview)).map(|e| (e.id(), e)).collect();
    let rows: Vec<(Uuid, Uuid, i16, String, String, Option<Value>, String, String, Uuid)> = sqlx::query_as(
        "SELECT q.id, q.exam_id, q.exam_part, q.prompt, q.kind, q.choices, q.question_type, q.skill, q.passage_id
         FROM questions q JOIN passages p ON p.id = q.passage_id
         WHERE q.exam_id IS NOT NULL AND q.status = 'approved' AND q.question_type IS NOT NULL
           AND ($1::text IS NULL OR q.question_type = $1) AND ($2::text IS NULL OR p.genre = $2)",
    )
    .bind(given(&f.dang))
    .bind(given(&f.the_loai))
    .fetch_all(&state.pool)
    .await?;
    let day = today_vn();
    let mut rows: Vec<_> = rows.into_iter().filter(|r| exams.contains_key(&r.1) && !skip.contains(&r.0)).collect();
    let het_cau_that = rows.is_empty();
    rows.sort_by_cached_key(|r| Sha256::digest(format!("{day}:{}", r.0).as_bytes()).to_vec());
    rows.truncate(limit);

    let mut passages: BTreeMap<Uuid, PassageRow> = BTreeMap::new();
    let mut cau = Vec::new();
    for (id, exam_id, part, prompt, kind, choices, dang, muc, pid) in rows {
        let e = &exams[&exam_id];
        if let std::collections::btree_map::Entry::Vacant(v) = passages.entry(pid) {
            v.insert(load_passage(&state, pid).await?);
        }
        let p = &passages[&pid];
        let diem = e.template.part(part).map(|c| c.diem);
        cau.push(json!({
            "id": id, "so": part, "de_bai": prompt, "dang": dang, "muc": muc, "diem": diem, "kind": kind, "choices": choices,
            "nguon": { "ma": e.row.slug, "ky_thi": e.row.exam_kind, "dia_phuong": e.dia_phuong(), "nam": e.nam(), "loai": e.row.exam_source, "nguon_url": e.row.source_url },
            "van_ban": { "ten": p.title, "tac_gia": p.author, "xuat_xu": p.source, "the_loai": p.genre, "is_poem": p.genre == "tho", "sentences": sentences_json(p) },
        }));
    }
    Ok(Json(json!({ "cau": cau, "het_cau_that": het_cau_that })))
}

#[derive(Deserialize)]
pub(super) struct BankGradeIn {
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    choice: Option<i32>,
    #[serde(default)]
    evidence: Vec<usize>,
    #[serde(default)]
    highlights: Vec<SpanAnchor>,
}

/// Chấm một câu luyện theo dạng bằng hàm chấm T23; điểm = tỉ lệ đạt × điểm của câu trong đề gốc.
/// Không ghi bài làm. Trả hướng dẫn chấm có nhãn và câu căn cứ đúng.
pub(super) async fn bank_grade(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    connect: Option<axum::extract::ConnectInfo<std::net::SocketAddr>>,
    headers: HeaderMap,
    Json(input): Json<BankGradeIn>,
) -> ApiResult<Value> {
    let sender = request_sender(&state, &headers, false, connect.map(|c| c.0));
    let not_found = || ApiError::not_found("Không tìm thấy câu hỏi.");
    let q = sqlx::query_as::<_, QuestionRow>(&format!(
        "SELECT {QUESTION_COLS} FROM questions WHERE id = $1 AND exam_id IS NOT NULL AND status = 'approved' AND question_type IS NOT NULL"
    ))
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(not_found)?;
    let (exam_id, part): (Uuid, i16) = sqlx::query_as("SELECT exam_id, exam_part FROM questions WHERE id = $1").bind(id).fetch_one(&state.pool).await?;
    let e = playable_exam(&state, exam_id).await.map_err(|_| not_found())?;
    let p = load_passage(&state, q.passage_id).await?;
    let answer = AnswerIn { question_id: id, choice: input.choice, text: input.text, evidence: input.evidence, highlights: input.highlights };
    match_answers(std::slice::from_ref(&q), std::slice::from_ref(&answer))?;
    let mut r = grade_answer(&state, &sender, &p, &p.sentences(), &q, &answer).await?;
    let first = r.score;
    r.finish(TrangThai::Chot, first, None);
    let toi_da = e.template.part(part).and_then(|c| to_hundredths(c.diem)).unwrap_or(0);
    let dat = (f64::from(first.clamp(0.0, 1.0)) * toi_da as f64).round() as i64;
    Ok(Json(json!({
        "diem": from_hundredths(dat),
        "toi_da": from_hundredths(toi_da),
        "cham_y": r.cham_y,
        "evidence_ok": r.evidence_ok,
        "huong_dan": e.guide(&q),
        "expected_evidence": r.expected_evidence,
        "feedback": r.feedback,
        "correct_index": r.correct_index,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tim_khong_dau() {
        assert!(fold("Trăng non  trên bến Lê Thanh Thảo").contains(&fold("thanh thao")));
        assert_eq!(rank(&LOAI_DE, "minh_hoa"), 1);
    }
}
