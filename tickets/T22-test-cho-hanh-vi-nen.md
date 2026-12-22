# T22 · Test cho các phần đã có

- **Mức** P0, giai đoạn Draft
- **Ai làm** Agent
- **Trạng thái** Chưa làm
- **Ước lượng** 2 ngày công
- **Phụ thuộc** Không. Nên merge trước các ticket máy chủ khác.
- **Change OpenSpec** `openspec/changes/add-baseline-specs/`
- **Người nhận / PR** (điền khi bắt đầu)

## Mục tiêu

Viết test cho các phần P0 đã có (xếp mức, ôn câu sai, lớp học, duyệt câu, chấm bài, gateway) theo 13 task của `add-baseline-specs`, rồi archive change đó. Có lưới an toàn này thì các ticket sau sửa code mà không sợ làm hỏng phần cũ.

## Xong khi

- [ ] 13 task test xanh trên CI.
- [ ] TC-001-1 → TC-001-3 đạt (tab Test case trong `docs/readclue-features.xlsx`).
- [ ] `openspec archive add-baseline-specs`, chuyển thư mục về đúng nhóm.
