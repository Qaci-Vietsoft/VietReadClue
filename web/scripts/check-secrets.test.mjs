import { describe, expect, it } from "vitest";
import { envValue, findSecrets, mask } from "./check-secrets.mjs";

const FIREBASE = "AIzaSyFAKEfirebaseWebKey000000000000000";
const GEMINI = "AIzaSyFAKEgeminiModelKey11111111111111";

describe("soát bí mật trong gói giao diện", () => {
  it("cho phép đúng khoá web Firebase, báo mọi khoá AIza khác", () => {
    const js = `const c={apiKey:"${FIREBASE}"};fetch(u,{headers:{k:"${GEMINI}"}})`;
    const hits = findSecrets(js, [FIREBASE]);
    expect(hits.map((h) => h.value)).toEqual([GEMINI]);
    expect(findSecrets(js, []).length).toBe(2);
  });

  it("báo chuỗi kết nối Postgres", () => {
    const hits = findSecrets('x="postgres://readclue:pw@db.neon.tech/readclue";y="postgresql://a@b/c"', [FIREBASE]);
    expect(hits.map((h) => h.kind)).toEqual(["chuỗi kết nối Postgres", "chuỗi kết nối Postgres"]);
  });

  it("gói sạch không báo gì", () => {
    expect(findSecrets("export const a = 1; // AIza ngắn không phải khoá", [])).toEqual([]);
  });

  it("đọc khoá Firebase từ tệp .env và che khi in", () => {
    expect(envValue(`# chú thích\nVITE_FIREBASE_API_KEY=${FIREBASE}\nVITE_X=1`, "VITE_FIREBASE_API_KEY")).toBe(FIREBASE);
    expect(envValue(`VITE_FIREBASE_API_KEY="${FIREBASE}"`, "VITE_FIREBASE_API_KEY")).toBe(FIREBASE);
    expect(mask(GEMINI)).not.toContain(GEMINI.slice(8, -2));
  });
});
