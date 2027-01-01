#!/bin/sh
# Dựng giao diện cho Cloudflare Pages vào deploy/pages/dist. Cấu hình Firebase lấy từ
# web/.env.production (vite tự đọc khi build); có deploy/pages/.env.production (chép từ
# .env.production.example) thì giá trị trong đó đè lên. Dựng xong soát bí mật trong gói.
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
if [ -f "$here/pages/.env.production" ]; then
  set -a
  . "$here/pages/.env.production"
  set +a
fi
cd "$here/../web"
# Kịch bản và tiếng giảng không nằm trong repo: máy nào thiếu thì dừng, đừng đưa lên một trang có buổi học hỏng.
python3 scripts/kho-giang.py soat
npm ci
npx tsc --noEmit
npx vite build --outDir "$here/pages/dist" --emptyOutDir
cp "$here/pages/_headers" "$here/pages/dist/_headers"
node scripts/check-secrets.mjs "$here/pages/dist"
echo "Đã dựng vào $here/pages/dist"
