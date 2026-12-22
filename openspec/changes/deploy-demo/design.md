# Design

## Context

- Xem proposal.md (Why); requirement ở `specs/platform/deployment/spec.md`.
- Hiện trạng: `main.rs` đọc `DATABASE_URL`, `READCLUE_ADDR` (mặc định `127.0.0.1:8090`), `READCLUE_WEB_DIR`, `READCLUE_LLM_*`; chạy `sqlx::migrate!` lúc khởi động; CORS chỉ cho `http://localhost:5173`. `GET /api/health` trả `{ok, model}` mà không chạm cơ sở dữ liệu. Chưa có `server/Dockerfile`, chưa có `deploy/`.
- `27.VietNotion/deploy/` đã chạy thật cùng bộ ba Cloudflare Pages + Azure Container Apps (malaysiawest, Azure for Students) + Neon Singapore; hàm `pages/functions/api/[[path]].js` chuyển `/api/*` bằng secret `BACKEND_URL`.
- Trước change này phải có: kết quả chấm từng ý và trần chi phí (T23), nội dung đã duyệt (T25), tài khoản GV (T27), vòng sửa (T26), đề thi thử (T31), nhập văn bản (T32), kiểm ý (T33), nhiệm vụ hôm nay (T34), báo cáo PH (T30). Change này không có migration; `seed --demo` ghi vào bảng các change đó đã tạo (đến `0008`).

## Goals / Non-Goals

**Goals:**
- Một lệnh dựng ảnh, một lệnh đẩy giao diện, một lệnh dựng lại lớp mẫu; người khác làm lại được theo `deploy/README.md`.
- Bản demo không bao giờ chứa dữ liệu học sinh thật, và bản thử nghiệm (T29) không bao giờ chứa dữ liệu giả lập.
- Kịch bản 7 phút chạy được cả khi mô hình lỗi.

**Non-Goals:**
- Bản thử nghiệm có học sinh thật: dựng ở `prepare-pilot` bằng đúng công thức này, chế độ giả lập tắt, cơ sở dữ liệu khác.
- Tên miền riêng, CI/CD tự triển khai, giám sát/cảnh báo, sao lưu ngoài mức Neon có sẵn.
- Chạy mô hình tự host (`deploy/llm` của VietNotion): dùng Gemini qua `READCLUE_LLM_*`.

## Decisions

**1. Hạ tầng (chép mẫu VietNotion, rút gọn).**

| Mảnh | Dịch vụ | Tên đề xuất | Ghi chú |
|---|---|---|---|
| Giao diện | Cloudflare Pages | project `readclue-demo` | `deploy/pages/` + `build-pages.sh` (chạy `npm run build` trong `web/`, chép `dist` và `functions`) |
| Máy chủ | Azure Container Apps, malaysiawest | `readclue-demo-server`, nhóm `readclue-rg` | ảnh `ghcr.io/<org>/readclue-server:<commit>` từ `server/Dockerfile` |
| Cơ sở dữ liệu | Neon, AWS Singapore | project `readclue`, database `readclue_demo` | địa chỉ trực tiếp (không `-pooler`) vì di trú giữ khoá theo phiên |
| Mô hình | Gemini qua chuẩn OpenAI | `READCLUE_LLM_URL=https://generativelanguage.googleapis.com/v1beta/openai` | khoá trong secret |

Biến của container app: `DATABASE_URL=secretref:database-url`, `READCLUE_LLM_API_KEY=secretref:llm-key`, `READCLUE_REVIEWER_KEY=secretref:reviewer-key`, `READCLUE_PROXY_SECRET=secretref:proxy-secret`, `READCLUE_LLM_MODEL`, `READCLUE_LLM_DAILY_CAP` (T23), `READCLUE_ADDR=0.0.0.0:8080`, `READCLUE_DEMO_MODE=true`, `READCLUE_VERSION=<commit>`, `READCLUE_FIREBASE_PROJECT_ID` (T27, không bí mật). Giao diện dựng với `VITE_FIREBASE_API_KEY`, `VITE_FIREBASE_AUTH_DOMAIN`, `VITE_FIREBASE_PROJECT_ID`, `VITE_FIREBASE_APP_ID` trong `deploy/pages/.env.production` (khoá web Firebase là định danh công khai, không phải bí mật; vẫn không chép vào repo). Dự án Firebase riêng cho ReadClue, bật đăng nhập Google, thêm `<tên-pages>.pages.dev` vào Authorized domains. `--min-replicas 0 --max-replicas 1`; ngày demo đặt `--min-replicas 1` từ sáng để tránh chờ khởi động lạnh, xong hạ về 0.
- Đã cân nhắc: một máy chủ duy nhất phục vụ cả web tĩnh (`READCLUE_WEB_DIR` đã có). Bỏ vì máy ngủ (`min-replicas 0`) làm trang trắng vài giây; Pages luôn trả giao diện ngay và hiện "đang khởi động máy chủ". Fly.io/Render: không có hạn mức sinh viên đã dùng thử như Azure.

