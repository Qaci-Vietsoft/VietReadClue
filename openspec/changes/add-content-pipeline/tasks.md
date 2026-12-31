# Tasks

## 1. Nguồn hợp lệ và định dạng tệp (B1)

- [ ] 1.1 (Người, T02) Lập `content/sources.json`: tác giả hết bảo hộ kèm năm mất và nguồn bản in/số hoá gợi ý, nhóm văn học dân gian, quy ước văn bản nhóm tự viết (người biên tập, ghi "AI viết nháp" nếu có). Kiểm: mentor hoặc người phụ trách nội dung ký duyệt danh sách trong PR.
- [x] 1.2 Mở rộng `SeedPassage`/`SeedQuestion` trong `content.rs` với `in_textbook`, `editor`, `id`, `origin`, `review` (serde default); `choice_explanations` dùng trường T23 đã thêm (nếu T23 chưa merge thì thêm trường cùng định dạng T23 D9). Kiểm: `cargo run --bin seed -- ../content/seed --check` vẫn qua với 9 tệp cũ; test đọc tệp có đủ trường mới.
- [x] 1.3 Thêm vào `content::check` kiểm nguồn/ghi chú giấy phép, tác giả `public-domain` có trong `sources.json` và năm mất + 50 < năm hiện tại, `original` có `editor`. Kiểm: test `cargo test -p readclue-server content::` có ca tác giả mất 1980 bị từ chối, tác giả thiếu trong danh sách bị từ chối, văn bản `original` có người biên tập được nhận.
- [x] 1.4 Điền `in_textbook: true` cho 2 bài trong SGK, `editor` cho bài `original`, điền sẵn tác giả của 9 tệp vào `sources.json` để người xác nhận ở 1.1. Kiểm: `seed --check` qua. **(sources.json còn chờ người phụ trách nội dung xác nhận ở 1.1)**

## 2. Hiệu chỉnh độ khó (B3)

- [ ] 2.1 Dựng `src/syllable_freq.tsv` từ kho tiếng Việt mở (ghi nguồn, giấy phép, ngày lấy ở đầu tệp; chỉ bảng đếm). Kiểm: tệp < 1 MB, không có câu văn nào; test nạp bảng và tra được "mùa", "thu".
- [ ] 2.2 Viết lại `text.rs::features` dùng bảng tần suất và hệ số từ `src/difficulty_model.json`; xoá `common_syllables.txt`. Kiểm: test cũ về độ khó, test âm tiết ngoài bảng (mức trong 1–10), test NFC/NFD cùng mức đều xanh.
- [ ] 2.3 Bin `calibrate-difficulty` khớp OLS theo nhãn lớp (ViMMRC 2.0 đọc từ thư mục ngoài repo + `content/seed`), ghi `difficulty_model.json` và `content/eval/difficulty.csv` (đặc trưng, lớp, tập train/test, không văn bản). Kiểm: chạy lệnh in hệ số và Spearman trên tập test; `git grep` không thấy văn bản ViMMRC trong repo.
- [ ] 2.4 Test CI đọc `difficulty.csv` + `difficulty_model.json`, tính Spearman trên tập test lớp 6–9, fail khi < 0,6. Kiểm: `cargo test -p readclue-server tuong_quan_hang` xanh với hệ số đã commit; sửa tay một hệ số cho tương quan rơi dưới ngưỡng thì test đỏ.
- [ ] 2.5 Ghi trong `docs/` hoặc đầu `difficulty_model.json` cách chạy lại hiệu chỉnh và ánh xạ lớp → mức. Kiểm: người khác chạy lại theo hướng dẫn ra cùng hệ số (hạt giống cố định).

## 3. Lệnh `draft-content` (B2)

- [x] 3.1 Tạo `src/drafting.rs`: chuyển `parse_drafts` từ `routes/review.rs` sang (đọc cả mảng trần lẫn `{"cau": [...]}`), thêm `validate_structure` theo spec (thứ tự 5 câu, 4 lựa chọn, đủ giải thích phương án, rubric 2–4 ý, trọng số dương, gợi ý không chứa từ khoá của chính ý theo âm tiết không dấu, căn cứ trong khoảng). Kiểm: test đơn vị cho từng lỗi cấu trúc (thiếu TH trả lời ngắn, thiếu giải thích một phương án sai, giải thích phương án sai chứa nguyên văn đáp án, gợi ý lộ "tĩnh lặng", gợi ý "mua thu" lộ "mùa thu", căn cứ câu 40/12); test API review hiện có vẫn xanh.
- [x] 3.2 Cập nhật lời nhắc `Task::DraftQuestions` trong `llm-gateway/src/local_model.rs` (thứ tự 5 câu, `trong_so`, gợi ý không lộ từ khoá, câu 5 viết 5–7 dòng, trả `{"cau": [...]}`). Thống nhất với T23 trước khi merge. Kiểm: test `instructions` của llm-gateway xanh; `no_bypass.rs` xanh.
- [x] 3.3 Bin `draft-content`: đọc front matter + thân văn bản, từ chối giấy phép/nguồn sai và văn bản dài hơn giới hạn đầu vào trước khi gọi mô hình, gửi qua `gateway_from_env()`, thử lại 1 lần kèm danh sách ô thiếu, đổi số câu căn cứ thành trích dẫn, cấp `id` uuid, `origin: "ai"`, chạy `content::check`, ghi `content/drafts/<slug>.json`. Kiểm: test tích hợp với `FakeProvider` (fake.rs) cho ca thành công, ca sai cấu trúc hai lần (không ghi tệp, báo ô thiếu), ca chưa cấu hình mô hình, ca văn bản có họ tên (provider chỉ thấy chỗ giữ).
- [ ] 3.4 Chạy thử với Gemini trên 3 văn bản (1 thơ, 1 truyện, 1 nghị luận). Kiểm: 3 tệp nháp qua `seed --check`; ghi số lần thử lại và thời gian vào PR.

