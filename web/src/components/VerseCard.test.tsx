import { expect, it } from "vitest";
import type { PassageSummary } from "../api";
import { verseOf } from "./VerseCard";

const bai = (slug: string, o: Partial<PassageSummary> = {}) =>
  ({ id: slug, slug, title: slug, author: "Nguyễn Khuyến", genre: "tho", grade: 8, opening: "Câu một, / Câu hai.", ...o }) as PassageSummary;
const ngay = (d: number) => new Date(2026, 11, d);

it("mỗi ngày một bài, trong ngày không đổi", () => {
  const kho = [bai("b"), bai("a")];
  expect(verseOf(kho, ngay(1), 8)).toBe(verseOf([...kho].reverse(), ngay(1), 8));
  expect(verseOf(kho, ngay(1), 8)).not.toBe(verseOf(kho, ngay(2), 8));
});

it("chỉ lấy thơ của tác giả thật, vừa lớp em và khác bài hôm nay", () => {
  const kho = [bai("van", { genre: "truyen" }), bai("tu-viet", { author: "ReadClue" }), bai("mot-dong", { opening: "Một câu." }), bai("lop-9", { grade: 9 }), bai("hom-nay"), bai("dung")];
  for (const d of [1, 2, 3, 4]) expect(verseOf(kho, ngay(d), 8, "hom-nay")?.slug).toBe("dung");
});

it("không có bài vừa lớp thì lấy bài lớp trên, không có thơ thì thôi", () => {
  expect(verseOf([bai("lop-9", { grade: 9 })], ngay(1), 6)?.slug).toBe("lop-9");
  expect(verseOf([], ngay(1), 8)).toBeNull();
});
