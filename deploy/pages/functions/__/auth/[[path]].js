// Cloudflare Pages Function: chuyển /__/auth/* (trang xử lý đăng nhập của Firebase) sang
// <project>.firebaseapp.com, để đăng nhập Google kiểu chuyển trang chạy cùng nguồn với giao diện.
export async function onRequest({ request, env }) {
  const host = env.FIREBASE_AUTH_HOST || "vietreadclue.firebaseapp.com";
  const incoming = new URL(request.url);
  const target = new URL(incoming.pathname + incoming.search, `https://${host}`);
  return fetch(new Request(target, request));
}
