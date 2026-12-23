# T27 · Tài khoản giáo viên: đăng nhập Google, nhiều lớp, vào lớp bằng link/QR

- **Mức** P0, đợt 1 (roadmap D1, D4), UC-05, UC-06
- **Ai làm** Agent (người tạo dự án Firebase và kiểm trên điện thoại)
- **Trạng thái** Đang làm: T27-1 xong; T27-2 (nhiều lớp, phân quyền, xoá HS) xong ở nhánh `feat/t27-2-nhieu-lop-phan-quyen`; T27-3 (link/QR) chưa làm
- **Ước lượng** 3–4 ngày
- **Phụ thuộc** T22 (`add-baseline-specs`). Mở khoá T32, T33, T30, T28.
- **Change OpenSpec** `openspec/changes/add-teacher-accounts/`
- **Người nhận / PR** Agent · T27-2: https://github.com/Qaci-Vietsoft/VietReadClue/pull/20

## Mục tiêu

Giáo viên đăng nhập bằng Google thay cho khoá chép tay, quản lý nhiều lớp trong một tài khoản và nhận lại lớp cũ bằng khoá. Học sinh vào lớp bằng link hoặc QR, vẫn không có tài khoản. Giáo viên xoá được học sinh cùng toàn bộ bài làm của em đó. Đây là định danh mà T32 (văn bản riêng) và T33 (duyệt điểm từng ý) dựa vào.

## Xong khi

- [x] Giáo viên đăng nhập Google, tạo 2 lớp và chỉ thấy lớp của mình; giáo viên khác mở bảng điểm hay bài làm của lớp đó nhận 404 (test API hai giáo viên).
- [ ] Token Google hết hạn, sai dự án hoặc email chưa xác minh bị từ chối; đăng xuất xong mã phiên cũ trả 401; chưa cấu hình đăng nhập thì chức năng giáo viên trả 503 còn luyện tự do vẫn chấm.
- [x] Nhập khoá giáo viên cũ nhận được lớp kèm đủ học sinh và bài làm; khoá dùng lại bị từ chối với cùng lời báo như khoá sai; khoá cũ không còn mở bảng điểm.
- [ ] Học sinh quét QR mở `/vao-lop/<MÃ>`, chỉ nhập biệt danh và xác nhận phụ huynh đồng ý; sau khi giáo viên đổi mã, link cũ báo hết hiệu lực còn học sinh đã vào vẫn thấy bài giao; QR sinh tại chỗ, không gọi dịch vụ ngoài.
- [ ] Giáo viên xoá học sinh đã nộp 3 bài: 3 bài biến khỏi máy chủ và bảng điểm, thiết bị của em báo không còn trong lớp, tiến độ tự luyện trên máy giữ nguyên.
- [ ] `cargo test -p llm-gateway` xanh với test mới `key_fetch_stays_a_single_fixed_get`; thêm khách mạng ở tệp khác của máy chủ thì test đỏ.

## Tệp liên quan

- `server/migrations/0003_teacher_accounts.sql` (mới)
- `server/crates/readclue-server/src/{auth.rs,google_keys.rs}` (mới), `lib.rs`, `main.rs`, `routes/{mod.rs,classroom.rs}`, `Cargo.toml`, `tests/api.rs`
- `server/crates/llm-gateway/tests/no_bypass.rs`
- `web/src/firebase.ts` (mới), `web/src/pages/{Teacher.tsx,ClassPage.tsx}`, `web/src/{api.ts,store.tsx,App.tsx}`
- Tham khảo: `27.VietNotion/vietnotion/crates/server/src/{auth.rs,google_keys.rs}`, `27.VietNotion/web/src/firebase.ts`
- [Roadmap D1, D4](../docs/roadmap.md), [UC-05, UC-06](../docs/use-cases.md)

## Chia nhỏ (22/12/2026)

| Ticket | Giai đoạn | Việc | Feature | Nhóm task | Phụ thuộc |
|---|---|---|---|---|---|
| T27-1 | Draft | Đăng nhập Google cho GV | FR-040 | 1, 2, 3 | — |
| T27-2 | MVP | Nhiều lớp, phân quyền, xoá HS | FR-041, FR-043 | 4, 6 | T27-1 |
| T27-3 | MVP | Vào lớp bằng link hoặc QR | FR-042 | 5 | T27-2 |

Test case của từng phần: tab Test case trong `docs/readclue-features.xlsx`.
