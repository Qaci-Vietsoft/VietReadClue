import { beforeEach, describe, expect, it, vi } from "vitest";
import { CHO_MS, DANH_SACH, luuDuoc, MOI_MS, quaBanLuu } from "../../deploy/pages/lib/danh-sach.js";
import { onRequest as api } from "../../deploy/pages/functions/api/[[path]].js";
import { onRequest as giang } from "../../deploy/pages/functions/giang/[[path]].js";

const B = "https://web.test";
const json = (v, init) => new Response(JSON.stringify(v), { headers: { "content-type": "application/json" }, ...init });
const flush = () => new Promise((r) => setTimeout(r, 0));

let store, cache, t;
beforeEach(() => {
  store = new Map();
  t = 1_000_000;
  cache = {
    match: vi.fn(async (k) => store.get(k.url)?.clone()),
    put: vi.fn(async (k, r) => void store.set(k.url, r)),
  };
});
const goi = async (path, hoiMayChu, cho = 20) => {
  const r = await quaBanLuu(new Request(B + path), { hoiMayChu, cache, waitUntil: () => {}, now: () => t, cho });
  const out = { status: r.status, nguon: r.headers.get("x-readclue-cache"), luu: r.headers.get("cache-control"), body: await r.text() };
  await flush();
  return out;
};

describe("bản lưu danh sách", () => {
  it("chỉ lưu bốn đường danh sách, không lưu bài đọc, lớp, điểm hay tìm theo chữ", () => {
    const ok = (p, init) => luuDuoc(new Request(B + p, init));
    expect([...DANH_SACH].every((p) => ok(p))).toBe(true);
    expect(ok("/api/passages?genre=tho")).toBe(true);
    for (const p of ["/api/passages/abc", "/api/exams/abc", "/api/me", "/api/auth/me", "/api/health", "/api/placement/items", "/api/exam-bank/questions",
      "/api/teacher/classes", "/api/teacher/passages", "/api/teacher/classes/1/gradebook", "/api/review/questions", "/api/passages/", "/api/exam-bank?q=que"]) expect(ok(p), p).toBe(false);
    expect(ok("/api/passages", { method: "POST" })).toBe(false);
  });

  it("còn mới thì không hỏi máy chủ, quá một phút thì hỏi lại", async () => {
    const may = vi.fn(async () => json(["a"]));
    expect(await goi("/api/passages", may)).toMatchObject({ nguon: "khong", body: '["a"]', luu: "no-cache" });
    t += MOI_MS - 1;
    expect(await goi("/api/passages", may)).toMatchObject({ nguon: "moi", body: '["a"]', luu: "no-cache" });
    expect(may).toHaveBeenCalledTimes(1);
    t += 1;
    expect(await goi("/api/passages", async () => json(["b"]))).toMatchObject({ nguon: "lam-moi", body: '["b"]' });
    expect(await goi("/api/passages", may)).toMatchObject({ nguon: "moi", body: '["b"]' });
  });

  it("mỗi bộ lọc một bản lưu, thứ tự tham số không quan trọng", async () => {
    await goi("/api/passages?genre=tho&grade=9", async () => json(["tho"]));
    expect((await goi("/api/passages?grade=9&genre=tho", async () => json([]))).body).toBe('["tho"]');
    expect((await goi("/api/passages?genre=truyen", async () => json(["truyen"]))).body).toBe('["truyen"]');
  });

  it("máy chủ đang ngủ thì trả bản cũ, trả lời xong thì lưu bản mới", async () => {
    await goi("/api/exams", async () => json(["cu"]));
    t += MOI_MS * 60;
    let day;
    const ngu = () => new Promise((r) => { day = () => r(json(["moi"])); });
    expect(await goi("/api/exams", ngu)).toMatchObject({ nguon: "cu", body: '["cu"]' });
    day();
    await flush(); await flush();
    expect(await goi("/api/exams", ngu)).toMatchObject({ nguon: "moi", body: '["moi"]' });
    expect(CHO_MS).toBeLessThan(2000);
  });

  it("máy chủ lỗi: có bản lưu thì dùng, chưa có thì trả nguyên lỗi và không lưu", async () => {
    const loi = async () => json({ error: "x" }, { status: 503 });
    expect(await goi("/api/exams", loi)).toMatchObject({ status: 503, body: '{"error":"x"}' });
    expect(store.size).toBe(0);
    await goi("/api/exams", async () => json(["cu"]));
    t += MOI_MS;
    expect(await goi("/api/exams", loi)).toMatchObject({ status: 200, nguon: "cu", body: '["cu"]' });
    expect(await goi("/api/exams", async () => { throw new Error("mất mạng"); })).toMatchObject({ nguon: "cu" });
  });

  it("trang HTML hay kho lưu hỏng không làm hỏng danh sách", async () => {
    await goi("/api/exams", async () => new Response("<html>", { headers: { "content-type": "text/html" } }));
    expect(store.size).toBe(0);
    cache.match = async () => { throw new Error("hỏng"); };
    cache.put = async () => { throw new Error("hỏng"); };
    expect(await goi("/api/exams", async () => json(["a"]))).toMatchObject({ status: 200, body: '["a"]' });
  });
});

