# ReadClue

Luyện đọc hiểu tiếng Việt cho học sinh THCS, đúng dạng đề thi vào lớp 10: văn bản ngoài SGK theo cấp độ,
câu hỏi ba mức (nhận biết, thông hiểu, vận dụng), học sinh **tô câu căn cứ** cho từng câu trả lời, AI gợi mở
chứ không làm hộ. Giáo viên tạo lớp bằng mã, giao bài, xem bảng điểm theo kỹ năng × thể loại.

Bối cảnh, đối thủ và thứ tự tính năng: [`docs/product-brief.md`](docs/product-brief.md). Mượn gì từ dự án mã nguồn
mở nào: [`docs/oss-borrowing.md`](docs/oss-borrowing.md). Việc còn lại: [`tickets/README.md`](tickets/README.md).

## Cấu trúc

```
server/                 Rust (axum + PostgreSQL)
  crates/readclue-server  API, chấm bài, nạp ngữ liệu (bin `server`, `seed`)
  crates/llm-gateway      Cửa duy nhất gọi mô hình, luôn qua che định danh (từ VietNotion)
  crates/pii-shield       Che định danh tiếng Việt (từ VietNotion)
  crates/vn-text          Chuẩn hoá, bỏ dấu tiếng Việt (từ VietNotion)
  migrations/             Lược đồ cơ sở dữ liệu
web/                    React + Vite (PWA cài được như app)
content/seed/           Ngữ liệu mẫu: 21 văn bản, 168 câu hỏi (JSON)
content/drafts/         Bài đọc nháp chờ duyệt, học sinh chưa thấy
```

## Bản chạy thử trên mạng

https://readclue.pages.dev (cách triển khai: `deploy/README.md`).

## Chạy ở máy cá nhân

Cần: Rust, Docker. Node không bắt buộc (có thể build web bằng Docker như dưới).

```bash
# 1. Cơ sở dữ liệu (cổng 5433, không đụng Postgres của VietNotion)
cd server
cp .env.example .env            # đặt READCLUE_REVIEWER_KEY nếu muốn dùng trang duyệt câu hỏi
docker compose -p readclue up -d

# 2. Nạp ngữ liệu mẫu. --approve-demo đánh dấu câu hỏi mẫu là đã duyệt để chạy thử.
cargo run --bin seed -- ../content/seed --approve-demo

# 3. Build web
cd ../web
npm install && npm run build
# hoặc không cài Node: docker run --rm -v "$PWD":/app -w /app node:22-alpine sh -c "npm install && npm run build"

# 4. Chạy máy chủ (phục vụ luôn web đã build)
cd ../server
READCLUE_WEB_DIR=../web/dist cargo run --bin server
# mở http://127.0.0.1:8090
```

Phát triển giao diện có tải lại nóng: chạy máy chủ như bước 4 (không cần `READCLUE_WEB_DIR`), rồi `cd web && npm run dev`
và mở http://localhost:5173.

**macOS với Command Line Tools mới (SDK 27):** nếu `cargo build` báo `ld: tapi error: malformed file ... unknown architecture arm64e.x1-macos`,
trình liên kết chưa đọc được SDK 27. Chỉ định SDK cũ hơn: `export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk`.

## Quy trình đặc tả (OpenSpec)

Thay đổi lớn đi qua OpenSpec: đề xuất trong `openspec/changes/`, bản nền trong `openspec/specs/`, quy ước ở
`openspec/config.yaml`. Skill cho trợ lý AI không commit; sau khi clone chạy
`openspec init --tools agents,claude --scope project` để sinh lại `.agents/skills/` và `.claude/skills/`
(`/openspec-propose`, `/openspec-apply-change`, `/openspec-archive-change`…).

## Kiểm thử

```bash
cd server && cargo test              # tách câu, độ khó, chấm theo rubric, bất biến của gateway
# test API với Postgres thật (mỗi test tạo cơ sở dữ liệu tạm):
READCLUE_TEST_DATABASE_URL=postgres://readclue:change-me@127.0.0.1:5433/readclue cargo test --test api
cd server && cargo run --bin seed -- ../content/seed --check   # kiểm ngữ liệu: giấy phép, đáp án, neo căn cứ
cd server && cargo run --bin seed -- ../content/exams --check   # kiểm đề; thư mục đề khác thì thêm --templates ../content/exams/templates
cd web && npm test                   # xếp mức, lên/xuống cấp, ôn 1-3-7 ngày, kỹ năng × thể loại
```

## Cấu hình

