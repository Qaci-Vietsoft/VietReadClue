# Design

## Context

- Tệp ngữ liệu `content/seed/*.json` (kiểu `SeedPassage` trong `content.rs`) ghi căn cứ bằng trích dẫn; `content::check` kiểm giấy phép, đáp án, rubric, neo căn cứ; `content::upsert` xoá câu `origin = 'seed'` rồi chèn lại, `--approve-demo` đánh dấu duyệt bằng `demo-seed`.
- `text.rs::features` dùng `common_syllables.txt` (317 âm tiết) và hệ số đoán tay; mức lưu ở `passages.level`, đặc trưng ở `passages.features` (jsonb).
- `Task::DraftQuestions` đã có lời nhắc trong `llm-gateway/src/local_model.rs`; đường `/api/review/passages/:id/draft-questions` (review.rs) dùng cùng lời nhắc và `parse_drafts`.
- `questions.id` là uuid, nhận được giá trị do bên ngoài cấp; không có cột đánh dấu câu "đến từ tệp".
- Ràng buộc: không migration; repo công khai nên không commit văn bản còn bản quyền (kể cả văn bản ViMMRC lấy từ SGK); mọi lời gọi mô hình qua gateway.

## Goals / Non-Goals

**Goals:**
- Một vòng khép kín tệp văn bản → `draft-content` → nạp nháp → duyệt trên `/duyet` → xuất về `content/seed/` → nạp lại ở bất kỳ cơ sở dữ liệu nào (máy dev, Neon của T28) với đúng trạng thái duyệt.
- Mô hình độ khó tái lập được và kiểm được trong CI mà không cần kho gốc.
- Số liệu tiến độ 60 bài/300 câu và độ phủ xếp mức in ra bằng một lệnh.

**Non-Goals:**
- Không đổi màn duyệt `/duyet` (thuộc T32 `content/question-review`); câu nháp hiện ở đó như câu AI soạn hiện nay. Sửa giải thích từng phương án trên màn duyệt là việc của T23/T32.
- Không soạn đề thi thử (T31 mở rộng `draft-content` bằng mẫu đề).
- Không đo chất lượng câu AI soạn bằng bộ đo riêng; tỉ lệ duyệt nguyên/sửa/loại do T29 đo.

## Decisions

### 1. Định dạng tệp: mở rộng `SeedPassage`, tương thích ngược
Thêm trường tuỳ chọn (serde default) để 9 tệp cũ vẫn đọc được:
- Văn bản: `in_textbook: bool`, `editor: Option<String>` (bắt buộc với `original`).
- Câu hỏi: `id: Option<Uuid>`, `origin: Option<"seed"|"ai">` (mặc định `seed`), `choice_explanations: Option<Vec<Option<String>>>` (cùng độ dài `choices`, `null` ở vị trí đáp án; đúng định dạng T23 D9 đã chốt, T23 thêm trường và bước kiểm, change này dùng lại), `review: Option<{by, at}>`.

Tệp văn bản đầu vào của `draft-content` dùng phần đầu kiểu front matter (`---` … `---`) với các khoá trùng tên trường JSON; slug lấy từ tên tệp.
*Phương án khác:* tệp YAML riêng cho siêu dữ liệu: thêm một tệp phải giữ đồng bộ, bỏ.

### 2. Nạp theo mã câu, không cần migration
- Câu có `id`: `INSERT … ON CONFLICT (id) DO UPDATE … WHERE questions.reviewed_at IS NULL OR excluded.reviewed_at > questions.reviewed_at`. Không ghi đè bản người duyệt đã sửa nếu tệp không có bản ghi duyệt mới hơn.
- `status` = `approved` khi tệp có `review`, ngược lại `draft`; `origin = 'ai'` thì bỏ qua `--approve-demo`.
- Câu không có `id`: giữ hành vi cũ (xoá và chèn lại câu `origin = 'seed'` không có trong tệp).
- `choice_explanations` ghi vào cột cùng tên do T23 thêm ở `0002`. Nếu T23 chưa merge, `upsert` chưa ghi cột này (tệp vẫn giữ dữ liệu); task 4.3 chờ T23.
*Phương án khác:* cột `questions.seed_key` (cần migration), hoặc so khớp theo nội dung đề (vỡ khi người duyệt sửa đề). Mã uuid do `draft-content` cấp đủ dùng.

