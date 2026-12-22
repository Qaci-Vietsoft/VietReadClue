# T32 · Giáo viên nhập văn bản riêng: AI soạn 5 câu, duyệt và giao lớp

- **Mức** P0, đợt 2 (roadmap D2), UC-05, chỉ số E1
- **Ai làm** Agent (người kiểm chất lượng câu AI trên văn bản thật)
- **Trạng thái** Chưa làm
- **Ước lượng** 3 ngày
- **Phụ thuộc** T27 (tài khoản giáo viên, phân quyền theo lớp). Dùng lời nhắc soạn câu hiện có; theo T25 nếu cấu trúc 5 câu đổi; trần lượt gọi theo T23.
- **Change OpenSpec** `openspec/changes/add-teacher-import/`
- **Người nhận / PR** (điền khi bắt đầu)

## Mục tiêu

Giáo viên dán văn bản hoặc chọn PDF có lớp chữ, AI soạn 5 câu theo 3 mức kèm rubric từng ý, giáo viên sửa và duyệt ngay trên màn duyệt rồi giao cho lớp. Văn bản thuộc riêng giáo viên, không vào kho chung. App ghi phút từ lúc dán đến lúc giao và câu nào được duyệt nguyên, sửa hay loại, làm số liệu cho E1 và UC-05.

## Xong khi

- [ ] Dán một bài nghị luận lớp 9 → 5 câu nháp nguồn `ai` hiện trên màn duyệt; PDF chỉ có ảnh bị báo "không có lớp chữ" và không gửi gì lên máy chủ; không có mô hình hoặc hết trần thì văn bản vẫn lưu, giao diện báo rõ và giáo viên tự thêm câu được.
- [ ] Văn bản riêng không có trong thư viện, bài xếp mức, hàng duyệt bằng khoá duyệt; người ngoài lớp, học sinh lớp khác và giáo viên khác nhận 404 ở mở văn bản, nộp bài và kiểm đáp án (test API).
- [ ] Giáo viên sửa và duyệt câu bằng tài khoản, không cần khoá duyệt; giáo viên khác sửa câu đó nhận 404; giao văn bản chưa có câu duyệt bị từ chối.
- [ ] Học sinh lớp được giao làm và được chấm như bài từ kho, không thấy đáp án trước khi nộp.
- [ ] Danh sách "Văn bản của tôi" hiện phút soạn đến giao (dán 8:00, giao 8:12 → 12 phút) và đếm được câu duyệt nguyên / sửa rồi duyệt / loại.
- [ ] Văn bản có số điện thoại: mô hình chỉ nhận chỗ giữ (test với nhà cung cấp giả).

## Tệp liên quan

- `server/migrations/0006_teacher_passages.sql` (mới)
- `server/crates/readclue-server/src/routes/{teacher_content.rs (mới),review.rs,practice.rs,classroom.rs,mod.rs}`, `tests/api.rs`
- `web/src/pages/{Import.tsx (mới),ReviewQuestions.tsx,Teacher.tsx}`, `web/src/{api.ts,App.tsx}`
- [Roadmap D2](../docs/roadmap.md), [UC-05 và phụ lục E1](../docs/use-cases.md)

## Chia nhỏ (22/12/2026)

| Ticket | Giai đoạn | Việc | Feature | Nhóm task | Phụ thuộc |
|---|---|---|---|---|---|
| T32-1 | MVP | Văn bản riêng của GV, soạn nháp | FR-080, FR-081 | 1, 2, 3 | T27-2 |
| T32-2 | MVP | Duyệt, giao bài, nhập PDF | FR-083, FR-082 | 4, 5, 6 | T32-1 |

Test case của từng phần: tab Test case trong `docs/readclue-features.xlsx`.
