// Soát gói giao diện trước khi đưa lên mạng (T28, scenario "Soát gói giao diện"): không tệp nào
// trong thư mục đã dựng được chứa khoá Google (`AIza...`, như khoá Gemini) hay chuỗi kết nối
// Postgres. Ngoại lệ duy nhất: khoá web Firebase của chính trang (VITE_FIREBASE_API_KEY), vốn là
// định danh công khai Firebase cho phép để trong mã trình duyệt.
//
//   node scripts/check-secrets.mjs [thư mục]   (mặc định: dist)
//
// Khoá web Firebase được phép đọc từ biến môi trường VITE_FIREBASE_API_KEY, không có thì từ
// web/.env.production (đúng thứ tự vite dùng khi dựng).

import { readdirSync, readFileSync, statSync, existsSync } from "node:fs";
import { join, relative, resolve, dirname } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const GOOGLE_KEY = /AIza[0-9A-Za-z_-]{20,}/g;
const POSTGRES_URL = /postgres(?:ql)?:\/\/[^\s"'`]*/gi;

/** Che phần giữa để lời báo không chép lại bí mật. */
export function mask(s) {
  return s.length <= 10 ? `${s.slice(0, 4)}…` : `${s.slice(0, 8)}…${s.slice(-2)}`;
}

/**
 * Chuỗi giống bí mật trong `text`, trừ các khoá web Firebase trong `allowed`.
 * @param {string} text
 * @param {string[]} allowed
 * @returns {{ kind: string, value: string }[]}
 */
export function findSecrets(text, allowed = []) {
  const ok = new Set(allowed.filter(Boolean));
  const out = [];
  for (const m of text.matchAll(GOOGLE_KEY)) {
    if (!ok.has(m[0])) out.push({ kind: "khoá Google (AIza…)", value: m[0] });
  }
  for (const m of text.matchAll(POSTGRES_URL)) out.push({ kind: "chuỗi kết nối Postgres", value: m[0] });
  return out;
}

/** Đọc VITE_FIREBASE_API_KEY từ nội dung một tệp .env. */
export function envValue(content, name) {
  for (const line of content.split(/\r?\n/)) {
    const m = line.match(/^\s*(?:export\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(.*)\s*$/);
    if (m && m[1] === name) return m[2].replace(/^(['"])(.*)\1$/, "$2").trim();
  }
  return undefined;
}

function allowedKeys(webDir) {
  const keys = [];
  if (process.env.VITE_FIREBASE_API_KEY) keys.push(process.env.VITE_FIREBASE_API_KEY.trim());
  const envFile = join(webDir, ".env.production");
  if (existsSync(envFile)) {
    const v = envValue(readFileSync(envFile, "utf8"), "VITE_FIREBASE_API_KEY");
    if (v) keys.push(v);
  }
  return keys;
}

function* files(dir) {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) yield* files(p);
    else yield p;
  }
}

function main() {
  const webDir = resolve(dirname(fileURLToPath(import.meta.url)), "..");
  const target = resolve(process.argv[2] ?? join(webDir, "dist"));
  if (!existsSync(target)) {
    console.error(`Không thấy ${target}: chạy \`npm run build\` trước.`);
    process.exit(2);
  }
  const allowed = allowedKeys(webDir);
  let count = 0;
  let found = 0;
  for (const file of files(target)) {
    count += 1;
    const text = readFileSync(file).toString("latin1");
    for (const hit of findSecrets(text, allowed)) {
      found += 1;
      console.error(`${relative(process.cwd(), file)}: ${hit.kind} ${mask(hit.value)}`);
    }
  }
  if (found > 0) {
    console.error(`Soát bí mật: ${found} chuỗi giống bí mật trong gói giao diện. Không đưa bản này lên mạng.`);
    process.exit(1);
  }
  console.log(`Soát bí mật: ${count} tệp trong ${relative(process.cwd(), target) || "."} sạch (khoá web Firebase được phép: ${allowed.length ? "có" : "không"}).`);
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) main();
