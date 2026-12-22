# Design

## Context

- Hiện trạng: `routes/classroom.rs::gradebook` trả `avg(sa.score)` theo (học sinh, kỹ năng, thể loại) trên mọi bài nộp và 200 bài mới nhất; `submission_detail` trả từng câu với `score`, `feedback`, `graded_by`, căn cứ. Không có khái niệm lần làm, phán định từng ý hay trạng thái kiểm.
- T23 (`add-rubric-item-grading`, migration `0002`) định nghĩa kết quả chấm câu trả lời ngắn theo từng ý: mỗi ý có `dat`, `trich` (chuỗi con của bài làm hoặc rỗng), điểm câu = tổng trọng số ý đạt / tổng trọng số, `nhan_xet`, `goi_y`, `cach_cham` = `rule` | `model`.
- T26 (`add-revise-loop`, migration `0004`) định nghĩa mỗi câu có điểm lần đầu (khoá, dùng cho thống kê/báo cáo) và tối đa một điểm lần sửa.
- T27 (`add-teacher-accounts`, migration `0003`) cung cấp `current_teacher`, `owned_class`, đường `/api/teacher/classes/:id/…`, và yêu cầu mọi bảng mới tham chiếu bài làm khai `ON DELETE CASCADE` (xoá học sinh xoá trọn bài làm).
- T33 chạy song song với T26 ở đợt 2, nên tên cột lưu lần làm của T26 chưa chốt; thiết kế dưới đây chỉ dựa vào khoá `(submission_id, question_id, attempt)` và gom mọi chỗ đọc điểm về một view.

## Goals / Non-Goals

**Goals:**
- Một nguồn sự thật cho "điểm hiệu lực" (AI hoặc giáo viên sửa) dùng chung cho bảng điểm, thẻ tổng quan, CSV, danh sách bài giao của học sinh và T30.
- Lưu đủ dữ liệu cho E1 (phút bài nộp đầu → duyệt xong) và E2 (tỉ lệ ý sửa, độ phủ, tách `rule`/`model`) mà không lưu thêm nội dung bài làm.
- Giáo viên kiểm một bài trong vài cú bấm: mở bài → đổi ý sai → "đã kiểm" → bài tiếp theo.

**Non-Goals:**
- Giáo viên viết nhận xét riêng cho học sinh, chấm lại câu trắc nghiệm, chấm Viết (P2).
- Xuất bài làm từng ý kèm nguyên văn câu trả lời để bổ sung bộ đo A5 (dữ liệu trẻ em, cần quyết riêng — xem Open Questions).
- Giao bài bù tự động cho nhóm cần chú ý (T34 phía học sinh; giáo viên vẫn giao tay).
- Thông báo/nhắc học sinh chưa nộp (T18, P1).

## Decisions

### D1. Phán định của giáo viên nằm ở bảng riêng, không ghi đè kết quả AI
```sql
CREATE TABLE answer_item_reviews (
  submission_id uuid NOT NULL, question_id uuid NOT NULL,
  attempt smallint NOT NULL CHECK (attempt IN (1, 2)),
  item_index integer NOT NULL,
  item_text text NOT NULL,          -- ý rubric lúc chấm (rubric có thể bị sửa sau)
  weight real NOT NULL,
  ai_dat boolean NOT NULL,
  teacher_dat boolean NOT NULL,
  cach_cham text NOT NULL CHECK (cach_cham IN ('rule', 'model')),
  reviewed_by uuid REFERENCES teachers(id) ON DELETE SET NULL,
  reviewed_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (submission_id, question_id, attempt, item_index),
  FOREIGN KEY (submission_id, question_id) REFERENCES submission_answers ON DELETE CASCADE
);
CREATE TABLE answer_reviews (
  submission_id uuid NOT NULL, question_id uuid NOT NULL,
  attempt smallint NOT NULL CHECK (attempt IN (1, 2)),
  ai_score real NOT NULL, teacher_score real NOT NULL,
  reviewed_by uuid REFERENCES teachers(id) ON DELETE SET NULL,
  reviewed_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (submission_id, question_id, attempt),
  FOREIGN KEY (submission_id, question_id) REFERENCES submission_answers ON DELETE CASCADE
);
```
`ai_dat`, `item_text`, `weight`, `cach_cham` chép từ kết quả T23 lúc giáo viên kiểm lần đầu, để đối chiếu không phụ thuộc rubric bị sửa sau. `teacher_score` = Σ `weight` của ý `teacher_dat` / Σ `weight`, tính lại sau mỗi lần đổi.
- *Phương án khác:* ghi đè `submission_answers.score` và JSON ý của T23: đơn giản nhưng mất "trước" cho E2/A5 và lẫn với vòng sửa của T26. Bỏ.