describe("hàm Pages /api/*", () => {
  it("bài đọc luôn hỏi thẳng máy chủ và giữ khoá cổng; danh sách thì dùng bản lưu", async () => {
    const f = vi.fn(async () => json(["a"]));
    vi.stubGlobal("fetch", f);
    vi.stubGlobal("caches", { default: cache });
    const env = { BACKEND_URL: "https://may.test", PROXY_SECRET: "khoa" };
    const mo = async (p) => { const r = await api({ request: new Request(B + p, { headers: { "x-readclue-proxy": "gia", "x-member-token": "em" } }), env, waitUntil: () => {} }); await flush(); return r; };
    await mo("/api/passages/1"); await mo("/api/passages/1");
    expect(f).toHaveBeenCalledTimes(2);
    expect(f.mock.calls[0][0].headers.get("x-readclue-proxy")).toBe("khoa");
    expect(f.mock.calls[0][0].headers.get("x-member-token")).toBe("em");
    expect(cache.match).not.toHaveBeenCalled();
    await mo("/api/passages");
    vi.spyOn(Date, "now").mockReturnValue(Date.now());
    const r = await mo("/api/passages");
    expect(f).toHaveBeenCalledTimes(3);
    expect(r.headers.get("x-readclue-proxy")).toBeNull();
    vi.restoreAllMocks(); vi.unstubAllGlobals();
  });
});

describe("hàm Pages /giang/*", () => {
  const mo = (p, res) => giang({ request: new Request(B + p), env: { ASSETS: { fetch: async () => res } } });
  const tep = (type, status = 200) => new Response(status === 304 ? null : "x", { status, headers: { ...(type && { "content-type": type }), "cache-control": "public, max-age=0, must-revalidate" } });
  it("tệp không có thì 404 và không lưu, kể cả khi có dấu", async () => {
    const r = await mo("/giang/a/b/c.m4a?v=1", tep("text/html; charset=utf-8"));
    expect([r.status, r.headers.get("cache-control")]).toEqual([404, "no-store"]);
  });
  it("chỉ tiếng có dấu mới được giữ lâu", async () => {
    const cc = async (p, ...a) => (await mo(p, tep(...a))).headers.get("cache-control");
    expect(await cc("/giang/a/b/c.m4a?v=1", "audio/mp4")).toContain("max-age=604800");
    expect(await cc("/giang/a/b/c.m4a?v=1", null, 304)).toContain("max-age=604800");
    expect(await cc("/giang/a/b/c.m4a", "audio/mp4")).toContain("max-age=0");
    expect(await cc("/giang/a/b/nhip.json?v=1", "application/json")).toContain("max-age=0");
  });
});
