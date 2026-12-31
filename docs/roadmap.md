# ReadClue: kế hoạch phát triển 6 tuần (từ MVP lên bản demo rồi thử nghiệm thật)

## Context

Bản P0 trên nhánh `feat/p0-khung` chạy được nhưng yếu ở cả bốn mặt (người dùng xác nhận "tất cả"):

| Mặt | Hiện trạng cụ thể trong mã |
|---|---|
| AI | Chưa nối mô hình nào; `grading.rs` chấm trả lời ngắn bằng khớp từ khoá, góp ý là câu soạn sẵn trong rubric. App tên "AI Reading" mà người dùng không thấy AI. |
| Nội dung | 9 bài, 45 câu, 2 bài nằm trong SGK; độ khó trong `text.rs::features` là công thức đoán, danh sách âm tiết thông dụng tự liệt kê (317 âm tiết); xếp mức chỉ có 9 câu nên kết quả vô nghĩa; chưa có đề thi thử đúng cấu trúc vào 10. |
| Trải nghiệm học sinh | Giao diện giống form quản trị; văn bản và câu hỏi hiện cùng lúc; tô căn cứ chỉ theo cả câu; sai là thấy đáp án ngay, không có vòng thử lại; không có lý do để quay lại ngoài chuỗi ngày. |
| Giáo viên | Khoá giáo viên phải chép tay; không nhập được văn bản/đề của mình; bảng điểm chỉ là ma trận %; chưa chạy trên mạng. |

Mục tiêu đã chốt với người dùng:
- **Demo** cho mentor/hội đồng sau khoảng 3 tuần, dùng **Gemini** (mô hình cho bản chính thức chưa chốt).
- Sau đó **thử nghiệm 20 học sinh trong 2 tuần**.
- Nguồn lực: 1 người + agent, 4–6 tuần.

Nguyên tắc: làm trước những gì **người xem demo thấy được trong 5 phút** và **học sinh thử nghiệm cần để quay lại**. AI là trọng tâm của demo, nhưng mọi đầu ra AI phải đo được và có giáo viên duyệt.

**Ưu tiên từ [12 use case](use-cases.md).** Demo tuần 3 đi từ đề thi thử B4 qua vòng sửa C3 và bài ôn C4 tới bảng lớp D3 và báo cáo phụ huynh D5. Dùng dữ liệu giả lập cho demo. Chỉ dùng dữ liệu thật sau khi hoàn tất điều kiện đồng ý ở F.

## Lộ trình

| Tuần | Đợt | Kết quả nhìn thấy được |
|---|---|---|
| 0 (1 ngày) | Dọn nền | PR P0 lên GitHub; đặc tả nền OpenSpec, tách `api.rs` và ghi thời gian GV theo cách cũ |
| 1 | A. AI thật | Chấm trả lời ngắn bằng Gemini theo từng ý rubric; gợi ý từng bước; bộ đo chất lượng chấm |
| 1–3 (song song) | B. Nội dung | 60 bài (15/thể loại), 300 câu đã duyệt; độ khó hiệu chỉnh; đề thi thử đúng cấu trúc |
| 2–3 | C. Trải nghiệm học sinh | Màn đọc mới, tô theo cụm từ, thử lại có gợi ý, nhiệm vụ hằng ngày theo điểm yếu |
| 3 | D. Giáo viên | Đăng nhập Google, nhập văn bản của mình để AI soạn câu hỏi, bảng điểm có "ai cần chú ý" và báo cáo PH tối thiểu T30 |
| cuối 3 | E. Triển khai + **DEMO** | Bản chạy trên mạng, lớp mẫu, kịch bản demo 7 phút |
| 4 | F. Chuẩn bị thử nghiệm | Xác nhận đồng ý, đo bốn chỉ số, chuẩn bị đề trước/sau và trang đặt trước |
| 5–6 | **Thử nghiệm 20 học sinh** | Báo cáo thời gian GV, độ khớp AI, ngày 7, chấp nhận giá, tỉ lệ duyệt và điểm trước/sau |

