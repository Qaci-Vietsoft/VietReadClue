# T31 · Đề thi thử Đọc hiểu vào 10 theo mẫu tỉnh

- **Mức** P0, đợt B4, đợt feature 2, trước demo cuối tuần 3
- **Ai làm** Cả hai (agent: mã, soạn nháp đề; người: giáo viên chốt thời gian và phân mức, duyệt 2 đề)
- **Trạng thái** Chưa làm
- **Ước lượng** 4–5 ngày
- **Phụ thuộc** T23 (chấm từng ý `cham_y`), T25 (`draft-content`, nạp theo mã). Chế độ chữa cần T26 (lần làm, gợi ý); giao đề qua lớp cần T27. Migration `0005`.
- **Change OpenSpec** `openspec/changes/add-mock-exam/`
- **Người nhận / PR** (điền khi bắt đầu)

## Mục tiêu

Học sinh lớp 9 làm đề Đọc hiểu đúng mẫu Hà Nội 2026 có giờ, nhận điểm lần đầu theo thang /4 cùng nhận xét từng câu và điểm theo mức, rồi mới chữa bài (UC-01). Mẫu đề là dữ liệu nên thêm được TP.HCM, Thanh Hoá mà không đổi mã. Cung cấp điểm lần đầu theo thang của đề cho báo cáo phụ huynh T30 và hai đề tương đương cho đề trước/sau của T29.

## Xong khi

- [ ] Mẫu Hà Nội 2026 (5 câu 0,5+0,5+1+1+1 = 4) nạp được; mẫu khai sai tổng bị từ chối; test đơn vị cho mẫu 2 văn bản 3+1 và mẫu tổng 3 hiện điểm theo thang của mẫu.
- [ ] Đề chỉ hiện khi đủ câu đã duyệt đúng mức/loại; văn bản và câu của đề không có trong thư viện, xếp mức, và đường chấm bài luyện trả 400 với câu đề.
- [ ] Trên 390px và 1280px: đồng hồ đếm ngược, nhắc còn 5 phút, hết giờ tự nộp; tải lại trang giữ bài viết và thời gian còn lại đúng.
- [ ] Kết quả lần đầu hiện tổng theo thang (không làm tròn 0,25, ví dụ 0,67/1), bảng nhận biết/thông hiểu/vận dụng, ý đã nêu/còn thiếu từng câu, câu "điểm ước tính trên bài đã làm, không dự báo điểm thi thật"; sửa xong điểm lần đầu không đổi, điểm sau sửa ghi riêng.
- [ ] Học sinh trong lớp làm đề được giao: GV đọc được lần nộp đầu, điểm từng câu theo thang và thời gian làm; tự luyện không thêm hàng nào vào `submissions`.
- [ ] Có 2 đề Hà Nội tương đương đã duyệt trong `content/exams/`.

## Tệp liên quan

- [Change OpenSpec](../openspec/changes/add-mock-exam/) (proposal, design, spec `practice/mock-exam`, tasks)
- [B4 và đợt feature](../docs/roadmap.md), [UC-01 và "Giới hạn của đề thi thử"](../docs/use-cases.md)
- `server/migrations/0005_mock_exam.sql`, mới `server/crates/readclue-server/src/{exam.rs,routes/exam.rs}`; sửa nhỏ `routes/{mod.rs,practice.rs,classroom.rs}`, đường gợi ý của T26, `content.rs`, `bin/seed.rs`, `bin/draft-content.rs`
- `web/src/exam.ts`, mới `web/src/pages/{Exam,ExamList}.tsx`; sửa `App.tsx`, `pages/{ClassPage,Teacher,ProgressPage}.tsx`
- `content/exams/templates/ha-noi-2026.json`, `content/exams/*.json`
- [T25](T25-day-chuyen-noi-dung-60-bai-300-cau-hieu-chinh-do-kho.md), [T30](T30-bao-cao-phu-huynh-toi-thieu.md)

## Chia nhỏ (22/12/2026)

| Ticket | Giai đoạn | Việc | Feature | Nhóm task | Phụ thuộc |
|---|---|---|---|---|---|
| T31-2 | Draft | Làm đề có đồng hồ | FR-073 | 5 | — (dùng đề mẫu giả) |
| T31-1 | Draft | Mẫu đề thi thử, tách khỏi luyện tập | FR-070 | 1, 2, 3 | — |
| T31-4 | MVP | Chấm theo thang điểm đề | FR-072 | 4 | T23-1, T26-2, T31-1 |
| T31-5 | MVP | Chữa đề, GV giao đề cho lớp | FR-074, FR-075 | 6, 7, 8 | T26-5, T31-2, T31-4, T27-2 |
| T31-3 | MVP | 2 đề Hà Nội 2026 | FR-071 | 2 | T31-1, T25-2 |

## Cập nhật 26/12/2026: ra đề theo phong cách đề thật

Change [`add-exam-style`](../openspec/changes/add-exam-style/). Đã có: khung Hà Nội 2026, cuối kì I lớp 6 và 7; bộ kiểm chặn đề lệch khung và quá dễ; `draft-content --exam` (task 2.2); 4 đề nháp trong `content/exams/`, gồm 2 đề theo mẫu Hà Nội cho T31-3.

Còn chờ giáo viên Ngữ văn: duyệt theo [phiếu duyệt](../content/exams/PHIEU-DUYET.md), chốt các giả định trong khung.

Test case của từng phần: tab Test case trong `docs/readclue-features.xlsx`.
