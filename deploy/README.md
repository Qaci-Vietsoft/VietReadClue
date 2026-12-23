# Đưa ReadClue lên mạng

Làm giống VietNotion, dùng chung tài khoản và môi trường:

| Mảnh | Dịch vụ | Cấu hình |
|---|---|---|
| Giao diện web (React) | Cloudflare Pages, project `readclue-qaci` | `deploy/pages/` (proxy `/api/*` và `/__/auth/*`, `_headers`), dựng bằng `deploy/build-pages.sh` |
| Máy chủ (Rust, axum) | Azure Container Apps `readclue-server`, nhóm `vietnotion-rg`, môi trường `vietnotion-env` (Malaysia West) | `server/Dockerfile`, ảnh `ghcr.io/qaci-vietsoft/readclue-server` do workflow `cd.yml` dựng |
| Cơ sở dữ liệu | Neon Postgres (vùng Singapore), cơ sở dữ liệu `readclue` riêng trên cùng project với VietNotion | chỉ là `DATABASE_URL` |
| Đăng nhập giáo viên | Firebase Auth, dự án `vietreadclue` | `READCLUE_FIREBASE_PROJECT_ID` ở máy chủ, `web/.env.production` ở giao diện |

Trình duyệt chỉ nói chuyện với địa chỉ Pages; hàm `functions/api/[[path]].js` chuyển `/api/*` sang
máy chủ Azure (secret `BACKEND_URL` của Pages), nên không cần CORS. Máy chủ chạy migration khi khởi động.

## Bản đang chạy (2026-12-23)

- Giao diện: https://readclue-qaci.pages.dev
- Máy chủ: https://readclue-server.nicedesert-9bd6a937.malaysiawest.azurecontainerapps.io (`/api/health`)
- `--min-replicas 0`: máy ngủ khi không ai dùng, lần mở đầu chờ khoảng 10–20 giây.
- Chưa nối mô hình chấm (chấm theo từ khoá rubric). Khoá trang duyệt câu hỏi nằm trong secret `reviewer-key` của container app.

## Việc làm một lần còn lại

Firebase Console, dự án `vietreadclue` → Authentication: bấm **Get started**, bật **Google**, rồi ở
**Settings → Authorized domains** thêm `readclue-qaci.pages.dev`. Chưa làm bước này thì giáo viên
chưa đăng nhập được; phần học sinh vẫn dùng bình thường.

## Cập nhật về sau

Azure CLI chạy qua Docker: `az() { docker run --rm -v ~/.azure:/root/.azure mcr.microsoft.com/azure-cli az "$@"; }`.

- **Máy chủ:** đẩy lên `main` rồi chạy workflow `cd.yml` (hoặc đẩy tag `v*`), lấy tag commit ngắn rồi
  `az containerapp update -n readclue-server -g vietnotion-rg --image ghcr.io/qaci-vietsoft/readclue-server:<commit>`.
- **Giao diện:** `cd deploy/pages && ../build-pages.sh && wrangler pages deploy dist --project-name readclue-qaci --branch main`.
- **Ngữ liệu:** `cd server && DATABASE_URL='<chuỗi Neon readclue>' cargo run --bin seed -- ../content/seed --approve-demo`
  (và `../content/exams` cho mẫu đề). Lấy chuỗi bằng `az containerapp secret show -n readclue-server -g vietnotion-rg --secret-name database-url`.
