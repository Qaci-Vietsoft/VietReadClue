# Design

## Context

- `grading.rs` có `rule_grade` (khớp dãy âm tiết đã bỏ dấu), `hints_for_missing`, `parse_model_grade` đọc `{"diem","nhan_xet","goi_y"}`. `routes/practice.rs::grade_short` lấy `max(diem mô hình, điểm từ khoá)`. Khi chấm bằng mô hình, kết quả không cho biết ý nào đạt.
- `llm-gateway` là đường gọi mô hình duy nhất (`SealedPrompt`, `tests/no_bypass.rs`). `LocalModelProvider::with_api_key` đã gọi được cổng chuẩn OpenAI của Gemini (`https://generativelanguage.googleapis.com/v1beta/openai`). Lời nhắc bị cắt ở 6.000 ký tự (`MAX_INPUT_CHARS`), tính từ đầu.
- `AppState::model_slots` là semaphore 4 chỗ, dùng `try_acquire` nên bận thì chấm từ khoá.
- `submission_answers` chỉ lưu `score`, `feedback`, `graded_by`. Bảng chấm của giáo viên (T33) và báo cáo phụ huynh (T30) cần biết từng ý.
- Ràng buộc: học sinh tự luyện không để lại dữ liệu trên máy chủ; so khớp tiếng Việt đúng cả khi gõ không dấu; không đưa đáp án mẫu cho trả lời ngắn.

## Goals / Non-Goals

**Goals:**
- Chốt hình dạng dữ liệu `cham_y` để T24, T26, T31, T33 dùng chung mà không phải đợi mã của T23.
- Giữ đường chấm từ khoá là đường dự phòng luôn chạy được, trả cùng hình dạng dữ liệu.
- Bật Gemini chỉ bằng cấu hình, có trần chi phí.

**Non-Goals:**
- Gợi ý 3 bậc, vòng sửa, hoãn hiện đáp án: T26.
- Bộ đo chất lượng và lệnh `eval-grading`: T24. Change này chỉ cung cấp hàm chấm để T24 gọi.
- Giáo viên sửa phán định từng ý: T33. Change này chỉ lưu phán định của máy để T33 đọc.
- Chấm phần Viết (P2).

## Decisions

### D1. Hình dạng dữ liệu dùng chung (hợp đồng cho T24, T26, T31, T33)

**Mô hình trả về** (lời dặn `Task::Grade`, bật `response_format: {"type": "json_object"}`):

```json
{"y": [{"dat": true, "trich": "cụm từ trong bài làm"}, {"dat": false, "trich": ""}],
 "nhan_xet": "1–2 câu về điều đã làm được",
 "goi_y": "1–2 câu hỏi gợi mở cho ý còn thiếu"}
```

`y` theo đúng thứ tự rubric và có đúng số phần tử như rubric. Trường thừa, kể cả `diem`, bị bỏ qua. Sai số phần tử hoặc không đọc được JSON thì coi như lỗi định dạng và chấm từ khoá.

**API trả cho học sinh**: `POST /api/passages/:id/grade` → `{score, results: [GradedAnswer]}`. `GradedAnswer` giữ mọi trường cũ và thêm hai trường:

```jsonc
{
  "question_id": "uuid", "kind": "short", "skill": "thong_hieu",
  "score": 0.5,                 // = cham_y.diem với câu trả lời ngắn
  "correct": false,             // score >= 0.6 (PASS)
  "feedback": ["..."],          // giữ cho web cũ: [nhan_xet, goi_y] đã lọc, rồi câu về căn cứ
  "evidence_ok": true, "expected_evidence": [2],
  "explanation": null, "correct_index": null,
  "graded_by": "model",         // giữ cho web cũ, luôn bằng cham_y.cach_cham
  "choice_explanation": null,   // MỚI, chỉ trắc nghiệm: giải thích của phương án đã chọn khi sai
  "cham_y": {                   // MỚI, chỉ trả lời ngắn; trắc nghiệm là null
    "y": [
      {"i": 0, "goi_y": "Cảnh trong bài thuộc mùa nào?", "dat": true,  "trich": "mua thu"},
      {"i": 1, "goi_y": "Âm thanh trong bài thế nào?",   "dat": false, "trich": ""}
    ],
    "diem": 0.5,                // tổng trọng số ý đạt / tổng trọng số, 0–1
    "nhan_xet": "Em đã nêu đúng thời điểm.",
    "goi_y": "Em thử đọc lại hai dòng cuối: tiếng động nào còn lại?",
    "cach_cham": "model",       // "rule" | "model"
    "du_phong": null            // null | "het_tran_ngay" | "qua_nhanh" | "ban" | "loi_mo_hinh"
  }
}
```