**2. `server/Dockerfile` hai tầng.** Tầng dựng `rust:1-bookworm` biên dịch `readclue-server` và `seed` (`cargo build --release --locked`); tầng chạy `debian:bookworm-slim` + `ca-certificates`, người dùng không phải root, `EXPOSE 8080`. Di trú nhúng trong nhị phân (`sqlx::migrate!`), không cần tệp ngoài. Ảnh dựng `--platform linux/amd64` trên Mac ARM như VietNotion. Không chép `.env` vào ảnh (`.dockerignore`).

**3. Cổng web là đường duy nhất vào API.** Hàm Pages thêm header `x-readclue-proxy: <READCLUE_PROXY_SECRET>` và `x-readclue-client-ip` lấy từ `CF-Connecting-IP`; máy chủ có `READCLUE_PROXY_SECRET` thì từ chối `/api/*` thiếu hoặc sai header (403), trừ `/api/health`. Giới hạn theo IP của T23 (A6) MUST đọc `x-readclue-client-ip` chỉ khi header proxy hợp lệ, không thì dùng địa chỉ kết nối. Chạy ở máy cá nhân không đặt biến nên hành vi như cũ.
- Đã cân nhắc: chặn theo dải IP Cloudflare (danh sách đổi theo thời gian, Container Apps không lọc sẵn); mở CORS cho địa chỉ Pages (vẫn gọi thẳng được máy chủ).

**4. Kiểm tra sức khoẻ.** `GET /api/health` chạy `SELECT 1` với hạn 2 giây, trả `{ok, db, model, demo, version}`; `db=false` thì mã 503. Container Apps dùng đường này làm readiness probe, nên phiên bản mới chỉ nhận lưu lượng sau khi di trú xong và cơ sở dữ liệu trả lời; di trú lỗi thì tiến trình thoát, phiên bản mới không bao giờ sẵn sàng, phiên bản cũ giữ lưu lượng (chế độ một revision). Giao diện đọc `demo` để hiện biểu ngữ.

**5. Chế độ dữ liệu giả lập là cờ môi trường + cơ sở dữ liệu riêng, không thêm cột.** `READCLUE_DEMO_MODE=true` làm ba việc: `/api/join` (và đường vào bằng liên kết của T27) trả 403 "Đây là bản trình diễn"; hàm `consent_channel` của T30 luôn trả lý do khoá; health báo `demo=true`. Lớp mẫu có UUID cố định (hằng trong `demo.rs`), nên `seed --demo` nhận ra lớp không phải lớp mẫu và dừng (scenario "Nhầm vào cơ sở dữ liệu thật"); lệnh cũng dừng khi thiếu `READCLUE_DEMO_MODE=true`.
- Đã cân nhắc: cột `classes.is_demo` trong cùng cơ sở dữ liệu với dữ liệu thật. Bỏ vì phải thêm migration vào bảng của T27, mọi truy vấn thống kê thử nghiệm (T29) phải nhớ lọc, và một lỗi lọc là lẫn dữ liệu; tách hẳn cơ sở dữ liệu thì không truy vấn nào lẫn được.

**6. `seed --demo` (mô-đun `demo.rs`, gọi từ `bin/seed.rs`).**
- Bộ sinh số giả cố định hạt giống, nên mỗi lần chạy ra cùng biệt danh, điểm, phán định; thời điểm tính lùi từ lúc chạy. Lịch sử 14 ngày; bài gần nhất của phần lớn học sinh rơi vào tuần lịch hiện tại (giờ Việt Nam, đặt trong hôm nay nếu hôm nay là thứ Hai) để báo cáo T30 mặc định có dữ liệu.
- Dựng lại: trong một giao dịch, xoá lớp mẫu theo UUID (cascade xoá thành viên, bài làm, báo cáo, bài giao và mọi thứ người trình bày tạo trong lúc demo), rồi tạo lại.
- 25 học sinh với biệt danh bịa từ danh sách cố định (tên con vật, thiên nhiên: "Mây", "Sóc Nâu"…), không có họ tên người thật. Phân bố có chủ đích: 3 em tụt điểm và 2 em chưa nộp bài giao gần nhất (nhóm cần chú ý của T33), 1 em không có bài nào (trường hợp "chưa đủ bài để nhận xét" của T30), 1 em "nhân vật chính" có đề thử Hà Nội 2,5/4 lần đầu, 3/4 sau sửa, yếu thông hiểu nghị luận (đúng mẫu phụ lục C).
- Câu trả lời ngắn sinh từ mẫu do nhóm viết sẵn trong `content/demo/answers.json`, mỗi ý đạt có `trich` là chuỗi con của câu trả lời (đúng hợp đồng T23). Khoảng 70% ý AI chấm đã được GV kiểm (ghi vào `answer_item_reviews` của T33, điểm hiện qua `effective_submission_scores`), trong đó vài ý bị GV đổi; phần còn lại chưa kiểm để trình diễn luồng kiểm.
- Lệnh tạo **GV mẫu** (UUID cố định) sở hữu lớp mẫu, gắn email Google của người trình bày qua `--teacher-email <email>` (hoặc `READCLUE_DEMO_TEACHER_EMAIL`); người trình bày đăng nhập Google bằng email đó là vào đúng GV mẫu (phiên máy chủ `Authorization: Bearer` của T27). Dựng lại xoá và tạo lại cả GV mẫu theo UUID. GV mẫu cũng có văn bản đã dán (`passages.pasted_at`, `first_assigned_at`) và bài giao đã duyệt xong (`assignments.reviewed_at`) để trang GV không trống.
- Chỉ dùng văn bản và câu hỏi đã duyệt có sẵn trong kho (T25), không sinh nội dung mới, không gọi mô hình.

