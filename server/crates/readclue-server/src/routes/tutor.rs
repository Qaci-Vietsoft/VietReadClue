//! Hỏi cô 1-1: học sinh hỏi bằng lời của mình về bài đang đọc, AI trả lời trong phạm vi bài đó.
//!
//! AI có thể giảng sai, nên lời trả lời phải qua các chốt trước khi tới học sinh:
//! 1. Mô hình phải dẫn một câu nguyên văn; máy chủ tìm câu đó trong bài. Không thấy thì bỏ lời, báo "chưa chắc".
//! 2. Đang làm câu nào thì lời không được chứa ý trong rubric của câu ấy; lộ thì thay bằng gợi ý đã duyệt.
//! 3. Văn bản của đề chỉ hỏi được sau khi đã nộp (cần mã lần làm).
//! 4. Em bấm "Cô nói chưa đúng" thì người duyệt thấy, đã che thông tin cá nhân và không ghi ai báo.
//!
//! Tắt mặc định (`READCLUE_TUTOR=on` mới mở). Câu hỏi không được lưu hay ghi nhật ký, trừ khi em bấm báo.

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::Mutex;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::ConnectInfo;
use axum::http::header;
use axum::response::{IntoResponse, Response};

use super::*;
use llm_gateway::MAX_INPUT_CHARS;
use crate::model_budget::{self, Caller};
use crate::voice::{Voice, MAX_PCM};

const MAX_ASK_CHARS: usize = 300;
const MAX_REPLY_CHARS: usize = 600;
/// Số lời em đã nghe gửi kèm cho mô hình, để nó nói cách khác.
const MAX_HEARD: usize = 6;
/// Thường mất 1–2 giây; quá mức này thì hỏi lại một lần còn nhanh hơn chờ.
const TIMEOUT: Duration = Duration::from_secs(8);
/// Số lời gần nhất giữ trong bộ nhớ để đọc thành tiếng và để báo sai.
const KEEP: usize = 500;

struct Said {
    id: Uuid,
    passage: Uuid,
    hoi: String,
    loi: String,
}

#[derive(Default)]
pub struct Tutor {
    pub on: bool,
    /// Cho AI sinh thêm lời giải khi em nghe hết kho mà chưa hiểu (`READCLUE_EXPLAIN=on`).
    pub explain: bool,
    pub voice: Option<Voice>,
    said: Mutex<VecDeque<Said>>,
}

impl Tutor {
    pub fn from_env() -> anyhow::Result<Self> {
        let flag = |name: &str| std::env::var(name).is_ok_and(|v| v.trim().eq_ignore_ascii_case("on"));
        // Tiếng không phụ thuộc AI: tắt hỏi đáp thì cô vẫn đọc được lời chữa bài soạn sẵn.
        Ok(Self { on: flag("READCLUE_TUTOR"), explain: flag("READCLUE_EXPLAIN"), voice: Voice::from_env()?, said: Mutex::default() })
    }

    pub fn enabled() -> Self {
        Self { on: true, explain: true, ..Self::default() }
    }

    fn keep(&self, s: Said) {
        let mut said = self.said.lock().expect("khoá lời cô");
        if said.len() >= KEEP {
            said.pop_front();
        }
        said.push_back(s);
    }

    fn find<T>(&self, id: Uuid, pick: impl Fn(&Said) -> T) -> Option<T> {
        self.said.lock().expect("khoá lời cô").iter().find(|s| s.id == id).map(pick)
    }
}

fn need_on(state: &AppState) -> Result<(), ApiError> {
    if state.tutor.on { Ok(()) } else { Err(ApiError::unavailable("Phần hỏi cô đang tắt.")) }
}

#[derive(Deserialize)]
pub(super) struct AskIn {
    passage_id: Uuid,
    /// Câu bài tập em đang làm hoặc đang xem lại.
    #[serde(default)]
    question_id: Option<Uuid>,
    hoi: String,
    /// Lượt hỏi đáp ngay trước, để hiểu "ý đó là sao ạ".
    #[serde(default)]
    truoc: Option<(String, String)>,
    /// Những lời em đã nghe về chỗ này mà vẫn hỏi tiếp.
    #[serde(default)]
    da_noi: Vec<String>,
    /// `true` khi em chọn giọng thầy.
    #[serde(default)]
    thay: bool,
    #[serde(default)]
    lan_lam: Option<String>,
    /// Buổi học: `hoi` là lời em nói thử cho câu cô vừa hỏi, không phải câu hỏi.
    #[serde(default)]
    thu: Option<TryIn>,
}

