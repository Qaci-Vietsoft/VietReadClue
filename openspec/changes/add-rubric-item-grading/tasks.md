# Tasks

## 1. Lược đồ và nội dung

- [x] 1.1 Viết `server/migrations/0002_rubric_item_grading.sql` theo design D10; kiểm bằng `cargo test --test api` (máy chủ test chạy migration trên Postgres sạch) và `\d questions` có cột `choice_explanations`
- [x] 1.2 Thêm `choice_explanations: Option<Vec<Option<String>>>` vào `SeedQuestion`, ghi vào cột mới khi nạp; `content::check` từ chối độ dài khác `choices` và giải thích chứa phương án đúng (so âm tiết bỏ dấu); kiểm bằng test đơn vị trong `content.rs` và `cargo run --bin seed -- --check` vẫn xanh với `content/seed/`
- [x] 1.3 Thêm `choice_explanations` cho ít nhất một câu trắc nghiệm trong `content/seed/` để có dữ liệu demo; kiểm bằng `seed --check`
- [x] 1.4 `routes/review.rs`: trả và nhận `choice_explanations`, dùng cùng hàm kiểm, trả 400 nêu chữ cái phương án; kiểm bằng test API "giải thích lộ đáp án bị từ chối"; `QuestionRow::public()` không có trường này (test API đọc `/api/passages/:id` không thấy khoá `choice_explanations`)

## 2. Chấm từng ý trong `grading.rs`

- [x] 2.1 Thêm tách âm tiết giữ vị trí byte (cạnh `text::syllables`) và `rule_items` trả `ItemGrade` với `trich` là đoạn nguyên văn khớp từ khoá; kiểm bằng test đơn vị: "Cảnh thu rat yen tinh." cho `trich = "yen tinh"`, trọng số 2/1 cho điểm 2/3, test cũ "thu" không khớp "thuyền" vẫn xanh
- [x] 2.2 Viết `merge_model`: đọc JSON `{"y":[{dat,trich}],nhan_xet,goi_y}`, từ chối khi sai số ý, bỏ qua `diem`, kiểm `trich` theo D3, gộp với từ khoá theo D2; kiểm bằng test đơn vị cho bốn kịch bản: sai định dạng, sai số ý, trích bịa, gõ không dấu trả nguyên văn
- [x] 2.3 Viết bộ lọc góp ý D4; kiểm bằng test đơn vị "Em hãy nói về tình mẹ" bị thay bằng gợi ý soạn sẵn, nhận xét nhắc từ khoá của ý đã đạt vẫn giữ
- [x] 2.4 Viết `rubric_sha` (SHA-256 JSON chuẩn, 8 hex) và lời nhắc mới theo D5; kiểm bằng test đơn vị: thứ tự CÂU HỎI → RUBRIC → TRẢ LỜI → VĂN BẢN, lời nhắc không chứa `tu_khoa`, băm ổn định khi đổi thứ tự khoá JSON

## 3. Gateway và Gemini

- [ ] 3.1 `local_model.rs`: lời dặn `Task::Grade` mới (JSON từng ý, gợi mở, không viết đáp án), `max_tokens` 700, gửi `response_format: {"type":"json_object"}` cho `Grade` và `DraftQuestions`, gửi lại một lần không có trường đó khi máy chủ trả 400; lời dặn `DraftQuestions` thêm `choice_explanations`; kiểm bằng `cargo test -p llm-gateway` (test lời dặn giữ chỗ định danh vẫn xanh)
- [ ] 3.2 `fake.rs`: `Task::Grade` trả JSON từng ý tiền định (đạt ý 1 với trích là 2 âm tiết đầu của bài làm, các ý sau không đạt); kiểm bằng test đơn vị trong `fake.rs` và `tests/no_bypass.rs` vẫn xanh
- [ ] 3.3 Thử tay với Gemini: đặt `READCLUE_LLM_URL=https://generativelanguage.googleapis.com/v1beta/openai`, `READCLUE_LLM_MODEL`, `READCLUE_LLM_API_KEY`, `READCLUE_AI_GRADING=on`, nộp một câu trả lời ngắn có số điện thoại; kiểm bằng nhật ký `prompt_sent` chỉ có chỗ giữ `[SDT_1]` và kết quả có `cach_cham = "model"`; ghi kết quả vào PR

## 4. Trần chi phí, lỗi phân biệt và lưu tạm

