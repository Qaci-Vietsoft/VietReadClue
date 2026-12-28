/** Bỏ dấu và viết thường từng ký tự, giữ số ký tự như cũ để vị trí tìm được trùng với chữ gốc. */
function fold(text: string): string[] {
  return Array.from(text.normalize("NFC")).map((c) => c.normalize("NFD").replace(/\p{M}/gu, "").replace(/[đĐ]/g, "d").toLowerCase() || c);
}

export interface QuotePart {
  text: string;
  /** Các ý có trích dẫn phủ lên đoạn này. */
  items: number[];
}

/**
 * Chia câu trả lời của học sinh thành các đoạn có hoặc không có trích dẫn của máy chấm. Khớp nguyên
 * văn trước, rồi khớp không dấu, vì học sinh hay gõ thiếu dấu. Trích dẫn rỗng hoặc không tìm thấy
 * thì bỏ qua.
 */
export function quoteParts(text: string, quotes: { i: number; trich: string }[]): QuotePart[] {
  const chars = Array.from(text.normalize("NFC"));
  const exact = chars.map((c) => c);
  const folded = fold(text);
  const marks: number[][] = chars.map(() => []);
  const find = (hay: string[], needle: string[]) => {
    for (let at = 0; at + needle.length <= hay.length; at++) if (needle.every((c, k) => hay[at + k] === c)) return at;
    return -1;
  };
  for (const { i, trich } of quotes) {
    const q = trich.trim();
    if (!q) continue;
    const needle = Array.from(q.normalize("NFC"));
    let at = find(exact, needle);
    if (at < 0) at = find(folded, fold(q));
    if (at < 0) continue;
    for (let k = at; k < at + needle.length; k++) marks[k].push(i);
  }
  const out: QuotePart[] = [];
  chars.forEach((c, k) => {
    const last = out[out.length - 1];
    if (last && last.items.join() === marks[k].join()) last.text += c;
    else out.push({ text: c, items: marks[k] });
  });
  return out;
}
