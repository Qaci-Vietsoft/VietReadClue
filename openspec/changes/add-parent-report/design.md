# Design

## Context

- Xem proposal.md (Why). Requirement ở `specs/classroom/parent-report/spec.md`.
- Dữ liệu báo cáo nằm ở máy chủ và do change khác tạo ra, change này chỉ đọc:
  - **T31 `add-mock-exam`**: lần làm đề thi thử, mẫu đề (tên, thang từng câu, tổng điểm Đọc hiểu), điểm lần đầu từng câu (khoá) và điểm lần sửa.
  - **T26 `add-revise-loop`**: điểm lần đầu và lần sửa từng câu của bài luyện trong lớp (tối đa 1 lần sửa).
  - **T23 `add-rubric-item-grading`**: kết quả từng ý `dat`, `trich`, `cach_cham` và gợi ý của ý (`goi_y` trong rubric).
  - **T33 `add-class-grading-review`**: phán định từng ý trước/sau khi GV kiểm ở bảng `answer_item_reviews`; điểm đã tính lại theo phán định GV ở view `effective_submission_scores`.
  - **T27 `add-teacher-accounts`**: GV định danh bằng Google, một GV nhiều lớp, xoá HS khỏi lớp xoá luôn bài làm.
  - **T29 `prepare-pilot`** (đợt 4, sau change này): hồ sơ đồng ý có kênh nhận báo cáo, rút đồng ý.
- Tiến độ học sinh tự luyện (`adaptive/learner-progress`) nằm trên máy học sinh và không lên máy chủ, nên báo cáo không dùng được nhiệm vụ hôm nay (T34) đã tính trên máy; chỉ dùng cùng quy tắc "ô kỹ năng × thể loại yếu nhất" trên dữ liệu lớp.
- Bảng hiện có: `class_members`, `submissions`, `submission_answers` (0001). Migration giữ chỗ của change này: `0008`.

## Goals / Non-Goals

**Goals:**
- Báo cáo tính được hoàn toàn từ dữ liệu đã lưu, cùng đầu vào cho cùng kết quả (kiểm được bằng test).
- Bản gửi đúng bản GV đã kiểm; số liệu đổi sau đó không lặng lẽ đổi bản đã chốt.
- Chạy đẹp ở 390px và 1280px để T28 trình diễn trong một phút.

**Non-Goals:**
- Gửi tự động qua Zalo/email, liên kết công khai cho PH, PH tự đăng nhập xem báo cáo (để T17/P1).
- Phân tích nhiều tuần, biểu đồ tiến bộ, so sánh với lớp (T17).
- Đo phản hồi giá (T29 làm trang đặt trước riêng).

## Decisions

**1. Tính bản nháp lúc mở, chỉ lưu bản đã kiểm.** Bản nháp dựng mỗi lần GV mở từ dữ liệu hiện tại; bấm "Đã kiểm" thì lưu một bản chốt (JSON gồm số liệu, câu đã dựng, bài tuần tới) kèm băm số liệu nguồn. Lần mở sau so băm: khác thì hiện lời nhắc "có số liệu mới" (scenario "Dữ liệu đổi sau khi đã kiểm").
- Đã cân nhắc: lưu cả bản nháp (thêm trạng thái phải đồng bộ, không cần cho P0); không lưu gì và gửi bản đang tính (không chứng minh được bản gửi là bản đã kiểm).

**2. Dựng câu theo mẫu, không gọi mô hình.** Mỗi phần có 2–3 mẫu câu cố định trong `report.rs` điền số liệu, theo đúng mẫu ở phụ lục C của `docs/use-cases.md`.
- Đã cân nhắc: để mô hình viết nhận xét như tổng kết tuần C4. Bỏ vì có thể bịa số, phải gửi dữ liệu học sinh qua gateway mà không thêm thông tin mới, và GV phải đọc soát lâu hơn. Xem lại ở T17 khi đã có bộ đo.