- [ ] 4.1 Viết `model_budget.rs` (trần ngày bằng `llm_usage`, cửa sổ 60 giây theo người gửi, đọc `READCLUE_LLM_DAILY_CAP`, `READCLUE_LLM_PER_MIN`, `READCLUE_LLM_CONCURRENCY`) và hàm `client_ip` theo design D7 (tin `x-readclue-client-ip` chỉ khi `x-readclue-proxy` khớp `READCLUE_PROXY_SECRET`); `main.rs` dùng `into_make_service_with_connect_info`; kiểm bằng test đơn vị cửa sổ trượt, test đổi ngày theo UTC+7, test `client_ip` (khoá đúng thì lấy header, khoá sai hoặc thiếu thì lấy địa chỉ kết nối, không đặt biến thì bỏ qua header), và test API: trần 1 thì bài thứ hai có `du_phong = "het_tran_ngay"`
- [ ] 4.2 Test API: hai thẻ học sinh khác nhau cùng IP không chung giới hạn; IP tự luyện vượt giới hạn có `du_phong = "qua_nhanh"`; kiểm bằng `cargo test --test api`; rà `grep -rn "ip" server/crates/readclue-server/src` không có chỗ ghi IP vào nhật ký hay cơ sở dữ liệu
- [ ] 4.3 Viết `model_budget::call` trả `ModelCallError` (design D7) và thêm `code` vào `ApiError`; chuyển `routes/review.rs::draft_questions` sang hàm này; kiểm bằng test API: trần 0 thì soạn nháp trả 429 với `code = "het_tran_ngay"`; nhà cung cấp giả luôn lỗi thì trả 502 với `code = "loi_mo_hinh"`; chưa cấu hình thì 503
- [ ] 4.4 Viết `grade_cache.rs` (LRU 5.000, hạn 24 giờ, khoá theo D6, chỉ lưu kết quả `model`); kiểm bằng test API với nhà cung cấp giả đếm lời gọi: nộp hai lần cùng bài thì số lời gọi là 1; sửa rubric qua `/api/review` rồi nộp lại thì số lời gọi là 2; luyện tự do không có hàng mới trong bảng nào ngoài `llm_usage`

## 5. API chấm và lưu bài giao

- [ ] 5.1 `routes/practice.rs`: thay `grade_short`/`model_grade` bằng luồng D7 (công tắc → bộ nhớ tạm → giới hạn → semaphore → trần → gọi, hạn 20 giây); điền `cham_y` theo D1, `graded_by = cach_cham`, `feedback` từ `nhan_xet`/`goi_y` đã lọc; câu trống không gọi mô hình; kiểm bằng test API với nhà cung cấp giả: `cach_cham = "model"`, `diem` không thấp hơn điểm từ khoá, JSON trả về không có khoá `y` (nội dung ý), `tu_khoa`, `trong_so`
- [x] 5.2 Điền `choice_explanation` cho câu trắc nghiệm chọn sai; kiểm bằng test API: chọn C sai thì nhận đúng giải thích của C
- [ ] 5.3 `record_submission` ghi `submission_answers.items` (có `y`, `trong_so`, `rubric_sha`); kiểm bằng test API: học sinh trong lớp nộp xong thì `items` có số phần tử bằng số ý rubric; luyện tự do không ghi
- [ ] 5.4 `AppState` thêm công tắc AI, ngân sách, bộ nhớ tạm; `/api/health` trả thêm `ai_grading: bool`; cập nhật `server/.env.example` với các biến mới và giải thích; kiểm bằng `cargo test` và đọc lại `.env.example`

## 6. Web

- [x] 6.1 `web/src/api.ts`: thêm kiểu `ChamY`, `ItemResult`, `choice_explanation`; kiểm bằng `npm run build` (tsc không lỗi)
- [x] 6.2 `components/QuestionCard.tsx`: hiện danh sách "Đã nêu" (gợi ý + «trích») và "Còn thiếu" (gợi ý) từ `cham_y.y`; hiện `choice_explanation` dưới phương án sai; kiểm bằng test thành phần trong `npm test` và xem tay ở 1280px và 390px
- [x] 6.3 Hiện thông báo "AI chấm đang tạm nghỉ, câu này được chấm theo từ khoá" khi `du_phong` khác `null` (Practice và Review); kiểm bằng test thành phần với dữ liệu giả có `du_phong = "het_tran_ngay"`, và không có thông báo khi `du_phong = null`

## 7. Kiểm tích hợp

- [ ] 7.1 Chạy `cargo test`, `npm test`, `seed --check` xanh trong CI; `openspec validate add-rubric-item-grading --strict` qua
- [ ] 7.2 Chạy lại toàn bộ bài luyện mẫu với `READCLUE_AI_GRADING=off` và nhà cung cấp giả; kiểm bằng mắt rằng web cũ vẫn hiện điểm và góp ý như trước

## Workflow follow-up

- Sau khi review và merge: `openspec archive add-rubric-item-grading`.
- Lệnh archive ghi spec vào `openspec/specs/<tên>/` một cấp: kiểm `openspec/specs/practice/grading/spec.md` và `openspec/specs/platform/model-gateway/spec.md` đã được cập nhật đúng chỗ. Nếu có thư mục mới sinh ở cấp một (ví dụ `openspec/specs/grading/`), chuyển nội dung vào đúng nhóm rồi xoá thư mục thừa.
- Báo T24, T26, T31, T33 rằng hình dạng `cham_y` đã merge.
