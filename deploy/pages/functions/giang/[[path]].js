// Cloudflare Pages Function cho /giang/*: tiếng và kịch bản buổi học.
// - Tệp không có: Pages trả index.html (200); đổi thành 404 không lưu, để trình duyệt không nhớ HTML thay cho tiếng.
// - Tiếng có `?v=` (dấu của bản thu, xem `clipOf` trong web/src/giang.ts): trình duyệt giữ 7 ngày, nghe lại không
//   phải tải. Thu lại thì dấu đổi nên nhận bản mới ngay. Các tệp .json vẫn hỏi lại mỗi lần, vì dấu nằm trong đó.
export async function onRequest({ request, env }) {
  const res = await env.ASSETS.fetch(request);
  if (res.status === 200 && (res.headers.get("content-type") || "").includes("text/html")) {
    return new Response("Không tìm thấy tệp.", { status: 404, headers: { "cache-control": "no-store", "content-type": "text/plain; charset=utf-8" } });
  }
  const url = new URL(request.url);
  if (!url.pathname.endsWith(".m4a") || !url.searchParams.get("v") || ![200, 206, 304].includes(res.status)) return res;
  const out = new Response(res.body, res);
  out.headers.set("cache-control", "public, max-age=604800, immutable");
  return out;
}
