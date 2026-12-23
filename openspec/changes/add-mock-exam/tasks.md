# Tasks

Bắt đầu khi T23 (`add-rubric-item-grading`) và T25 (`add-content-pipeline`) đã merge. Nhóm 6 cần T26 (`add-revise-loop`) đã merge; nhóm 7 cần T27 (`add-teacher-accounts`). Lệnh máy chủ chạy trong `server/` (test API cần `READCLUE_TEST_DATABASE_URL`), lệnh web chạy trong `web/`.

## 1. Lược đồ và mẫu đề

- [x] 1.1 Viết `server/migrations/0005_mock_exam.sql` theo design mục 8. Kiểm: `cargo test --test api` chạy migrate trên Postgres trống không lỗi; test cũ xanh.
- [x] 1.2 Tạo `src/exam.rs`: kiểu `ExamTemplate` (đọc JSON mẫu), kiểm tổng điểm = tổng câu (tính bằng phần trăm điểm nguyên), mỗi câu trỏ văn bản có trong mẫu, mức/loại hợp lệ; `score(template, graded)` trả điểm từng câu, tổng, theo mức. Kiểm: `cargo test -p readclue-server exam::` có ca Hà Nội 0,5+0,5+1+1+1 = 4, ca khai tổng 4 mà cộng 3,5 bị từ chối, ca 2 văn bản 3+1, ca tổng 3 đạt một nửa = 1,5/3, ca 2/3 ý trên câu 1 điểm = 0,67, ca bảng theo mức NB 1/1, TH 1,5/2, VD 0/1.
- [x] 1.3 Tạo `content/exams/templates/ha-noi-2026.json` (nguồn ghi URL đề đã đối chiếu). Kiểm: `cargo run --bin seed -- ../content/exams --check` đọc được mẫu và in "Hà Nội · tuyển sinh 10 năm 2026 · 5 câu · /4".

## 2. Nạp và soạn đề

- [x] 2.1 Mở rộng `content.rs`/`bin/seed.rs` nạp mẫu (`exam_templates`) và tệp đề (`exams`, `exam_passages`, câu có `exam_id`/`exam_part`) theo quy tắc nạp theo mã của T25; `--check` báo đề thiếu câu, thừa câu đã duyệt cùng vị trí, lệch mức/loại, văn bản thuộc hai đề. Kiểm: test đơn vị cho từng lỗi (có ca "lệch mức ở câu 5"); test API nạp một đề rồi đọc lại đúng 5 câu ở trạng thái nháp.
- [ ] 2.2 `draft-content --exam <code>`: lời nhắc có khối cấu trúc đề, kiểm theo `cau` của mẫu, ghi `content/exams/<slug>.json`. Kiểm: test với `FakeProvider` sinh đúng 5 câu theo mẫu; ca thiếu câu vận dụng thì không ghi tệp và báo ô thiếu.
- [ ] 2.3 (Agent soạn, Người duyệt) Soạn và duyệt 2 đề Hà Nội tương đương (văn bản riêng, cùng thể loại, chênh mức ≤ 1), xuất về `content/exams/`. Kiểm: `seed --check` báo 2 đề mở; giáo viên ghi xác nhận thời gian 40 phút và phân mức trong PR.

## 3. Tách đề khỏi bài luyện

- [x] 3.1 Lọc câu `exam_id IS NOT NULL` khỏi `approved_questions`, văn bản trong `exam_passages` khỏi `list_passages` và `placement_items`. Kiểm: test API: văn bản của đề không có trong `GET /api/passages` và `GET /api/placement/items`; `POST /api/passages/:id/grade` với mã câu đề trả 400.

## 4. Làm đề, chấm theo thang, khoá điểm lần đầu (máy chủ)

- [ ] 4.1 `routes/exam.rs`: `GET /api/exams` (chỉ đề mở theo `exam::is_open`), `GET /api/exams/:id` (không rubric, đáp án, căn cứ). Kiểm: test API: đề còn một câu nháp không có trong danh sách; JSON đề không chứa `rubric`, `answer_index`, `evidence`, `explanation`.
- [ ] 4.2 `POST /api/exams/:id/submit`: chấm từng câu bằng hàm chấm của T23, quy đổi bằng `exam::score`, kẹp `elapsed_seconds`, không trả giải thích/căn cứ đúng; người tự luyện không ghi gì. Kiểm: test API với `FakeProvider`: tổng và theo mức đúng thang; khi mô hình lỗi, câu có `cach_cham = "rule"` vẫn quy đổi đúng thang; đếm hàng `submissions` không đổi khi gọi không có thẻ lớp.
- [ ] 4.3 Ghi bài làm học sinh trong lớp từ bài giao có `exam_id`: `submissions` (`exam_id`, `elapsed_seconds`, `timed_out`, `score` = tổng/thang), `submission_answers` (điểm lần đầu, `items`); lần nộp thứ hai trả `lan: "lam_lai"`, không ghi đè lần đầu. Kiểm: test API hai lần nộp cùng bài giao → lần đầu giữ nguyên điểm; xoá học sinh (T27) xoá luôn bài đề.