- `i` là vị trí ý trong rubric lúc chấm. Học sinh **không** nhận `y` (nội dung ý), `tu_khoa` hay `trong_so`.
- `trich` là đoạn nguyên văn trong bài làm, rỗng khi `dat = false`.
- `du_phong` khác `null` chỉ khi AI chấm đang bật mà phải chấm từ khoá. Chưa cấu hình mô hình hoặc `READCLUE_AI_GRADING` tắt thì `cach_cham = "rule"`, `du_phong = null`.
- Câu bỏ trống: mọi ý `dat = false`, `cach_cham = "rule"`, không gọi mô hình.

**Lưu cho bài giao** (`submission_answers.items jsonb`, chỉ học sinh trong lớp): cùng hình dạng, mỗi ý có thêm `y` và `trong_so` chụp lại lúc chấm, để T33 hiện đúng ý kể cả khi rubric bị sửa sau đó:

```json
{"y": [{"i": 0, "y": "Mùa thu", "trong_so": 1, "dat": true, "trich": "mua thu"}],
 "diem": 0.5, "nhan_xet": "...", "goi_y": "...", "cach_cham": "model", "du_phong": null,
 "rubric_sha": "a1b2c3d4"}
```

`rubric_sha` là 8 ký tự hex đầu của SHA-256 trên JSON chuẩn của rubric. T24 dùng cùng hàm băm để chốt nhãn theo rubric.

**Kiểu trong Rust** (`grading.rs`, công khai để `eval-grading` của T24 gọi):

```rust
pub struct ItemVerdict { pub i: usize, pub dat: bool, pub trich: String }
pub enum GradedBy { Rule, Model }
pub enum Fallback { DailyCap, TooFast, Busy, ModelError }
pub struct ItemGrade { pub items: Vec<ItemVerdict>, pub diem: f32, pub nhan_xet: String,
                       pub goi_y: String, pub cach_cham: GradedBy, pub du_phong: Option<Fallback> }
pub fn rule_items(answer: &str, rubric: &[RubricPoint]) -> ItemGrade;
pub fn merge_model(answer: &str, rubric: &[RubricPoint], reply: &str) -> Option<ItemGrade>; // None = sai định dạng
pub fn rubric_sha(rubric: &[RubricPoint]) -> String;
```

Phương án đã cân nhắc: (a) thêm trường phẳng vào `GradedAnswer`. Cách này trộn khoá tiếng Anh và tiếng Việt, và T31/T33 phải chép nhiều trường lẻ. (b) Bỏ `graded_by` và `feedback`. Cách này phá web cũ trong lúc T26 chưa xong. Chọn đối tượng lồng `cham_y` và giữ trường cũ.

### D2. Gộp phán định mô hình với từ khoá theo từng ý

> Sửa ngày 26/12/2026 (change `add-exam-style`): khi mô hình đã chấm thì theo mô hình. Từ khoá chỉ xác nhận ý mô hình báo đạt nhưng trích sai, đếm các ý có `so_can`, và chấm thay khi mô hình lỗi hoặc tắt. Lý do: với bài tự luận, quy tắc cũ cho điểm cả câu nói ngược ý hoặc chép từ khoá. Đoạn dưới là quyết định ban đầu, giữ để tra cứu.

Ý đạt nếu (mô hình báo `dat` và `trich` hợp lệ) **hoặc** khớp từ khoá. Khi chỉ khớp từ khoá thì `trich` là đoạn khớp từ khoá. Cách này giữ bảo đảm cũ "điểm không thấp hơn điểm từ khoá" mà không lấy điểm mô hình tự cho. Phương án chỉ tin mô hình bị loại: mô hình chặt hơn giáo viên với diễn đạt ngắn thì học sinh mất điểm ý đã có từ khoá do giáo viên soạn. T24 đo đúng hàm gộp này, tức là đúng kết quả học sinh nhận.

