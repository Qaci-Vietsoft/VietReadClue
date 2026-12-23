# Tasks

Bắt đầu nhóm 1–3 bất cứ lúc nào; nhóm 4 cần bảng dữ liệu của T26, T31, T33 và T30 đã merge; nhóm 5 cần mọi change đợt 1–2 và T30 đã merge. Lệnh máy chủ chạy trong `server/`, lệnh web trong `web/`.

## 1. Máy chủ sẵn sàng chạy trên mạng

- [x] 1.1 Mở rộng `GET /api/health` (`routes/mod.rs`): `SELECT 1` hạn 2 giây, trả `{ok, db, model, demo, version}` với `version` từ `READCLUE_VERSION`, mã 503 khi `db=false`; test API: phản hồi bình thường có mã 200 và không chứa giá trị `READCLUE_LLM_API_KEY`/`DATABASE_URL` đặt trong test; test đóng pool thì nhận 503; kiểm bằng `cargo test --test api health`
- [x] 1.2 Thêm kiểm khoá cổng web: khi có `READCLUE_PROXY_SECRET`, mọi `/api/*` trừ `/api/health` thiếu hoặc sai `x-readclue-proxy` trả 403; đưa địa chỉ trình duyệt từ `x-readclue-client-ip` vào phần mở rộng của yêu cầu chỉ khi khoá hợp lệ (cho giới hạn IP của T23); test API scenario "Gọi thẳng địa chỉ máy chủ" và "Kiểm tra sức khoẻ gọi thẳng"; kiểm bằng `cargo test --test api proxy`
- [x] 1.3 Đọc `READCLUE_DEMO_MODE` vào `AppState`; ở chế độ này `/api/join` và đường vào lớp bằng liên kết của T27 trả 403 "Đây là bản trình diễn" và không tạo `class_members`; `consent_channel` (T30) trả lý do khoá; test API scenario "Học sinh thật vào lớp trên bản demo"; kiểm bằng `cargo test --test api demo_mode`
  - Ghi chú T28-1: chặn bằng lớp giữa `gate.rs` theo tiền tố `/api/join` (đường liên kết của T27 đặt dưới `/api/join/...` là tự bị chặn). `consent_channel` của T30 chưa có trên `main`: khi T30 merge, hàm đó đọc `state.demo` để trả lý do khoá.
- [x] 1.4 Bảo đảm bí mật không vào nhật ký và lời báo lỗi: lỗi từ nhà cung cấp mô hình được thay bằng lời báo chung trước khi ghi nhật ký hoặc trả về; test đơn vị với nhà cung cấp giả trả lỗi chứa khoá thì lời báo và bản ghi nhật ký không chứa khoá (scenario "Mô hình từ chối khoá"); kiểm bằng `cargo test -p readclue-server`, và `cargo test -p llm-gateway` (`no_bypass.rs` vẫn xanh, không thêm đường ra mạng)
- [x] 1.5 Cập nhật `server/.env.example` với các biến mới (`READCLUE_DEMO_MODE`, `READCLUE_PROXY_SECRET`, `READCLUE_VERSION`, `READCLUE_DEMO_TEACHER_EMAIL`) và `deploy/pages/.env.production.example` với `VITE_FIREBASE_*`, không giá trị thật; kiểm bằng `cargo run` ở máy với `.env` cũ vẫn chạy như trước

## 2. Ảnh máy chủ và cổng web

- [x] 2.1 Viết `server/Dockerfile` hai tầng và `server/.dockerignore` (loại `.env`, `target/`) theo design mục 2; kiểm bằng `docker buildx build --platform linux/amd64 --load -t readclue-server:amd64 server/` rồi `docker run` với Postgres cục bộ: `curl /api/health` trả `db=true`
- [x] 2.2 Kiểm di trú lỗi: dựng ảnh thử có một migration hỏng, chạy cạnh ảnh tốt; tiến trình ảnh hỏng thoát khác 0 và không mở cổng; ghi kết quả vào PR (scenario "Di trú lỗi")
  - Ghi chú T28-1: kiểm bằng test `di_tru_loi_tien_trinh_thoat_khac_0` (chạy nhị phân thật: bản tốt trả health; sửa checksum một migration đã chạy thì bản mới thoát mã 1, không mở cổng, không lộ chuỗi kết nối).
- [x] 2.3 Tạo `deploy/pages/functions/api/[[path]].js` (chuyển `/api/*` tới `BACKEND_URL`, thêm `x-readclue-proxy` từ secret `PROXY_SECRET`, `x-readclue-client-ip` từ `CF-Connecting-IP`), `deploy/pages/_headers` (chặn nhúng khung, `nosniff`, `Referrer-Policy`), `_redirects` cho trang con về `index.html`, và `deploy/build-pages.sh`; kiểm bằng `wrangler pages dev` cục bộ: tải lại `/giao-vien/...` không 404, `/api/passages` trả dữ liệu
  - Ghi chú T28-1: không cần `_redirects`: thư mục dựng không có `404.html` nên Pages tự trả `index.html` cho trang con (đã kiểm bằng `wrangler pages dev`: `/giao-vien`, `/de-thi/abc`, `/lop` đều 200).
- [x] 2.4 Thêm script `check:secrets` trong `web/package.json` quét gói giao diện: sau `npm run build`, không tệp nào trong `web/dist` chứa chuỗi bắt đầu bằng `AIza` hay `postgres://` (scenario "Soát gói giao diện"); chạy trong CI; kiểm bằng `npm run build && npm run check:secrets`

