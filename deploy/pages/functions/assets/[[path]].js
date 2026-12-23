// Cloudflare Pages Function cho /assets/*: tệp không có thì trả 404 không cache.
// Nếu thiếu hàm này, Pages trả index.html (200) cho tệp chưa có, và _headers gắn
// "immutable, 1 năm" cho mọi đường /assets/*: trình duyệt mở trang đúng lúc bản mới đang lan
// ra sẽ nhớ HTML thay cho tệp JS và thấy trang trắng tới khi xoá cache.
export async function onRequest({ request, env }) {
  const res = await env.ASSETS.fetch(request);
  const type = res.headers.get("content-type") || "";
  if (res.status === 200 && type.includes("text/html")) {
    return new Response("Không tìm thấy tệp.", { status: 404, headers: { "cache-control": "no-store", "content-type": "text/plain; charset=utf-8" } });
  }
  return res;
}