### D3. Kiểm `trich` bằng dãy âm tiết đã bỏ dấu, trả về nguyên văn

Tách bài làm thành âm tiết kèm vị trí byte trong chuỗi gốc NFC. Tách `trich` thành âm tiết đã bỏ dấu và tìm cửa sổ liền nhau khớp trong bài làm. Khớp thì `trich` trả về là lát cắt gốc từ âm tiết đầu tới âm tiết cuối. Không khớp thì ý không đạt, trừ khi khớp từ khoá. Kiểm sau bước khôi phục chỗ giữ định danh của gateway, nên `[SDT_1]` đã trở lại số gốc trước khi so. Dùng chung bộ tách âm tiết với `rule_grade` (`text::syllables`), thêm biến thể giữ vị trí. Không khớp chuỗi thô vì mô hình hay thêm dấu cho bài gõ không dấu.

### D4. Lọc góp ý của mô hình

`nhan_xet`/`goi_y` chứa trọn dãy âm tiết của một từ khoá thuộc ý **còn thiếu** thì bị thay bằng `goi_y` soạn sẵn của ý thiếu đầu tiên. Nhận xét nhắc từ khoá của ý đã đạt vẫn được giữ, vì đó là lời của chính học sinh. Câu trả lời đủ ý thì `goi_y` rỗng.

### D5. Thứ tự lời nhắc và giới hạn độ dài

Lời nhắc mới đặt CÂU HỎI → RUBRIC (đánh số, chỉ `y`) → TRẢ LỜI → VĂN BẢN, để khi cắt ở `MAX_INPUT_CHARS` chỉ mất đuôi văn bản chứ không mất bài làm. `max_tokens` của `Task::Grade` tăng từ 300 lên 700 cho JSON từng ý. Mỗi lời chấm dùng thời hạn riêng 20 giây (`tokio::time::timeout` quanh `gateway.send`), ngắn hơn 60 giây của gateway, để học sinh không phải chờ.

### D6. Lưu tạm trong bộ nhớ (`grade_cache.rs`)

Khoá: SHA-256 của `question_id`, `rubric_sha`, băm lời nhắc câu hỏi, tên mô hình và bài làm sau NFC, gộp khoảng trắng, cắt đầu cuối. Giá trị: `ItemGrade` của đường mô hình. Chỉ lưu kết quả `cach_cham = model`, không lưu kết quả dự phòng. LRU 5.000 mục, hạn 24 giờ, trong một `Mutex<LruMap>` (viết tay bằng `HashMap` + `VecDeque` để khỏi thêm phụ thuộc). Phương án bảng Postgres bị loại: bảng đó sẽ ghi bền `trich`, tức là chữ của học sinh tự luyện, trái `platform/access-control`. Mất bộ nhớ tạm khi khởi động lại là chấp nhận được.

### D7. Trần chi phí (`model_budget.rs`)