### 3. Lệnh xuất `seed --export-approved <dir>`
Với mỗi tệp trong `<dir>`, đọc văn bản theo `slug`, lấy câu `approved` có trong kho (mọi nguồn trừ `teacher`), ghi lại tệp: giữ siêu dữ liệu văn bản, câu kèm `id`, `origin`, `choice_explanations`, căn cứ là trích dẫn của câu được neo, `review.by` = nhãn ẩn danh `reviewer:xxxx` sẵn có (không phải khoá), `review.at`. Chỉ xuất văn bản đã có tệp, nên văn bản riêng của GV (T32) không bao giờ ra repo. Sau khi xuất, chạy `check` trên tệp mới; lỗi thì không ghi.
Quy trình thư mục: `content/drafts/` chứa tệp nháp mới soạn; khi một văn bản có đủ 5 câu duyệt, chuyển tệp sang `content/seed/` bằng lệnh xuất với `--to content/seed`.

### 4. `draft-content`: bin mới, dùng chung bộ kiểm
- `cargo run --bin draft-content -- <file.txt> [--out content/drafts]`. Dựng gateway bằng `gateway_from_env()` (cùng `READCLUE_LLM_*`), gửi văn bản đánh số câu `[i]` như review.rs.
- Mã mới trong `src/drafting.rs`: `validate_structure(drafts) -> Result<[Draft; 5], Missing>` (đúng thứ tự 2 NB-mcq, 1 TH-mcq, 1 TH-short, 1 VD-short; 4 lựa chọn; đủ giải thích cho 3 phương án sai, vị trí đáp án `null`, giải thích không chứa nguyên văn phương án đúng (dùng chung hàm kiểm của T23 D9); rubric 2–4 ý, `trong_so > 0`; `goi_y` không chứa `tu_khoa` của chính ý theo `grading::contains_seq` trên âm tiết bỏ dấu; căn cứ trong khoảng câu). Thử lại 1 lần, lần hai gửi kèm danh sách ô còn thiếu.
- `parse_drafts` chuyển từ review.rs sang `drafting.rs` để hai đường dùng chung; review.rs vẫn chấp nhận nháp thiếu cấu trúc như hiện nay (hành vi của `content/question-review` không đổi).
- Từ chối trước khi gọi mô hình: giấy phép/nguồn không hợp lệ (gọi phần kiểm văn bản của `content::check`), độ dài > `MAX_INPUT_CHARS` của provider (lấy hằng công khai từ llm-gateway thay vì để `clip` cắt im lặng).
- Lời nhắc `DraftQuestions` cập nhật (T23 D9 đã thêm `choice_explanations`; change này thêm phần còn lại): nêu thứ tự 5 câu, `trong_so`, "gợi ý không được chứa từ khoá", câu 5 yêu cầu 5–7 dòng; thêm `response_format: json_object` theo A1 nếu T23 đã thêm cơ chế đó. Trả về đối tượng `{"cau": [...]}` thay vì mảng trần để hợp `json_object`; `parse_drafts` đọc cả hai dạng.

### 5. Hiệu chỉnh độ khó
- **Bảng tần suất:** `src/syllable_freq.tsv` (âm tiết đã bỏ dấu → log tần suất) dựng từ một kho tiếng Việt mở có giấy phép cho phép phân phối thống kê (ưu tiên kho Wikipedia tiếng Việt, CC BY-SA, ghi nguồn ở đầu tệp). Chỉ commit bảng đếm, không commit văn bản. Âm tiết không có trong bảng nhận log tần suất nhỏ nhất.
- **Đặc trưng:** số âm tiết/câu trung bình, trung bình −log tần suất âm tiết, tỉ lệ âm tiết ngoài 3.000 âm tiết phổ biến nhất, log độ dài, cờ thơ. `Features` giữ các trường cũ (`rare_ratio` tính lại theo bảng mới) và thêm trường mới; jsonb nên không cần migration.
- **Hồi quy:** bin `calibrate-difficulty -- --vimmrc <thư mục ngoài repo> --seed content/seed` khớp OLS dự đoán lớp; ghi `src/difficulty_model.json` (hệ số, phiên bản bảng tần suất) và `content/eval/difficulty.csv` (mã văn bản, nguồn, lớp, đặc trưng, tập train/test; không có văn bản). Tập kiểm: 20% văn bản lớp 6–9 chọn ngẫu nhiên có hạt giống cố định, phân tầng theo lớp.
- **Ánh xạ sang mức:** `level = clamp(round(2 × (lớp_dự_đoán − 5)), 1, 10)` (lớp 6 → 2, lớp 9 → 8, lớp 9,5 → 9) để lớp 6–9 trải mức 2–9, mỗi lớp khoảng 2 mức, đủ chỗ cho bậc thang xếp mức.
- **Kiểm trong CI:** test Rust đọc `difficulty.csv` + `difficulty_model.json`, tính Spearman trên tập test, fail nếu < 0,6. Test cũ `do_kho_tang_theo_cau_dai_va_tu_hiem` giữ nguyên.
*Phương án khác:* hồi quy thứ bậc (ordinal): chính xác hơn với nhãn lớp rời rạc nhưng khó giải thích và thêm phụ thuộc; OLS đủ cho ngưỡng 0,6, xem lại nếu không đạt.

