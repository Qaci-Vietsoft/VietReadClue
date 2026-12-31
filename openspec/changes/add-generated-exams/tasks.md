# Tasks

## 1. Format
- [x] 1.1 `thong_ke_format.py` và `docs/format-de.md` từ 248 đề thật.
- [x] 1.2 Mười khung mới trong `content/exams/templates/`. Kiểm: `cargo test --lib exam_style`.

## 2. Chọn tác phẩm
- [x] 2.1 Danh sách loại trừ SGK ba bộ, lớp 6–9, và `content/sgk/kiem_trung.py`. Kiểm: 30 văn bản, 0 trùng.
- [x] 2.2 30 văn bản cắt từ trang nguồn, phiếu `corpus/private/tac-pham/danh-sach.csv`. Kiểm: không có cụm 8 chữ trùng với đề, kho và trang SGK.
- [ ] 2.3 (Người) So mục lục loại trừ với sách in: danh sách lấy từ trang loigiaihay.com.

## 3. Soạn đề
- [x] 3.1 Bộ kiểm chống chép, đường nạp nội bộ, lời hỏi mẫu cho mô hình. Kiểm: test `exam_style`, `draft_content`, `api`.
- [x] 3.2 30 đề, 160 câu. Kiểm: `seed --check` không lỗi ở cả hai thư mục.
- [x] 3.3 Nhãn trên web theo loại bài đọc. Kiểm: vitest.

## 4. Người duyệt
- [ ] 4.1 (Người) Giáo viên duyệt 19 đề nhóm A (`content/exams/PHIEU-DUYET.md`) và 11 đề nhóm B (`corpus/private/de-moi/PHIEU-DUYET.md`).
- [ ] 4.2 (Người) Phiếu mù 6 đề mới, 6 đề thật (`corpus/private/de-moi/PHIEU-MU.md`).
- [ ] 4.3 (Người) Xác nhận quyền bốn tác giả mới trong `content/sources.json`: Nam Cao, Phan Bội Châu, Nguyễn Văn Vĩnh, Phan Khôi.
- [ ] 4.4 (Người) Xin phép 11 tác phẩm hiện đại (`corpus/private/tac-pham/XIN-PHEP.md`).