- **Trần ngày:** bảng `llm_usage(day date PRIMARY KEY, calls integer)`. Trước mỗi lời gọi thật, chạy `INSERT … ON CONFLICT (day) DO UPDATE SET calls = llm_usage.calls + 1 WHERE llm_usage.calls < $cap RETURNING calls`. Không có hàng trả về nghĩa là đã hết trần. `day` tính theo `Asia/Ho_Chi_Minh` (UTC+7 cố định, không có giờ mùa hè). Dùng Postgres vì Azure Container Apps có thể chạy nhiều bản. Đếm trong bộ nhớ của từng bản sẽ vượt trần.
- **Theo người gửi:** cửa sổ trượt 60 giây trong bộ nhớ, khoá là `member:<băm thẻ>` hoặc `ip:<địa chỉ>`. IP lấy bằng một hàm duy nhất `client_ip(&parts)`: khi máy chủ có `READCLUE_PROXY_SECRET` (T28) và header `x-readclue-proxy` khớp khoá đó (so băm, hằng thời gian) thì lấy `x-readclue-client-ip` (hàm Pages điền từ `CF-Connecting-IP`). Mọi trường hợp khác (không đặt biến, thiếu hoặc sai khoá, header IP không phân tích được) thì lấy địa chỉ kết nối (`into_make_service_with_connect_info`), nên chạy ở máy cá nhân không cần proxy. Nếu T28 merge trước và đã đặt IP đã kiểm vào phần mở rộng của yêu cầu, `client_ip` đọc phần mở rộng đó thay vì tự kiểm lại, để chỉ có một chỗ tin header. Bản đồ được dọn mục cũ mỗi phút. Không ghi IP ra nhật ký.
- **Thứ tự kiểm:** công tắc AI → bộ nhớ tạm → giới hạn người gửi → semaphore → trần ngày → gọi. Lấy từ bộ nhớ tạm thì không tốn lượt.
- **Cấu hình:** `READCLUE_LLM_DAILY_CAP` (mặc định 1.000; `0` = không gọi), `READCLUE_LLM_PER_MIN` (mặc định 20), `READCLUE_LLM_CONCURRENCY` (mặc định 4, thay hằng số hiện tại).
- Trần dùng chung cho mọi `Task` (chấm, gợi ý T26, soạn nháp của người duyệt và của GV ở T32). Giới hạn người gửi chỉ áp cho đường học sinh gọi.
- **Lỗi phân biệt được (cho T32 và mọi việc không có đường dự phòng):** mọi lời gọi mô hình của `readclue-server` đi qua một hàm `model_budget::call(state, task, prompt, sender) -> Result<Completion, ModelCallError>` với `ModelCallError = Disabled | NotConfigured | DailyCap | TooFast | Busy | Model(GatewayError)`. Đường chấm và gợi ý đổi lỗi thành `du_phong` (`DailyCap → "het_tran_ngay"`, `TooFast → "qua_nhanh"`, `Busy → "ban"`, `Model → "loi_mo_hinh"`). Đường không có dự phòng đổi thành HTTP: `DailyCap` → 429 `het_tran_ngay`, `TooFast` → 429 `qua_nhanh`, `Model` → 502 `loi_mo_hinh`, `NotConfigured`/`Disabled` → 503. `ApiError` thêm trường tuỳ chọn `code`, thân lỗi là `{"error": "<câu tiếng Việt>", "code": "het_tran_ngay"}`. T23 chuyển `routes/review.rs::draft_questions` sang hàm này. T32 dùng lại hàm này cho soạn câu hỏi từ văn bản của GV.

### D8. Công tắc `READCLUE_AI_GRADING`

Giá trị `on`/`off`, mặc định `off`. Chỉ `on` mới chấm bằng mô hình cho học sinh. Soạn nháp của người duyệt không phụ thuộc công tắc này. Khởi động thì ghi nhật ký trạng thái công tắc và tên mô hình. T24 quy định chỉ bật sau khi `eval-grading` đạt ngưỡng trên đúng `READCLUE_LLM_MODEL` đang chạy. Phương án để máy chủ tự đọc báo cáo đo bị loại vì phức tạp mà không chặn được người vận hành cố tình bật.

### D9. Giải thích phương án sai

- Cột `questions.choice_explanations jsonb NULL`: mảng cùng độ dài `choices`, mỗi phần tử là chuỗi hoặc `null`; phần tử ở vị trí đáp án bị bỏ qua.
- Seed JSON: khoá tuỳ chọn `"choice_explanations": [null, "…", "…", "…"]`. `content::check` từ chối khi độ dài khác `choices` hoặc khi một giải thích chứa trọn dãy âm tiết đã bỏ dấu của phương án đúng. Lỗi nêu `slug`, số câu và chữ cái phương án. `routes/review.rs::update_question` dùng cùng hàm kiểm, trả 400. `QuestionRow::public()` **không** chứa trường này.
- `GradedAnswer.choice_explanation` chỉ có khi chọn sai và phương án đó có giải thích.
- Lời dặn `Task::DraftQuestions` thêm `choice_explanations`. T25 sinh trường này trong `draft-content`.

### D10. Migration `0002_rubric_item_grading.sql`

```sql
ALTER TABLE questions ADD COLUMN choice_explanations jsonb;
ALTER TABLE submission_answers ADD COLUMN items jsonb;   -- D1, chỉ câu trả lời ngắn
CREATE TABLE llm_usage (day date PRIMARY KEY, calls integer NOT NULL DEFAULT 0);
```

