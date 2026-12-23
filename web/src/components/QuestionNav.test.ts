import { describe, expect, it } from "vitest";
import { navItems } from "./QuestionNav";

const show = (count: number, active: number, max = 7) =>
  navItems(count, active, max).map((x) => (x.kind === "gap" ? "…" : String(x.i + 1))).join(" ");

describe("thanh số câu rút gọn khi nhiều câu", () => {
  it("it_cau_thi_hien_het", () => {
    expect(show(5, 0)).toBe("1 2 3 4 5");
    expect(show(7, 3)).toBe("1 2 3 4 5 6 7");
  });
  it("nhieu_cau_o_dau", () => {
    expect(show(1001, 0)).toBe("1 2 3 4 5 … 1001");
  });
  it("nhieu_cau_o_giua_giu_cau_dang_lam", () => {
    const s = show(1001, 499);
    expect(s.startsWith("1 … ")).toBe(true);
    expect(s.endsWith(" … 1001")).toBe(true);
    expect(s).toContain("500");
  });
  it("nhieu_cau_o_cuoi", () => {
    expect(show(1001, 1000)).toBe("1 … 997 998 999 1000 1001");
  });
  it("khong_bao_gio_qua_max_o_so", () => {
    for (const n of [8, 9, 12, 40, 1001]) {
      for (let a = 0; a < n; a += Math.max(1, Math.floor(n / 13))) {
        const items = navItems(n, a);
        expect(items.filter((x) => x.kind === "q").length).toBeLessThanOrEqual(7);
        expect(items.some((x) => x.kind === "q" && x.i === a)).toBe(true);
      }
    }
  });
});
