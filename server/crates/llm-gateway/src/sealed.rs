//! Hai kiểu niêm phong làm nên bảo đảm cốt lõi của gateway.
//!
//! [`SealedPrompt`] là **kiểu duy nhất** mà một nhà cung cấp mô hình nhận được, và nó chỉ
//! có thể được tạo bởi [`crate::gateway`] sau khi lớp che định danh chạy xong. Hàm tạo
//! `seal` là `pub(crate)` nên bên ngoài crate này không có cách nào dựng một
//! `SealedPrompt`; nghĩa là **không có cách nào gọi mô hình mà không qua gateway**, và đó
//! là điều trình biên dịch bảo đảm chứ không phải quy ước.
//!
//! Ngược lại, [`ModelReply`] do nhà cung cấp tạo ra nhưng chỉ gateway đọc được phần văn
//! bản, nên đầu ra buộc phải đi qua bước khôi phục chỗ giữ trước khi tới người dùng.

/// Việc cần mô hình làm trên vùng văn bản đã che.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Task {
    /// Viết tiếp phần được chọn.
    Write,
    /// Tóm tắt phần được chọn.
    Summarize,
    /// Dịch phần được chọn sang `target_language`, giữ nguyên cấu trúc khối.
    Translate { target_language: String },
    /// Trả lời câu hỏi chỉ dựa trên các nguồn đi kèm, ghi số nguồn đã dùng.
    ///
    /// Cố ý không mang câu hỏi trong biến thể: câu hỏi của người dùng cũng có thể chứa định
    /// danh, nên nó nằm **trong** văn bản bị che (dòng đầu `Câu hỏi: …`), không đi vòng qua lớp
    /// che bằng một trường riêng.
    Answer,
    /// Chấm câu trả lời ngắn của học sinh theo từng ý rubric (ReadClue). Văn bản gồm câu hỏi,
    /// rubric, câu trả lời và đoạn đọc; mô hình trả JSON
    /// `{"y": [{"dat": bool, "trich": "..."}], "nhan_xet": "...", "goi_y": "..."}`.
    Grade,
    /// Soạn nháp câu hỏi đọc hiểu theo khung 3 mức cho một văn bản (ReadClue). Kết quả luôn là
    /// bản nháp, giáo viên duyệt rồi mới vào kho.
    DraftQuestions,
    /// Soạn nháp cả đề Đọc hiểu tự luận theo khung của đề thật (ReadClue `draft-content --exam`).
    /// Văn bản gồm khung từng câu (mức, điểm, dạng) và văn bản đọc đã đánh số câu; mô hình trả JSON
    /// `{"cau": [...]}`. Kết quả luôn là bản nháp.
    DraftExam,
    /// Gợi ý bậc 2 cho câu trả lời ngắn còn thiếu ý (ReadClue). Văn bản gồm câu hỏi, ý cần gợi mở,
    /// bản nháp của học sinh và văn bản; mô hình trả đúng một câu hỏi gợi mở, không nêu đáp án.
    Hint,
    /// Trả lời câu hỏi của học sinh về bài đang đọc (ReadClue, hỏi cô 1-1). Mô hình trả JSON
    /// `{"loai": "...", "loi": "...", "trich": "..."}`; máy chủ kiểm trích dẫn rồi mới cho học sinh thấy.
    Tutor,
    /// Buổi học: em nói thử cách em hiểu, cô nghe rồi chọn đi tiếp, gợi thêm hay giảng.
    TutorListen,
    /// Giải thích lại một câu hỏi đã chốt theo cách khác những cách đã có (ReadClue, kho lời giải). Đầu vào chỉ có văn
    /// bản, câu hỏi và đáp án đã duyệt, không có chữ nào của học sinh. Mô hình trả JSON `{"loi": ["...", "..."]}`.
    Explain,
}

impl Task {
    /// Nhãn ngắn, ổn định, dùng khi ghi nhật ký (không bao giờ kèm văn bản).
    pub fn label(&self) -> &'static str {
        match self {
            Task::Write => "write",
            Task::Summarize => "summarize",
            Task::Translate { .. } => "translate",
            Task::Answer => "answer",
            Task::Grade => "grade",
            Task::DraftQuestions => "draft_questions",
            Task::DraftExam => "draft_exam",
            Task::Hint => "hint",
            Task::Tutor => "tutor",
            Task::TutorListen => "tutor_listen",
            Task::Explain => "explain",
        }
    }
}

/// Lời nhắc đã được niêm phong: văn bản bên trong chắc chắn đã đi qua lớp che định danh.
///
/// Không có hàm tạo công khai. Chỉ [`crate::gateway::Gateway::send`] tạo được giá trị
/// này, và chỉ sau khi `PiiShield::mask` trả về thành công.
#[derive(Debug)]
pub struct SealedPrompt {
    masked: String,
    task: Task,
}

impl SealedPrompt {
    /// Niêm phong một lời nhắc **đã che**. Chỉ gateway gọi được hàm này.
    pub(crate) fn seal(masked: String, task: Task) -> Self {
        Self { masked, task }
    }

    /// Văn bản đã che mà nhà cung cấp được phép đọc và gửi tới mô hình.
    pub fn masked_text(&self) -> &str {
        &self.masked
    }

    /// Việc cần mô hình làm.
    pub fn task(&self) -> &Task {
        &self.task
    }
}

/// Câu trả lời của mô hình, vẫn còn ở dạng đã che.
///
/// Nhà cung cấp dựng được giá trị này, nhưng không đọc lại được phần văn bản: chỉ gateway
/// mở ra, ngay trước bước khôi phục chỗ giữ.
#[derive(Debug)]
pub struct ModelReply {
    masked: String,
}

impl ModelReply {
    /// Nhà cung cấp trả lời bằng văn bản vẫn còn chỗ giữ.
    pub fn new(masked: impl Into<String>) -> Self {
        Self {
            masked: masked.into(),
        }
    }

    pub(crate) fn into_masked_text(self) -> String {
        self.masked
    }
}
