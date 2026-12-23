# T28 · Triển khai bản demo, lớp mẫu và kịch bản 7 phút

- **Mức** P0, đợt E, cuối tuần 3
- **Ai làm** Cả hai
- **Trạng thái** Đang làm (T28-1 mở PR, T28-2 chưa làm)
- **Ước lượng** 2 ngày
- **Phụ thuộc** Mọi change đợt 1–2 (T23, T24, T25, T26, T27, T31, T32, T33, T34) và T30.
- **Change OpenSpec** `openspec/changes/deploy-demo/`
- **Người nhận / PR** T28-1: PR #18 (nhánh `feat/t28-1-ban-mang`)

## Mục tiêu

Đưa ReadClue lên mạng (Cloudflare Pages + Azure Container Apps + Neon Singapore, khoá Gemini trong secret) để demo cho mentor/hội đồng trên một lớp mẫu giả lập 25 học sinh, theo kịch bản 7 phút đi qua vòng học UC-01 → 02 → 03 → 05 → 06 → 08. Bản demo chạy ở chế độ dữ liệu giả lập trên cơ sở dữ liệu riêng, nên không bao giờ lẫn với dữ liệu học sinh thật của đợt F.

## Xong khi

- [ ] `https://<pages>/api/health` trả `db=true, model=true, demo=true` và mã phiên bản; gọi thẳng địa chỉ máy chủ (không qua Pages) bị 403; tải lại một trang con không 404.
- [ ] Không tìm thấy khoá mô hình hay chuỗi kết nối trong repo, gói `web/dist`, nhật ký hay phản hồi API (quét bí mật xanh trong CI).
- [ ] Trên bản demo mọi trang có biểu ngữ "Dữ liệu giả lập", học sinh nhập mã lớp bị từ chối, nút gửi báo cáo PH bị khoá.
- [ ] `seed --demo --teacher-email <email>` tạo GV mẫu (người trình bày đăng nhập Google vào được) và lớp mẫu 25 HS, lịch sử 14 ngày, bảng lớp đủ ba màu, có HS cần chú ý và HS chưa có bài; chạy lại cho đúng dữ liệu như cũ; chạy trên cơ sở dữ liệu có lớp thật thì dừng không ghi gì.
- [ ] Chạy `docs/demo-script.md` hai lần liên tiếp trên bản triển khai, mỗi lần ≤ 7 phút, không lỗi, ở 1280px và 390px; khi mô hình lỗi kịch bản vẫn đi tiếp bằng chấm từ khoá có báo.

## Tệp liên quan

- [Change OpenSpec `deploy-demo`](../openspec/changes/deploy-demo/) (proposal, spec `platform/deployment`, design, tasks)
- Mã dự kiến: `server/Dockerfile`, `server/.dockerignore`, `deploy/` (`README.md`, `build-pages.sh`, `pages/functions/api/[[path]].js`, `pages/_headers`), `server/crates/readclue-server/src/{demo.rs,routes/mod.rs,main.rs}`, `src/bin/seed.rs`, `content/demo/answers.json`, `web/src/App.tsx`
- [Kịch bản demo](../docs/demo-script.md) (tạo trong change này)
- [Đợt E và kiểm chứng](../docs/roadmap.md)
- [Mẫu triển khai VietNotion](../../27.VietNotion/deploy/README.md)

## Chia nhỏ (22/12/2026)

| Ticket | Giai đoạn | Việc | Feature | Nhóm task | Phụ thuộc |
|---|---|---|---|---|---|
| T28-1 | Draft | Đưa bản hiện tại lên mạng | FR-120, FR-121, FR-122 | 1, 2, 3 | — |
| T28-2 | MVP | Lớp mẫu và kịch bản demo | FR-123, FR-124 | 4, 5, 6 | Các ticket MVP khác |

Test case của từng phần: tab Test case trong `docs/readclue-features.xlsx`.