### D2. View điểm hiệu lực
`CREATE VIEW effective_answer_scores AS` nối `submission_answers` (và cột/bảng lần làm của T26) với `answer_reviews`: `effective = coalesce(teacher_score, ai_score)` cho từng `(submission_id, question_id, attempt)`; và `effective_submission_scores` (điểm lần đầu hiệu lực của cả bài = trung bình điểm câu lần đầu hiệu lực, như cách tính `submissions.score` hiện nay). Bảng điểm, thẻ, CSV, `/api/me` (điểm cao nhất của học sinh) và T30 chỉ đọc qua hai view này.
- Định nghĩa view viết sau khi T26 merge migration `0004`; nếu T33 merge trước T26, view coi mọi câu là `attempt = 1` từ `submission_answers.score` và T26 cập nhật view trong migration của mình. Ghi rõ trong PR để người merge sau sửa đúng một chỗ.
- *Phương án khác:* tính điểm hiệu lực trong Rust ở từng đường: dễ lệch giữa bảng điểm, CSV và báo cáo. Bỏ.

### D3. Đường API (dưới `owned_class` của T27)
| Đường | Việc |
|---|---|
| `GET /api/teacher/classes/:id/gradebook?assignment=` | ô kỹ năng × thể loại (điểm lần đầu hiệu lực), danh sách bài làm kèm `reviewed`, ba thẻ tổng quan |
| `GET /api/teacher/classes/:id/submissions/:sid` | chi tiết: từng câu, từng lần làm, từng ý (`dat` AI, `trich`, `cach_cham`, `teacher_dat` nếu có) |
| `PUT /api/teacher/classes/:id/submissions/:sid/items` `{question_id, attempt, item_index, dat}` | đổi một ý; trả điểm câu và điểm bài mới |
| `POST /api/teacher/classes/:id/submissions/:sid/reviewed` | xác nhận đã kiểm: chèn mọi ý chưa có dòng với `teacher_dat = ai_dat`, đặt `submissions.reviewed_at/by` |
| `POST /api/teacher/classes/:id/assignments/:aid/done` | duyệt xong bài giao: đặt `assignments.reviewed_at/by`; gọi lại thì cập nhật mốc |
| `GET /api/teacher/classes/:id/export.csv?assignment=` | CSV |
| `GET /api/teacher/classes/:id/ai-agreement` | tỉ lệ ý sửa, độ phủ, tách `rule`/`model`, theo lớp và theo câu |

Câu trắc nghiệm không có ý để sửa; `PUT …/items` cho câu trắc nghiệm hoặc `item_index` ngoài rubric trả 400.

### D4. Cách tính ba thẻ tổng quan (SQL trên view, không bảng tổng hợp)
- **Kỹ năng yếu nhất:** nhóm điểm câu lần đầu hiệu lực theo (kỹ năng, thể loại), giữ ô `count(*) ≥ 5 AND count(DISTINCT member) ≥ 3`, lấy ô `avg` thấp nhất; hoà thì ưu tiên ô nhiều câu hơn.
- **Chưa nộp:** bài giao đang lọc, hoặc bài giao có `created_at` mới nhất; `class_members` không có `submissions` gắn `assignment_id` đó; quá hạn khi `due_at < now()`.
- **Tụt điểm:** với mỗi học sinh, mỗi bài giao lấy bài nộp **đầu tiên** của em (điểm lần đầu hiệu lực), xếp theo thời điểm nộp; cần ≥ 4 bài giao; `avg(2 bài mới nhất)` ≤ `avg(các bài trước) − 0,20`.
- Ngưỡng (5 câu, 3 học sinh, 20 điểm %, 2 bài) là hằng trong `routes/gradebook.rs`, có test; đổi ngưỡng thì sửa spec.
- *Phương án khác:* bảng tổng hợp cập nhật khi nộp bài: nhanh hơn với lớp lớn, nhưng lớp thử nghiệm 20–40 em, vài trăm bài nộp; SQL trực tiếp đủ nhanh và không lệch dữ liệu sau khi giáo viên sửa điểm hay xoá học sinh.

