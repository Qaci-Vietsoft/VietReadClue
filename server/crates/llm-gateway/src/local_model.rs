//! Nhà cung cấp mô hình thật: một mô hình ngôn ngữ nhỏ (mặc định Gemma 3 4B) chạy bằng llama.cpp
//! server trên hạ tầng của chính ứng dụng (container riêng, chỉ máy chủ gọi được). Quyết định
//! 2026-12-15. Giao thức là kiểu OpenAI (`/v1/chat/completions`), nên đổi sang máy chủ khác cùng
//! chuẩn (vLLM, Ollama) chỉ là đổi địa chỉ.
//!
//! Đây là đường ra duy nhất tới mô hình, và nó nằm trong gateway: [`LocalModelProvider::complete`]
//! chỉ nhận [`SealedPrompt`] — văn bản đã che định danh. Ngoài ra chỉ có một lời gọi không mang văn
//! bản người dùng: hỏi máy mô hình đã sẵn sàng chưa (`/health`), cũng là cách đánh thức máy đang tắt.
//! Bài kiểm `local_model_only_sends_the_sealed_prompt` trong `no_bypass.rs` canh các điều này.

use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::provider::{ModelProvider, ProviderError};
use crate::sealed::{ModelReply, SealedPrompt, Task};

/// CPU chậm: giới hạn độ dài đầu vào để một lần gọi không quá vài chục giây. Công khai để nơi gọi
/// (như `draft-content`) từ chối văn bản quá dài thay vì để [`clip`] cắt im lặng.
pub const MAX_INPUT_CHARS: usize = 6_000;

/// Dặn chung cho mọi việc: giữ nguyên chỗ giữ định danh.
const KEEP_PLACEHOLDERS: &str = "Các mã trong ngoặc vuông viết hoa như [HO_TEN_1], [SDT_2], [CCCD_1] là thông tin đã được che để bảo vệ quyền riêng tư: giữ nguyên y hệt khi cần nhắc tới, không đoán, không dịch, không thay đổi.";

pub struct LocalModelProvider {
    http: reqwest::Client,
    base: String,
    model: String,
    /// Khi có (đặt bằng `READCLUE_LLM_API_KEY`), mô hình là dịch vụ ngoài chuẩn OpenAI như Gemini
    /// (`.../v1beta/openai`): gửi kèm khoá, đường chat là `{base}/chat/completions`.
    api_key: Option<String>,
}

impl LocalModelProvider {
    /// `base` là địa chỉ nội bộ của máy mô hình (ví dụ `http://vietnotion-llm`), do người vận
    /// hành cấu hình qua biến môi trường, không bao giờ lấy từ yêu cầu của người dùng.
    pub fn new(base: &str, model: &str) -> Result<Self, ProviderError> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(240))
            .no_proxy()
            .build()
            .map_err(|error| ProviderError::Failed(error.to_string()))?;
        Ok(Self {
            http,
            base: base.trim_end_matches('/').to_string(),
            model: model.to_string(),
            api_key: None,
        })
    }

    pub fn with_api_key(mut self, key: &str) -> Self {
        self.api_key = Some(key.trim().to_string()).filter(|key| !key.is_empty());
        self
    }

    fn url(&self, path: &str) -> String {
        // llama.cpp: `/v1/chat/completions`, `/health`. Dịch vụ ngoài có khoá: `/chat/completions`, `/models`.
        match (&self.api_key, path) {
            (None, "chat") => format!("{}/v1/chat/completions", self.base),
            (None, _) => format!("{}/health", self.base),
            (Some(_), "chat") => format!("{}/chat/completions", self.base),
            (Some(_), _) => format!("{}/models", self.base),
        }
    }

    fn authorize(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.api_key {
            Some(key) => request.bearer_auth(key),
            None => request,
        }
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    /// Máy mô hình đã nạp xong mô hình và trả lời được chưa. Không gửi văn bản nào; gọi tới cũng
    /// là cách đánh thức máy đang tắt (Azure bật lại khi có yêu cầu đầu tiên).
    pub async fn status(&self) -> Result<bool, ProviderError> {
        let response = self
            .authorize(self.http.get(self.url("status")))
            .timeout(Duration::from_secs(5))
            .send()
            .await
            .map_err(|error| ProviderError::Failed(error.to_string()))?;
        Ok(response.status().is_success())
    }
}

