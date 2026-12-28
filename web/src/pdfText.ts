/** Lấy chữ từ tệp PDF ngay trên máy của thầy cô (tệp không gửi lên máy chủ). */

export const MAX_PAGES = 30;
const MAX_BYTES = 20 * 1024 * 1024;

/** Một mẩu chữ của pdf.js: chữ, toạ độ dọc và có xuống dòng sau mẩu này không. */
export interface PdfItem {
  str: string;
  y: number;
  height: number;
  hasEOL: boolean;
}

/**
 * Ghép các mẩu chữ thành đoạn. Hết dòng thì nối bằng dấu cách; khoảng cách dọc lớn hơn hẳn chiều
 * cao dòng thì sang đoạn mới. PDF không ghi đoạn nên thầy cô vẫn cần xem lại.
 */
export function itemsToText(items: PdfItem[]): string {
  let out = "";
  let last: PdfItem | null = null;
  for (const it of items) {
    if (last && it.str.trim()) {
      const gap = Math.abs(last.y - it.y);
      const line = Math.max(last.height, it.height, 1);
      if (gap > line * 1.9) out = `${out.trimEnd()}\n\n`;
      else if (gap > line * 0.5 && !/\s$/.test(out)) out += " ";
    }
    out += it.str;
    if (it.str.trim()) last = it;
    if (it.hasEOL && !/\s$/.test(out)) out += " ";
  }
  return out.replace(/[ \t]+/g, " ").replace(/ *\n */g, "\n").trim();
}

export async function pdfText(file: File): Promise<string> {
  if (file.size > MAX_BYTES) throw new Error("Tệp lớn hơn 20 MB. Thầy cô tách bớt trang rồi thử lại.");
  const [pdfjs, worker] = await Promise.all([import("pdfjs-dist/legacy/build/pdf.mjs"), import("pdfjs-dist/legacy/build/pdf.worker.min.mjs?url")]);
  pdfjs.GlobalWorkerOptions.workerSrc = worker.default;
  const task = pdfjs.getDocument({ data: new Uint8Array(await file.arrayBuffer()) });
  try {
    const doc = await task.promise.catch((e: Error) => {
      throw new Error(e.name === "PasswordException" ? "Tệp PDF có mật khẩu. Thầy cô bỏ mật khẩu rồi thử lại." : "Không đọc được tệp này. Thầy cô kiểm tra đúng là tệp PDF.");
    });
    if (doc.numPages > MAX_PAGES) throw new Error(`Tệp có ${doc.numPages} trang, chỉ đọc được tối đa ${MAX_PAGES} trang.`);
    const pages: string[] = [];
    for (let n = 1; n <= doc.numPages; n++) {
      const content = await (await doc.getPage(n)).getTextContent();
      pages.push(itemsToText(content.items.flatMap((it) => ("str" in it ? [{ str: it.str, y: it.transform[5] as number, height: it.height, hasEOL: it.hasEOL }] : []))));
    }
    const text = pages.filter(Boolean).join("\n\n").normalize("NFC");
    if (text.replace(/\s/g, "").length < 20) throw new Error("Tệp này là ảnh chụp nên không lấy được chữ. Thầy cô gõ hoặc dán chữ vào ô bên dưới.");
    return text;
  } finally {
    await task.destroy();
  }
}