| Biến | Ý nghĩa |
|---|---|
| `DATABASE_URL` | PostgreSQL |
| `READCLUE_ADDR` | Địa chỉ nghe, mặc định `127.0.0.1:8090` |
| `READCLUE_WEB_DIR` | Thư mục web đã build; bỏ trống khi chạy `npm run dev` |
| `READCLUE_LLM_MODE` | `local`: mô hình tự chạy. `provider`: dịch vụ của một hãng. Bỏ trống: như trước khi có chế độ, và chỉ chấm theo từ khoá nếu không đặt địa chỉ |
| `READCLUE_LLM_PROVIDER` | Hãng khi dùng `provider`: `qwen` (đang chọn, `qwen4-35b-a3b`), `claude`, `gpt`, `gemini`, `grok`, `deepseek`, hoặc `khac` (chuẩn OpenAI, tự đặt địa chỉ) |
| `READCLUE_LLM_URL`, `READCLUE_LLM_MODEL`, `READCLUE_LLM_API_KEY` | Địa chỉ (chỉ cho `local` và `khac`), tên mô hình, khoá. Ví dụ từng hãng ở `server/.env.example` |
| `READCLUE_REVIEWER_KEY` | Khoá vào trang duyệt kho câu hỏi (≥ 12 ký tự). Bỏ trống: tắt trang duyệt |
| `READCLUE_FIREBASE_PROJECT_ID` | Đăng nhập giáo viên bằng Google. Dự án ReadClue: `vietreadclue`. Đặt biến này thì chỉ nhận đăng nhập Google |
| `READCLUE_DEV_AUTH` | `1`: đăng nhập thử theo tên, không kiểm Google. Chỉ dùng trên máy phát triển, bị bỏ qua khi đã có Firebase |
| `READCLUE_EXPLAIN` | Cho AI sinh thêm lời giải khi học sinh nghe hết kho mà vẫn "Chưa hiểu" (mặc định tắt, kho dùng lời soạn sẵn đã duyệt; chưa bật trên trang thật với Gemini, điều khoản cấm dịch vụ hướng tới người dưới 18 tuổi) |
| `READCLUE_TUTOR`, `READCLUE_VOICE_URL` | Hỏi cô ảo 1-1 (mặc định tắt) và địa chỉ máy đọc, máy nghe trong mạng riêng. Xem [docs/huong-thay-co-ao.md](docs/huong-thay-co-ao.md) |
| `READCLUE_ATTEMPT_SECRET` | Khoá ký mã lần làm của vòng sửa (≥ 32 byte). Bỏ trống: khoá ngẫu nhiên, khởi động lại thì học sinh mất quyền sửa bài đang làm dở |

### Đăng nhập Google cho giáo viên

Dự án Firebase: `vietreadclue` (tổ chức vnu.edu.vn). Cấu hình web nằm ở `web/.env.production`, nên `npm run build`
ra bản có nút đăng nhập Google. Chạy máy chủ với `READCLUE_FIREBASE_PROJECT_ID=vietreadclue`.

Việc làm một lần trên Firebase Console (Authentication):
1. Bấm **Get started**, vào **Sign-in method**, bật **Google**.
2. Ở **Settings > Authorized domains**, thêm `readclue.pages.dev` và tên miền khác nếu có (`localhost` có sẵn; `127.0.0.1` phải thêm tay).

## Dữ liệu và quyền riêng tư

- Học sinh tự luyện: **không có tài khoản**, tiến độ chỉ lưu trong trình duyệt (`localStorage`). Máy chủ chỉ chấm, không ghi lại.
- Học sinh vào lớp: chỉ biệt danh, phải có xác nhận phụ huynh đồng ý (Luật BVDLCN 91/2025). Bài làm lưu trên máy chủ cho giáo viên xem.
  Luồng đồng ý đầy đủ (xác minh phụ huynh, rút lại đồng ý, xoá dữ liệu) là ticket T14.
- Mọi văn bản gửi tới mô hình đi qua `pii-shield` che định danh trước; trình biên dịch và `tests/no_bypass.rs` chặn mọi đường gọi khác.

## Ngữ liệu

Chỉ dùng văn bản **hết thời hạn bảo hộ** (ca dao, Hồ Xuân Hương, Nguyễn Khuyến) hoặc **nhóm tự viết**. Mỗi tệp trong
`content/seed/` ghi `license` và `license_note`. Câu hỏi mẫu do AI soạn: phải được giáo viên thật duyệt lại trước khi
dùng với học sinh (trang `/duyet`).