## 4. Nạp, duyệt và xuất

- [x] 4.1 `content::upsert` nạp câu có `id` theo mã (không ghi đè câu có `reviewed_at` mới hơn bản ghi duyệt của tệp), `approved` khi có `review`, `origin = 'ai'` luôn `draft` dù có `--approve-demo`; câu không có `id` giữ hành vi cũ. Kiểm: test API với Postgres (`tests/api.rs`): nạp tệp nháp với `--approve-demo` → 5 câu `draft`/`ai`, không có trong `GET /api/passages/:id`; sửa một câu qua `PATCH /api/review/questions/:id` rồi nạp lại → bản sửa còn nguyên.
- [x] 4.2 `seed --export-approved <dir> [--to <dir>]`: ghi câu `approved` (trừ nguồn `teacher`) về tệp theo `slug`, nhãn người duyệt ẩn danh, căn cứ bằng trích dẫn, chạy `check` trước khi ghi. Kiểm: test với Postgres: duyệt 4 câu, loại 1, xuất → tệp có đúng 4 câu; nạp tệp đó vào cơ sở dữ liệu trống → 4 câu `approved` đúng người duyệt và thời điểm.
- [x] 4.3 (Chờ T23 merge `0002`) Ghi và xuất `choice_explanations` qua cột cùng tên. Kiểm: test với Postgres: nạp tệp có giải thích phương án, xuất lại giữ nguyên nội dung.
- [x] 4.4 `seed --check` in báo cáo độ phủ (thể loại × lớp không tính `in_textbook`, câu đã duyệt theo tệp, câu xếp mức mỗi mức 1–10, cảnh báo 60/15/300/≥ 3 mỗi mức 2–9); thêm `--db` để so số câu đã duyệt trong kho với trong tệp. Kiểm: test đơn vị tạo kho giả có mức 8 chỉ 2 câu xếp mức → có dòng "mức 8: 2/3"; 61 văn bản có 2 bài SGK → báo 59 và cảnh báo.

## 5. Đạt mục tiêu nội dung trước demo

- [ ] 5.1 (Người + agent) Chọn và chuẩn bị 60 văn bản (15 mỗi thể loại, rải lớp 6–9, ưu tiên ngoài SGK) theo `sources.json`; văn bản nhóm tự viết qua người biên tập. Kiểm: `seed --check` báo đủ 15 mỗi thể loại, không cảnh báo nguồn.
- 28/12/2026: lô nháp đầu 12 văn bản, 60 câu ở `content/drafts/` (mỗi thể loại 3 bài), agent soạn trực tiếp, chưa qua `draft-content`. Lúc ấy kho còn thiếu 33 văn bản ngoài SGK; chờ góp ý về giọng văn của lô này rồi soạn tiếp.
- 31/12/2026: thêm 20 văn bản, nay `content/drafts/` có 32 văn bản, 160 câu tự luận. Kho có 47/60 văn bản ngoài SGK (truyện 11, thơ 12, nghị luận 12, thông tin 12), còn thiếu 13; agent soạn trực tiếp, chưa qua `draft-content`, chưa có người duyệt.
- [ ] 5.2 (Agent) Chạy `draft-content` cho 60 văn bản vào `content/drafts/`. Kiểm: 60 tệp nháp qua `seed --check`.
- [ ] 5.3 (Người, giáo viên) Duyệt, sửa hoặc loại câu trên `/duyet`, soạn bù câu bị loại; xuất về `content/seed/` sau mỗi buổi duyệt. Kiểm: báo cáo độ phủ đạt ≥ 300 câu đã duyệt, mỗi mức 2–9 có ≥ 3 câu xếp mức; ghi tỉ lệ duyệt nguyên/sửa/loại vào PR cho T29.
- [ ] 5.4 Kiểm bản chạy: nạp `content/seed/` vào cơ sở dữ liệu trống, mở `/xep-muc` và `/thu-vien`. Kiểm: bài xếp mức đi đủ 8 câu ở nhiều mức khác nhau; thư viện lọc theo thể loại thấy ≥ 15 bài mỗi thể loại; trên 390px và 1280px.

## Workflow follow-up

- Sau khi review xong và merge: `openspec archive add-content-pipeline`.
- Lệnh archive ghi capability mới vào `openspec/specs/question-drafting/` một cấp: chuyển thư mục đó vào `openspec/specs/content/question-drafting/` và kiểm `openspec list --specs` thấy `content/question-drafting`, `content/corpus` đã cập nhật.
- Cập nhật trạng thái T25 trong `tickets/README.md` và tệp ticket.
