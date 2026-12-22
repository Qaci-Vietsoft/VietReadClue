# Design

## Context

- Xem proposal.md (Why); requirement ở `specs/platform/parental-consent/spec.md` và `specs/platform/pilot-metrics/spec.md`. Công thức và mẫu số theo `docs/use-cases.md` phụ lục E (E1–E4).
- Hiện trạng: `/api/join` nhận `parent_consent: true` do học sinh tự tick, ghi `class_members.parent_consent_at`; không có xác nhận của GV, trang chính sách, rút lại hay xoá theo yêu cầu (T14 còn thiếu, xem `tickets/README.md`). Luyện tự do không lưu bài làm (`practice/practice-session`), tiến độ tự luyện nằm trên máy (`adaptive/learner-progress`).
- Có sẵn từ change trước (tên đã chốt với các change đó): GV đăng nhập Google, phiên máy chủ `Authorization: Bearer`, đường GV dạng `/api/teacher/classes/:id/...`, xoá HS cascade (T27); mốc soạn → giao `passages.pasted_at`, `passages.first_assigned_at` (T32/T27); mốc duyệt xong `assignments.reviewed_at` và phán định ý trước/sau ở `answer_item_reviews`, điểm sau GV kiểm ở view `effective_submission_scores` (T33); cờ câu AI soạn đã sửa trước khi duyệt `questions.edited_before_review` (T32/T25); điểm lần đầu khoá (T26, T31); phán định ý trước/sau GV kiểm (T33); nhập văn bản và trạng thái duyệt câu AI soạn (T32/T25); nhiệm vụ hôm nay (T34); báo cáo PH với `consent_channel` (T30); chế độ dữ liệu giả lập, khoá cổng web và công thức triển khai (T28).
- Migration giữ chỗ: `0009`.

## Goals / Non-Goals

**Goals:**
- Không lưu được byte bài làm nào của học sinh lớp thật khi chưa có xác nhận của GV theo chính sách đã duyệt.
- Mọi chỉ số tính lại được từ bảng sự kiện và bảng nghiệp vụ bằng truy vấn cố định, có test với số liệu dựng tay khớp ví dụ trong spec.
- Sau khi kết thúc, dữ liệu đo không nối ngược được về học sinh.

**Non-Goals:**
- Xác minh danh tính phụ huynh điện tử (eKYC), chữ ký số; phiếu giấy do GV giữ.
- Thu tiền thật, cổng thanh toán.
- Gửi báo cáo/liên kết tự động qua Zalo/email (GV gửi thủ công như T30).
- Nút "Góp ý" trong ứng dụng và họp nhanh hằng ngày (quy trình của người, ghi trong `docs/pilot-runbook.md`).

## Decisions

**1. Xác nhận sau khi vào lớp (trạng thái chờ), không phải GV nhập danh sách trước.** Học sinh vẫn vào lớp bằng mã/liên kết như `classroom/classes` và T27; trên bản thật em ở trạng thái chờ; GV bấm xác nhận khi đã cầm phiếu. Trong lúc chờ, máy chủ chỉ có biệt danh và thời điểm (đúng phạm vi `classroom/classes` đã cho phép), chấm nhưng không lưu; quá 7 ngày tự xoá (việc nền chạy mỗi giờ).
- Đã cân nhắc: GV nhập biệt danh trước rồi phát liên kết riêng cho từng em. Sạch hơn về dữ liệu (không có gì trước khi có phiếu) nhưng phải đổi requirement "Vào lớp bằng mã, biệt danh và phụ huynh đồng ý" của `classroom/classes` (chủ là T27) và thêm luồng phát liên kết từng em. Để mentor/pháp chế chọn; nếu chọn cách này, mở change sửa `classroom/classes` thay vì làm trong change này.

**2. Chính sách là điều kiện bật.** `READCLUE_POLICY_VERSION` (ví dụ `2027-01-v1`) và `READCLUE_POLICY_APPROVED_ON` chỉ được đặt sau khi mentor/pháp chế duyệt văn bản `docs/chinh-sach-quyen-rieng-tu.md`. Thiếu thì API xác nhận trả 403 và mọi thành viên lớp thật giữ trạng thái chờ. Bản chạy ở máy cá nhân đặt giá trị trong `.env.example` để phát triển. Chế độ dữ liệu giả lập (T28) bỏ qua toàn bộ cổng đồng ý vì không có học sinh thật và đã chặn vào lớp.