Chỉ thêm cột cho phép NULL, không đổi dữ liệu cũ. Bài làm cũ có `items = NULL`, T33 hiện như "chưa có chấm từng ý". `items` nằm trong `submission_answers` nên bị xoá theo khi GV xoá học sinh (chuỗi `ON DELETE CASCADE` sẵn có từ `class_members` → `submissions` → `submission_answers`). `llm_usage` chỉ có ngày và số đếm, không tham chiếu học sinh hay bài làm.

### D11. Ranh giới với change khác trong `platform/model-gateway`

- T23 chỉ sửa requirement "Mô hình là tuỳ chọn và có giới hạn tải" và thêm ba requirement mới. T23 **không** sửa requirement "Mọi văn bản gửi mô hình qua lớp che định danh".
- T27 (`add-teacher-accounts`) sẽ MODIFIED requirement đó để thêm đúng một ngoại lệ: đường tải khoá công khai của nhà cung cấp đăng nhập (Google), không mang dữ liệu người dùng. T27 cũng cập nhật `no_bypass.rs` theo cùng ngoại lệ. Vì hai change sửa hai requirement khác nhau của cùng capability, archive theo thứ tự nào cũng được. Người archive sau cần chạy `openspec validate --strict` trên spec chính để kiểm lại.
- Hàm `model_budget::call` và các mã lỗi ở D7 là giao diện cho T26 (gợi ý) và T32 (soạn câu hỏi từ văn bản của GV).

## Risks / Trade-offs

- [Gemini chấm tiếng Việt chưa đạt ngưỡng A5] → công tắc mặc định tắt; học sinh vẫn có chấm từ khoá cùng hình dạng `cham_y`; thử mô hình khác chỉ bằng `READCLUE_LLM_*`.
- [Trích dẫn quá ngắn ("là", "và") vẫn là chuỗi con hợp lệ] → T24 có nhóm "chép nguyên văn" và "lạc đề" để bắt trường hợp này. Nếu độ khớp thấp vì lỗi này thì thêm điều kiện độ dài tối thiểu, chỉ sửa `merge_model`.
- [Gộp với từ khoá giữ lỗi khớp phủ định ("không yên tĩnh" khớp "yên tĩnh")] → đây là hành vi đang có. T24 đo cả hai đường (`--chi-tu-khoa`) để thấy chênh lệch. T33 cho giáo viên sửa.
- [Giới hạn theo IP chặn nhầm cả lớp dùng chung mạng] → học sinh trong lớp tính theo thẻ. Người tự luyện chung IP chỉ bị chuyển sang chấm từ khoá, không bị chặn.
- [Bộ nhớ tạm làm kết quả cũ sống tiếp sau khi đổi lời dặn mô hình] → khoá có tên mô hình. Khi đổi lời dặn thì khởi động lại máy chủ, vì bộ nhớ tạm không bền.
- [Chế độ JSON không được mọi máy chủ chuẩn OpenAI hỗ trợ] → `parse` vẫn tìm đối tượng JSON đầu tiên như hiện nay. Nếu máy chủ trả 400 vì `response_format` thì gửi lại một lần không có trường này.
- [Đổi hợp đồng `Task::Grade` làm hỏng `fake.rs` và test cũ] → sửa `DeterministicFakeProvider` trả JSON từng ý dựa trên số ý đếm được trong lời nhắc. Test `no_bypass.rs` không đổi.

## Migration Plan

1. Merge migration `0002` (chỉ thêm cột/bảng). Máy chủ cũ vẫn chạy với lược đồ mới.
2. Triển khai mã mới với `READCLUE_AI_GRADING=off`: mọi câu trả lời ngắn có `cham_y` từ đường từ khoá.
3. Đặt `READCLUE_LLM_URL/MODEL/API_KEY` cho Gemini, chạy `eval-grading` (T24). Đạt ngưỡng thì đặt `READCLUE_AI_GRADING=on`.
4. Quay lui: đặt `READCLUE_AI_GRADING=off`, không cần đổi mã hay dữ liệu.

## Open Questions

- Tên mô hình Gemini cụ thể chốt khi chạy T24, ví dụ một bản Flash để giữ chi phí. Đây chỉ là giá trị `READCLUE_LLM_MODEL`.
- Giá trị mặc định của trần ngày (1.000) và giới hạn mỗi phút (20) chỉnh lại sau khi biết giá Gemini và quy mô thử nghiệm 20 học sinh.
