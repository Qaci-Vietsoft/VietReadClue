# Tasks

Change này chỉ ghi lại hành vi đã có. Việc cần làm là đối chiếu từng đặc tả với mã và bổ sung test cho kịch bản chưa được canh; không đổi hành vi. Nếu test mới lộ ra chỗ mã lệch đặc tả, ghi vào tasks của change tương ứng trong `docs/roadmap.md`, không sửa trong change này.

## 1. Nội dung (content)

- [x] 1.1 Thêm test đơn vị trong `content.rs` cho `check`: giấy phép lạ, đáp án ngoài khoảng, ý rubric không có từ khoá, trích dẫn căn cứ không có trong văn bản; xác nhận bằng `cargo test -p readclue-server content`
- [x] 1.2 Thêm test API: nạp lại cùng `slug` thay câu hỏi nguồn `seed` nhưng giữ câu nguồn `ai`; xác nhận bằng `cargo test --test api`
- [x] 1.3 Thêm test API cho duyệt câu hỏi với khoá duyệt đặt trong test: từ chối trắc nghiệm < 2 lựa chọn, rubric thiếu từ khoá, căn cứ ngoài văn bản; câu chuyển về `draft` biến mất khỏi bài luyện; AI soạn nháp khi chưa có mô hình trả 503

## 2. Luyện tập và chấm (practice)

- [x] 2.1 Thêm test API: luyện tự do không tạo bản ghi trong `submissions`; bài nộp quá 2.000 ký tự bị từ chối
- [x] 2.2 Thêm test API chấm bằng mô hình giả (`DeterministicFakeProvider`): câu trả lời ngắn có `graded_by = "model"` và điểm không thấp hơn điểm từ khoá; câu trống không gọi mô hình
- [x] 2.3 Kiểm thủ công trên trình duyệt (1280px và 390px): nút nộp bị vô hiệu khi chưa trả lời; sau khi nộp, chọn câu thì căn cứ đúng tô vàng và câu đã tô gạch xanh; ghi ảnh chụp vào PR

## 3. Thích ứng (adaptive)

- [x] 3.1 Thêm test `progress.test.ts` cho kịch bản "ôn đúng hai lần rồi sai" và "một bài kém không làm xuống mức (50% rồi 80%)"; xác nhận bằng `npm test`
- [x] 3.2 Thêm test API: kiểm lựa chọn xếp mức chỉ trả `correct`, không có đáp án; đề xếp mức mỗi văn bản tối đa một câu và không có câu vận dụng

## 4. Lớp học (classroom)

- [x] 4.1 Thêm test API: biệt danh trùng bị từ chối; mã lớp không chứa 0, O, 1, I, L (tạo 50 lớp); nộp kèm mã bài giao của lớp khác thì bài không được tính cho bài giao đó
- [x] 4.2 Thêm test API: giao lại cùng văn bản cập nhật hạn nộp, không tạo bài giao thứ hai

## 5. Nền tảng (platform)

- [x] 5.1 Xác nhận `tests/no_bypass.rs` vẫn canh đúng: chỉ `llm-gateway` có khách HTTP, chỉ một chỗ niêm phong lời nhắc; chạy `cargo test -p llm-gateway`
- [x] 5.2 Thêm test API: không trường nào trong `answer_index`, `rubric`, `tu_khoa`, `evidence` xuất hiện trong dữ liệu bài giao (`/api/me`) và đề xếp mức

## 6. Kiểm tổng

- [x] 6.1 `openspec validate add-baseline-specs` không lỗi; toàn bộ `cargo test` (có `READCLUE_TEST_DATABASE_URL`) và `npm test` xanh trong CI

## Workflow follow-up

- Sau khi merge: `openspec archive add-baseline-specs`, rồi chuyển các thư mục capability mới sinh trong `openspec/specs/` vào đúng nhóm `content/`, `practice/`, `adaptive/`, `classroom/`, `platform/` (lệnh archive ghi một cấp).
