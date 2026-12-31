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
- [ ] 3.3 (Người) Giáo viên Ngữ văn duyệt 10 đề, chốt giả định của khung.
- [x] 3.4 Thêm 6 đề nháp (lớp 6, 7, 9 mỗi lớp 2 đề). Kiểm: `seed -- ../content/exams --check`, test API `de_nhap_trong_kho_an_toi_khi_duyet_du_va_cham_dung_thang`.
- [ ] 3.5 (Người) Giáo viên cung cấp ma trận cuối kì lớp 8 để lập khung và soạn đề lớp 8.

## 4. Bài luyện

- [x] 4.1 63 câu tự luận trong `content/seed/`, qua cùng bộ kiểm quá dễ.
- [x] 4.2 Bài luyện chỉ có tự luận dù AI chấm bật hay tắt (`routes/practice.rs`). Kiểm: test API `bai_luyen_chi_co_tu_luan_du_ai_cham_bat_hay_tat`.
- [x] 4.4 Bỏ trắc nghiệm khỏi `content/seed`, `content/drafts`; mỗi bài đủ 2 nhận biết, 2 thông hiểu, 1 vận dụng và qua bộ kiểm quá dễ. Kiểm: `seed -- ../content/seed --check`, `seed -- ../content/drafts --check`.
- [x] 4.5 Nạp tệp mới rút câu cũ mà không mất bài đã nộp. Kiểm: test API `nap_tep_moi_rut_trac_nghiem_ma_khong_mat_bai_da_nop`.
- [x] 4.6 Xếp mức bằng câu tự luận, `POST /api/questions/:id/check` nhận `text`. Kiểm: test API `de_xep_muc_khong_lo_dap_an`.
- [x] 4.7 Giáo viên và người duyệt không thêm, không duyệt được câu trắc nghiệm mới. Kiểm: test API `nhap_soan_duyet_giao_va_chi_lop_duoc_giao_xem`, `duyet_cau_hoi_kiem_hop_le`.
- [ ] 4.3 (Người) Giáo viên duyệt 73 câu của bài đang mở trên `/duyet` (phiếu: `content/PHIEU-DUYET.md`, phần 1).

## 5. Giao diện (đợt sau)

- [x] 5.1 Đưa đề đúng lớp lên đầu trang chủ (`ExamInvite`), đề luyện đứng đầu Kho đề, có nhãn AI. `GET /api/exams` trả thêm `khoi`, `ky_thi`, `loai`. Kiểm: `vitest run src/components/ExamInvite.test.tsx`.