/// Lời dặn hệ thống và số chữ tối đa được sinh cho từng việc.
fn instructions(task: &Task) -> (String, u32) {
    let (text, limit) = match task {
        Task::Write => (
            "Bạn là trợ lý viết trong ứng dụng. Viết tiếp nội dung người dùng đưa, cùng giọng văn và ngôn ngữ, khoảng 2–4 câu. Chỉ trả về phần viết thêm, không lặp lại đoạn gốc, không giải thích.".to_string(),
            220,
        ),
        Task::Summarize => (
            "Bạn là trợ lý tóm tắt trong ứng dụng. Tóm tắt nội dung người dùng đưa bằng tiếng Việt thành 3–5 gạch đầu dòng ngắn, mỗi dòng bắt đầu bằng \"- \". Chỉ trả về phần tóm tắt.".to_string(),
            300,
        ),
        Task::Translate { target_language } => (
            format!("Bạn là người dịch trong ứng dụng. Dịch nội dung người dùng đưa sang {target_language}. Giữ nguyên số dòng và ký hiệu đầu dòng (#, -, 1., >). Chỉ trả về bản dịch."),
            700,
        ),
        Task::Answer => (
            "Bạn là trợ lý hỏi đáp tài liệu nội bộ của VietNotion. Dòng đầu là câu hỏi, sau đó là các nguồn đánh số [1], [2]… Chỉ dùng thông tin có trong các nguồn đó, không suy đoán thêm. Trả lời bằng tiếng Việt, ngắn gọn (tối đa 5 câu); ghi số nguồn ngay sau ý dùng nó, mỗi số một cặp ngoặc, ví dụ [1][3]. Nếu không nguồn nào trả lời trực tiếp câu hỏi, chỉ viết đúng một câu: \"Không tìm thấy trong tài liệu.\"".to_string(),
            350,
        ),
        Task::Grade => (
            "Bạn là giáo viên Ngữ văn THCS chấm phần Đọc hiểu trong ứng dụng ReadClue. Đầu vào gồm CÂU HỎI, RUBRIC (các ý cần có, đánh số 1, 2, …), TRẢ LỜI CỦA HỌC SINH và VĂN BẢN. Xét lần lượt từng ý của rubric: ý đạt khi bài làm nêu được ý đó, chấp nhận cách diễn đạt khác nếu đúng ý. Bài chỉ chép lại câu trong VĂN BẢN mà không trả lời điều câu hỏi yêu cầu thì ý không đạt, trừ khi câu hỏi yêu cầu tìm, ghi lại, chỉ ra từ ngữ. Bài phủ định hoặc nói ngược ý thì ý không đạt. Với ý đạt, \"trich\" phải là một cụm từ chép nguyên văn từ TRẢ LỜI CỦA HỌC SINH (không lấy từ văn bản, không sửa chữ, không thêm dấu); ý không đạt thì \"trich\" là chuỗi rỗng. Không cho điểm. Không viết lại đáp án hộ học sinh, không nhắc nội dung của ý còn thiếu; góp ý phải gợi mở (đặt câu hỏi, chỉ chỗ cần đọc lại). Nhận xét và gợi ý viết thẳng cho học sinh, gọi học sinh là \"em\", không nhắc lại tên hay các mã trong ngoặc vuông. Chỉ trả về đúng một đối tượng JSON, không thêm chữ nào khác: {\"y\": [{\"dat\": true hoặc false, \"trich\": \"cụm từ trong bài làm\"}, …] (đúng số phần tử và đúng thứ tự như RUBRIC), \"nhan_xet\": \"1–2 câu về điều đã làm được\", \"goi_y\": \"1–2 câu hỏi gợi mở cho ý còn thiếu, rỗng nếu đủ ý\"}".to_string(),
            700,
        ),
        // T25 (`draft-content`): đúng 5 câu theo thứ tự đề vào 10; máy chủ kiểm lại từng điều ở
        // đây (`drafting::validate_structure`) và thử lại một lần kèm danh sách chỗ còn thiếu.
        Task::DraftQuestions => (
            "Bạn soạn câu hỏi Đọc hiểu Ngữ văn THCS theo cấu trúc đề thi vào lớp 10 cho ứng dụng ReadClue. Đầu vào: dòng đầu ghi thể loại và lớp, sau đó là văn bản, mỗi câu có số thứ tự [0], [1]…; cuối có thể có mục \"LẦN TRƯỚC CÒN THIẾU HOẶC SAI\": khi đó sửa đúng các chỗ được nêu. \
Soạn đúng 5 câu, theo đúng thứ tự: câu 1 và câu 2 nhận biết, trắc nghiệm; câu 3 thông hiểu, trắc nghiệm; câu 4 thông hiểu, trả lời ngắn; câu 5 vận dụng, trả lời ngắn, đề bài ghi rõ \"viết đoạn văn 5–7 dòng\". \
Câu trắc nghiệm: đúng 4 lựa chọn, một đáp án; \"explanation\" nêu vì sao đáp án đúng, dựa vào văn bản; \"choice_explanations\" là mảng 4 phần tử theo thứ tự lựa chọn: null ở vị trí đáp án, mỗi phương án sai một câu giải thích vì sao sai, không chép lại nguyên văn phương án đúng. \
Câu trả lời ngắn: rubric 2–4 ý; mỗi ý có \"y\" (ý cần có), \"tu_khoa\" (các từ khoá thay thế nhau, khớp một là đạt ý), \"goi_y\" (câu hỏi gợi mở cho học sinh còn thiếu ý này; không được chứa từ khoá nào của chính ý đó, không nói ra đáp án) và \"trong_so\" (số dương, ý quan trọng hơn thì lớn hơn). \
Mỗi câu ghi \"evidence\" là các số thứ tự câu căn cứ, chỉ dùng số có trong văn bản. \
Chỉ trả về đúng một đối tượng JSON, không thêm chữ nào khác: {\"cau\": [5 phần tử]}, mỗi phần tử: {\"kind\": \"mcq\"|\"short\", \"skill\": \"nhan_biet\"|\"thong_hieu\"|\"van_dung\", \"prompt\": \"...\", \"choices\": [4 chuỗi] (chỉ với mcq), \"answer_index\": 0–3 (chỉ với mcq), \"choice_explanations\": [chuỗi hoặc null] (chỉ với mcq), \"rubric\": [{\"y\": \"...\", \"tu_khoa\": [\"...\"], \"goi_y\": \"...\", \"trong_so\": 1}] (chỉ với short), \"evidence\": [số câu], \"explanation\": \"...\"}".to_string(),
            4000,
        ),
        // add-exam-style (`draft-content --exam`): khung từng câu nằm trong lời nhắc vì mỗi kỳ thi một
        // khác; máy chủ kiểm lại bằng `exam_style::problems` và thử lại một lần.
        Task::DraftExam => (
            "Bạn là giáo viên Ngữ văn THCS ra đề kiểm tra phần Đọc hiểu cho ứng dụng ReadClue. Đầu vào: KHUNG ĐỀ (mỗi dòng một câu: số câu, mức, điểm, mã dạng được phép kèm tên dạng), rồi VĂN BẢN, mỗi câu hoặc dòng thơ có số thứ tự [0], [1]…; cuối có thể có mục \"LẦN TRƯỚC CÒN SAI\": khi đó sửa đúng các chỗ được nêu. \
Soạn đúng số câu và đúng thứ tự của khung. Tất cả là câu TỰ LUẬN: không trắc nghiệm, không cho lựa chọn A, B, C, D. Lời văn như đề thi thật: \"Xác định…\", \"Ghi lại…\", \"Chỉ ra và nêu tác dụng của…\", \"Em hiểu thế nào về…\", \"Nhận xét…\", \"Thông điệp nào… Vì sao?\". \
Câu nhận biết: trả lời được ngay từ văn bản hoặc kiến thức thể loại. Câu thông hiểu: trích nguyên văn dòng thơ, câu văn, hình ảnh cần hỏi trong ngoặc kép “…”; học sinh phải suy ra ý nghĩa, tác dụng, tâm trạng, không chép lại văn bản mà đủ điểm. Câu vận dụng: ghi rõ độ dài \"viết khoảng 5–7 dòng\", yêu cầu nêu suy nghĩ hoặc cảm xúc riêng có lí giải. \
Mỗi câu có rubric 1–4 ý; mỗi ý có \"y\" (ý cần có), \"tu_khoa\" (4–8 cách nói khác nhau của học sinh, khớp một là đạt ý), \"goi_y\" (câu hỏi gợi mở, không chứa từ khoá nào của ý đó, không nói ra đáp án), \"trong_so\" (số dương). Từ khoá của câu thông hiểu và vận dụng là lời diễn giải, không lấy nguyên văn trong văn bản, trừ ý yêu cầu chỉ ra từ ngữ. Khi đề hỏi hai, ba hay bốn từ ngữ, hình ảnh: dùng một ý có thêm \"so_can\" bằng số lượng đó và \"tu_khoa\" liệt kê hết các đáp án đúng, mỗi đáp án một phần tử ngắn. \
Mỗi câu ghi \"evidence\" là các số thứ tự câu căn cứ có trong văn bản. \
Chỉ trả về đúng một đối tượng JSON, không thêm chữ nào khác: {\"cau\": [{\"so\": 1, \"dang\": \"mã dạng\", \"prompt\": \"...\", \"rubric\": [{\"y\": \"...\", \"tu_khoa\": [\"...\"], \"goi_y\": \"...\", \"trong_so\": 1}], \"evidence\": [số câu], \"explanation\": \"...\"}]}".to_string(),
            6000,
        ),
        // T26-4: một câu hỏi gợi mở; máy chủ lọc lại (có `?`, ≤ 200 ký tự, không chứa từ khoá ý thiếu).
        Task::Hint => (
            "Bạn là giáo viên Ngữ văn THCS trong ứng dụng ReadClue, giúp học sinh tự sửa câu trả lời Đọc hiểu. Đầu vào gồm CÂU HỎI, Ý CẦN GỢI MỞ (điều bài làm còn thiếu), TỪ KHÔNG ĐƯỢC DÙNG, BẢN NHÁP của học sinh và VĂN BẢN. Viết đúng một câu hỏi gợi mở, ngắn (dưới 30 chữ), kết thúc bằng dấu chấm hỏi, hướng học sinh tới chỗ cần đọc lại hoặc điều cần nghĩ thêm. Không nêu đáp án, không dùng lại từ ngữ trong Ý CẦN GỢI MỞ, tuyệt đối không viết bất kỳ cụm nào trong TỪ KHÔNG ĐƯỢC DÙNG (kể cả khi chúng có trong văn bản; hãy chỉ vị trí, ví dụ \"câu thơ thứ ba\"), không khen chê, gọi học sinh là \"em\". Chỉ trả về câu hỏi đó.".to_string(),
            120,
        ),
    };
    (format!("{text}\n{KEEP_PLACEHOLDERS}"), limit)
}