/// Chỗ cô đang dạy: câu vừa hỏi và lời giảng của kịch bản cho chỗ đó.
#[derive(Deserialize)]
struct TryIn {
    cau_hoi: String,
    y: String,
}

/// Mức hiểu, chỉ để buổi học rẽ nhánh. Không phải điểm, không lưu.
#[derive(Deserialize)]
struct Heard {
    muc: String,
    #[serde(default)]
    loi: String,
    #[serde(default)]
    trich: String,
}

#[derive(Debug, Deserialize)]
struct Reply {
    loai: String,
    #[serde(default)]
    loi: String,
    #[serde(default)]
    trich: String,
}

/// Lời đã qua kiểm: loại, lời nói, câu trong bài làm chỗ dựa.
#[derive(Debug, PartialEq)]
struct Checked {
    loai: &'static str,
    loi: String,
    cau: Option<usize>,
}

fn unsure(xung: &str) -> Checked {
    let cap = if xung == "thầy" { "Thầy" } else { "Cô" };
    Checked { loai: "khong_chac", loi: format!("Chỗ này {xung} chưa chắc, nên {xung} không trả lời bừa. Em hỏi thầy cô ở lớp nhé. {cap} vẫn giúp được em về từ ngữ và ý trong bài này."), cau: None }
}