**3. Migration `0009_consent_pilot.sql`.**
```sql
CREATE TABLE consent_records (
    member_id      uuid PRIMARY KEY REFERENCES class_members(id) ON DELETE CASCADE,
    confirmed_by   uuid NOT NULL,                       -- GV: FK bảng GV của T27, ON DELETE CASCADE
    confirmed_at   timestamptz NOT NULL DEFAULT now(),
    form_kind      text NOT NULL CHECK (form_kind IN ('giay', 'bieu_mau')),
    report_channel text NOT NULL CHECK (report_channel IN ('zalo', 'email', 'giay', 'khong')),
    policy_version text NOT NULL
);
CREATE TABLE deletion_requests (                        -- xoá khi đã xử lý
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    class_id uuid NOT NULL REFERENCES classes(id) ON DELETE CASCADE,
    nickname text NOT NULL, created_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE deletion_log (                             -- không có biệt danh
    id bigserial PRIMARY KEY, class_id uuid, kind text NOT NULL CHECK (kind IN ('rut_dong_y', 'xoa_hs', 'het_han_cho', 'xoa_gv')),
    at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE pilot_classes (
    class_id uuid PRIMARY KEY REFERENCES classes(id) ON DELETE CASCADE,
    day1 date NOT NULL, exam_a uuid NOT NULL, exam_b uuid NOT NULL,   -- 2 đề thi thử của T31
    grouped_at timestamptz, ended_at timestamptz
);
CREATE TABLE pilot_members (                            -- bảng nối, xoá khi kết thúc
    member_id uuid PRIMARY KEY REFERENCES class_members(id) ON DELETE CASCADE,
    pseudo_id uuid NOT NULL UNIQUE DEFAULT gen_random_uuid(),
    exam_order text NOT NULL CHECK (exam_order IN ('AB', 'BA')),
    nhom text CHECK (nhom IN ('gv_giao', 'tu_chon')), late boolean NOT NULL DEFAULT false
);
CREATE TABLE pilot_teachers (teacher_id uuid PRIMARY KEY,  -- FK bảng GV của T27, ON DELETE CASCADE
    pseudo_id uuid NOT NULL UNIQUE DEFAULT gen_random_uuid());
CREATE TABLE events (                                   -- không khoá ngoại tới học sinh
    id bigserial PRIMARY KEY, pseudo_id uuid NOT NULL,   -- chỉ học sinh
    nhom text, kind text NOT NULL, ref_id uuid, at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX events_kind_at ON events (kind, at);
CREATE TABLE teacher_baselines (pseudo_id uuid PRIMARY KEY, prep_min int, grading_min int, class_size int, essay_questions int);
CREATE TABLE teacher_time_adjust (assignment_id uuid PRIMARY KEY REFERENCES assignments(id) ON DELETE CASCADE,
    wait_min int NOT NULL DEFAULT 0, outside_min int NOT NULL DEFAULT 0);
CREATE TABLE price_offers (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    member_id uuid REFERENCES class_members(id) ON DELETE CASCADE,  -- rỗng sau khi kết thúc
    code_hash text NOT NULL UNIQUE, class_id uuid NOT NULL,
    sent_at timestamptz NOT NULL, send_failed boolean NOT NULL DEFAULT false,
    views int NOT NULL DEFAULT 0, response text CHECK (response IN ('chap_nhan', 'tu_choi')),
    responded_at timestamptz, late boolean NOT NULL DEFAULT false, preordered_at timestamptz
);
```
Mọi bảng mới trỏ tới học sinh, bài làm, lớp hay GV đều `ON DELETE CASCADE`. Ngoại lệ có chủ đích: `events` không có khoá ngoại để còn ẩn danh được sau `pilot end`, nên mọi đường xoá (rút đồng ý, xoá HS của T27, xoá tài khoản GV, chờ quá hạn) gọi chung một hàm xoá sự kiện theo `pseudo_id` trước khi xoá hàng nối. Rút đồng ý chạy trong một giao dịch: xoá `events` theo `pseudo_id` của em, ghi `deletion_log`, rồi xoá `class_members` (cascade xoá bài làm, báo cáo T30, hồ sơ đồng ý, `pilot_members`, `price_offers`). Thành viên đang chờ = có hàng `class_members` nhưng không có `consent_records`.

**4. Chặn lưu khi chưa xác nhận.** Một hàm `member_may_store(member)` dùng chung ở `record_submission` (bài luyện, T26 lần sửa, T31 đề thi thử): bản thật + không có `consent_records` → không ghi, phản hồi kèm `stored: false, reason: "cho_xac_nhan"`. T30 `consent_channel` đọc `consent_records.report_channel` (`khong` → khoá với lý do "phụ huynh chọn không nhận báo cáo").