**3. Công thức.**
- Tuần: thứ Hai 00:00 đến Chủ nhật 24:00 giờ `Asia/Ho_Chi_Minh`; tham số `week` là ngày thứ Hai.
- Điểm đề thi thử: lấy lần làm đề thi thử nộp muộn nhất trong tuần. Điểm lần đầu = Σ(điểm tối đa của câu × tỉ lệ ý đạt có trọng số của lần đầu), trong đó phán định ý lấy bản sau khi GV kiểm nếu có (`answer_item_reviews`), không thì bản AI/từ khoá; điểm từng câu đọc từ view `effective_submission_scores` của T33, không tự tính lại song song. Điểm lần sửa tính cùng cách trên điểm lần sửa. Hiện tối đa 2 chữ số thập phân, dấu phẩy thập phân, bỏ số 0 thừa (2,5). Không làm tròn theo bước 0,25 vì chưa có hướng dẫn chấm từng ý (phụ lục C).
- Ô yếu nhất: gom mọi câu có điểm lần đầu trong tuần (bài luyện trong lớp và đề thi thử) theo (kỹ năng, thể loại); chỉ xét ô có ≥ 3 câu; chọn trung bình điểm lần đầu thấp nhất; hoà thì ô nhiều câu hơn, rồi theo thứ tự kỹ năng vận dụng → thông hiểu → nhận biết. Hằng số `MIN_OBS = 3` đặt ở một chỗ.
- Câu thiếu ý: câu trả lời ngắn có ít nhất một ý `dat = false` ở lần đầu. Ví dụ thiếu ý: gợi ý của ý thiếu ở câu mới nhất trong ô. Câu tự bổ sung đúng: câu thiếu ý mà lần sửa đạt ít nhất một ý đã thiếu. Ô chỉ có trắc nghiệm thì ghi số câu sai thay cho ví dụ thiếu ý.
- Việc tuần tới: bài đã duyệt cùng thể loại ô yếu nhất, học sinh chưa nộp, ưu tiên bài đã giao cho lớp mà em chưa làm, rồi bài có mức gần trung bình mức các bài em đã làm trong tuần. Thao tác đọc lấy từ bảng 3 câu cố định theo kỹ năng (nhận biết: "đọc lại đoạn có chi tiết và gạch chân trước khi trả lời"; thông hiểu: "gạch chân câu làm bằng chứng trước khi trả lời"; vận dụng: "viết đủ 5–7 dòng, nêu ý kiến rồi lý do"). Thiếu dữ liệu kỹ năng thì việc tuần tới là bài giao gần nhất em chưa làm, hoặc "làm bài GV giao tuần tới".
- Đã cân nhắc: ngưỡng 2 câu (quá ít, một câu sai đã thành "yếu nhất"); ngưỡng 5 câu (lớp mẫu một tuần thường không đủ, báo cáo demo toàn "chưa đủ bài").

**4. Migration `0008_parent_reports.sql`.**
```sql
CREATE TABLE parent_reports (
    id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    member_id       uuid NOT NULL REFERENCES class_members(id) ON DELETE CASCADE,
    week_start      date NOT NULL,             -- thứ Hai, giờ Việt Nam
    version         smallint NOT NULL,         -- tăng mỗi lần kiểm lại
    content         jsonb NOT NULL,            -- bản chốt: số liệu, câu đã dựng, bài tuần tới
    source_hash     text NOT NULL,             -- băm số liệu nguồn lúc kiểm
    next_passage_id uuid REFERENCES passages(id) ON DELETE SET NULL,
    reviewed_by     uuid NOT NULL,             -- GV: khoá ngoại tới bảng GV của T27, ON DELETE CASCADE
    reviewed_at     timestamptz NOT NULL DEFAULT now(),
    sent_channel    text CHECK (sent_channel IN ('zalo', 'email', 'giay')),
    sent_at         timestamptz,
    UNIQUE (member_id, week_start, version),
    CHECK ((sent_channel IS NULL) = (sent_at IS NULL))
);
```
Trạng thái suy ra: không có bản → nháp; có bản, `sent_at` rỗng → đã kiểm; có `sent_at` → đã gửi. `ON DELETE CASCADE` theo `class_members` đáp ứng requirement xoá cùng học sinh (xoá HS ở T27, rút đồng ý ở T29 đều xoá hàng `class_members`). Bản chốt chỉ chứa biệt danh, không mã lớp.