/// Cắt văn bản đã che cho vừa giới hạn, ở ranh giới ký tự.
fn clip(text: &str) -> &str {
    match text.char_indices().nth(MAX_INPUT_CHARS) {
        Some((at, _)) => &text[..at],
        None => text,
    }
}

/// Việc cần mô hình trả đúng một đối tượng JSON: bật chế độ JSON của cổng chuẩn OpenAI
/// (`response_format`), để Gemini không bọc JSON trong chữ thừa hay rào ```json.
fn wants_json(task: &Task) -> bool {
    matches!(task, Task::Grade | Task::DraftQuestions | Task::DraftExam)
}

/// Thân yêu cầu `/chat/completions` cho một lời nhắc đã che.
fn request_body(model: &str, task: &Task, masked: &str, json_mode: bool) -> Value {
    let (system, limit) = instructions(task);
    let mut body = json!({
        "model": model,
        "stream": false,
        "temperature": 0.3,
        "max_tokens": limit,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": clip(masked)},
        ],
    });
    if json_mode {
        body["response_format"] = json!({"type": "json_object"});
    }
    body
}

/// Đổi mã lỗi HTTP của dịch vụ mô hình thành lỗi phân biệt được: 429 (hết hạn mức theo phút) và
/// 503 (quá tải, Gemini hay trả khi đông) là lỗi tạm; mã khác là mô hình lỗi. Không chép thân
/// phản hồi vào lỗi, để lời báo không mang theo gì ngoài mã.
fn status_error(status: u16) -> ProviderError {
    match status {
        429 | 503 => ProviderError::Overloaded { status },
        _ => ProviderError::Failed(format!("mô hình trả mã {status}")),
    }
}

