# Proposal

## Why

Bản P0 chấm trả lời ngắn chủ yếu bằng khớp từ khoá. Đường chấm bằng mô hình chỉ trả về một con số `diem` do mô hình tự cho, nên không kiểm được, không chỉ ra được học sinh đã nêu ý nào, và không chặn được mô hình bịa. Vòng học của UC-01, UC-02 và UC-06 cần kết quả chấm **theo từng ý rubric**, có dẫn chứng lấy từ chính bài làm. Kết quả này là nền cho vòng sửa (T26), đề thi thử (T31) và màn giáo viên kiểm từng ý (T33). Demo tuần 3 dùng Gemini nên cũng cần trần chi phí.

## What Changes

- Nối Gemini qua cổng chuẩn OpenAI đã có, chỉ bằng cấu hình `READCLUE_LLM_*` (roadmap A1). Các việc trả JSON yêu cầu mô hình trả đúng định dạng JSON.
- **BREAKING (hợp đồng mô hình):** mô hình chấm trả về từng ý rubric `{"y": [{"dat", "trich"}], "nhan_xet", "goi_y"}` thay cho `{"diem", ...}`. Điểm câu tính từ trọng số các ý đạt, không lấy điểm mô hình tự cho (A2).
- Ý mô hình báo đạt mà `trich` không phải chuỗi con của bài làm (so khớp không dấu theo âm tiết) bị coi là không đạt.
- Kết quả chấm câu trả lời ngắn thêm đối tượng `cham_y` dùng chung cho mọi change sau (xem design.md). Học sinh thấy danh sách ý "đã nêu / còn thiếu" qua gợi ý của từng ý, không thấy nội dung ý hay từ khoá.
- Góp ý của mô hình bị lọc: lộ từ khoá của ý còn thiếu thì thay bằng gợi ý soạn sẵn của ý đó.
- Lưu tạm kết quả chấm bằng mô hình trong bộ nhớ, theo băm (câu hỏi, bài làm), để không gọi lại mô hình cho bài giống hệt. Không lưu bền bài làm của học sinh tự luyện.
- Trần số lời gọi mô hình mỗi ngày (`READCLUE_LLM_DAILY_CAP`) và giới hạn theo người gửi mỗi phút (A6). Hết trần thì chấm từ khoá, kết quả ghi lý do để giao diện báo rõ. Việc không có đường dự phòng (soạn nháp) trả lỗi có mã riêng: hết trần là 429 `het_tran_ngay`, lỗi mô hình là 502 `loi_mo_hinh`.
- AI chấm cho học sinh có công tắc riêng (`READCLUE_AI_GRADING`), mặc định tắt, chỉ bật sau khi bộ đo T24 đạt ngưỡng.
- Câu trắc nghiệm có giải thích riêng cho từng phương án sai (`choice_explanations`, migration `0002`). Học sinh chọn sai phương án nào thì thấy giải thích của phương án đó (A4). Giải thích phương án sai không được chứa nguyên văn phương án đúng.
- Tách việc chấm trắc nghiệm khỏi việc hiện đáp án: khi nào hiện đáp án do đặc tả bài luyện quy định. Bài luyện hiện nay vẫn hiện ngay sau khi nộp; T26 sẽ hoãn tới sau lần sửa.

## Capabilities

### New Capabilities
- (không có)

### Modified Capabilities
- `practice/grading`: chấm trả lời ngắn theo từng ý có trích dẫn kiểm được; kết quả `cham_y`; lọc góp ý; lưu tạm theo băm; báo rõ khi chấm dự phòng; giải thích từng phương án sai; tách việc chấm trắc nghiệm khỏi việc hiện đáp án.
- `platform/model-gateway`: giới hạn đồng thời áp cho mọi lời gọi phục vụ học sinh (chấm, gợi ý); thêm trần lời gọi mỗi ngày, giới hạn theo người gửi, và mã lỗi phân biệt hết lượt gọi (`het_tran_ngay`, `qua_nhanh`) với lỗi mô hình (`loi_mo_hinh`) cho việc không có đường dự phòng như AI soạn nháp.

## Impact

- Máy chủ: `server/crates/readclue-server/src/{grading.rs, lib.rs, main.rs, content.rs, routes/practice.rs, routes/review.rs}`, mới `src/model_budget.rs` và `src/grade_cache.rs`. `server/crates/llm-gateway/src/{sealed.rs, local_model.rs, fake.rs}`: đổi lời dặn `Task::Grade`, bật chế độ JSON và sửa nhà cung cấp giả.
- Cơ sở dữ liệu: `server/migrations/0002_rubric_item_grading.sql` (cột `questions.choice_explanations`, `submission_answers.items`, bảng đếm `llm_usage`).
- API: `POST /api/passages/:id/grade` thêm `cham_y` và `choice_explanation`. Các trường cũ giữ nguyên nên web cũ vẫn chạy.
- Nội dung: định dạng `content/seed/*.json` thêm khoá tuỳ chọn `choice_explanations`. T25 (`draft-content`) và màn duyệt cần biết tên khoá này.
- Web: `web/src/api.ts`, `components/QuestionCard.tsx`, `pages/Practice.tsx`, `pages/Review.tsx` hiện danh sách ý, giải thích phương án sai và thông báo khi chấm dự phòng.
- Cấu hình mới: `READCLUE_AI_GRADING`, `READCLUE_LLM_DAILY_CAP`, `READCLUE_LLM_PER_MIN`, `READCLUE_LLM_CONCURRENCY`. Giới hạn theo IP đọc `x-readclue-client-ip` chỉ khi khoá proxy `x-readclue-proxy` khớp `READCLUE_PROXY_SECRET` (biến do T28 thêm). Cập nhật `server/.env.example`.
