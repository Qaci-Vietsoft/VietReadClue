import { existsSync, readdirSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { TEXTBOOK_APPROVED } from "../giang";

const book = JSON.parse(readFileSync("../content/sgk/lop-6.json", "utf8")) as { duyet: unknown; bai: { van_ban: { ten: string; slug: string | null; cau_hoi?: string[] }[] }[] };
const slugs = new Set(["seed", "drafts"].flatMap((d) => (existsSync(`../content/${d}`) ? readdirSync(`../content/${d}`) : [])).map((f) => f.replace(/\.json$/, "")));

describe("mục lục sách lớp 6", () => {
  it("cờ duyệt khớp với tệp", () => expect(TEXTBOOK_APPROVED).toBe(!!book.duyet));
  it("bài nào cũng dùng được: có trong kho, hoặc có ba câu gợi ý để đọc trong sách", () => {
    for (const v of book.bai.flatMap((b) => b.van_ban)) {
      if (v.slug) expect(slugs, v.ten).toContain(v.slug);
      else expect(v.cau_hoi, v.ten).toHaveLength(3);
    }
  });
});
