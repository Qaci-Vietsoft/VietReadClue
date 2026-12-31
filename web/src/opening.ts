import type { Genre, Sentence } from "./api";

/** Mấy dòng mở đầu của văn bản: bốn dòng thơ, hoặc các câu đầu của văn xuôi tới khoảng `max` ký tự. */
export function opening(sentences: Sentence[], genre: Genre, max = 230): string[] {
  if (genre === "tho") return sentences.slice(0, 4).map((s) => s.text);
  let out = "";
  for (const s of sentences) {
    if (s.para !== sentences[0].para) break;
    if (out && out.length + s.text.length > max) break;
    out += (out ? " " : "") + s.text;
  }
  if (out.length > max + 60) out = `${out.slice(0, max).replace(/\s+\S*$/, "")}…`;
  return out ? [out] : [];
}

const KEY = "readclue.opening.v2";
/** Đủ cho cả thư viện; quá số này thì bỏ bài nhớ lâu nhất. */
const KEEP = 80;

function read(): Record<string, string[]> {
  try {
    const x = JSON.parse(localStorage.getItem(KEY) ?? "null");
    return x && typeof x === "object" && !Array.isArray(x) ? x : {};
  } catch {
    return {};
  }
}

/** Nhớ lời mở đầu trên máy để mở lại trang không phải hỏi máy chủ lần nữa. */
export function keepOpening(id: string, lines: string[]) {
  try {
    const { [id]: _, ...rest } = read();
    localStorage.setItem(KEY, JSON.stringify(Object.fromEntries([...Object.entries(rest).slice(1 - KEEP), [id, lines]])));
  } catch {
    /* chế độ riêng tư: lần sau không có lời mở đầu, việc khác vẫn chạy */
  }
}

export function keptOpening(id: string): string[] {
  const x = read()[id];
  return Array.isArray(x) ? x.filter((l) => typeof l === "string") : [];
}
