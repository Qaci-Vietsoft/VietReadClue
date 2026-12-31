// Cloudflare Pages Function: chuyển mọi yêu cầu /api/* sang máy chủ ReadClue, để giao diện và API
// cùng một nguồn (trình duyệt không cần CORS). Secret của Pages:
// - BACKEND_URL: https://readclue-server.<môi trường>.malaysiawest.azurecontainerapps.io
// - PROXY_SECRET (tuỳ chọn): cùng giá trị với READCLUE_PROXY_SECRET của máy chủ. Hàm gắn vào header
//   x-readclue-proxy để máy chủ biết yêu cầu đi qua cổng web; máy chủ có khoá thì từ chối mọi
//   /api/* gọi thẳng (trừ /api/health).
// Địa chỉ trình duyệt (CF-Connecting-IP) đi kèm trong x-readclue-client-ip cho giới hạn theo IP.
// Hai header này luôn bị ghi đè hoặc xoá, nên trình duyệt không tự gửi giả được.
// Danh sách bài và đề đi qua bản lưu ở Cloudflare (`lib/danh-sach.js`); mọi đường khác hỏi thẳng máy chủ.
import { luuDuoc, quaBanLuu } from "../../lib/danh-sach.js";

export async function onRequest({ request, env, waitUntil }) {
  if (!env.BACKEND_URL) {
    return new Response("BACKEND_URL chưa được đặt cho Cloudflare Pages", { status: 503 });
  }
  const incoming = new URL(request.url);
  const target = new URL(incoming.pathname + incoming.search, env.BACKEND_URL);
  const headers = new Headers(request.headers);
  if (env.PROXY_SECRET) {
    headers.set("x-readclue-proxy", env.PROXY_SECRET);
  } else {
    headers.delete("x-readclue-proxy");
  }
  const ip = request.headers.get("CF-Connecting-IP");
  if (ip) {
    headers.set("x-readclue-client-ip", ip);
  } else {
    headers.delete("x-readclue-client-ip");
  }
  const hoiMayChu = () => fetch(new Request(target, { method: request.method, headers, body: request.body, redirect: "manual" }));
  if (luuDuoc(request)) return quaBanLuu(request, { hoiMayChu, cache: caches.default, waitUntil });
  return hoiMayChu();
}
