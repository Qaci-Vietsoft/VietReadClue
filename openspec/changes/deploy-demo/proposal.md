# Proposal

## Why

Cuối tuần 3 phải demo cho mentor/hội đồng (roadmap mục E), nhưng ReadClue mới chạy trên máy cá nhân (`docker compose` + `cargo run` + Vite) và chưa có dữ liệu nào để bảng lớp, "ai cần chú ý" hay báo cáo phụ huynh trông như thật. Cần một bản chạy trên mạng, một lớp mẫu giả lập đủ lịch sử, và một kịch bản 7 phút đi qua vòng học, đồng thời bảo đảm dữ liệu demo không lẫn với dữ liệu học sinh thật của đợt thử nghiệm F.

## What Changes

- Đưa ReadClue lên mạng theo mẫu `27.VietNotion/deploy/`: web trên Cloudflare Pages chuyển `/api/*` sang máy chủ, máy chủ Rust trên Azure Container Apps, Postgres trên Neon (Singapore), khoá mô hình và chuỗi kết nối trong secret.
- Trình duyệt chỉ nói chuyện với một địa chỉ HTTPS; máy chủ từ chối yêu cầu API không đi qua địa chỉ web đó.
- Mở rộng kiểm tra sức khoẻ: báo máy chủ sống, cơ sở dữ liệu kết nối được, có cấu hình mô hình hay không và phiên bản đang chạy, không lộ bí mật.
- Thêm **chế độ dữ liệu giả lập** cho bản demo: biểu ngữ "Dữ liệu giả lập" trên mọi trang, học sinh không vào lớp được, gửi báo cáo phụ huynh bị khoá, cơ sở dữ liệu riêng với bản thật.
- Lệnh `seed --demo` tạo một giáo viên mẫu (đăng nhập bằng Google của người trình bày) và lớp mẫu 25 học sinh (biệt danh bịa) với lịch sử 2 tuần: bài luyện, đề thi thử có lần đầu/lần sửa, ý AI chấm đã và chưa kiểm, học sinh cần chú ý, học sinh chưa có bài; chạy lại thì dựng lại đúng như cũ.
- Viết `docs/demo-script.md`: kịch bản 7 phút UC-01 → 02 → 03 → 05 → 06 → 08, có phương án khi mô hình lỗi.

## Capabilities

### New Capabilities
- `platform/deployment`: bản chạy trên mạng (một địa chỉ web, kiểm tra sức khoẻ, bí mật không lộ, khởi động có di trú an toàn), chế độ dữ liệu giả lập tách khỏi dữ liệu thật, lớp mẫu `seed --demo` và kịch bản demo 7 phút.

### Modified Capabilities
- (không có: không đổi requirement của capability nào khác; chặn vào lớp và khoá gửi báo cáo ở chế độ giả lập được ghi như ràng buộc của bản demo trong `platform/deployment`)

## Impact

- Triển khai: mới `server/Dockerfile`, `deploy/` (`README.md`, `build-pages.sh`, `pages/functions/api/[[path]].js`, `pages/_headers`), chép và rút gọn từ `27.VietNotion/deploy/`.
- Máy chủ: `routes/mod.rs` (kiểm tra sức khoẻ, kiểm khoá cổng proxy), `main.rs` (đọc `READCLUE_DEMO_MODE`, `READCLUE_PROXY_SECRET`), `routes/classroom.rs` (chặn vào lớp ở chế độ giả lập), `bin/seed.rs` (cờ `--demo`) và mô-đun mới `demo.rs`. Không có migration.
- Web: biểu ngữ dữ liệu giả lập (`App.tsx`, đọc từ kiểm tra sức khoẻ).
- Nội dung: mẫu câu trả lời giả lập `content/demo/answers.json` (nhóm tự viết).
- Tài liệu: `docs/demo-script.md`.
- Dịch vụ ngoài: Cloudflare Pages, Azure Container Apps (Azure for Students), Neon, Firebase Auth (đăng nhập Google của T27: `READCLUE_FIREBASE_PROJECT_ID`, `VITE_FIREBASE_*`), Gemini (khoá do người vận hành cấp). Phụ thuộc mọi change đợt 1–2 và T30 đã merge để kịch bản đi hết.