### 6. Nguồn hợp lệ và báo cáo độ phủ
- `content/sources.json`: `[{tac_gia, nam_mat, ghi_chu, nguon_goi_y[]}]` do người lập (T02); agent chỉ điền sẵn tác giả của 9 tệp hiện có để người xác nhận. `check` từ chối `public-domain` có `author` không có trong danh sách hoặc `nam_mat + 50 >= năm hiện tại` (năm lấy từ đồng hồ hệ thống, test truyền năm cố định).
- `seed --check` in thêm bảng thể loại × lớp, số câu đã duyệt (theo `review` trong tệp), số câu xếp mức theo mức 1–10 (mcq NB/TH đã duyệt, mức của văn bản), và cảnh báo theo ngưỡng 60/15/300/≥ 3. Cảnh báo không làm lệnh thất bại (chỉ lỗi dữ liệu mới làm thất bại).

## Risks / Trade-offs

- [Giấy phép ViMMRC 2.0 không cho dùng lại] → chỉ dùng cục bộ để khớp hệ số, commit số liệu tổng hợp; nếu không được phép, khớp chỉ trên kho của ta + văn bản hết bảo hộ có nhãn lớp do GV gán, ghi rõ trong `difficulty_model.json`.
- [Tương quan < 0,6 vì nhãn lớp ồn] → báo riêng ViMMRC và kho ta; thử thêm đặc trưng (tỉ lệ từ Hán Việt theo bảng, số dấu phẩy/câu) trước khi đổi mô hình; không nới ngưỡng.
- [Mức mọi văn bản đổi sau hiệu chỉnh, học sinh đang ở mức cũ thấy bài khó/dễ bất thường] → mức học sinh tự điều chỉnh sau 2–3 bài theo luật lên/xuống; ghi chú phát hành khuyên làm lại xếp mức.
- [Mô hình soạn câu sai sự thật hoặc rubric hẹp] → không tự duyệt bao giờ; GV duyệt trên `/duyet`; kiểm tự động chỉ bắt lỗi cấu trúc.
- [Xung đột với T23 ở `local_model.rs`] → chỉ đổi chuỗi lời nhắc `DraftQuestions`; merge sau T23 hoặc rebase, test `instructions` hiện có giữ xanh.
- [`draft-content` chạy ngoài máy chủ nên đi vòng trần ngày `llm_usage` của T23 (D7), 60 bài × tối đa 2 lời gọi có thể ăn trần của học sinh nếu dùng chung khoá] → khi có `DATABASE_URL`, `draft-content` tăng cùng bộ đếm `llm_usage` và dừng khi hết trần; khuyến nghị dùng khoá Gemini riêng cho soạn nội dung.
- [Người duyệt sửa trong kho nhưng quên xuất] → `seed --check --db` (khi có `DATABASE_URL`) in số câu đã duyệt trong kho chưa có trong tệp; checklist trước demo trong tasks.
- [Mục tiêu 300 câu phụ thuộc thời gian duyệt của người] → theo dõi hằng ngày bằng báo cáo độ phủ; nếu trễ, ưu tiên đủ 15 bài mỗi thể loại và độ phủ xếp mức trước tổng số câu.

## Migration Plan

Không có migration. Triển khai: merge mã → chạy `calibrate-difficulty` cục bộ, commit bảng và hệ số → `seed` nạp lại mọi văn bản (mức được tính lại) → nạp `content/drafts/` → duyệt → `seed --export-approved`. Rollback: hoàn tác commit; mức cũ được tính lại khi nạp lại.

## Open Questions

- Kho tần suất cụ thể (Wikipedia tiếng Việt hay kho báo chí mở khác) chốt khi chạy task 2.1; không đổi spec.
- Có giữ 2 bài trong SGK để chạy thử sau khi đủ 60 bài hay gỡ hẳn: quyết định của người khi rà soát nguồn (T02).
