# Đưa ReadClue lên mạng

Làm giống VietNotion, dùng chung tài khoản và môi trường:

| Mảnh | Dịch vụ | Cấu hình |
|---|---|---|
| Giao diện web (React) | Cloudflare Pages, project `readclue` | `deploy/pages/` (proxy `/api/*` và `/__/auth/*`, bản lưu danh sách, `_headers`), dựng bằng `deploy/build-pages.sh` |
| Máy chủ (Rust, axum) | Azure Container Apps `readclue-server`, nhóm `vietnotion-rg`, môi trường `vietnotion-env` (Malaysia West) | `server/Dockerfile`, ảnh `ghcr.io/qaci-vietsoft/readclue-server` do workflow `cd.yml` dựng |
| Cơ sở dữ liệu | Neon Postgres (vùng Singapore), cơ sở dữ liệu `readclue` riêng trên cùng project với VietNotion | chỉ là `DATABASE_URL` |
| Đăng nhập giáo viên | Firebase Auth, dự án `vietreadclue` | `READCLUE_FIREBASE_PROJECT_ID` ở máy chủ, `web/.env.production` ở giao diện |

Trình duyệt chỉ nói chuyện với địa chỉ Pages; hàm `functions/api/[[path]].js` chuyển `/api/*` sang
máy chủ Azure (secret `BACKEND_URL` của Pages), nên không cần CORS. Máy chủ chạy migration khi khởi động;
migration lỗi thì tiến trình thoát mã khác 0, không mở cổng (test `di_tru_loi_tien_trinh_thoat_khac_0`),
nên revision mới không bao giờ sẵn sàng và revision cũ giữ lưu lượng.

Tải lại trang con (`/giao-vien`, `/de-thi/...`) không 404: thư mục dựng không có `404.html` nên Pages tự
trả `index.html` cho đường không có tệp (chế độ SPA). Đừng thêm `404.html` hay luật `/* /index.html 200`.

### Bản lưu tạm (cache)

| Thứ | Lưu ở đâu | Bao lâu |
|---|---|---|
| Danh sách bài và đề (`/api/passages`, `/api/exams`, `/api/exam-bank`, `/api/exam-bank/question-types`) | Cloudflare, theo từng trung tâm dữ liệu | Trong 60 giây không hỏi máy chủ. Sau đó hỏi lại; máy chủ quá 1,5 giây chưa trả (đang ngủ) hoặc lỗi thì đưa bản cũ, tối đa 1 ngày |
| Tiếng buổi học (`/giang/**/*.m4a?v=…`) | Trình duyệt | 7 ngày; thu lại thì `v` đổi nên nhận ngay |
| JS, CSS (`/assets/*`) | Trình duyệt | 1 năm, tên tệp có mã băm |

Vừa duyệt hay gỡ một bài thì danh sách đổi sau khoảng một phút. Xem câu trả lời lấy từ đâu ở header `x-readclue-cache`:
`khong` (chưa có bản lưu), `moi`, `lam-moi` (vừa hỏi lại), `cu` (máy chủ chậm hoặc lỗi). Bài đọc, lớp, điểm, bài làm và
đăng nhập không bao giờ lưu; chỉ thêm đường vào `deploy/pages/lib/danh-sach.js` khi máy chủ trả giống nhau cho mọi người.

### Biến của máy chủ và secret của Pages

| Ở đâu | Tên | Ý nghĩa |
|---|---|---|
| Container app (secret `proxy-secret`) | `READCLUE_PROXY_SECRET` | Khoá cổng web. Đặt rồi thì mọi `/api/*` trừ `/api/health` thiếu/sai header `x-readclue-proxy` trả 403: không ai gọi thẳng máy chủ được. Chưa đặt: chạy như cũ. |
| Pages (secret) | `PROXY_SECRET` | Cùng giá trị với trên; hàm Pages gắn vào header `x-readclue-proxy`, kèm `x-readclue-client-ip` lấy từ `CF-Connecting-IP`. |
| Ảnh Docker / container app | `READCLUE_VERSION` | Mã phiên bản `/api/health` trả về. `cd.yml` đã đặt sẵn mã commit ngắn trong ảnh; đặt trên container app thì đè lên. |
| Container app | `READCLUE_DEMO_MODE` | `true` chỉ cho bản demo dữ liệu giả lập trên cơ sở dữ liệu riêng (T28-2): học sinh không vào lớp được, giao diện hiện "Dữ liệu giả lập". Không đặt cho bản có học sinh thật. |
| Container app | `READCLUE_ADMIN_EMAILS` | Email quản trị, cách nhau bằng dấu phẩy. Quản trị đăng nhập Google thì thấy và mở được mọi lớp, vào trang Duyệt câu không cần khoá duyệt. Chỉ đặt ở container app, không ghi email vào repo (repo công khai). Bỏ email khỏi biến là mất quyền ngay ở lần gọi sau. |
| Container app | `READCLUE_POLICY_VERSION`, `READCLUE_POLICY_APPROVED_ON` | Phiên bản (ví dụ `2027-01-v1`) và ngày duyệt (`YYYY-MM-DD`) của chính sách quyền riêng tư. **Chỉ đặt sau khi người phụ trách pháp chế duyệt.** Bỏ trống: máy chủ vẫn chấm nhưng không lưu bài của lớp nào, và giáo viên không xác nhận phiếu được. |
| Container app (secret) | `READCLUE_PILOT_KEY` | Khoá mở `/thong-ke-thu-nghiem`, ít nhất 12 ký tự. Bỏ trống hoặc ngắn hơn: trang thống kê tắt. |
| Container app | `READCLUE_EXAM_BANK_PREVIEW` | **Không đặt** trên bản mạng. `1` chỉ ở máy thử nghiệm nội bộ: học sinh thấy cả đề có văn bản chưa rõ quyền sử dụng (T38). Không đặt thì đề chưa xác nhận quyền chỉ hiện thẻ thông tin và link đề gốc. |