/// Bỏ ký hiệu trình bày (lời này sẽ được đọc thành tiếng) và gộp khoảng trắng.
fn plain(s: &str) -> String {
    s.replace(['*', '#', '`', '_'], "").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Chia lời thành từng đoạn để đọc: đoạn đầu đọc xong là phát được ngay, khỏi chờ cả lời. Câu cụt ("Đúng rồi.") đi liền câu sau.
fn spoken_parts(loi: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for s in split_sentences(loi, false) {
        match out.last_mut() {
            Some(last) if last.chars().count() < 25 => {
                last.push(' ');
                last.push_str(&s.text);
            }
            _ => out.push(s.text),
        }
    }
    out
}

/// Câu trong bài chứa trích dẫn. Trích liền hai, ba câu (thường gặp ở thơ) vẫn là trích thật, neo vào câu đầu.
fn anchor(sentences: &[Sentence], quote: &str) -> Option<usize> {
    if quote.chars().count() < 4 {
        return None;
    }
    text::anchor_quote(sentences, quote).map(|a| a.i).or_else(|| {
        (2..=3).find_map(|n| {
            let runs: Vec<Sentence> = sentences.windows(n).map(|w| Sentence { text: w.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join(" "), para: w[0].para }).collect();
            text::anchor_quote(&runs, quote).map(|a| a.i)
        })
    }).or_else(|| {
        // Ghép nhiều câu rời nhau: từng câu đều phải có thật.
        let parts = split_sentences(quote, false);
        let found: Option<Vec<usize>> = parts.iter().map(|p| text::anchor_quote(sentences, &p.text).map(|a| a.i)).collect();
        found.filter(|_| parts.len() > 1).and_then(|f| f.first().copied())
    })
}

/// Các chốt kiểm lời của mô hình. `notes`: lời giải thích đã duyệt, cũng được làm chỗ dựa. `open`: rubric của câu em đang làm (rỗng khi không có).
fn check(raw: &str, sentences: &[Sentence], notes: &[String], open: &[RubricPoint], xung: &str) -> Checked {
    let parsed = raw.find('{').and_then(|a| raw.rfind('}').filter(|b| *b > a).map(|b| &raw[a..=b])).and_then(|j| serde_json::from_str::<Reply>(j).ok());
    let Some(r) = parsed else { return unsure(xung) };
    let loi = plain(&r.loi);
    if loi.is_empty() || loi.chars().count() > MAX_REPLY_CHARS {
        return unsure(xung);
    }
    let cau = anchor(sentences, &r.trich);
    // Chỉ ghi loại và có neo được không, không ghi câu hỏi của em.
    tracing::debug!(loai = %r.loai, neo = cau.is_some(), trich = %r.trich, "lời của mô hình");
    let in_notes = r.trich.chars().count() >= 12 && notes.iter().any(|n| text::anchor_quote(&[Sentence { text: n.clone(), para: 0 }], &r.trich).is_some());
    let missing: Vec<&RubricPoint> = open.iter().collect();
    if grading::leaks_missing(&loi, &missing) {
        let hint = open.iter().map(|p| p.goi_y.trim()).find(|g| !g.is_empty()).unwrap_or("Em đọc lại đoạn có câu hỏi này, xem từ ngữ nào làm em chú ý nhất?");
        return Checked { loai: "goi_mo", loi: format!("Câu này em tự tìm được. {hint}"), cau: None };
    }
    match r.loai.as_str() {
        "tra_loi" if cau.is_some() || in_notes => Checked { loai: "tra_loi", loi, cau },
        "goi_mo" => Checked { loai: "goi_mo", loi, cau },
        "ngoai_bai" => Checked { loai: "ngoai_bai", loi, cau: None },
        _ => unsure(xung),
    }
}

/// Kiểm lời đáp cho điều em nói thử. Lời không có chỗ dựa thì bỏ, coi như "chua" với lời rỗng: buổi học giảng theo kịch bản.
fn check_heard(raw: &str, sentences: &[Sentence], y: &str) -> (&'static str, String, Option<usize>) {
    let give_up = ("chua", String::new(), None);
    let Some(r) = raw.find('{').and_then(|a| raw.rfind('}').filter(|b| *b > a).map(|b| &raw[a..=b])).and_then(|j| serde_json::from_str::<Heard>(j).ok()) else { return give_up };
    let loi = plain(&r.loi);
    if loi.is_empty() || loi.chars().count() > MAX_REPLY_CHARS {
        return give_up;
    }
    let cau = anchor(sentences, &r.trich);
    let in_y = r.trich.chars().count() >= 12 && text::anchor_quote(&[Sentence { text: y.to_string(), para: 0 }], &r.trich).is_some();
    match r.muc.as_str() {
        "dung" if cau.is_some() || in_y => ("dung", loi, cau),
        "gan" if cau.is_some() || in_y => ("gan", loi, cau),
        "chua" => ("chua", loi, None),
        "khac" => ("khac", loi, None),
        _ => give_up,
    }
}

/// Lời nhắc cho điều em nói thử. Cũng như [`prompt`], lời của em nằm cuối và không bao giờ bị cắt.
fn listen_prompt(p: &PassageRow, sentences: &[Sentence], i: &AskIn, t: &TryIn) -> String {
    let cut = |t: &str| t.replace('\n', " ").chars().take(MAX_REPLY_CHARS).collect::<String>();
    let head = format!("XƯNG HÔ: tự xưng \"{}\", gọi học sinh là \"em\".\n\nVĂN BẢN ({}, {}):\n", if i.thay { "thầy" } else { "cô" }, p.title, p.author.as_deref().unwrap_or("không rõ tác giả"));
    let before = i.truoc.as_ref().map(|(em, co)| format!("\nLƯỢT TRƯỚC:\nHọc sinh: {}\nTrả lời: {}\n", cut(em), cut(co))).unwrap_or_default();
    let tail = format!("\nÝ CẦN HIỂU: {}\n\nCÂU VỪA HỎI: {}\n{before}\nHỌC SINH NÓI:\n{}", cut(&t.y), cut(&t.cau_hoi), i.hoi.trim());
    let room = MAX_INPUT_CHARS.saturating_sub(head.chars().count() + tail.chars().count() + 200);
    head + &sentences.iter().map(|x| format!("{}\n", x.text)).collect::<String>().chars().take(room).collect::<String>() + &tail
}

/// Lời nhắc gửi mô hình, không dài quá trần của cổng: cổng cắt ở cuối, mà cuối là câu hỏi của em. Bài đọc và câu hỏi
/// luôn có mặt; ghi chú và lời đã nghe chỉ thêm khi còn chỗ.
fn prompt(p: &PassageRow, sentences: &[Sentence], notes: &[String], open: Option<&QuestionRow>, i: &AskIn) -> String {
    let len = |t: &str| t.chars().count();
    let cut = |t: &str| t.replace('\n', " ").chars().take(MAX_REPLY_CHARS).collect::<String>();
    let head = format!("XƯNG HÔ: tự xưng \"{}\", gọi học sinh là \"em\".\n\nVĂN BẢN ({}, {}):\n", if i.thay { "thầy" } else { "cô" }, p.title, p.author.as_deref().unwrap_or("không rõ tác giả"));
    let mut tail = String::new();
    if let Some(q) = open {
        tail.push_str(&format!("\nCÂU BÀI TẬP ĐANG LÀM (không được làm hộ): {}\n", q.prompt));
    }
    if let Some((hoi, loi)) = &i.truoc {
        tail.push_str(&format!("\nLƯỢT TRƯỚC:\nHọc sinh: {}\nTrả lời: {}\n", cut(hoi), cut(loi)));
    }
    tail.push_str(&format!("\nHỌC SINH HỎI:\n{}", i.hoi.trim()));

    // Chừa chỗ cho nhãn các mục và cho thẻ che thông tin cá nhân, thường dài hơn chữ gốc.
    let mut room = MAX_INPUT_CHARS.saturating_sub(len(&head) + len(&tail) + 200);
    let body: String = sentences.iter().map(|x| format!("{}\n", x.text)).collect::<String>().chars().take(room).collect();
    room -= len(&body);
    let mut fit = |list: &mut dyn Iterator<Item = String>| -> Vec<String> {
        list.take_while(|t| {
            let ok = len(t) + 3 <= room;
            if ok {
                room -= len(t) + 3;
            }
            ok
        })
        .collect()
    };
    let mut heard = fit(&mut i.da_noi.iter().rev().take(MAX_HEARD).map(|t| cut(t)));
    heard.reverse();
    let notes = fit(&mut notes.iter().cloned());

    let mut s = head + &body;
    if !notes.is_empty() {
        s.push_str(&format!("\nGHI CHÚ GIÁO VIÊN ĐÃ DUYỆT:\n- {}\n", notes.join("\n- ")));
    }
    if !heard.is_empty() {
        s.push_str(&format!("\nEM ĐÃ NGHE (đừng nhắc lại):\n- {}\n", heard.join("\n- ")));
    }
    s + &tail
}

/// Gọi mô hình, quá tải thì thử lại một lần. `say`: đổi lỗi thành lời dành cho học sinh, không nói "mô hình".
pub(super) async fn call(state: &AppState, caller: &Caller, task: Task, text: &str, limit: Duration, say: impl Fn(model_budget::ModelCallError) -> ApiError) -> Result<String, ApiError> {
    let mut answer = model_budget::call(state, caller, task.clone(), text, Some(limit)).await;
    if matches!(answer, Err(model_budget::ModelCallError::Busy | model_budget::ModelCallError::Model(llm_gateway::GatewayError::Timeout(_)))) {
        // Dịch vụ mô hình hay quá tải hoặc treo trong chốc lát: thử lại một lần, em khỏi phải bấm lại.
        tokio::time::sleep(Duration::from_millis(700)).await;
        answer = model_budget::call(state, caller, task, text, Some(limit)).await;
    }
    answer.map(|done| done.text).map_err(say)
}

fn cannot_answer(xung: &str) -> impl Fn(model_budget::ModelCallError) -> ApiError + '_ {
    move |e| match e {
        model_budget::ModelCallError::TooFast => ApiError::coded(StatusCode::TOO_MANY_REQUESTS, "qua_nhanh", "Em hỏi nhanh quá, đợi một phút rồi hỏi tiếp nhé."),
        model_budget::ModelCallError::DailyCap => ApiError::coded(StatusCode::TOO_MANY_REQUESTS, "het_tran_ngay", "Hôm nay đã hết lượt hỏi. Mai em hỏi tiếp nhé."),
        _ => ApiError::unavailable(format!("Lúc này {xung} chưa trả lời được. Em thử lại sau ít phút nhé.")),
    }
}