**5. Ghi sự kiện ở máy chủ, một hàm, chỉ cho học sinh.** `record_event(member, kind, ref_id)` tra `pilot_members`; không có mã giả thì không làm gì. Các loại cố định: `nop_de_truoc`, `nop_de_sau`, `nop_bai_luyen`, `nop_de_thu`, `xem_goi_y`, `sua_bai`. Thời gian GV (E1) không cần sự kiện riêng vì các mốc đã nằm trong bảng nghiệp vụ của T27/T32/T33. Tự luyện và ôn câu sai trên máy học sinh không lưu bài: web của thành viên lớp thử nghiệm gọi `POST /api/pilot/events {kind}` bằng thẻ học sinh, máy chủ chỉ nhận các loại phía học sinh và tự gắn mã giả, nhóm, thời điểm máy chủ (không tin giờ máy học sinh). Không ghi IP vào bảng; giới hạn 60 sự kiện/giờ/em để chặn bơm số.
- Đã cân nhắc: suy sự kiện từ bảng `submissions` (không thấy tự luyện vì không lưu bài); công cụ phân tích bên thứ ba (gửi dữ liệu trẻ ra ngoài, trái `platform/model-gateway` về đường ra mạng).

**6. Ghi danh, chia nhóm, kết thúc bằng lệnh `cargo run --bin pilot`.** `pilot enroll --class <mã> --day1 YYYY-MM-DD --exam-a <id> --exam-b <id>` (từ chối khi còn thành viên chờ; gán `exam_order` bằng hoán vị ngẫu nhiên một nửa AB một nửa BA); `pilot group --class <mã>` (sau ngày 1: xếp học sinh bắt đầu ngày 1 theo điểm lần đầu đề trước, chia hai nửa cao/thấp, trong mỗi nửa xáo trộn rồi chia xen kẽ hai nhóm); `pilot price --class <mã>` (mở giai đoạn gửi báo cáo kèm giá); `pilot end --class <mã>` (chốt số liệu vào bảng tổng hợp rồi xoá bảng nối, `price_offers.member_id`, `pilot_teachers`). Lệnh chạy bằng `DATABASE_URL` của bản thử nghiệm, chỉ người vận hành có.
- Đã cân nhắc: làm các thao tác này trên trang web có khoá vận hành. Bỏ vì là việc vài lần trong cả đợt, lệnh dễ kiểm và để lại lịch sử trong runbook.

**7. Hai nhóm trên trang lớp.** `GET /api/me` (T27 có thể đã đổi tên) thêm `pilot: {nhom, de_truoc, de_sau}`. Nhóm `tu_chon` không nhận danh sách bài giao (máy chủ lọc), web hiện nhiệm vụ hôm nay (T34) và mục đề sau khi tới ngày 14. Trước khi chia nhóm mọi em thấy như nhau, chỉ có đề trước.

**8. Thống kê.** `GET /api/pilot/stats?class=` với header `x-pilot-key` (`READCLUE_PILOT_KEY`, ≥ 12 ký tự, giống quy tắc khoá duyệt). Mỗi chỉ số trả `{tu, mau, ty_le, nguong, thieu}`. Ngày theo `Asia/Ho_Chi_Minh`.
- E3: tử = số `pseudo_id` riêng biệt có `nop_bai_luyen` ngày `day1 + 6`, trong tập có `nop_de_truoc` ngày `day1`; theo nhóm lấy `nhom` hiện tại.
- E1: phút soạn = `passages.first_assigned_at − passages.pasted_at` của văn bản GV dán trong thời gian thử nghiệm; phút chấm = `assignments.reviewed_at −` thời điểm bài nộp đầu tiên của bài giao đó (`min(submissions.created_at)`); bài giao chưa có `reviewed_at` ghi là thiếu dữ liệu; gộp hợp các khoảng chồng nhau của cùng GV; trừ `wait_min`, cộng `outside_min`; so với `prep_min + grading_min`; trung vị qua GV có mốc > 0.
- E2: đọc `answer_item_reviews` (phán định trước/sau, cách chấm) của T33 trên bài làm thuộc lớp thử nghiệm trong `[day1, day1 + 13]`; tỉ lệ duyệt đọc câu `origin = 'ai'` có quyết định trong khoảng đó: `approved` và `edited_before_review = false` là duyệt nguyên, `approved` và `true` là sửa rồi duyệt, `rejected` là loại.
- Đề trước/sau đọc điểm lần đầu đã GV kiểm qua `effective_submission_scores`.
- Đề trước/sau: điểm lần đầu đề A/B theo `exam_order`, chỉ em có cả hai.
- E4: tử = hộ có `response = 'chap_nhan'` và `late = false`; mẫu = hộ có `send_failed = false`.
- Ngoài ra hiện `x/y đã xác nhận` của mỗi lớp thử nghiệm (UC-07).

