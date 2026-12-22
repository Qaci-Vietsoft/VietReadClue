# T33 · Bảng điểm "ai cần chú ý", giáo viên kiểm và sửa từng ý AI chấm, xuất CSV

- **Mức** P0, đợt 2 (roadmap D3), UC-06, chỉ số E1 và E2
- **Ai làm** Agent (người cùng giáo viên kiểm thử trên lớp mẫu)
- **Trạng thái** Chưa làm
- **Ước lượng** 3–4 ngày
- **Phụ thuộc** T23 (kết quả chấm từng ý), T27 (tài khoản giáo viên, phân quyền theo lớp). Dùng điểm lần đầu/lần sửa của T26 nếu đã merge. Mở khoá T30.
- **Change OpenSpec** `openspec/changes/add-class-grading-review/`
- **Người nhận / PR** (điền khi bắt đầu)

## Mục tiêu

Khi cả lớp nộp, giáo viên thấy ngay kỹ năng yếu nhất của lớp, ai chưa nộp, ai đang tụt điểm; mở từng bài để đối chiếu từng ý AI chấm với lời học sinh, sửa ý sai, xác nhận đã kiểm và duyệt xong bài giao; tải CSV. App giữ phán định AI và phán định giáo viên để tính tỉ lệ ý sửa (E2) và phút từ bài nộp đầu đến duyệt xong (E1).

## Xong khi

- [ ] Ba thẻ hiện đúng trên dữ liệu kiểm thử: kỹ năng yếu nhất chỉ xét ô ≥ 5 câu từ ≥ 3 học sinh; chưa nộp liệt kê đúng 2/25 em và đánh dấu quá hạn; tụt điểm bắt được em 80% → 55%, bỏ qua em mới có 3 bài giao.
- [ ] Lọc theo bài giao áp cho bảng điểm, danh sách bài làm và thẻ; ô kỹ năng dùng điểm lần đầu, không dùng điểm lần sửa.
- [ ] Mở bài thấy từng ý AI chấm với cụm trích tô trong câu trả lời; đổi ý 2 sang đạt thì câu 50% → 100% và bảng điểm, danh sách bài giao của học sinh cập nhật; phán định và điểm AI ban đầu vẫn lưu.
- [ ] "Đã kiểm" ghi các ý chưa đổi là đồng ý với AI; "Độ khớp AI với thầy cô" hiện tỉ lệ ý sửa tách mô hình và từ khoá (40 ý đổi 6 → 15%) kèm độ phủ; "Duyệt xong" ghi phút từ bài nộp đầu (19:00 → 21:30 = 150 phút).
- [ ] CSV mở đúng tiếng Việt, chỉ có biệt danh, ô "=Mèo" không chạy thành công thức; lọc bài giao thì chỉ có dòng của bài đó.
- [ ] Giáo viên lớp khác mở, sửa, duyệt hay xuất dữ liệu của lớp này đều nhận 404; xoá học sinh (T27) xoá luôn phán định của em.

## Tệp liên quan

- `server/migrations/0007_grading_review.sql` (mới)
- `server/crates/readclue-server/src/routes/{gradebook.rs (mới),classroom.rs,mod.rs}`, `tests/api.rs`
- `web/src/pages/Teacher.tsx`, `web/src/api.ts`, thành phần chi tiết bài làm trong `web/src/components/`
- [Roadmap D3](../docs/roadmap.md), [UC-06 và phụ lục E1, E2](../docs/use-cases.md)

## Chia nhỏ (22/12/2026)

| Ticket | Giai đoạn | Việc | Feature | Nhóm task | Phụ thuộc |
|---|---|---|---|---|---|
| T33-2 | Draft | Thẻ “ai cần chú ý” | FR-091 | 3 | — (dùng bảng điểm hiện có) |
| T33-1 | MVP | GV sửa điểm từng ý | FR-090, FR-092 | 1, 2, 4 | T23-1, T27-2 |
| T33-3 | MVP | Duyệt xong, xuất CSV | FR-093, FR-094 | 5, 6, 7 | T33-1 |

Test case của từng phần: tab Test case trong `docs/readclue-features.xlsx`.