/// Văn bản trả lời trong phản hồi chuẩn OpenAI. Trường thừa (như `extra_content` của Gemini) bị
/// bỏ qua.
fn reply_text(body: &Value) -> Result<&str, ProviderError> {
    body.pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .ok_or_else(|| ProviderError::Failed("phản hồi của mô hình không có nội dung".into()))
}

impl LocalModelProvider {
    /// Lời gọi sinh chữ, nơi duy nhất gửi văn bản (đã che) ra ngoài.
    async fn post_chat(&self, body: &Value) -> Result<reqwest::Response, ProviderError> {
        self.authorize(self.http.post(self.url("chat")))
            .json(body)
            .send()
            .await
            .map_err(|error| {
                ProviderError::Failed(if error.is_connect() || error.is_timeout() {
                    "mô hình đang khởi động hoặc quá tải, thử lại sau khoảng một phút".to_string()
                } else {
                    "không gửi được yêu cầu tới mô hình".to_string()
                })
            })
    }
}

#[async_trait]
impl ModelProvider for LocalModelProvider {
    async fn complete(&self, prompt: SealedPrompt) -> Result<ModelReply, ProviderError> {
        let json_mode = wants_json(prompt.task());
        let mut body = request_body(&self.model, prompt.task(), prompt.masked_text(), json_mode);
        let mut response = self.post_chat(&body).await?;
        // Máy chủ chuẩn OpenAI không nhận `response_format` (như llama.cpp bản cũ) trả 400: gửi lại
        // đúng một lần không có trường đó. Bộ đọc JSON ở nơi gọi vẫn tìm đối tượng đầu tiên.
        if json_mode && response.status() == reqwest::StatusCode::BAD_REQUEST {
            if let Some(fields) = body.as_object_mut() {
                fields.remove("response_format");
            }
            response = self.post_chat(&body).await?;
        }
        let status = response.status();
        if !status.is_success() {
            return Err(status_error(status.as_u16()));
        }
        let body: Value = response
            .json()
            .await
            .map_err(|_| ProviderError::Failed("phản hồi của mô hình không đọc được".into()))?;
        Ok(ModelReply::new(reply_text(&body)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moi_viec_deu_dan_giu_cho_giu_dinh_danh() {
        for task in [Task::Write, Task::Summarize, Task::Translate { target_language: "tiếng Anh".into() }, Task::Answer, Task::Grade, Task::DraftQuestions, Task::DraftExam, Task::Hint] {
            let (system, limit) = instructions(&task);
            assert!(system.contains("[HO_TEN_1]"), "{task:?}");
            assert!(limit > 0);
        }
        assert!(instructions(&Task::Translate { target_language: "tiếng Anh".into() }).0.contains("tiếng Anh"));
    }

    #[test]
    fn loi_dan_cham_theo_tung_y_khong_cho_diem() {
        let (system, limit) = instructions(&Task::Grade);
        assert!(system.contains("{\"y\": [{\"dat\""), "khuôn JSON từng ý");
        assert!(!system.contains("\"diem\""), "không còn xin mô hình tự cho điểm");
        assert!(system.contains("gọi học sinh là \"em\""));
        assert_eq!(limit, 700);
    }

    #[test]
    fn loi_dan_soan_cau_neu_du_cau_truc_de() {
        let (system, limit) = instructions(&Task::DraftQuestions);
        for must in ["đúng 5 câu", "câu 4 thông hiểu, trả lời ngắn", "5–7 dòng", "choice_explanations", "trong_so", "không được chứa từ khoá", "{\"cau\":"] {
            assert!(system.contains(must), "lời dặn thiếu {must}");
        }
        assert!(limit >= 3000, "5 câu kèm giải thích và rubric cần đủ chỗ sinh");
    }

    #[test]
    fn loi_dan_soan_de_chi_tu_luan() {
        let (system, limit) = instructions(&Task::DraftExam);
        for must in ["KHUNG ĐỀ", "TỰ LUẬN: không trắc nghiệm", "5–7 dòng", "so_can", "không chứa từ khoá", "{\"cau\":"] {
            assert!(system.contains(must), "lời dặn thiếu {must}");
        }
        assert!(limit >= 5000, "7 câu kèm rubric cần đủ chỗ sinh");
    }

    #[test]
    fn che_do_json_chi_cho_cham_va_soan_cau() {
        for task in [Task::Grade, Task::DraftQuestions, Task::DraftExam] {
            let body = request_body("gemini-3.1-flash-lite", &task, "[SDT_1]", true);
            assert_eq!(body["response_format"], json!({"type": "json_object"}), "{task:?}");
            assert_eq!(body["messages"][1]["content"], "[SDT_1]");
            assert!(wants_json(&task));
        }
        for task in [Task::Write, Task::Summarize, Task::Answer] {
            assert!(!wants_json(&task), "{task:?}");
            assert!(request_body("m", &task, "x", false).as_object().unwrap().keys().all(|k| k != "response_format"));
        }
        assert_eq!(request_body("m", &Task::Grade, "x", true)["max_tokens"], 700);
    }

    #[test]
    fn ma_429_va_503_la_loi_tam() {
        for status in [429, 503] {
            assert!(status_error(status).is_temporary(), "{status}");
        }
        for status in [400, 401, 404, 500] {
            let error = status_error(status);
            assert!(!error.is_temporary(), "{status}");
            assert!(error.to_string().contains(&status.to_string()));
        }
    }

    #[test]
    fn doc_phan_hoi_gemini_bo_qua_truong_thua() {
        let gemini = json!({
            "choices": [{"index": 0, "finish_reason": "stop",
                         "message": {"role": "assistant", "content": " {\"y\": []} ",
                                     "extra_content": {"google": {"thought_signature": "abc"}}}}],
            "usage": {"prompt_tokens": 10, "completion_tokens": 5},
        });
        assert_eq!(reply_text(&gemini).unwrap(), "{\"y\": []}");
        for empty in [json!({"choices": []}), json!({"choices": [{"message": {"content": null}}]}), json!({"choices": [{"message": {"content": "  "}}]})] {
            assert!(reply_text(&empty).is_err(), "{empty}");
        }
    }

    #[test]
    fn cat_dau_vao_o_ranh_gioi_ky_tu() {
        let long = "ệ".repeat(MAX_INPUT_CHARS + 10);
        assert_eq!(clip(&long).chars().count(), MAX_INPUT_CHARS);
        assert_eq!(clip("ngắn"), "ngắn");
    }
}