`GET /api/health` trả `{ok, db, model, ai_grading, auth, demo, version}`, mã 503 khi cơ sở dữ liệu không trả
lời trong 2 giây; không bao giờ chứa khoá hay chuỗi kết nối. Giao diện hỏi đường này khi tải: quá 2 giây
chưa trả (máy đang ngủ) thì hiện "Đang khởi động máy chủ…".

## Sau khi merge T28-1 (làm một lần, theo đúng thứ tự)

Pages trước, máy chủ sau: máy chủ chưa có khoá thì bỏ qua header, nên đặt khoá ở Pages trước không làm
hỏng gì; ngược lại thì mọi yêu cầu bị 403 cho tới khi Pages có khoá.

```sh
az() { docker run --rm -v ~/.azure:/root/.azure mcr.microsoft.com/azure-cli az "$@"; }
export PROXY_SECRET="$(openssl rand -hex 32)"   # chỉ nằm trong biến, không in ra, không ghi vào tệp

# 1. Pages: đặt secret rồi dựng và đẩy lại (secret chỉ áp cho bản đẩy sau đó).
printf %s "$PROXY_SECRET" | wrangler pages secret put PROXY_SECRET --project-name readclue
cd deploy/pages && ../build-pages.sh && wrangler pages deploy dist --project-name readclue --branch main && cd ../..

# 2. Máy chủ: chạy workflow cd.yml trên main, lấy tag commit ngắn <commit>, rồi
az containerapp secret set -n readclue-server -g vietnotion-rg --secrets proxy-secret="$PROXY_SECRET"
az containerapp update -n readclue-server -g vietnotion-rg \
  --image ghcr.io/qaci-vietsoft/readclue-server:<commit> \
  --set-env-vars READCLUE_PROXY_SECRET=secretref:proxy-secret
unset PROXY_SECRET
```

3. (Nên làm) Readiness probe của container: HTTP GET `/api/health`, cổng 8080 (Portal → Container App →
   Containers → Health probes), để revision mới chỉ nhận lưu lượng khi migration xong và cơ sở dữ liệu trả lời.
4. Kiểm:
   - `curl https://readclue.pages.dev/api/health` → `db: true`, `version` = `<commit>`, `demo: false`.
   - `curl -o /dev/null -w '%{http_code}\n' https://readclue-server.nicedesert-9bd6a937.malaysiawest.azurecontainerapps.io/api/passages` → `403`;
     cùng địa chỉ `/api/health` → `200`.
   - Mở https://readclue.pages.dev/giao-vien rồi tải lại: không 404; thư viện vẫn có bài.
5. Lùi nếu lỗi: `az containerapp update -n readclue-server -g vietnotion-rg --remove-env-vars READCLUE_PROXY_SECRET`
   (máy chủ lại nhận mọi yêu cầu như cũ).

## Bản đang chạy (v0.5.3, 2027-01-02)

