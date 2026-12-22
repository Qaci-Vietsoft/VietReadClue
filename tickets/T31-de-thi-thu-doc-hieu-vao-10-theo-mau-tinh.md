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