pub(super) async fn ask(State(state): State<AppState>, connect: Option<ConnectInfo<SocketAddr>>, headers: HeaderMap, Json(input): Json<AskIn>) -> ApiResult<Value> {
    need_on(&state)?;
    let n = input.hoi.trim().chars().count();
    if n < 2 {
        return Err(ApiError::bad("Em viết câu hỏi trước nhé."));
    }
    if n > MAX_ASK_CHARS {
        return Err(ApiError::bad("Câu hỏi dài quá. Em hỏi gọn từng ý một nhé."));
    }
    let p = load_passage(&state, input.passage_id).await?;
    passage_access(&state, &headers, &p).await?;
    let member = request_member(&state, &headers).await?;
    let question = match input.question_id {
        Some(id) => Some(
            sqlx::query_as::<_, QuestionRow>(&format!("SELECT {QUESTION_COLS} FROM questions WHERE id = $1 AND passage_id = $2 AND status = 'approved'"))
                .bind(id)
                .bind(p.id)
                .fetch_optional(&state.pool)
                .await?
                .ok_or_else(|| ApiError::bad("Câu hỏi không thuộc văn bản này."))?,
        ),
        None => None,
    };

    // Văn bản của đề: chỉ hỏi được sau khi nộp. Mã lần làm được ký nên không tự chế ra được.
    let exam: Option<Uuid> = sqlx::query_scalar("SELECT exam_id FROM exam_passages WHERE passage_id = $1 LIMIT 1").bind(p.id).fetch_optional(&state.pool).await?;
    let done = match (exam, &question) {
        (Some(_), None) => return Err(ApiError(StatusCode::FORBIDDEN, "Em nộp đề rồi mới hỏi được nhé.".into())),
        (Some(_), Some(q)) => {
            let own: Option<Uuid> = sqlx::query_scalar("SELECT exam_id FROM questions WHERE id = $1").bind(q.id).fetch_one(&state.pool).await?;
            let attempt = open_attempt(&state, input.lan_lam.as_deref(), own.unwrap_or(p.id), member.as_ref()).await?;
            attempt.question(q.id).is_some_and(|s| s.t != TrangThai::ChoSua)
        }
        (None, Some(q)) if input.lan_lam.is_some() => {
            let attempt = open_attempt(&state, input.lan_lam.as_deref(), p.id, member.as_ref()).await?;
            attempt.question(q.id).is_some_and(|s| s.t != TrangThai::ChoSua)
        }
        _ => false,
    };
    let open = question.as_ref().filter(|_| !done);

    // Lời giải thích của các câu đã duyệt là chỗ dựa. Em còn đang làm bài thì không đưa vào: đó là lời giải của những câu em chưa nộp.
    let notes: Vec<String> = if open.is_some() {
        Vec::new()
    } else {
        sqlx::query_scalar("SELECT explanation FROM questions WHERE passage_id = $1 AND status = 'approved' AND explanation IS NOT NULL ORDER BY position").bind(p.id).fetch_all(&state.pool).await?
    };
    let sentences = p.sentences();
    let xung = if input.thay { "thầy" } else { "cô" };
    let sender = request_sender(&state, &headers, member.is_some(), connect.map(|c| c.0));
    let caller = Caller::Tutor(sender);
    if let Some(t) = &input.thu {
        let raw = call(&state, &caller, Task::TutorListen, &listen_prompt(&p, &sentences, &input, t), TIMEOUT, cannot_answer(xung)).await?;
        let (muc, loi, cau) = check_heard(&raw, &sentences, &t.y);
        let id = Uuid::new_v4();
        let so_doan = spoken_parts(&loi).len();
        state.tutor.keep(Said { id, passage: p.id, hoi: input.hoi.trim().to_string(), loi: loi.clone() });
        return Ok(Json(json!({ "id": id, "loai": "nghe_em", "muc": muc, "loi": loi, "cau": cau, "so_doan": so_doan })));
    }
    let text = prompt(&p, &sentences, &notes, open, &input);
    let raw = call(&state, &caller, Task::Tutor, &text, TIMEOUT, cannot_answer(xung)).await?;
    let out = check(&raw, &sentences, &notes, &open.map(QuestionRow::rubric).unwrap_or_default(), xung);
    let id = Uuid::new_v4();
    state.tutor.keep(Said { id, passage: p.id, hoi: input.hoi.trim().to_string(), loi: out.loi.clone() });
    Ok(Json(json!({ "id": id, "loai": out.loai, "loi": out.loi, "cau": out.cau, "so_doan": spoken_parts(&out.loi).len() })))
}