- Giao diện: https://readclue.pages.dev (dựng từ `8842307`, cùng mã với thẻ `v0.5.3`)
- Máy chủ: ảnh `ghcr.io/qaci-vietsoft/readclue-server:v0.5.3`, https://readclue-server.nicedesert-9bd6a937.malaysiawest.azurecontainerapps.io (chỉ `/api/health` gọi thẳng được: đã bật khoá cổng web)
- Secret của container app: `database-url`, `reviewer-key`, `attempt-secret` (`READCLUE_ATTEMPT_SECRET`), `proxy-secret` (`READCLUE_PROXY_SECRET`, cùng giá trị với secret `PROXY_SECRET` của Pages, cả production và preview).
- `--min-replicas 0`: máy ngủ khi không ai dùng, lần mở đầu chờ khoảng 10–20 giây.
- AI chấm cho học sinh đang tắt (`READCLUE_AI_GRADING` chưa đặt, chờ T24 đạt 85%): trả lời ngắn chấm theo từ khoá, gợi ý bậc 2 dùng gợi ý soạn sẵn.
- Dữ liệu Neon (Postgres 18, sao lưu bằng image `postgres:18`): 27 bài thư viện với 70 câu đã duyệt, 248 đề thật: 12 đề làm được (bài đọc đã hết thời hạn bảo hộ, chủ dự án duyệt ngày 2027-01-01), 236 đề chỉ hiện thẻ thông tin; 49 đề tự soạn còn là nháp, 590 lời giải của cô do chủ dự án duyệt ngày 2027-01-01. Học sinh nghe được 124 lời của 62 câu đã duyệt; lời còn lại mở khi câu của nó được duyệt. 80 lời chưa nạp vì câu hỏi chưa có trên Neon. Bảng `voice_clips` có tiếng cho 5.559 lời chữa bài, tính cả câu chờ duyệt của bài thư viện và 12 đề làm được; 7 lời của đề máy đọc chưa đúng chữ nên chỉ hiện chữ.
- `READCLUE_VERSION` đặt cứng trên container app: đổi ảnh thì đặt lại cùng lúc (`--set-env-vars READCLUE_VERSION=<commit>`), nếu không `/api/health` báo số cũ.
- Sáu bài Ngữ văn 7 đã có trong repo nhưng chưa mở: chờ duyệt câu hỏi, nạp lên Neon rồi mới thêm vào `LESSONS`.

### Khi đưa bản bài luyện toàn tự luận lên

1. Đưa máy chủ và giao diện mới lên cùng lúc: giao diện cũ gửi `choice` ở bài xếp mức, máy chủ mới từ chối `choice` cho câu tự luận.
2. Nạp ngữ liệu: `seed ../content/seed --approve-demo`, rồi `seed ../content/drafts` và `seed ../content/exams` (không thêm cờ). Câu trắc nghiệm cũ được cất đi, không xoá; bài học sinh đã nộp vẫn đọc lại được.
3. Giáo viên duyệt phần 1 của `content/PHIEU-DUYET.md` trên `/duyet` ngay sau khi nạp. Trước lúc đó mỗi bài chỉ có 1 hoặc 2 câu.
4. Kiểm: mở vài bài thấy câu xếp nhận biết, thông hiểu, vận dụng và không còn trắc nghiệm; bài xếp mức nhận câu trả lời gõ.

### Khi đưa kho lời giải của cô lên

1. Đưa máy chủ (migration 0014) và giao diện lên cùng lúc. Để trống `READCLUE_EXPLAIN`: học sinh chỉ nghe lời ghép từ đáp án và lời đã duyệt.
2. Từ máy có `corpus/private/giai-thich/` (không có trong repo): `seed ../corpus/private/giai-thich --check`, rồi chạy lại không có `--check` với `DATABASE_URL` của Neon. Chạy lại bao nhiêu lần cũng được, không đè lên lời đã có người duyệt.
3. Giáo viên duyệt ở `/duyet`, thẻ **Lời giải của cô**. Lời chưa duyệt thì học sinh không nghe được. Lời soạn cho câu nào thì câu ấy cũng phải được duyệt.

### Kịch bản và tiếng buổi giảng

Nằm ở một kho riêng tư trên Hugging Face, kèm bản lưu lời giải soạn sẵn (`corpus/private/giai-thich`). Repo chỉ giữ `nhip.json` và mã bản đang dùng (`web/giang.rev`), nên dựng lại bản cũ vẫn ra đúng tiếng của bản đó. Trang thật vẫn phát tiếng từ Cloudflare Pages, học sinh không gọi sang Hugging Face.

Đặt `HUGGINGFACE_API_KEY` và `HUGGINGFACE_GIANG_REPO` (`<tài khoản>/<kho>`) trong `.env` ở gốc dự án, rồi:

```sh
uvx --from huggingface_hub python web/scripts/kho-giang.py tai    # máy mới, hoặc sau khi kéo mã mới về
uvx --from huggingface_hub python web/scripts/kho-giang.py day    # sau khi sửa kịch bản hay thu lại; commit kèm web/giang.rev
```

