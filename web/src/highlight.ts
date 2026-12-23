// Tô căn cứ theo cụm từ (design D5 của add-revise-loop).
//
// Một cụm nằm trọn trong một câu: số câu `i`, vị trí `[start, end)` đếm theo ký tự Unicode
// (code point) trong `sentences[i].text`, và trích dẫn. Máy chủ quy cụm về câu bằng trích dẫn,
// nên vị trí lệch một chút vẫn không sao.

import type { Sentence } from "./api";

export interface Span {
  i: number;
  start: number;
  end: number;
  quote: string;
}

/// Giới hạn của máy chủ: tối đa 10 cụm mỗi câu hỏi, mỗi trích dẫn 1–300 ký tự.
export const MAX_SPANS = 10;
export const MAX_QUOTE = 300;

/// Một phần của vùng chọn trên trình duyệt nằm trong câu `i`, vị trí theo UTF-16 (như `Range`).
export interface RawPart {
  i: number;
  start: number;
  end: number;
}

const WORD = /[\p{L}\p{M}\p{N}]/u;
const isWord = (c: string | undefined) => c !== undefined && WORD.test(c);

/// Đổi vị trí UTF-16 `k` trong `text` sang vị trí code point.
export function utf16ToCodePoint(text: string, k: number): number {
  return Array.from(text.slice(0, Math.max(0, Math.min(k, text.length)))).length;
}

const quoteOf = (text: string, start: number, end: number) => Array.from(text).slice(start, end).join("").normalize("NFC");

/// Đổi các phần vùng chọn (đã tách theo câu) thành cụm: đổi sang code point, nới ra cho trọn
/// từ (kéo chuột dễ cắt giữa chữ), bỏ khoảng trắng và dấu câu ở hai đầu. Phần chỉ có khoảng
/// trắng hoặc dấu câu bị bỏ.
export function partsToSpans(sentences: Sentence[], parts: RawPart[]): Span[] {
  const out: Span[] = [];
  for (const part of parts) {
    const text = sentences[part.i]?.text;
    if (text === undefined) continue;
    const chars = Array.from(text);
    let start = utf16ToCodePoint(text, part.start);
    let end = utf16ToCodePoint(text, part.end);
    while (start > 0 && isWord(chars[start - 1]) && isWord(chars[start])) start--;
    while (end < chars.length && isWord(chars[end - 1]) && isWord(chars[end])) end++;
    while (start < end && !isWord(chars[start])) start++;
    while (end > start && !isWord(chars[end - 1])) end--;
    if (start < end) out.push({ i: part.i, start, end, quote: quoteOf(text, start, end) });
  }
  return out;
}

/// Thêm cụm mới: cụm chồng hoặc sát nhau trong cùng câu được gộp làm một. Kết quả xếp theo
/// câu rồi vị trí.
export function addSpans(sentences: Sentence[], existing: Span[], added: Span[]): Span[] {
  const all = [...existing, ...added].sort((a, b) => a.i - b.i || a.start - b.start);
  const out: Span[] = [];
  for (const s of all) {
    const last = out[out.length - 1];
    if (last && last.i === s.i && s.start <= last.end) {
      last.end = Math.max(last.end, s.end);
      last.quote = quoteOf(sentences[s.i].text, last.start, last.end);
    } else {
      out.push({ ...s });
    }
  }
  return out;
}

export function removeSpan(existing: Span[], span: Span): Span[] {
  return existing.filter((s) => !(s.i === span.i && s.start === span.start && s.end === span.end));
}

/// Câu `i` được tô cả câu, một phần, hay chưa tô.
export function coverage(sentences: Sentence[], spans: Span[], i: number): "full" | "partial" | "none" {
  const mine = spans.filter((s) => s.i === i);
  if (mine.length === 0) return "none";
  const chars = Array.from(sentences[i].text);
  const covered = new Array<boolean>(chars.length).fill(false);
  for (const s of mine) for (let k = s.start; k < s.end && k < chars.length; k++) covered[k] = true;
  return chars.every((c, k) => covered[k] || !isWord(c)) ? "full" : "partial";
}

/// Bấm (chuột, chạm, Enter, phím cách) vào câu: đã tô cả câu thì bỏ tô cả câu; chưa tô hoặc
/// mới tô một phần thì tô cả câu.
export function toggleSentence(sentences: Sentence[], spans: Span[], i: number): Span[] {
  const rest = spans.filter((s) => s.i !== i);
  if (coverage(sentences, spans, i) === "full") return rest;
  const text = sentences[i].text;
  return addSpans(sentences, rest, [{ i, start: 0, end: Array.from(text).length, quote: text.normalize("NFC") }]);
}

/// Chia câu thành các đoạn để hiển thị: đoạn thường và đoạn tô (kèm cụm của nó).
export function segments(text: string, spans: Span[]): { text: string; span?: Span }[] {
  const chars = Array.from(text);
  const sorted = [...spans].sort((a, b) => a.start - b.start);
  const out: { text: string; span?: Span }[] = [];
  let k = 0;
  for (const s of sorted) {
    const start = Math.max(k, Math.min(s.start, chars.length));
    const end = Math.min(s.end, chars.length);
    if (end <= start) continue;
    if (start > k) out.push({ text: chars.slice(k, start).join("") });
    out.push({ text: chars.slice(start, end).join(""), span: s });
    k = end;
  }
  if (k < chars.length) out.push({ text: chars.slice(k).join("") });
  return out;
}

/// Các câu có cụm tô (để hiện "Câu căn cứ đã tô: …").
export function sentencesOf(spans: Span[]): number[] {
  return [...new Set(spans.map((s) => s.i))].sort((a, b) => a - b);
}

/// Dữ liệu căn cứ gửi máy chủ. Cụm dài quá giới hạn trích dẫn (thường là cả một câu văn xuôi
/// rất dài) gửi theo cách cũ: số câu, máy chủ coi như tô cả câu.
export function toAnswerEvidence(spans: Span[]): { evidence: number[]; highlights: Span[] } {
  const highlights = spans.filter((s) => Array.from(s.quote).length <= MAX_QUOTE);
  const evidence = sentencesOf(spans.filter((s) => Array.from(s.quote).length > MAX_QUOTE));
  return { evidence, highlights };
}