#[derive(Deserialize)]
pub(super) struct SpeakQuery {
    giong: String,
    /// Đoạn thứ mấy của lời, tính từ 0.
    #[serde(default)]
    doan: usize,
}

/// Lời vừa trả lời, đọc thành tiếng. Chỉ đọc lời máy chủ đã nói ra, không đọc chữ bất kỳ gửi lên.
pub(super) async fn speak(State(state): State<AppState>, Path(id): Path<Uuid>, Query(q): Query<SpeakQuery>) -> Result<Response, ApiError> {
    need_on(&state)?;
    let voice = state.tutor.voice.as_ref().ok_or_else(|| ApiError::unavailable("Máy chủ chưa bật giọng nói."))?;
    let loi = state.tutor.find(id, |s| s.loi.clone()).ok_or_else(|| ApiError::not_found("Lời này đã cũ, em hỏi lại nhé."))?;
    let doan = spoken_parts(&loi).into_iter().nth(q.doan).ok_or_else(|| ApiError::not_found("Lời này đã hết."))?;
    mp3(voice, &q.giong, &doan).await
}

/// Đọc `loi` (lời của máy chủ, không phải chữ người dùng gửi) bằng giọng `giong`.
async fn mp3(voice: &Voice, giong: &str, loi: &str) -> Result<Response, ApiError> {
    Ok(as_mp3(read(voice, giong, loi).await?))
}

