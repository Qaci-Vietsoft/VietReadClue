import { describe, expect, it } from "vitest";
import { itemsToText, type PdfItem } from "./pdfText";

const line = (str: string, y: number, hasEOL = true): PdfItem => ({ str, y, height: 12, hasEOL });

describe("ghép chữ từ PDF", () => {
  it("nối các dòng của một đoạn, tách đoạn khi cách xa", () => {
    expect(itemsToText([line("Mùa thu về trên", 700), line("những con đường.", 685), line("Lá rơi đầy sân.", 640)])).toBe("Mùa thu về trên những con đường.\n\nLá rơi đầy sân.");
  });
  it("giữ dấu tiếng Việt, không chèn khoảng trắng giữa chữ cùng dòng", () => {
    expect(itemsToText([line("Đường ", 700, false), line("làng", 700, false), line(" quanh co.", 700)])).toBe("Đường làng quanh co.");
  });
});