Các mục A–F bên dưới mô tả **nội dung kỹ thuật**. **Thứ tự làm** do các đợt feature dưới đây quyết định: mỗi dòng là một change OpenSpec trong `openspec/changes/`, một ticket và một PR riêng.

## Đợt feature theo OpenSpec (thứ tự làm)

> **Cập nhật 22/12/2026:** thứ tự làm đã chia lại thành ticket nhỏ theo giai đoạn Draft → MVP → Thử nghiệm, 5 luồng song song. Xem [tickets/README.md](../tickets/README.md#ticket-theo-giai-đoạn-xem-tab-ticket-trong-docsreadclue-featuresxlsx) và tab Ticket trong `docs/readclue-features.xlsx`. Bảng đợt dưới đây giữ để tra phụ thuộc giữa các change và số migration.

Nguyên tắc xếp: (1) change mở khoá nhiều use case P0 nhất làm trước; (2) trong cùng đợt, các luồng không đụng cùng tệp/bảng để chạy song song bằng nhiều agent; (3) change chỉ bắt đầu khi change nó phụ thuộc đã merge (hoặc đã chốt giao diện trong `design.md`).

Hạng giá trị, mức so với đối thủ và tiêu chí thành công của từng change nằm ở [features.md](features.md).

Spec chính ở `openspec/specs/` đã được sync từ `add-baseline-specs` (22/12/2026). Change đó vẫn mở để bổ sung test cho hành vi nền.

| Đợt | Change | Ticket | Use case | Nội dung (mục kỹ thuật) | Phụ thuộc | Migration giữ chỗ |
|---|---|---|---|---|---|---|
| 0 | `add-baseline-specs` | T22 | — | Test cho hành vi nền, rồi archive | — | — |
| **1** | `add-rubric-item-grading` | T23 | UC-01, 02, 06 | A1 nối Gemini, A2 chấm từng ý có trích, A4 giải thích phương án sai, A6 trần chi phí | T22 | `0002` |
| **1** | `add-grading-eval` | T24 | UC-06 | A5 bộ đo ≥ 80 bài có nhãn GV, lệnh `eval-grading`, ngưỡng bật AI | — (gắn vào T23 khi chạy) | — |
| **1** | `add-content-pipeline` | T25 | UC-01, 03, 05 | B1 nguồn hợp lệ, B2 lệnh `draft-content`, B3 hiệu chỉnh độ khó, 60 bài/300 câu | T02 (người) | — |
| **1** | `add-teacher-accounts` | T27 | UC-05, 06 | D1 đăng nhập Google, nhiều lớp/GV, D4 vào lớp bằng link/QR, xoá HS | T22 | `0003` |
| **2** | `add-revise-loop` | T26 | UC-02 | A3 gợi ý 3 bậc, C2 màn đọc mới + tô cụm từ, C3 sửa một lần, lưu điểm lần đầu/lần sửa | T23 | `0004` (+ `0010` nếu T33 merge trước, để cập nhật view điểm) |
| **2** | `add-mock-exam` | T31 | UC-01 | B4 đề thi thử theo mẫu tỉnh (Hà Nội trước), đồng hồ, thang điểm thi, khoá điểm lần đầu | T23, T25; chế độ chữa (nhóm task 6) chờ T26 | `0005` |
| **2** | `add-teacher-import` | T32 | UC-05 | D2 dán văn bản/PDF có lớp chữ → AI soạn 5 câu → duyệt → giao; văn bản riêng của GV | T27 | `0006` |
| **2** | `add-class-grading-review` | T33 | UC-06 | D3 GV kiểm/sửa từng ý AI chấm, "ai cần chú ý", xuất CSV | T23, T27 | `0007` |
| **2** | `add-daily-mission` | T34 | UC-03 | C1 làm quen 3 bước, C4 nhiệm vụ hôm nay theo kỹ năng × thể loại yếu + câu sai đến hạn | T22 (chỉ web, chạy song song bất cứ lúc nào) | — |
| **3** | `add-parent-report` | T30 | UC-08 | D5 báo cáo PH tối thiểu do GV kiểm | T31, T33, T34 | `0008` |
| **3** | `deploy-demo` | T28 | tất cả P0 | E triển khai, lớp mẫu, kịch bản demo 7 phút | đợt 1–2, T30 | — |
| **4** | `prepare-pilot` | T29 | UC-07 + 4 chỉ số | F đồng ý PH, sự kiện ẩn danh, đề trước/sau, trang đặt trước 79.000đ | T28, T14 | `0009` |

**Luồng song song gợi ý (1 người + agent):**
- Đợt 1 có 4 luồng độc lập: chấm (T23), bộ đo (T24, phần gán nhãn là việc người), nội dung (T25, chạy dài 2–3 tuần), tài khoản GV (T27). T23 và T27 đụng tệp khác nhau (`grading.rs`/`llm-gateway` và `routes/classroom.rs`/auth).
- Đợt 2 có 5 luồng: phía HS (T26, T31, T34) và phía GV (T32, T33). T26 và T31 cùng dùng kết quả chấm từng ý nên chốt kiểu dữ liệu ở `design.md` của T23 trước.
- Đợt 3 hội tụ để demo cuối tuần 3; đợt 4 sau demo.
- Thứ tự merge nên giữ: T23 trước T25 (cùng sửa lời nhắc soạn câu trong `local_model.rs`); T27 trước T32, T33; T26 trước nhóm task 6 của T31.
- Giao diện dùng chung đã chốt trong `design.md`: kết quả chấm từng ý `cham_y` (T23), lần làm và cột `revised_*` (T26), phiên GV `Authorization: Bearer` + `/api/teacher/classes/:id/…` (T27), view `effective_submission_scores` và bảng `answer_item_reviews` (T33).

**P1 chưa mở change:** học khi mất mạng (C5), mã khôi phục (C6), nhập đề từ ảnh (T16), trung tâm nhiều lớp (UC-09). Mở change khi có kết quả thử nghiệm.

---

## Đợt 0: dọn nền (½–1 ngày)

- Push `feat/p0-khung`, mở PR #2 (repo công khai, đã được đồng ý ở PR #1).
- `/openspec-propose add-baseline-specs`: viết đặc tả cho những gì P0 đã có, chia theo 5 nhóm trong `openspec/config.yaml`.
- Tách `server/crates/readclue-server/src/api.rs` (≈700 dòng) thành `routes/{practice,placement,classroom,review}.rs` + `auth.rs`, giữ nguyên hành vi; test API tích hợp với Postgres (`tests/api.rs`, chạy bằng docker compose trong CI qua service container).
- Ghi mốc thời gian cho F trước khi dùng ReadClue. Mỗi GV ghi phút soạn và giao một đề, chấm và trả bài một lớp theo cách cũ, kèm sĩ số và số câu tự luận.

## Đợt A: AI thật (tuần 1)

**A1. Nối Gemini.** `LocalModelProvider::new(url, model).with_api_key(key)` trong `server/crates/llm-gateway/src/local_model.rs` đã hỗ trợ dịch vụ chuẩn OpenAI có khoá (VietNotion đang dùng Gemini đúng cách này, base `.../v1beta/openai`). Chỉ cần cấu hình `READCLUE_LLM_*`; thêm `response_format: json_object` cho các việc trả JSON.

**A2. Chấm trả lời ngắn theo từng ý.** Đổi `Task::Grade` để mô hình trả về **từng ý rubric**: `{"y": [{"dat": true|false, "trich": "cụm từ trong bài làm chứng minh"}], "nhan_xet", "goi_y"}`. Điểm tính từ các ý đạt (có trọng số), **không lấy điểm mô hình tự cho**. Chữ `trich` phải là chuỗi con của bài làm, không thì ý đó coi như không đạt (chặn mô hình bịa). Từ khoá trong `grading.rs::rule_grade` giữ làm đường dự phòng khi mô hình lỗi/quá tải. Cache kết quả theo băm (câu hỏi, bài làm).

**A3. Gợi ý từng bước (Socratic).** Endpoint `POST /api/questions/:id/hint {level, draft}` với 3 bậc: (1) chỉ đoạn cần đọc lại, (2) một câu hỏi gợi mở dựa trên bài làm hiện tại, (3) tô câu căn cứ. Không bậc nào đưa đáp án. Tham khảo prompt trong `27.VietNotion/.claude/skills/socratic-tutor/`. Thêm `Task::Hint` vào `sealed.rs` (gateway vẫn là đường gọi mô hình duy nhất, `no_bypass.rs` giữ nguyên).

**A4. Giải thích từng phương án sai** cho câu trắc nghiệm: cột mới `choice_explanations jsonb` (migration `0002`), hiện khi học sinh chọn sai đúng phương án đó. Từ 12/2026 chỉ còn áp cho đề thật có trắc nghiệm và bài đã nộp trước đây.

**A5. Bộ đo chất lượng chấm** (như T14 của VietNotion): `content/eval/grading.jsonl` gồm ≥ 80 bài làm thật/giả lập có điểm giáo viên chấm (đủ 3 mức, có bài lạc đề, bài gõ không dấu, bài chép nguyên văn). Lệnh `cargo run --bin eval-grading` in độ khớp đạt/không đạt và sai số trung bình. **Ngưỡng để bật AI chấm cho học sinh: khớp đạt/không đạt ≥ 85%, sai số tuyệt đối trung bình ≤ 0,2.**

**A6. Giới hạn chi phí:** semaphore đã có (`AppState::model_slots`); thêm giới hạn theo IP/phút và trần số lời gọi/ngày (`READCLUE_LLM_DAILY_CAP`). Hết trần thì về chấm từ khoá, báo rõ trên giao diện.

## Đợt B: nội dung (tuần 1–3, song song)

**B1. Nguồn văn bản hợp lệ (việc của người, T02).** Danh sách nguồn: văn học dân gian (ca dao, tục ngữ, truyện cổ); tác giả mất trước năm 1976 (bảo hộ là suốt đời + 50 năm, cần kiểm từng tác giả: Thạch Lam, Nam Cao, Vũ Trọng Phụng, Hàn Mặc Tử, Tản Đà, Ngô Tất Tố…); văn bản nghị luận/thông tin nhóm tự viết (AI viết nháp, người biên tập). Ưu tiên văn bản **không có trong SGK**. Mỗi bài ghi giấy phép như `content/seed/*.json` hiện nay.

**B2. Dây chuyền soạn nội dung.** Lệnh `cargo run --bin draft-content -- <file.txt>`: dùng `Task::DraftQuestions` (đã có prompt trong `local_model.rs`) sinh 5 câu theo cấu trúc đề (2 nhận biết, 2 thông hiểu, 1 vận dụng 5–7 dòng, tất cả là tự luận) kèm rubric và căn cứ. Ghi ra JSON đúng định dạng `content/seed/`, qua `content::check` (đã có), rồi nạp ở trạng thái `draft` để duyệt trên `/duyet`. Mục tiêu: **60 bài, 300 câu đã duyệt** trước demo; 120 bài trước thử nghiệm nếu kịp.

**B3. Hiệu chỉnh độ khó (T04).** Thay `common_syllables.txt` bằng bảng tần suất âm tiết lấy từ ViMMRC 2.0 hoặc một kho tiếng Việt mở; khớp lại hệ số trong `text.rs::features` bằng hồi quy tuyến tính theo nhãn lớp của ViMMRC + 60 bài của ta. Kiểm: tương quan hạng giữa mức tính ra và lớp ≥ 0,6. Xếp mức dùng tối thiểu 3 câu ở mỗi mức 2–9.

**B4. Đề thi thử vào 10 (UC-01).** Mẫu Hà Nội 2026 có 1 văn bản và 5 câu tự luận Đọc hiểu (0,5 + 0,5 + 1 + 1 + 1 = 4 điểm). Có đồng hồ, nhận xét từng câu và điểm theo mức. Khoá điểm lần đầu trước khi mở gợi ý ở chế độ chữa bài. Tách khỏi bài luyện B2. Chấm Viết để P2, cần bộ đo riêng.

## Đợt C: trải nghiệm học sinh (tuần 2–3)

Trước khi viết mã: chạy skill `improve-ui` trên các trang hiện có để có danh sách lỗi giao diện kiểm chứng được, và `ui-ux-pro-max` để chốt hệ thiết kế (giữ token trong `web/src/styles.css`, thêm minh hoạ, trạng thái rỗng, chuyển động nhẹ).

**C1. Làm quen 3 bước:** chọn lớp → mục tiêu (ôn thi vào 10 / luyện mỗi ngày, số phút/ngày) → xếp mức. Lưu trong `progress.ts`.

**C2. Màn đọc mới** (`pages/Practice.tsx`): đọc trước, câu hỏi hiện sau khi bấm "Đã đọc xong" (giống thi thật); trên điện thoại câu hỏi là ngăn kéo từ dưới lên, văn bản luôn nhìn thấy. **Tô theo cụm từ**: chọn đoạn bất kỳ, lưu vị trí ký tự + trích dẫn (mở rộng `text.rs::Anchor` từ cấp câu xuống cấp ký tự; dùng `vn_text::normalize` để ánh xạ vị trí); máy chủ quy về câu để chấm như hiện nay.

**C3. Vòng thử lại:** sai lần đầu thì không hiện đáp án, chỉ hiện checklist từng ý ("đã nêu được / còn thiếu" từ A2) và nút "Gợi ý" (A3); được sửa một lần rồi mới xem giải thích. Ghi cả điểm lần đầu và lần sửa.

**C4. Lý do để quay lại:** "Nhiệm vụ hôm nay" ở trang chủ (1 bài mới vừa sức theo kỹ năng × thể loại còn yếu + các câu sai đến hạn 1, 3, 7 ngày, ước lượng số phút); mục tiêu tuần; tổng kết tuần theo kỹ năng × thể loại có câu nhận xét do AI viết từ số liệu (không gửi bài làm); huy hiệu theo kỹ năng. Không bảng xếp hạng công khai (học sinh 11–15 tuổi).

**C5. Chạy khi mất mạng** (P1, ngoài phạm vi bắt buộc của demo): service worker cache khung app + bài đã mở + 3 bài gợi ý tiếp theo. Khi mất mạng vẫn đọc và làm bài được; bài nộp được xếp hàng và chấm khi có mạng lại (đáp án không bao giờ gửi về máy học sinh). Tham khảo `27.VietNotion/web/src/offline.ts`, `offlineSync.ts`.

**C6. Chuyển máy không cần tài khoản:** "mã khôi phục" (xuất tiến độ thành chuỗi/QR, nhập ở máy khác). Không thu thêm dữ liệu cá nhân.

## Đợt D: giáo viên (tuần 3)

**D1. Đăng nhập Google cho giáo viên** (giáo viên là người lớn): chép `FirebaseAuthProvider` từ `27.VietNotion/vietnotion/crates/server/src/auth.rs` và `google_keys.rs`, `web/src/firebase.ts`. Nhớ cập nhật `no_bypass.rs` cho đúng một đường ra thứ hai (tải khoá công khai Google), như VietNotion đã làm. Một giáo viên có nhiều lớp; khoá giáo viên cũ thành "nhập khoá để nhận lớp về tài khoản".

**D2. Nhập văn bản của mình (Smart Import, đưa P1 lên):** dán văn bản hoặc tải PDF có lớp chữ → AI soạn 5 câu (B2) → giáo viên sửa/duyệt ngay trong màn duyệt hiện có → giao cho lớp. Văn bản này **riêng của giáo viên**, không vào kho chung (cột `owner_teacher_id`, migration `0006`), nên không vướng bản quyền kho công khai.

**D3. Bảng điểm hữu ích:** thẻ tổng quan (kỹ năng yếu nhất của lớp, học sinh chưa nộp, học sinh tụt điểm); lọc theo bài; giáo viên kiểm và sửa từng ý AI chấm (lưu phán định từng ý và điểm trước/sau để đối chiếu A5); xuất CSV.

**D4. Vào lớp bằng link/QR** thay vì gõ mã; giáo viên xoá học sinh khỏi lớp (xoá luôn bài làm).

**D5. Báo cáo phụ huynh tối thiểu (UC-08, [T30](../tickets/T30-bao-cao-phu-huynh-toi-thieu.md)).** Trước demo cuối tuần 3, GV mở báo cáo của một HS từ D3. Hiện điểm ước tính của lần đầu trên đề thử Hà Nội /4, kỹ năng yếu nhất kèm số câu và một việc tuần tới từ C4. Tách điểm sau sửa, ghi rõ khi chưa đủ dữ liệu. Dùng lớp mẫu ở E. Gửi riêng sau khi GV kiểm và có đồng ý ở F. Phân tích mở rộng thuộc T17/P1.

## Đợt E: triển khai và demo (cuối tuần 3)

- Theo đúng mẫu `27.VietNotion/deploy/`: web trên Cloudflare Pages (hàm `functions/api/[[path]].js` chuyển `/api/*`), máy chủ Rust trên Azure Container Apps (`server/Dockerfile`), Postgres trên Neon (Singapore), khoá Gemini trong secret.
- Lệnh `seed --demo` tạo lớp mẫu 25 học sinh với lịch sử 2 tuần (bảng điểm có màu, có học sinh cần chú ý).
- Kịch bản 7 phút trong `docs/demo-script.md` dành 1 phút cho B4, 3 phút cho chấm từng ý → gợi mở → tô căn cứ → tự sửa → bài tiếp theo, 2 phút cho GV dán văn bản → duyệt đề → giao lớp → kiểm tra điểm và tìm nhóm cần chú ý, 1 phút cho báo cáo D5.

## Đợt F: chuẩn bị và chạy thử nghiệm (tuần 4–6)

- **Phụ huynh đồng ý (T14, bắt buộc trước thử nghiệm):** đề xuất cách đơn giản và đủ luật: giáo viên thu phiếu đồng ý (giấy hoặc biểu mẫu), app ghi nhận "giáo viên xác nhận đã có phiếu" khi thêm học sinh; trang chính sách quyền riêng tư; học sinh/phụ huynh yêu cầu xoá dữ liệu được. **Cần mentor/pháp chế duyệt trước tuần 4.**
- **Đo theo mã thử nghiệm.** Bảng `events` lưu mã giả, nhóm, loại sự kiện và thời điểm, không ghi nội dung bài làm. Theo dõi ngày 1/7, số bài, gợi ý và tỉ lệ câu được duyệt. Dùng [cách tính và mẫu số ở phụ lục E](use-cases.md#phụ-lục-e-đo-bốn-con-số-trong-thử-nghiệm).
- **Thời gian GV giảm ≥ 30%.** So với tuần 0 trên cùng GV và lớp tương đương. Ghi từ dán/tải đến giao và từ bài nộp đầu đến duyệt xong. GV đối chiếu nhật ký, trừ thời gian chờ và cộng việc ngoài app. Lấy trung vị phần trăm tiết kiệm từng GV.
- **AI khớp GV ≥ 85%.** Dùng A5 trước khi bật, giữ cả điều kiện sai số ≤ 0,2. Báo riêng số ý GV đổi / số ý AI đã được GV kiểm ở D3.
- **Quay lại ngày 7 ≥ 40%.** Đếm HS nộp bài luyện ngày 7 / HS bắt đầu ngày 1, tính mỗi em một lần. Tách nhóm GV giao và tự chọn, dự kiến 10 em mỗi nhóm.
- **PH chấp nhận giá ≥ 30%.** Cuối đợt gửi riêng T30 kèm trang đặt trước 79.000đ/tháng, chưa thu tiền. Sau 72 giờ tính số hộ chấp nhận / số hộ nhận thành công. Báo riêng số đặt trước, phỏng vấn 5–8 PH gồm cả người từ chối.
- **Đề trước/sau:** 2 đề thi thử tương đương (B4), làm ở ngày 1 và ngày 14.
- Nút "Góp ý" trong app; họp nhanh hằng ngày với giáo viên phụ trách; sửa lỗi trong 24 giờ.

## Ngoài phạm vi đợt này

P1 gồm C5, nhập ảnh rõ cho GV và phân tích mở rộng T17. P2 gồm AI trên máy, OCR ảnh khó, chấm Viết, đọc to và bản desktop V-Eco.

## Tệp chính sẽ đụng tới

- Máy chủ: `server/crates/readclue-server/src/{api.rs→routes/*, grading.rs, text.rs, content.rs}`, `server/crates/llm-gateway/src/{sealed.rs, local_model.rs, fake.rs}`, `server/migrations/0002_*.sql`…, bin mới `eval-grading`, `draft-content`.
- Web: `web/src/pages/{Practice,Home,Placement,Teacher,ReviewQuestions}.tsx`, `web/src/progress.ts`, mới `pages/Onboarding.tsx`, `pages/Exam.tsx`, `pages/Import.tsx`, service worker.
- Nội dung: `content/seed/*.json` (lên 60–120 bài), `content/eval/grading.jsonl`.
- Triển khai: `server/Dockerfile`, `deploy/` (chép từ VietNotion).

## Kiểm chứng

- Mỗi đợt: `cargo test`, `npm test`, `seed --check` xanh trong CI; test API tích hợp với Postgres.
- Đợt A: `eval-grading` đạt ngưỡng (≥ 85% khớp đạt/không đạt, sai số ≤ 0,2) **trước khi** bật AI chấm cho học sinh; test `no_bypass.rs` vẫn xanh.
- Đợt B: `seed --check` cho 60 bài; tương quan mức tính ra với lớp ≥ 0,6.
- Đợt C–D kiểm vòng sửa, điểm lần đầu và báo cáo D5 trên lớp mẫu ở 1280px và 390px. Kiểm chế độ máy bay khi triển khai C5 ở P1.
- Đợt E: chạy toàn bộ kịch bản demo trên bản đã triển khai, 2 lần liên tiếp không lỗi.
- Thử nghiệm báo cáo đủ bốn chỉ số ở F, số đặt trước, tỉ lệ câu AI được duyệt, chênh điểm trước/sau và lỗi đã sửa.

## Rủi ro

- Gemini chấm tiếng Việt chưa đạt ngưỡng → giữ chấm từ khoá + giáo viên sửa điểm; thử thêm mô hình khác bằng cùng bộ đo (chỉ đổi `READCLUE_LLM_*`).
- Không đủ văn bản hợp lệ → dồn vào văn bản nhóm tự viết và D2 (văn bản riêng của giáo viên).
- Luồng phụ huynh đồng ý chưa được duyệt → lùi thử nghiệm, không lùi demo.
- Nếu trễ, cắt theo thứ tự C5 (offline, P1) → C6 → D4. Giữ B4 Đọc hiểu, vòng sửa và báo cáo D5 trong demo. Chấm Viết đã để P2.