**7. Biểu ngữ và chặn ở giao diện.** `App.tsx` đọc health một lần khi tải; `demo=true` thì hiện dải "Dữ liệu giả lập · bản trình diễn" cố định đầu trang ở mọi trang, và trang vào lớp hiện lời báo thay cho biểu mẫu. Chặn thật nằm ở máy chủ (quyết định 5), giao diện chỉ để người xem hiểu.

**8. Kịch bản `docs/demo-script.md`.** Bảng phút, thao tác, câu nói và điều người xem phải thấy: 1 phút UC-01 (đề thử Hà Nội có đồng hồ, nộp, điểm lần đầu khoá), 3 phút UC-02/03 (chấm từng ý có trích, gợi ý 3 bậc, tô cụm căn cứ, sửa một lần, so hai điểm, nhiệm vụ hôm nay), 2 phút UC-05/06 (dán văn bản, AI soạn 5 câu, duyệt, giao lớp mẫu, kiểm/sửa một ý, nhóm cần chú ý), 1 phút UC-08 (báo cáo của "nhân vật chính", trường hợp chưa có bài). Kèm danh sách kiểm trước giờ demo (`seed --demo`, `min-replicas 1`, health `db=true, model=true`, còn trần lượt gọi) và phương án dự phòng (mô hình lỗi → chấm từ khoá có báo; mạng hỏng → video quay sẵn).

## Risks / Trade-offs

- [Khởi động lạnh vài giây khi `min-replicas 0`] → ngày demo đặt `min-replicas 1`; giao diện trên Pages hiện "đang khởi động máy chủ" khi health chưa trả.
- [Gemini chậm, lỗi hoặc hết trần giữa demo] → chấm từ khoá dự phòng có báo (T23); danh sách kiểm trước giờ demo xem còn trần; video dự phòng.
- [Lộ khoá qua lịch sử lệnh hoặc ảnh chụp màn hình] → chỉ nhập bí mật qua `az ... --secrets` và `wrangler pages secret put`, `deploy/README.md` không chứa giá trị thật; test quét gói `web/dist` không chứa chuỗi giống khoá.
- [Hạn mức miễn phí Neon/Azure hết] → một replica, ngủ khi không dùng; Neon gói miễn phí đủ cho 25 học sinh giả lập; ghi cách xem mức dùng trong README.
- [Dữ liệu demo bị dùng nhầm như số liệu thật trong báo cáo cho hội đồng] → biểu ngữ trên mọi trang và kịch bản nói rõ dữ liệu giả lập; T29 chỉ đọc cơ sở dữ liệu thử nghiệm.
- [Repo công khai làm lộ tên tài nguyên] → tên tài nguyên không phải bí mật; mọi giá trị nhạy cảm nằm trong kho bí mật.

## Migration Plan

- Lần đầu: làm theo `deploy/README.md` (Neon → ảnh → Container App với secret → Pages với `BACKEND_URL`, `READCLUE_PROXY_SECRET`) → `seed -- ../content/seed --approve-demo` cho kho → `seed --demo --owner <email>`.
- Cập nhật: đẩy ảnh tag commit mới, `az containerapp update --image ...`; di trú chạy khi khởi động; lỗi thì revision cũ giữ lưu lượng.
- Lùi: `az containerapp revision activate` revision trước; giao diện `wrangler pages deployment` về bản trước.

## Open Questions

- Tên tổ chức trên GHCR và ai giữ quyền Azure/Neon/Cloudflare sau demo (việc của người, không đổi thiết kế).
