import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { describe, expect, it, vi } from "vitest";
import { pdfText } from "./pdfText";

// Trong Node, pdf.js nạp worker từ đường dẫn tệp thật thay cho địa chỉ do Vite sinh.
vi.mock("pdfjs-dist/legacy/build/pdf.worker.min.mjs?url", async () => {
  const module = await import("node:module");
  return { default: module.default.createRequire(import.meta.url).resolve("pdfjs-dist/legacy/build/pdf.worker.min.mjs") };
});

const file = (name: string) => new File([readFileSync(fileURLToPath(new URL(`./__fixtures__/${name}`, import.meta.url)))], name);

describe("đọc tệp PDF", () => {
  it("lấy đúng chữ tiếng Việt và giữ hai đoạn", async () => {
    expect(await pdfText(file("van-ban.pdf"))).toBe(
      "Con đường làng chạy dài giữa hai hàng tre. Sáng nào tôi cũng đi học trên con đường ấy, gió thổi rì rào bên tai.\n\nMùa mưa, đường lầy lội. Bà tôi vẫn đứng ở đầu ngõ chờ tôi về.",
    );
  });
  it("tệp chỉ có ảnh thì báo để thầy cô tự dán", async () => {
    await expect(pdfText(file("anh-chup.pdf"))).rejects.toThrow("Tệp này là ảnh chụp");
  });
});