**5. Route (trong `routes/parent_report.rs`).**
- `GET /api/teacher/classes/:class_id/members/:member_id/report?week=YYYY-MM-DD` → bản nháp + các bản đã lưu + cờ `can_review`, `pending_items`, `send_block_reason`.
- `POST /api/teacher/classes/:class_id/members/:member_id/report/review` `{week, next_passage_id?}` → lưu bản chốt mới.
- `POST /api/teacher/classes/:class_id/reports/:id/sent` `{channel}` → ghi kênh, thời điểm.
- Quyền: GV xác thực bằng `Authorization: Bearer <phiên máy chủ>` (T27), phải sở hữu `:class_id` và học sinh phải thuộc lớp đó; sai thì 404 như `classroom/gradebook`. Đường dẫn theo dạng `/api/teacher/classes/:id/...` T27 đã chốt.

**6. Kênh gửi.** Gọi một hàm duy nhất `consent_channel(member_id)` trả kênh nhận báo cáo hoặc lý do khoá. Trước khi T29 có bảng hồ sơ đồng ý, hàm luôn trả "chưa có kênh phụ huynh đã đồng ý", nên gửi bị khoá ở mọi lớp (đúng ý roadmap: tuần 3 chỉ trình diễn). T29 thay thân hàm bằng truy vấn hồ sơ đồng ý (`consent_records.report_channel`; rút đồng ý xoá luôn hàng thành viên nên không còn hồ sơ để gửi). Bản chạy ở chế độ dữ liệu giả lập (T28) cũng khoá gửi.

**7. Gửi thủ công.** Trang báo cáo có nút "Chép nội dung" (văn bản thuần hợp Zalo/email) và bản in (CSS `@media print`). Không tạo liên kết công khai.
- Đã cân nhắc: liên kết riêng có mã khó đoán cho PH mở. Bỏ ở P0 vì lộ liên kết là lộ dữ liệu trẻ, phải thêm hết hạn và thu hồi; lượt xem cho E4 đo ở trang đặt trước của T29.

**8. Giao diện.** `pages/ParentReport.tsx`: đầu trang ghi biệt danh, lớp, tuần, trạng thái và nhãn "Dữ liệu giả lập" khi T28 bật; ba khối (Điểm đề thử, Kỹ năng cần luyện, Việc tuần tới) xếp một cột ở 390px; chọn tuần bằng nút tuần trước/sau. Nút "Báo cáo PH" thêm ở cuối hàng HS trên bảng lớp (sửa nhỏ `pages/Teacher.tsx`, không đổi hành vi bảng lớp).

## Risks / Trade-offs

- [T31/T33/T26 chưa merge khi bắt đầu] → viết `report.rs` là hàm thuần nhận một cấu trúc đầu vào (câu, ý, điểm lần đầu/lần sửa, thang đề); test đơn vị bằng dữ liệu dựng tay; lớp đọc cơ sở dữ liệu là bộ chuyển nhỏ viết sau khi bảng của các change kia chốt.
- [Ít câu quan sát làm nhận xét sai] → ngưỡng 3 câu, luôn ghi số câu quan sát, thiếu thì "chưa đủ bài để nhận xét".
- [PH hiểu điểm ước tính là dự báo điểm thi] → câu phủ nhận luôn đi cùng phần điểm, ghi tên mẫu đề và thang.
- [GV gửi nhầm PH khi gửi thủ công] → mỗi bản chỉ một HS, đầu bản ghi biệt danh và tuần, nút gửi hiện kênh đã đồng ý; tự động hoá gửi để sau.
- [Gợi ý của ý vô tình chứa đáp án] → gợi ý là chữ HS đã thấy sau khi chấm (T23), không thêm rủi ro mới; test khẳng định từ khoá rubric không xuất hiện ngoài phần gợi ý.
- [Băm số liệu nguồn nhạy với thay đổi không liên quan] → băm chỉ gồm các trường dùng để dựng báo cáo, sắp xếp ổn định.

## Migration Plan

- `0008_parent_reports.sql` chỉ thêm bảng, không đổi bảng cũ; chạy tự động khi máy chủ khởi động như các migration trước.
- Lùi: gỡ route và trang; bảng `parent_reports` giữ lại vô hại hoặc `DROP TABLE parent_reports` trong một migration sau.
- Phải merge sau T27 (khoá ngoại tới bảng GV) và trước T28 (lớp mẫu cần trang báo cáo).

## Open Questions

- Có cho GV thêm một dòng nhận xét tự do vào bản chốt không. Chưa cần cho demo, và không đổi công thức; quyết khi GV dùng thử ở đợt F.
