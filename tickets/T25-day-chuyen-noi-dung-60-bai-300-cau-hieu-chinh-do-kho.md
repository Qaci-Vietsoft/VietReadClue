# T25 · Dây chuyền nội dung: 60 bài/300 câu, hiệu chỉnh độ khó

- **Mức** P0, đợt B (B1, B2, B3), đợt feature 1, chạy song song 2–3 tuần trước demo
- **Ai làm** Cả hai (agent: mã và soạn nháp; người: danh sách nguồn T02, biên tập, giáo viên duyệt)
- **Trạng thái** Chưa làm
- **Ước lượng** 4–5 ngày mã; 2–3 tuần nội dung song song
- **Phụ thuộc** T02 (người, danh sách nguồn). Cột giải thích phương án từ T23 (migration `0002`) cho task 4.3. Không migration riêng.
- **Change OpenSpec** `openspec/changes/add-content-pipeline/`
- **Người nhận / PR** (điền khi bắt đầu)

## Mục tiêu

Có đủ 60 bài (15 mỗi thể loại) và 300 câu đã duyệt trước demo tuần 3, mức độ khó đáng tin để xếp mức và gợi ý bài. AI soạn nháp đúng cấu trúc đề vào 10, giáo viên duyệt, câu đã duyệt nằm trong repo để bản triển khai nạp lại được. Đề thi thử (T31) dùng lại dây chuyền này.

## Xong khi

- [ ] `cargo run --bin draft-content -- <file.txt>` ghi tệp nháp có đúng 5 câu (2 NB trắc nghiệm, 1 TH trắc nghiệm, 1 TH trả lời ngắn, 1 VD 5–7 dòng) kèm rubric, căn cứ, giải thích từng phương án, và tệp qua `seed --check`; sai cấu trúc hai lần thì không ghi tệp và báo ô thiếu.
- [ ] Nạp tệp nháp (kể cả với `--approve-demo`) chỉ tạo câu `draft`/`ai`, học sinh không thấy; câu người duyệt đã sửa không bị ghi đè khi nạp lại; `seed --export-approved` ghi đúng câu đã duyệt về tệp và nạp vào cơ sở dữ liệu trống giữ trạng thái duyệt.
- [ ] Test CI tính tương quan hạng giữa mức tính ra và lớp trên tập kiểm giữ riêng lớp 6–9 ≥ 0,6; repo không chứa văn bản ViMMRC.
- [ ] `seed --check` từ chối tác giả còn thời hạn bảo hộ hoặc chưa có trong `content/sources.json`, và báo cáo độ phủ cho thấy ≥ 60 bài (15 mỗi thể loại, không tính bài SGK), ≥ 300 câu đã duyệt, mỗi mức 2–9 có ≥ 3 câu xếp mức.
- [ ] Trên giao diện thật (390px và 1280px), nạp `content/seed/` vào cơ sở dữ liệu trống: thư viện có ≥ 15 bài mỗi thể loại, bài xếp mức đi đủ 8 câu qua nhiều mức.

## Tệp liên quan

- [Change OpenSpec](../openspec/changes/add-content-pipeline/) (proposal, design, specs `content/corpus`, `content/question-drafting`, tasks)
- [Đợt B1–B3](../docs/roadmap.md), [UC-01, UC-03, UC-05](../docs/use-cases.md)
- `server/crates/readclue-server/src/{content.rs,text.rs,bin/seed.rs}`, mới `src/drafting.rs`, `bin/draft-content.rs`, `bin/calibrate-difficulty.rs`, `src/syllable_freq.tsv`, `src/difficulty_model.json`
- `server/crates/llm-gateway/src/local_model.rs` (lời nhắc `DraftQuestions`, chung tệp với T23)
- `content/sources.json`, `content/drafts/`, `content/seed/`, `content/eval/difficulty.csv`
- [T02](T02-lap-danh-sach-nguon-ngu-lieu-duoc-phep-dung-ban-quyen.md), [T04](T04-do-kho-van-ban-am-tiet-do-dai-cau-tu-hiem-va-hieu-chinh.md), T31 dùng lại `draft-content`

## Chia nhỏ (22/12/2026)

| Ticket | Giai đoạn | Việc | Feature | Nhóm task | Phụ thuộc |
|---|---|---|---|---|---|
| T25-1 | Draft | Danh sách nguồn được phép dùng | FR-030 | 1 | — |
| T25-2 | Draft | Lệnh soạn đề, nạp và xuất câu đã duyệt | FR-032, FR-033 | 3, 4 | — (merge sau T23-1 vì cùng sửa lời nhắc soạn câu) |
| T25-3 | MVP | Hiệu chỉnh độ khó | FR-031 | 2 | T25-1 |
| T25-4 | MVP | Lô 1: 30 bài truyện, thơ | FR-034 | 5 | T25-2 |
| T25-5 | MVP | Lô 2: 30 bài nghị luận, thông tin | FR-035 | 5 | T25-2 |

Test case của từng phần: tab Test case trong `docs/readclue-features.xlsx`.
