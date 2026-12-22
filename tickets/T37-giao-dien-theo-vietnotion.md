# T37 · Giao diện theo hệ thiết kế của VietNotion

- **Mức** P0, giai đoạn Draft
- **Ai làm** Agent
- **Trạng thái** Đang làm
- **Ước lượng** 4 ngày công
- **Phụ thuộc** Không. Các ticket web (T26-1, T26-3, T34-1, T23-3, T31-2, T33-2) chờ ticket này merge.
- **Change OpenSpec** Không (chỉ đổi giao diện, không đổi hành vi)
- **Người nhận / PR** agent, nhánh `feat/t37-1-giao-dien-vietnotion`

## Mục tiêu

ReadClue nhìn và dùng giống VietNotion (cùng hệ thiết kế VietSoft trong V-Eco): thanh bên trái có icon, nền xám nhạt, thẻ trắng, màu nhấn chàm, chế độ sáng/tối/theo máy. Trên điện thoại dùng thanh mục dưới đáy. Giữ ý nghĩa màu riêng của việc đọc: căn cứ đúng tô vàng, câu em tô gạch xanh.

## Xong khi

- [ ] TC-150-1 → TC-150-3 đạt (tab Test case trong `docs/readclue-features.xlsx`).
- [ ] `npm test`, `npm run build` xanh; không đổi hành vi, đường dẫn, API.

## Chia nhỏ (22/12/2026)

| Ticket | Giai đoạn | Việc | Feature | Nhóm task | Phụ thuộc |
|---|---|---|---|---|---|
| T37-1 | Draft | Giao diện theo hệ thiết kế của VietNotion | FR-150 | — | — (các ticket web khác chờ ticket này merge) |

Test case của từng phần: tab Test case trong `docs/readclue-features.xlsx`.