**9. Trang đặt trước.** Khi giai đoạn giá mở, GV bấm "Đã gửi" ở báo cáo T30 thì tạo `price_offers` với mã 128 bit ngẫu nhiên (chỉ lưu băm), văn bản chép của T30 thêm một dòng liên kết `/dat-truoc/<mã>` tách khỏi nội dung báo cáo; GV có nút "Gửi lỗi". `pages/Preorder.tsx` không đăng nhập: tăng `views`, hiện quyền lợi gói (luyện thi chuyên sâu, báo cáo tuần, lộ trình 12 tuần), "chưa thu tiền", hai nút chấp nhận/từ chối giá; chấp nhận thì hiện nút "Đặt trước". Phản hồi sau `sent_at + 72h` ghi `late = true`. Trang không có dữ liệu học sinh, nên lộ liên kết chỉ lộ một lựa chọn giá.

**10. Xoá tài khoản GV.** Đường xoá tài khoản (T27 dựng nút, hoặc người vận hành xoá theo yêu cầu) trước tiên trả bản xem trước `{so_lop, so_hoc_sinh}`, GV xác nhận rồi mới xoá: gọi hàm xoá sự kiện cho mọi `pseudo_id` của các lớp, ghi `deletion_log` loại `xoa_gv` mỗi lớp, rồi xoá GV (cascade lớp → thành viên → bài làm, báo cáo, hồ sơ đồng ý).
- Đã cân nhắc: chuyển lớp cho GV khác trước khi xoá. Chưa có luồng chuyển lớp và cần PH đồng ý lại với người giữ dữ liệu mới; để P1.

**11. Bản thử nghiệm.** Dựng `readclue-pilot` theo `deploy/README.md` của T28: Container App riêng, database Neon `readclue_pilot`, không đặt `READCLUE_DEMO_MODE`, có `READCLUE_POLICY_VERSION` (sau khi duyệt) và `READCLUE_PILOT_KEY`. Dữ liệu demo không bao giờ ở cơ sở dữ liệu này (T28 chặn `seed --demo` khi không ở chế độ giả lập).

## Risks / Trade-offs

- [Mentor/pháp chế chưa duyệt kịp tuần 4] → cổng chính sách giữ mọi lớp thật ở trạng thái chờ; lùi thử nghiệm, không lùi demo (roadmap Rủi ro).
- [Gửi câu trả lời của trẻ tới nhà cung cấp mô hình ở nước ngoài] → đã qua PII Shield; chính sách nêu rõ nơi xử lý; đưa câu hỏi chuyển dữ liệu xuyên biên giới theo NĐ 356/2025 vào danh sách pháp chế duyệt; nếu không được phép, tắt chấm bằng mô hình ở bản thử nghiệm (chỉ chấm từ khoá + GV kiểm).
- [Yêu cầu xoá giả mạo từ trang chính sách] → yêu cầu không tự xoá, GV xác minh với phụ huynh qua kênh đã biết.
- [Rút đồng ý sau khi kết thúc không xoá được sự kiện vì đã ẩn danh] → chính sách nêu rõ; dữ liệu còn lại không nối được về em.
- [Mẫu nhỏ (20 em, 10 mỗi nhóm) làm tỉ lệ dao động mạnh] → luôn hiện tử/mẫu, phụ lục E coi đây là chọn hướng thử tiếp, không kết luận thống kê.
- [Sự kiện tự luyện do máy học sinh gửi có thể bị bơm] → chỉ nhận loại phía học sinh, giờ máy chủ, giới hạn 60/giờ, E3 đếm em riêng biệt nên nộp lặp không đổi kết quả.
- [GV quên bấm "duyệt xong" làm phút chấm phình] → GV đối chiếu nhật ký và sửa bằng `wait_min`; runbook nhắc trong họp hằng ngày.
- [Chia nhóm theo điểm đề trước khi một số em chưa làm] → chỉ chia em bắt đầu ngày 1; em muộn không vào E3 và ghi riêng.

## Migration Plan

- `0009_consent_pilot.sql` chỉ thêm bảng. Trên bản thật đã có lớp trước migration: thành viên cũ không có `consent_records` nên chuyển sang trạng thái chờ ngay khi triển khai; runbook yêu cầu GV xác nhận lại theo phiếu trước ngày 1.
- Thứ tự: duyệt chính sách (người) → triển khai bản thử nghiệm → GV thu phiếu và xác nhận → `pilot enroll` → ngày 1 đề trước → `pilot group` → ngày 14 đề sau → `pilot price` → sau 72 giờ đọc E4 → `pilot end`.
- Lùi: tắt `READCLUE_POLICY_VERSION` đưa mọi lớp về trạng thái chờ (không lưu thêm dữ liệu); bảng mới để nguyên.

## Open Questions

- Thời hạn lưu dữ liệu lớp thử nghiệm sau `pilot end` (đề xuất 30 ngày rồi xoá lớp) và thời hạn xử lý yêu cầu xoá (đề xuất 72 giờ): ghi vào chính sách theo ý kiến pháp chế, không đổi cấu trúc dữ liệu hay luồng.
