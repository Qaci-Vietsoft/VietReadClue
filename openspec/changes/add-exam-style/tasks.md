# Tasks

## 1. Khung và bộ kiểm

- [x] 1.1 Trường `ky_thi`, `khoi`, `so_chu`, `dang` trong `exam.rs`; `upsert_exam` ghi kỳ thi, lớp, nguồn, dạng câu.
- [x] 1.2 Khung `cuoi-ki-1-lop-6-2026`, `cuoi-ki-1-lop-7-2026`; bổ sung `ha-noi-2026`.
- [x] 1.3 `exam_style.rs` và gọi trong `seed --check`. Kiểm: `cargo test --lib exam_style`.

## 2. Chấm

- [x] 2.1 `merge_model` theo mô hình; `RubricPoint.so_can`. Kiểm: `cargo test --lib grading`.
- [ ] 2.2 (Người) Giáo viên gán nhãn ít nhất 80 bài, đạt ngưỡng T24 rồi mới bật AI chấm.

## 3. Soạn đề

- [x] 3.1 `Task::DraftExam`, `draft-content --exam`. Kiểm: `cargo test --test draft_content`.
- [x] 3.2 4 đề nháp và `content/exams/PHIEU-DUYET.md`.
- [ ] 3.3 (Người) Giáo viên Ngữ văn duyệt 4 đề, chốt giả định của khung.

## 4. Bài luyện

- [x] 4.1 63 câu tự luận trong `content/seed/`, qua cùng bộ kiểm quá dễ.
- [x] 4.2 Quy tắc chọn câu trong `routes/practice.rs`. Kiểm: test API `bai_luyen_chuyen_sang_tu_luan_khi_ai_cham_bat`.
- [ ] 4.3 (Người) Giáo viên duyệt 63 câu trên `/duyet`.

## 5. Giao diện (đợt sau)

- [ ] 5.1 Đưa đề đúng khung lên đầu trang chủ, sau khi thay đổi đang dở trong `web/` được commit.
