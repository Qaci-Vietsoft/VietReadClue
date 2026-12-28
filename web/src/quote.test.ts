import { describe, expect, it } from "vitest";
import { quoteParts } from "./quote";

const marked = (text: string, quotes: string[]) => quoteParts(text, quotes.map((trich, i) => ({ i, trich }))).filter((p) => p.items.length).map((p) => p.text);

describe("tô cụm máy chấm đã trích trong câu trả lời", () => {
  it("khớp nguyên văn", () => expect(marked("Tác giả dùng biện pháp so sánh rất hay.", ["biện pháp so sánh"])).toEqual(["biện pháp so sánh"]));
  it("bỏ qua trích dẫn rỗng hoặc không có trong bài", () => expect(marked("Em thích bài thơ.", ["", "  ", "nhân hoá"])).toEqual([]));
  it("học sinh gõ không dấu vẫn tô đúng chỗ", () => expect(marked("Em thay dieu dep o day", ["Điều đẹp"])).toEqual(["dieu dep"]));
  it("giữ nguyên toàn bộ chữ của học sinh", () => {
    const t = "Đúng 👍 là đẹp.";
    expect(quoteParts(t, [{ i: 0, trich: "là đẹp" }]).map((p) => p.text).join("")).toBe(t);
    expect(marked(t, ["là đẹp"])).toEqual(["là đẹp"]);
  });
});