Bản thu gốc chưa nén (flac 48 kHz, cả buổi giảng lẫn phần chữa bài) ở `goc/co-may-2027-01-01.zip` trong kho đó, lời chữa của 12 đề ở `goc/co-may-12-de-2027-01-01.zip`: muốn đổi kiểu xuất thì làm từ đây, khỏi thu lại.

Kéo bản gỡ tiếng này về thì git xoá các tệp `.m4a` cũ trên máy: chạy `tai` là có lại.

### Thu tiếng cô cho phần chữa bài

Trang thật không có máy đọc: cô chỉ nói được những lời đã thu sẵn trong bảng `voice_clips`, lời khác chỉ hiện chữ. Đề thi chỉ được liệt kê khi câu đã duyệt và mọi văn bản đã rõ quyền; mở thêm đề thì thu thêm. Duyệt thêm câu, sửa đáp án hay lời giải thì chạy lại, chỉ phần còn thiếu được thu. Chạy trong `server/`, `DATABASE_URL` là Neon:

```sh
cargo run --bin thu-tieng -- --thieu /tmp/tieng.json --ca-nhap     # bỏ --ca-nhap nếu chỉ thu câu đã duyệt
/tmp/vieneu/bin/python ../giong/thu-san.py /tmp/tieng.json /tmp/tieng   # khoảng 1,4 giây một lời trên Apple M5; nhiều thì chạy trên Kaggle
cargo run --bin thu-tieng -- --nap /tmp/tieng --ca-nhap
```

Đổi kiểu tiếng thì thêm `--lai` vào cả hai lệnh: `--thieu` liệt kê mọi lời, `--nap` thay tiếng cũ. Sao lưu `voice_clips` trước, và chạy `VACUUM voice_clips` sau khi nạp để kho không phình gấp đôi.

Tiếng buổi giảng và tiếng chữa bài đều xuất 48 kHz, khoảng 80–96 kbps, bỏ ù dưới 90 Hz và hạ âm gió (`soft` trong `web/scripts/dung-giong.py`): bản 32 kbps trước đây nghe rè trên loa điện thoại.

### Trước khi đưa bản có migration 0007–0011 lên

- Migration chỉ thêm bảng và cột; đã chạy thử trên bản sao dữ liệu máy phát triển, số lớp, học sinh và bài nộp không đổi. Vẫn nên tạo nhánh Neon để có đường lùi.
- **Lớp đang có sẽ ngừng lưu bài mới** cho tới khi đặt `READCLUE_POLICY_VERSION` và giáo viên xác nhận phiếu cho từng em. Bài đã lưu giữ nguyên. Báo trước cho giáo viên.
- Em chưa có phiếu và chưa có bài nào được lưu sẽ bị xoá khỏi lớp sau 7 ngày.

## Việc làm một lần còn lại

Firebase Console, dự án `vietreadclue` → Authentication: bấm **Get started**, bật **Google**, rồi ở
**Settings → Authorized domains** thêm `readclue.pages.dev`. Chưa làm bước này thì giáo viên
chưa đăng nhập được; phần học sinh vẫn dùng bình thường.

## Cập nhật về sau

Azure CLI chạy qua Docker: `az() { docker run --rm -v ~/.azure:/root/.azure mcr.microsoft.com/azure-cli az "$@"; }`.

- **Máy chủ:** đẩy lên `main` rồi chạy workflow `cd.yml` (hoặc đẩy tag `v*`), lấy tag commit ngắn rồi
  `az containerapp update -n readclue-server -g vietnotion-rg --image ghcr.io/qaci-vietsoft/readclue-server:<commit>`.
- **Giao diện:** `cd deploy/pages && ../build-pages.sh && wrangler pages deploy dist --project-name readclue --branch main`.
  `build-pages.sh` soát bí mật trong gói (`npm run check:secrets`: chỉ cho phép khoá web Firebase) và dừng nếu thấy.
  Bản Pages dùng dự án Firebase khác: chép `deploy/pages/.env.production.example` thành `deploy/pages/.env.production`.
- **Thử proxy ở máy:** chạy máy chủ với `READCLUE_PROXY_SECRET=<khoá thử>` ở cổng khác 8090, rồi trong `deploy/pages`:
  `wrangler pages dev dist --port 8788 --binding BACKEND_URL=http://127.0.0.1:<cổng> --binding PROXY_SECRET=<khoá thử>`.
- **Ngữ liệu:** `cd server && DATABASE_URL='<chuỗi Neon readclue>' cargo run --bin seed -- ../content/seed --approve-demo`
  (và `../content/exams` cho mẫu đề). Lấy chuỗi bằng `az containerapp secret show -n readclue-server -g vietnotion-rg --secret-name database-url`.