## 3. Biểu ngữ giả lập ở giao diện

- [x] 3.1 `App.tsx` đọc `/api/health` khi tải; `demo=true` thì hiện dải "Dữ liệu giả lập · bản trình diễn" ở mọi trang, trang vào lớp hiện lời báo thay biểu mẫu; `ok` chưa trả trong 2 giây thì hiện "đang khởi động máy chủ"; test vitest cho cả ba trạng thái; kiểm bằng `npm test`

## 4. Lớp mẫu `seed --demo`

- [ ] 4.1 Viết mẫu câu trả lời giả lập `content/demo/answers.json` cho các văn bản đã duyệt dùng trong lớp mẫu (mỗi câu trả lời ngắn có biến thể đủ ý, thiếu ý, lạc đề, gõ không dấu); kiểm bằng test đơn vị: mọi `trich` dự kiến là chuỗi con của câu trả lời tương ứng
- [ ] 4.2 Viết `server/crates/readclue-server/src/demo.rs` và cờ `--demo --teacher-email <email>` trong `bin/seed.rs` theo design mục 6 (GV mẫu và lớp mẫu UUID cố định, hạt giống cố định, 25 biệt danh bịa, lịch sử 14 ngày, phân bố nhóm cần chú ý, học sinh chưa có bài, "nhân vật chính" 2,5/4 → 3/4, ~70% ý đã kiểm); kiểm bằng `cargo build --bin seed`
- [ ] 4.3 Chặn chạy nhầm: thiếu `READCLUE_DEMO_MODE=true` hoặc có lớp không thuộc UUID lớp mẫu thì dừng, không ghi gì; test API scenario "Nhầm vào cơ sở dữ liệu thật"; kiểm bằng `cargo test --test api seed_demo`
- [ ] 4.4 Test API: chạy `seed --demo` hai lần, sau lần một tạo thêm một bài giao, sau lần hai vẫn đúng 25 học sinh, cùng biệt danh và điểm, bài giao thêm đã mất (scenario "Chạy lại lệnh"); bảng lớp có ô ở cả ba ngưỡng màu, có học sinh cần chú ý và học sinh chưa nộp (scenario "Bảng lớp có đủ tình huống"); báo cáo T30 tuần hiện tại của "nhân vật chính" có điểm 2,5/4; kiểm bằng `cargo test --test api seed_demo`

## 5. Triển khai và kịch bản

- [ ] 5.1 Viết `deploy/README.md` (làm một lần: Neon, ảnh GHCR, Container App với secret và readiness probe `/api/health`, Pages với `BACKEND_URL`/`PROXY_SECRET`; cập nhật; lùi; xem hạn mức), không ghi giá trị bí mật thật; kiểm bằng một người khác trong nhóm đọc lại và làm theo được tới bước health
- [ ] 5.2 (Người) Tạo dự án Firebase (đăng nhập Google, thêm miền Pages), tài nguyên Neon `readclue_demo`, Container App `readclue-demo-server` (`READCLUE_DEMO_MODE=true`, `READCLUE_FIREBASE_PROJECT_ID`), Pages `readclue-demo` dựng với `VITE_FIREBASE_*`; nhập bí mật qua kho bí mật; kiểm bằng `curl https://<pages>/api/health` trả `db=true, model=true, demo=true` và `curl https://<fqdn container>/api/passages` trả 403
- [ ] 5.3 Nạp kho đã duyệt và chạy `seed --demo --teacher-email <email người trình bày>` trên bản demo; kiểm bằng đăng nhập Google thấy lớp mẫu với biểu ngữ "Dữ liệu giả lập"
- [ ] 5.4 Viết `docs/demo-script.md` theo design mục 8 (bảng phút, thao tác, điều người xem thấy, danh sách kiểm trước giờ, dự phòng); kiểm bằng tổng thời lượng các bước ≤ 7 phút và mỗi bước trỏ tới UC tương ứng
- [ ] 5.5 Kiểm mô hình lỗi trên bản demo: tạm đặt `READCLUE_LLM_URL` trỏ địa chỉ không trả lời ở một revision thử, nộp câu trả lời ngắn thấy chấm từ khoá có báo (scenario "Mô hình không phản hồi giữa demo"); khôi phục revision chuẩn

## 6. Kiểm tổng

- [ ] 6.1 Chạy toàn bộ `docs/demo-script.md` trên bản đã triển khai hai lần liên tiếp, `seed --demo` trước mỗi lần, ở 1280px và 390px: mỗi lần ≤ 7 phút, không lỗi hiện trên màn hình; ghi thời gian từng phần và ảnh chụp vào PR (scenario "Hai lần liên tiếp")
- [ ] 6.2 `openspec validate deploy-demo --strict` qua; `cargo test` (có `READCLUE_TEST_DATABASE_URL`), `npm test` và quét bí mật xanh trong CI

## Workflow follow-up

- Sau khi merge và demo xong: `openspec archive deploy-demo`, rồi chuyển thư mục `openspec/specs/deployment/` mới sinh vào `openspec/specs/platform/deployment/` (lệnh archive ghi một cấp).
- Ngày demo xong: hạ `min-replicas` về 0; cập nhật trạng thái T28 trong `tickets/README.md`.
