import type { Sentence } from "../api";

/** Cắt gọn ở ranh giới từ để một câu dài vẫn nằm trong một hai dòng. */
export function clip(text: string, max = 56): string {
  const t = text.trim();
  return t.length <= max ? t : `${t.slice(0, max).replace(/\s+\S*$/, "")}…`;
}

/**
 * Căn cứ em đã tô, nhắc bằng chính lời của câu đó. Không ghi số thứ tự câu văn: bài đọc không đánh
 * số câu, và "câu 3" dễ hiểu nhầm là câu hỏi số 3.
 */
export function EvidenceNote({ picked, sentences, empty }: { picked: number[]; sentences?: Sentence[]; empty: string }) {
  if (picked.length === 0) return <span>{empty}</span>;
  const said = picked.flatMap((i) => sentences?.[i]?.text ?? []);
  if (said.length === 0) return <span>Em đã tô {picked.length} câu trong bài đọc.</span>;
  return <span>Em đã tô trong bài đọc: <span className="evidence-said">{said.map((t) => `“${clip(t)}”`).join(", ")}</span></span>;
}