## 5. Giao diện làm đề

- [x] 5.1 `web/src/exam.ts`: lưu bài dở dang và lịch sử trên máy (khoá `readclue.exam.v1`), thời gian còn lại theo `startedAt`, xác định lần đầu/làm lại, `clearAll`. Kiểm: `npm test` có ca tải lại ở phút 12 còn đúng thời gian, ca trình duyệt chặn lưu vẫn làm được, ca làm lại không đổi điểm lần đầu trong lịch sử.
- [x] 5.2 `pages/ExamList.tsx` + mục "Đề thi thử" trên thanh điều hướng; `pages/Exam.tsx` giới thiệu (tên mẫu, thời gian, thang Đọc hiểu, dòng "Đề thật còn phần Viết, ReadClue chưa chấm phần này") → làm bài (văn bản + câu, đồng hồ luôn hiện, nhắc 5 phút qua `aria-live`, không gợi ý) → xác nhận khi còn câu trống → tự nộp khi hết giờ. Kiểm: test vitest dựng trang ở 3 trạng thái; thử tay trên 390px và 1280px: hết giờ tự nộp, tải lại trang giữ chữ.
- [ ] 5.3 Trang kết quả: tổng lần đầu "x/thang" kèm câu "điểm ước tính…", bảng theo mức, từng câu với điểm, ý đã nêu/còn thiếu bằng gợi ý, nhận xét, nhãn "chấm bằng từ khoá" khi dự phòng; không lộ đáp án. Kiểm: test vitest với kết quả giả lập (câu thiếu một ý, câu chấm từ khoá); thử tay đọc bằng trình đọc màn hình thấy điểm và mức.
- [ ] 5.4 "Xoá tiến độ" ở `pages/ProgressPage.tsx` gọi thêm `exam.clearAll()` (báo T34 vì cùng trang). Kiểm: thử tay xoá tiến độ thì lịch sử đề cũng mất.

## 6. Chế độ chữa (cần T26)

- [ ] 6.1 `POST /api/exams/:id/revise` dùng cơ chế lưu lần sửa của T26: tối đa một lần sửa hoặc bỏ sửa mỗi câu, trả giải thích và căn cứ đúng sau khi sửa/bỏ sửa, tổng sau sửa tách riêng. Kiểm: test API: sửa lần hai bị từ chối; bỏ sửa câu 2 → điểm sau sửa câu 2 bằng lần đầu, có `explanation`; điểm lần đầu trong `submissions` không đổi.
- [ ] 6.2 Chặn gợi ý câu đề trong đường gợi ý của T26 khi học sinh trong lớp chưa nộp lần đầu đề đó. Kiểm: test API gọi gợi ý trước khi nộp → 403, sau khi nộp → 200.
- [ ] 6.3 Giao diện chữa bài trong `pages/Exam.tsx`: nút "Chữa bài" chỉ hiện sau khi có điểm lần đầu; mỗi câu có gợi ý theo bậc, ô sửa một lần, "Bỏ sửa"; điểm sau sửa hiện cạnh, không thay, điểm lần đầu. Kiểm: test vitest; thử tay luồng 2,5/4 → sửa → 3/4 sau sửa, lần đầu vẫn 2,5/4.

## 7. Giao đề qua lớp (cần T27)

- [ ] 7.1 `POST /api/teacher/classes/:id/exam-assignments` (dùng `current_teacher`, `owned_class`), thêm `exam_id` vào bài giao trong `/api/me`. Kiểm: test API: GV khác lớp nhận 404; học sinh thấy bài giao có `exam_id`.
- [ ] 7.2 `pages/Teacher.tsx` chọn đề để giao; `pages/ClassPage.tsx` mở bài giao là đề sang `/de-thi/:id` kèm `assignment_id` và báo "kết quả sẽ gửi cho giáo viên". Kiểm: thử tay trên lớp mẫu: GV giao đề, học sinh làm, `GET` chi tiết bài nộp của GV có điểm từng câu theo thang và thời gian làm.

## 8. Kiểm tích hợp

- [ ] 8.1 Chạy trọn luồng demo B4 trên bản chạy với dữ liệu giả lập: mở đề Hà Nội → làm có giờ → nộp → điểm lần đầu và theo mức → chữa một câu → điểm sau sửa riêng. Kiểm: hai lần liên tiếp không lỗi ở 390px và 1280px; `cargo test`, `npm test`, `seed --check` xanh trong CI.

## Workflow follow-up

- Sau khi review xong và merge: `openspec archive add-mock-exam`.
- Lệnh archive ghi capability vào `openspec/specs/mock-exam/` một cấp: chuyển thư mục đó vào `openspec/specs/practice/mock-exam/` và kiểm `openspec list --specs` thấy `practice/mock-exam`.
- Cập nhật trạng thái T31 trong `tickets/README.md` và tệp ticket; báo T30 rằng dữ liệu đề thi thử đã sẵn.