### D5. Mốc E1 và số liệu E2
- `submissions.reviewed_at`, `submissions.reviewed_by`; `assignments.reviewed_at`, `assignments.reviewed_by`. Phút E1 = `assignments.reviewed_at − min(submissions.created_at WHERE assignment_id = …)`, hiện ở danh sách bài giao. Không có bài nộp thì không cho bấm duyệt xong.
- E2: tỉ lệ ý sửa = `count(*) FILTER (WHERE teacher_dat <> ai_dat) / count(*)` trên `answer_item_reviews`, tách theo `cach_cham`; độ phủ = số ý đã có dòng / tổng số ý của các câu trả lời ngắn đã chấm trong lớp. T29 (`platform/pilot-metrics`) đọc trực tiếp hai bảng này và hai cột mốc; không ghi nội dung bài làm vào nơi khác.

### D6. CSV
Tạo trên máy chủ, `text/csv; charset=utf-8` có BOM `EF BB BF` để Excel đọc đúng tiếng Việt, dấu phân cách `,`, mọi ô đặt trong ngoặc kép. Ô bắt đầu bằng `=`, `+`, `-`, `@`, tab hoặc CR được thêm `'` ở đầu. Cột: `biet_danh, bai, ngay_nop, diem_lan_dau, diem_lan_sua, da_kiem, nhan_biet, thong_hieu, van_dung` (điểm 0–100, ô trống khi không có). Tên tệp `readclue-<mã lớp>-<yyyy-mm-dd>.csv`.
- *Phương án khác:* tạo CSV ở trình duyệt từ JSON bảng điểm: không cần đường mới, nhưng logic điểm hiệu lực và lọc phải lặp ở web. Bỏ.

### D7. Giao diện
- `Teacher.tsx`: hàng ba thẻ trên cùng tab "Bảng điểm" (mỗi tên bấm được → lọc/mở bài), bộ chọn bài giao, nút "Tải CSV", cột "Đã kiểm", nút "Duyệt xong" và phút E1 ở tab "Giao bài".
- Chi tiết bài làm: mỗi câu trả lời ngắn hiện câu trả lời với cụm `trich` tô màu theo ý; danh sách ý với công tắc "Đạt/Chưa đạt" (bàn phím dùng được), nhãn `AI` / `Từ khoá` theo `cach_cham`, dấu "đã sửa" khi khác AI; tab "Lần đầu / Lần sửa" khi có T26; nút "Đã kiểm, bài tiếp theo".
- Ô "Độ khớp AI với thầy cô" nhỏ trong tab "Bảng điểm" (tỉ lệ ý sửa, độ phủ).

## Risks / Trade-offs

- [T26 chưa chốt cột lần làm → view sai] → view là chỗ duy nhất phụ thuộc; test API cho bảng điểm dùng dữ liệu có cả lần đầu và lần sửa sau khi T26 merge; ghi rõ người merge sau sửa view.
- [Kết quả T23 lưu dưới dạng JSON thay đổi khi rubric sửa → `item_index` lệch] → chép `item_text`, `weight`, `ai_dat` vào `answer_item_reviews` lúc kiểm; chi tiết bài làm đọc ý từ kết quả chấm lưu kèm bài làm, không từ rubric hiện tại.
- [Giáo viên bấm "đã kiểm" hàng loạt không đọc → tỉ lệ ý sửa thấp giả] → không có nút "kiểm tất cả bài"; mỗi bài phải mở; báo độ phủ cạnh tỉ lệ sửa; E2 vẫn lấy A5 làm chuẩn, tỉ lệ sửa chỉ để tìm lỗi rubric.
- [Thẻ "tụt điểm" gắn nhãn sai học sinh vì bài khó hơn] → ngưỡng 20 điểm và tối thiểu 4 bài; thẻ ghi rõ "so với các bài trước", không dùng trong báo cáo PH.
- [CSV rời khỏi hệ thống chứa dữ liệu học sinh] → chỉ biệt danh và điểm; nhắc giáo viên ở nút tải "Tệp có điểm của học sinh, chỉ lưu trên máy của thầy cô".

## Migration Plan

1. Merge sau T23 và T27 (cần `teachers`, kết quả chấm từng ý). Migration `0007_grading_review.sql`: hai bảng D1, bốn cột mốc D5, hai view D2.
2. Dữ liệu cũ không có dòng review → điểm hiệu lực = điểm AI; không cần chuyển dữ liệu.
3. Quay lui: bản trước bỏ qua bảng/view mới và đọc lại `submissions.score` (điểm AI); phán định giáo viên còn trong bảng, không mất.

## Open Questions

- Có được dùng câu trả lời thật trong thử nghiệm (đã ẩn danh, có đồng ý PH) cùng phán định giáo viên để bổ sung bộ đo A5 của T24 không? Cần quyết cùng quy trình đồng ý ở T29; nếu có thì thêm một lệnh xuất riêng, không đổi bảng của change này.
