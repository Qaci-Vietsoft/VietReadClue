# Tasks

## 1. Dữ liệu

- [ ] 1.1 Viết `server/migrations/0007_grading_review.sql`: bảng `answer_item_reviews`, `answer_reviews` (design D1), cột `reviewed_at`/`reviewed_by` ở `submissions` và `assignments` (D5), view `effective_answer_scores` và `effective_submission_scores` (D2) theo cột lần làm của T26 nếu đã merge; kiểm: migration chạy sạch sau `0002`–`0006`; test API xoá học sinh (T27) xoá luôn dòng ở hai bảng mới

## 2. Bảng điểm và quyền (classroom/gradebook)

- [ ] 2.1 Chuyển `gradebook` và `submission_detail` sang mô-đun `routes/gradebook.rs`, đọc điểm qua view, tính ô kỹ năng × thể loại bằng điểm lần đầu hiệu lực; kiểm: test API câu lần đầu 40% sửa lên 100% thì ô tính 40%; giáo viên sửa câu 50% → 100% thì ô tính 100%; học sinh chỉ làm nghị luận thì ô thơ trống
- [ ] 2.2 Thêm lọc `?assignment=` cho bảng điểm, danh sách bài làm và thẻ; kiểm: test API lớp có hai bài giao, lọc "Mùa thu" chỉ trả bài nộp của "Mùa thu"
- [ ] 2.3 Mọi đường mới dùng `current_teacher` + `owned_class` của T27; kiểm: test API giáo viên lớp 9B mở bài làm, sửa ý, xác nhận đã kiểm, duyệt xong, xuất CSV của lớp 9A đều 404, không phiên thì 401, phán định không đổi

## 3. Thẻ "ai cần chú ý"

- [ ] 3.1 Thẻ kỹ năng yếu nhất (design D4, ngưỡng ≥ 5 câu, ≥ 3 học sinh); kiểm: test API ô vận dụng × thơ 45% / 8 câu / 4 học sinh được chọn, ô 0% / 2 câu / 1 học sinh bị bỏ qua, lớp ít dữ liệu trả "chưa đủ bài để nhận xét"
- [ ] 3.2 Thẻ học sinh chưa nộp (bài giao đang lọc hoặc mới nhất, đánh dấu quá hạn); kiểm: test API lớp 25 em, 23 bài nộp, hạn đã qua → đúng 2 biệt danh, cờ quá hạn
- [ ] 3.3 Thẻ học sinh tụt điểm (bài nộp đầu tiên mỗi bài giao, ≥ 4 bài giao, tụt ≥ 20 điểm %); kiểm: test API 80/80/80 rồi 55/55 → tụt 25 điểm; học sinh 3 bài giao không được xét

## 4. Kiểm và sửa từng ý

- [ ] 4.1 Chi tiết bài làm trả từng câu, từng lần làm, từng ý (`dat` AI, `trich`, `cach_cham`, `teacher_dat`); kiểm: test API câu 3 ý, AI đạt ý 1 với `trich` "biện pháp so sánh" → trả đúng 3 ý và cụm trích là chuỗi con của câu trả lời
- [ ] 4.2 `PUT …/submissions/:sid/items` đổi một ý, chép `item_text`/`weight`/`ai_dat`/`cach_cham` lần đầu, tính lại `teacher_score` và điểm bài; kiểm: test API 2 ý bằng trọng số, đổi ý 2 sang đạt → câu 100%, bảng điểm và `/api/me` của học sinh cập nhật; câu trắc nghiệm hoặc `item_index` ngoài rubric trả 400
- [ ] 4.3 `POST …/submissions/:sid/reviewed` ghi mọi ý chưa có dòng là đồng ý với AI và đặt mốc kiểm; kiểm: test API bài 6 ý bấm "đã kiểm" → 6 dòng `teacher_dat = ai_dat`, danh sách bài làm hiện đã kiểm
- [ ] 4.4 `GET …/ai-agreement` trả tỉ lệ ý sửa và độ phủ theo lớp và theo câu, tách `rule`/`model`; kiểm: test API 40 ý `model` đổi 6, 10 ý `rule` đổi 4 → 15% và 40% hiện riêng

## 5. Duyệt xong và xuất CSV

- [ ] 5.1 `POST …/assignments/:aid/done` đặt mốc duyệt xong, trả phút E1; bài giao chưa có bài nộp trả 400; kiểm: test API bài nộp đầu 19:00, duyệt xong 21:30 → 150 phút
- [ ] 5.2 `GET …/export.csv` theo design D6 (BOM, ngoặc kép, chặn công thức, chỉ biệt danh); kiểm: test đơn vị hàm thoát ô với `=Mèo`, `+1`, `-2`, `@x`; test API lọc "Mùa thu" chỉ có dòng của bài đó, không có cột nào ngoài danh sách cột; mở tệp mẫu bằng Excel/Google Sheets thấy đúng dấu tiếng Việt (ảnh chụp trong PR)

## 6. Giao diện web

- [ ] 6.1 `Teacher.tsx`: ba thẻ "ai cần chú ý" (bấm tên → lọc hoặc mở bài), bộ chọn bài giao, nút "Tải CSV" kèm nhắc lưu riêng, cột "Đã kiểm", nút "Duyệt xong" và phút E1 ở tab "Giao bài", ô "Độ khớp AI với thầy cô"; `api.ts` thêm các đường mới; kiểm: thủ công trên lớp mẫu ở 1280px và 390px, ảnh chụp trong PR
- [ ] 6.2 Màn chi tiết bài làm: tô cụm `trich` trong câu trả lời theo ý, công tắc Đạt/Chưa đạt dùng được bằng bàn phím, nhãn AI/Từ khoá, dấu "đã sửa", tab lần đầu/lần sửa, nút "Đã kiểm, bài tiếp theo"; kiểm: test vitest cho hàm tô cụm trích (gồm cụm rỗng và cụm gõ không dấu khớp đúng vị trí), thủ công kiểm 5 bài liên tiếp chỉ bằng bàn phím

## 7. Kiểm tổng

- [ ] 7.1 Chạy `cargo test` (có `READCLUE_TEST_DATABASE_URL`), `npm test`, `npm run build`, `openspec validate add-class-grading-review --strict`; kiểm luồng trên lớp mẫu: mở bảng điểm → thấy nhóm cần chú ý → mở một bài → sửa một ý → đã kiểm → duyệt xong bài giao → tải CSV, trong dưới 2 phút như kịch bản demo

## Workflow follow-up

- Báo T26 (`add-revise-loop`): nếu T26 merge sau, migration của T26 cập nhật view `effective_answer_scores` để có `attempt = 2`.
- Báo T30 (`add-parent-report`) và T29 (`prepare-pilot`): đọc điểm qua `effective_submission_scores`, mốc E1 ở `assignments.reviewed_at`, E2 ở `answer_item_reviews`.
- Sau khi merge: `openspec archive add-class-grading-review`; delta chỉ sửa `classroom/gradebook` đã có nên kiểm `openspec list --specs` vẫn hiện `classroom/gradebook` đúng nhóm, nếu archive sinh thư mục một cấp `openspec/specs/gradebook/` thì gộp lại vào `openspec/specs/classroom/gradebook/`.
