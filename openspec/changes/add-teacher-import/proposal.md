# Proposal

## Why

Giáo viên chỉ giao được bài từ kho chung (9 bài hiện nay, 60 bài sau T25), trong khi điều họ cần trước buổi dạy là dùng chính văn bản mình chọn (UC-05). Hôm nay muốn có câu hỏi cho văn bản đó, giáo viên phải tự soạn ngoài app rồi nhập lại. Roadmap D2 đưa Smart Import (dán chữ, PDF có lớp chữ) lên P0 cho demo tuần 3 và cho chỉ số E1 (giáo viên tiết kiệm ≥ 30% thời gian từ soạn đến giao). T27 đã có tài khoản giáo viên nên văn bản có thể thuộc riêng một người.

## What Changes

- Giáo viên đã đăng nhập dán văn bản hoặc chọn PDF có lớp chữ (tách chữ ngay trên trình duyệt), nhập tiêu đề, thể loại, lớp và xác nhận được dùng văn bản trong lớp mình. Hệ thống tính mức độ khó và chia đơn vị tô căn cứ như kho chung.
- Ngay sau khi nhập, AI soạn 5 câu theo 3 mức kèm rubric từng ý và căn cứ, qua gateway mô hình và lớp che định danh. Không có mô hình hoặc hết trần lượt gọi thì báo rõ, giáo viên vẫn tự thêm câu được.
- Giáo viên sửa, duyệt hoặc loại từng câu ngay trên màn duyệt hiện có bằng tài khoản của mình (không cần khoá duyệt), rồi giao văn bản cho một hoặc nhiều lớp của mình.
- Văn bản này thuộc riêng giáo viên: không vào kho chung (thư viện, xếp mức, hàng duyệt chung); giáo viên khác, người giữ khoá duyệt và học sinh ngoài lớp được giao không thấy.
- Ghi mốc từ lúc dán/tải văn bản đến lần giao đầu tiên, và cho mỗi câu AI soạn: duyệt nguyên, sửa rồi duyệt hay loại (đo E1 và tỉ lệ câu được duyệt của UC-05).

## Capabilities

### New Capabilities

- `content/teacher-passages`: văn bản riêng của giáo viên — nhập bằng dán chữ hoặc PDF có lớp chữ, phạm vi nhìn thấy, AI soạn nháp khi nhập, giao cho lớp mình, xoá, và ghi mốc thời gian soạn đến giao.

### Modified Capabilities

- `content/question-review`: hàng duyệt bằng khoá duyệt chỉ gồm câu của kho dùng chung; AI soạn nháp được gọi bởi người duyệt (kho chung) hoặc giáo viên sở hữu (văn bản riêng); thêm requirement giáo viên duyệt câu của văn bản riêng bằng tài khoản, thêm câu tự soạn, và ghi câu nào bị sửa trước khi duyệt.

## Impact

- Máy chủ: đường mới `/api/teacher/passages…`, `/api/teacher/questions/:id` trong `server/crates/readclue-server/src/routes/` (mô-đun mới `teacher_content.rs`); tách phần kiểm hợp lệ và lưu câu nháp ở `routes/review.rs` thành hàm dùng chung; lọc văn bản riêng ở `routes/practice.rs` (`list_passages`, `get_passage`, `grade`, `placement_items`, `check_choice`) và `review_questions`; `routes/classroom.rs` cho phép giao văn bản riêng của chính giáo viên.
- Dữ liệu: migration `0006` thêm `passages.owner_teacher_id`, giấy phép `teacher-use`, mốc `pasted_at`/`first_assigned_at`, cờ câu bị sửa trước khi duyệt.
- Web: trang mới `web/src/pages/Import.tsx`, chế độ giáo viên cho `ReviewQuestions.tsx`, mục "Văn bản của tôi" trong `Teacher.tsx`, `api.ts`; thêm thư viện tách chữ PDF chạy trên trình duyệt (nạp khi cần).
- Phụ thuộc: T27 (`current_teacher`, `owned_class`). Dùng lời nhắc soạn câu `Task::DraftQuestions` hiện có; nếu T25 (`content/question-drafting`) đổi cấu trúc 5 câu thì T32 dùng theo. Trần lượt gọi mô hình theo T23 (A6).
- Học sinh: trang luyện (T26 viết lại `Practice.tsx`) phải gửi thẻ học sinh khi mở bài giao là văn bản riêng.
