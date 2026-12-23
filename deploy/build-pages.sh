#!/bin/sh
# Dựng giao diện cho Cloudflare Pages vào deploy/pages/dist. Cấu hình Firebase lấy từ
# web/.env.production (vite tự đọc khi build).
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
cd "$here/../web"
npm ci
npx tsc --noEmit
npx vite build --outDir "$here/pages/dist" --emptyOutDir
cp "$here/pages/_headers" "$here/pages/dist/_headers"
echo "Đã dựng vào $here/pages/dist"
