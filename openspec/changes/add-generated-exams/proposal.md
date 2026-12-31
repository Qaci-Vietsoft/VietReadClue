# Proposal

## Why

Kho đề đã có 248 đề thật (`add-exam-bank`, Phase 1). Bước tiếp theo là ra đề mới cùng cách hỏi, trên văn bản học sinh chưa gặp trong sách giáo khoa hay trong đề cũ. Ở đợt này văn bản đọc phải là tác phẩm có thật, đã công bố. Văn bản do AI viết để sau.

## What Changes

- **Format rút từ đề thật.** Thống kê số câu, điểm, mức, dạng câu và độ dài theo kỳ thi, lớp, thể loại (`docs/format-de.md`), rồi lập thêm 10 khung trong `content/exams/templates/`. Khung ghi rõ cỡ mẫu và chỗ giả định, không nhận là ma trận chính thức.
- **Danh sách loại trừ SGK.** `content/sgk/danh-sach-loai-tru.json` gồm mục lục Ngữ văn 6–9 của ba bộ sách và script so tên bài.
- **30 đề mới.** 19 đề trên tác phẩm hết bảo hộ (`content/exams/`), 11 đề trên tác phẩm hiện đại chưa xin phép (chỉ ở `corpus/private/`).
- **Bộ kiểm.** Câu hỏi chép lời của đề thật bị từ chối. Văn bản chưa rõ quyền chỉ nạp được từ `corpus/private/`.
- **Nhãn.** Đề dùng tác phẩm thật ghi "Tác phẩm của …; câu hỏi do AI soạn, giáo viên đã duyệt."

## Capabilities

### New Capabilities

- `content/generated-exams`: đề mới trên tác phẩm đã công bố: chọn văn bản, khung rút từ đề thật, chống chép, quyền sử dụng, nhãn và duyệt.

### Modified Capabilities

- (không có)

## Impact

- Máy chủ: `content.rs`, `exam.rs`, `exam_style.rs`, `drafting.rs`, `bin/seed.rs` (`--templates`), `bin/draft_content.rs`, `routes/exam.rs` (`tac_gia_that`). Không có migration.
- Web: `exam.ts`, `api.ts`, trang Kho đề và trang làm đề.
- Người: giáo viên duyệt câu hỏi và phiếu mù; xác nhận bốn tác giả mới trong `content/sources.json`; xin phép 11 tác phẩm hiện đại.
- Ngoài phạm vi: tác phẩm AI viết, chấm phần Viết, giọng và bài giảng cho các văn bản này.
