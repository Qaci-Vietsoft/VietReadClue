# T30 · Báo cáo phụ huynh tối thiểu

- **Mức** P0, đợt D5, trước demo cuối tuần 3
- **Ai làm** Cả hai
- **Trạng thái** Chưa làm
- **Ước lượng** —
- **Phụ thuộc** T31 (đề thi thử), T33 (bảng điểm, phán định từng ý), T34 (nhiệm vụ theo điểm yếu). Dữ liệu thật cần T14 và quy trình đồng ý ở T29.
- **Change OpenSpec** `openspec/changes/add-parent-report/`
- **Người nhận / PR** (điền khi bắt đầu)

## Mục tiêu

Từ bảng lớp, GV mở báo cáo riêng để PH biết con đang mất điểm ở đâu và chọn được một việc cho tuần tới. Phần này tách từ T17. Phân tích dài hạn và tự động hoá gửi báo cáo để sau thử nghiệm.

## Xong khi

- [ ] Từ bảng lớp (D3), chọn một HS trong lớp mẫu và xem đúng dữ liệu của em đó trong tuần đã chọn, không lẫn biệt danh, bài hay thứ hạng của bạn cùng lớp; GV lớp khác mở thì nhận "không tìm thấy".
- [ ] Hiện điểm Đọc hiểu ước tính trên đề thử theo thang của đề (Hà Nội /4) từ lần nộp đầu, tính theo phán định từng ý sau khi GV kiểm. Ghi riêng điểm sau sửa nếu có. Luôn kèm câu không dự báo điểm thi thật.
- [ ] Nêu một kỹ năng còn yếu nhất kèm thể loại, số câu quan sát (≥ 3), số câu thiếu ý, ví dụ thiếu ý bằng gợi ý của ý (không lộ từ khoá) và một bài luyện tiếp theo cùng thể loại. Nếu thiếu dữ liệu, ghi "chưa đủ bài để nhận xét" thay vì tự suy đoán.
- [ ] Báo cáo cho GV xem trước: nút "Đã kiểm" khoá khi còn ý đề thử chưa kiểm; bản đã kiểm được chốt. Chỉ đánh dấu gửi khi hồ sơ đồng ý ghi kênh nhận báo cáo (đợt F, T29); trước đó nút gửi khoá kèm lý do.
- [ ] Không yêu cầu mua hay đăng ký để xem báo cáo; T29 đo phản hồi giá riêng. Xoá HS hoặc rút đồng ý thì xoá luôn mọi báo cáo của em đó.
- [ ] T28 trình diễn được trong một phút trên điện thoại (390px) và máy tính (1280px) với dữ liệu giả lập, kể cả trường hợp chưa có bài.

## Tệp liên quan

- [Change OpenSpec `add-parent-report`](../openspec/changes/add-parent-report/) (proposal, spec `classroom/parent-report`, design, tasks)
- Mã dự kiến: `server/crates/readclue-server/src/report.rs`, `src/routes/parent_report.rs`, `server/migrations/0008_parent_reports.sql`, `web/src/pages/ParentReport.tsx`, nút ở `web/src/pages/Teacher.tsx`
- [UC-08, báo cáo mẫu và phép đo E4](../docs/use-cases.md)
- [Đợt D, E và F](../docs/roadmap.md)
- [T17 và các phụ thuộc](README.md)

## Chia nhỏ (22/12/2026)

| Ticket | Giai đoạn | Việc | Feature | Nhóm task | Phụ thuộc |
|---|---|---|---|---|---|
| T30-1 | MVP | Tính báo cáo phụ huynh | FR-110 | 1 | T31-4, T33-1, T34-1 (viết trước được với dữ liệu mẫu) |
| T30-2 | MVP | Màn báo cáo phụ huynh | FR-111, FR-112 | 2, 3, 4 | T30-1 |

Test case của từng phần: tab Test case trong `docs/readclue-features.xlsx`.
