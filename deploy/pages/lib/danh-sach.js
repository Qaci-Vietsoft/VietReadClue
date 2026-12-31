// Lưu tạm danh sách bài và đề ở Cloudflare. Chỉ những đường trong DANH_SACH: máy chủ trả giống hệt nhau
// cho mọi người (không đọc phiên, mã học sinh hay khoá nào). Đừng thêm đường có kiểm quyền, điểm hay bài
// làm vào đây: bản lưu dùng chung cho mọi người xem.
export const DANH_SACH = new Set(["/api/passages", "/api/exams", "/api/exam-bank", "/api/exam-bank/question-types"]);

/** Còn mới: trả bản lưu, không hỏi máy chủ. */
export const MOI_MS = 60_000;
/** Bản lưu đã cũ: chờ máy chủ chừng này rồi mới trả bản cũ (máy đang ngủ thì khởi động mất vài giây). */
export const CHO_MS = 1_500;
/** Giữ bản lưu tối đa một ngày. */
const GIU_GIAY = 86_400;
const LUC = "x-readclue-luu-luc";

export function luuDuoc(request) {
  const url = new URL(request.url);
  // Tìm theo chữ gõ (`q`) thì mỗi người một khác, lưu lại không ai dùng lại.
  return request.method === "GET" && DANH_SACH.has(url.pathname) && !url.searchParams.has("q");
}

/** Bản gửi cho trình duyệt: luôn hỏi lại Cloudflare, để bài vừa gỡ không nằm lại trên máy học sinh. */
function traVe(body, nguon) {
  return new Response(body, { headers: { "content-type": "application/json", "cache-control": "no-cache", "x-readclue-cache": nguon } });
}

/**
 * `hoiMayChu`: gọi máy chủ, trả Response. `cache`: caches.default. `waitUntil`: giữ việc chạy tiếp sau khi đã trả lời.
 * Máy chủ lỗi hoặc chậm mà có bản lưu thì trả bản lưu; không có thì trả nguyên câu trả lời của máy chủ.
 */
export async function quaBanLuu(request, { hoiMayChu, cache, waitUntil, now = Date.now, cho = CHO_MS }) {
  const url = new URL(request.url);
  url.searchParams.sort();
  const khoa = new Request(url.toString());
  const cu = await cache.match(khoa).catch(() => undefined);
  if (cu && now() - Number(cu.headers.get(LUC)) < MOI_MS) return traVe(cu.body, "moi");

  const lay = (async () => {
    const res = await hoiMayChu();
    if (res.status !== 200 || !(res.headers.get("content-type") ?? "").includes("application/json")) return { res };
    const body = await res.text();
    const luu = new Response(body, {
      headers: { "content-type": "application/json", "cache-control": `public, max-age=${GIU_GIAY}`, [LUC]: String(now()) },
    });
    waitUntil(cache.put(khoa, luu).catch(() => undefined));
    return { body };
  })();
  if (!cu) {
    const { res, body } = await lay;
    return res ?? traVe(body, "khong");
  }

  const moi = lay.catch(() => ({}));
  waitUntil(moi);
  let hen;
  const het = new Promise((xong) => { hen = setTimeout(() => xong({}), cho); });
  const { body } = await Promise.race([moi, het]);
  clearTimeout(hen);
  return body === undefined ? traVe(cu.body, "cu") : traVe(body, "lam-moi");
}