async fn read(voice: &Voice, giong: &str, loi: &str) -> Result<Vec<u8>, ApiError> {
    if !giong.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') || giong.len() > 20 {
        return Err(ApiError::bad("Giọng không có."));
    }
    voice.speak(giong, loi).await.map_err(|error| {
        tracing::warn!(%error, "máy đọc lỗi");
        ApiError::unavailable("Chưa đọc được thành tiếng.")
    })
}

fn as_mp3(mp3: Vec<u8>) -> Response {
    ([(header::CONTENT_TYPE, "audio/mpeg"), (header::CACHE_CONTROL, "private, max-age=600")], mp3).into_response()
}

/// Tăng số này khi đổi máy đọc, để tiếng cũ thôi dùng.
const VOICE_REV: u8 = 1;

pub(super) fn clip_key(giong: &str, loi: &str) -> String {
    hex::encode(Sha256::digest(format!("{VOICE_REV}|{giong}|{loi}")))
}

/// Như [`mp3`], cho lời dùng chung của mọi học sinh (lời soạn sẵn, lời giải trong kho): đọc một lần rồi giữ tiếng lại.
/// Không có máy đọc thì chỉ phát tiếng đã thu sẵn. Không dùng cho lời trả lời riêng một em.
pub(super) async fn mp3_kept(state: &AppState, giong: &str, loi: &str) -> Result<Response, ApiError> {
    let khoa = clip_key(giong, loi);
    if let Some(mp3) = sqlx::query_scalar::<_, Vec<u8>>("SELECT mp3 FROM voice_clips WHERE khoa = $1").bind(&khoa).fetch_optional(&state.pool).await? {
        return Ok(as_mp3(mp3));
    }
    let voice = state.tutor.voice.as_ref().ok_or_else(|| ApiError::not_found("Lời này chưa thu tiếng."))?;
    let mp3 = read(voice, giong, loi).await?;
    sqlx::query("INSERT INTO voice_clips (khoa, mp3) VALUES ($1, $2) ON CONFLICT (khoa) DO NOTHING").bind(&khoa).bind(&mp3).execute(&state.pool).await?;
    Ok(as_mp3(mp3))
}

#[derive(Deserialize)]
pub(super) struct HearQuery {
    /// Bài em đang đọc.
    bai: Option<Uuid>,
}

/// Chép câu hỏi em nói thành chữ để em xem lại trước khi gửi. Tiếng không được lưu.
pub(super) async fn listen(State(state): State<AppState>, connect: Option<ConnectInfo<SocketAddr>>, headers: HeaderMap, Query(q): Query<HearQuery>, pcm: Bytes) -> ApiResult<Value> {
    need_on(&state)?;
    let voice = state.tutor.voice.as_ref().ok_or_else(|| ApiError::unavailable("Máy chủ chưa bật phần nghe."))?;
    if pcm.len() < 6_400 || pcm.len() > MAX_PCM {
        return Err(ApiError::bad("Em nói từ nửa giây đến 30 giây nhé."));
    }
    if !state.budget.allow(&request_sender(&state, &headers, false, connect.map(|c| c.0)), std::time::Instant::now()) {
        return Err(ApiError::coded(StatusCode::TOO_MANY_REQUESTS, "qua_nhanh", "Em hỏi nhanh quá, đợi một phút rồi hỏi tiếp nhé."));
    }
    let bai: String = match q.bai {
        Some(id) => {
            let p = load_passage(&state, id).await?;
            passage_access(&state, &headers, &p).await?;
            p.sentences().iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join(" ").chars().take(500).collect()
        }
        None => String::new(),
    };
    let chu = voice.listen(pcm.to_vec(), &bai).await.map_err(|error| {
        tracing::warn!(%error, "máy nghe lỗi");
        ApiError::unavailable("Chưa nghe được. Em gõ câu hỏi nhé.")
    })?;
    Ok(Json(json!({ "chu": chu.chars().take(MAX_ASK_CHARS).collect::<String>() })))
}

/// Em báo cô nói chưa đúng.
pub(super) async fn report(State(state): State<AppState>, Path(id): Path<Uuid>) -> ApiResult<Value> {
    need_on(&state)?;
    let (passage, hoi, loi) = state.tutor.find(id, |s| (s.passage, s.hoi.clone(), s.loi.clone())).ok_or_else(|| ApiError::not_found("Lời này đã cũ, em hỏi lại nhé."))?;
    let gateway = state.gateway.as_ref().ok_or_else(|| ApiError::unavailable("Phần hỏi cô đang tắt."))?;
    let hide = |t: &str| gateway.redact_shown(t).map(|r| r.text).map_err(|_| ApiError::unavailable("Chưa gửi được, em thử lại nhé."));
    sqlx::query("INSERT INTO tutor_reports (id, passage_id, hoi, loi) VALUES ($1, $2, $3, $4) ON CONFLICT (id) DO NOTHING")
        .bind(id)
        .bind(passage)
        .bind(hide(&hoi)?)
        .bind(hide(&loi)?)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "ok": true })))
}

/// Các lời bị báo, cho người duyệt.
pub(super) async fn reports(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Vec<Value>> {
    require_reviewer(&state, &headers).await?;
    let rows: Vec<(Uuid, String, String, String, DateTime<Utc>)> =
        sqlx::query_as("SELECT r.id, p.title, r.hoi, r.loi, r.created_at FROM tutor_reports r JOIN passages p ON p.id = r.passage_id WHERE r.done_at IS NULL ORDER BY r.created_at LIMIT 200")
            .fetch_all(&state.pool)
            .await?;
    Ok(Json(rows.into_iter().map(|(id, bai, hoi, loi, luc)| json!({ "id": id, "bai": bai, "hoi": hoi, "loi": loi, "luc": luc })).collect()))
}

pub(super) async fn report_done(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<Uuid>) -> ApiResult<Value> {
    require_reviewer(&state, &headers).await?;
    sqlx::query("UPDATE tutor_reports SET done_at = now() WHERE id = $1").bind(id).execute(&state.pool).await?;
    Ok(Json(json!({ "ok": true })))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poem() -> Vec<Sentence> {
        split_sentences("Thân em vừa trắng lại vừa tròn,\nBảy nổi ba chìm với nước non.", true)
    }
    fn said(loai: &str, loi: &str, trich: &str) -> String {
        json!({ "loai": loai, "loi": loi, "trich": trich }).to_string()
    }

    #[test]
    fn tra_loi_phai_dan_duoc_cau_co_that_trong_bai() {
        let ok = check(&said("tra_loi", "**Bảy nổi ba chìm** là long đong.", "Bảy nổi ba chìm"), &poem(), &[], &[], "cô");
        assert_eq!(ok, Checked { loai: "tra_loi", loi: "Bảy nổi ba chìm là long đong.".into(), cau: Some(1) });
        let hai_dong = check(&said("tra_loi", "Hai câu cùng nói về bánh.", "vừa trắng lại vừa tròn, Bảy nổi ba chìm"), &poem(), &[], &[], "cô");
        assert_eq!((hai_dong.loai, hai_dong.cau), ("tra_loi", Some(0)));
        let hai_cho = |trich: &str| check(&said("tra_loi", "Nói về bánh.", trich), &poem(), &["Chiếc bánh nói về thân phận người phụ nữ.".into()], &[], "cô");
        assert_eq!((hai_cho("Bảy nổi ba chìm. Thân em vừa trắng.").loai, hai_cho("Bảy nổi ba chìm. Bà mất năm 1822.").loai), ("tra_loi", "khong_chac"));
        assert_eq!((hai_cho("nói về thân phận người phụ nữ").loai, hai_cho("nói về thân phận người phụ nữ").cau), ("tra_loi", None));
        for bad in [said("tra_loi", "Bài viết năm 1802.", "sáng tác năm 1802"), said("tra_loi", "Bừa.", ""), said("tra_loi", "", "Thân em"), "không phải JSON".into(), said("lạ", "x y", "Thân em")] {
            let c = check(&bad, &poem(), &[], &[], "thầy");
            assert_eq!((c.loai, c.cau), ("khong_chac", None), "{bad}");
            assert!(c.loi.contains("thầy chưa chắc") && !c.loi.contains("1802"));
        }
    }

    #[test]
    fn doc_tung_doan_va_nhac_mo_hinh_dung_noi_lai() {
        assert_eq!(spoken_parts("Đúng rồi. Em đọc lại câu hai nhé. Chiếc bánh lúc chìm lúc nổi, giống điều gì?"), ["Đúng rồi. Em đọc lại câu hai nhé.", "Chiếc bánh lúc chìm lúc nổi, giống điều gì?"]);
        assert_eq!(spoken_parts("Không có dấu chấm"), ["Không có dấu chấm"]);
        let ask = |da_noi: Vec<String>| AskIn { passage_id: Uuid::nil(), question_id: None, hoi: "em chưa hiểu".into(), truoc: None, da_noi, thay: false, lan_lam: None, thu: None };
        let p = PassageRow { title: "Bánh trôi nước".into(), ..Default::default() };
        let many = prompt(&p, &poem(), &[], None, &ask((0..9).map(|n| format!("lời {n}")).collect()));
        assert!(many.contains("lời 8") && many.contains("lời 3") && !many.contains("lời 2"), "chỉ gửi {MAX_HEARD} lời gần nhất");
        assert!(!prompt(&p, &poem(), &[], None, &ask(vec![])).contains("EM ĐÃ NGHE"));
        // Bài dài: bỏ bớt ghi chú và lời đã nghe, không bao giờ mất câu hỏi của em.
        let long = split_sentences(&"Câu này dài vừa phải để thử. ".repeat(400), false);
        let s = prompt(&p, &long, &["ghi chú".repeat(100)], None, &ask(vec!["lời ".repeat(100); 6]));
        assert!(s.chars().count() <= MAX_INPUT_CHARS && s.ends_with("em chưa hiểu"));
    }

    #[test]
    fn em_noi_thu_thi_chi_nhan_loi_co_cho_dua() {
        let y = "Bảy nổi ba chìm là cuộc đời long đong, vất vả.";
        let heard = |muc: &str, loi: &str, trich: &str| check_heard(&json!({ "muc": muc, "loi": loi, "trich": trich }).to_string(), &poem(), y);
        assert_eq!(heard("dung", "Ừ, vất vả thật.", "Bảy nổi ba chìm"), ("dung", "Ừ, vất vả thật.".into(), Some(1)));
        assert_eq!(heard("gan", "Đúng một nửa.", "cuộc đời long đong").0, "gan");
        assert_eq!(heard("chua", "Mình cùng xem nhé.", ""), ("chua", "Mình cùng xem nhé.".into(), None));
        for bad in [heard("dung", "Bà viết năm 1802.", "năm 1802"), heard("mười điểm", "Giỏi.", "Bảy nổi ba chìm"), heard("dung", "", "Bảy nổi ba chìm"), check_heard("hỏng", &poem(), y)] {
            assert_eq!(bad, ("chua", String::new(), None));
        }
        let i = AskIn { passage_id: Uuid::nil(), question_id: None, hoi: "em nghĩ là khổ".into(), truoc: Some(("khổ".into(), "Khổ thế nào?".into())), da_noi: vec![], thay: false, lan_lam: None, thu: None };
        let long = split_sentences(&"Câu này dài vừa phải để thử. ".repeat(400), false);
        let s = listen_prompt(&PassageRow { title: "Bánh trôi nước".into(), ..Default::default() }, &long, &i, &TryIn { cau_hoi: "Em hiểu là gì?".into(), y: y.into() });
        assert!(s.chars().count() <= MAX_INPUT_CHARS && s.ends_with("em nghĩ là khổ") && s.contains(y) && s.contains("Khổ thế nào?"));
    }

    #[test]
    fn dang_lam_bai_thi_khong_noi_ra_y_trong_dap_an() {
        let r: Vec<RubricPoint> = vec![serde_json::from_value(json!({ "y": "Cuộc đời long đong", "tu_khoa": ["long đong", "vất vả"], "goi_y": "Chiếc bánh lúc chìm lúc nổi, giống điều gì?" })).unwrap()];
        let c = check(&said("tra_loi", "Ý là đời người vất vả.", "Bảy nổi ba chìm"), &poem(), &[], &r, "cô");
        assert_eq!(c.loai, "goi_mo");
        assert!(c.loi.contains("lúc chìm lúc nổi") && !c.loi.contains("vất vả"));
    }
}
