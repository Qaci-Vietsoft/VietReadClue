import type { ReactNode } from "react";
import { useCompanion } from "../companion";
import { fill, useVoice } from "../voices";

/**
 * Phần ghi lại lời cô ở thẻ câu, để em nhìn trong lúc viết. Cô thì đứng trong bài đọc (`CoGiang`); câu em chưa mở, hoặc
 * trang không có cô, thì lời nằm hết ở đây. `spoken`: lời cô đã nói trong bài, chỉ hiện khi không thấy cô.
 */
export function CoChua({ here, spoken = [], notes = [], children }: { here: boolean; spoken?: string[]; notes?: string[]; children?: ReactNode }) {
  const { on } = useCompanion();
  const { voice } = useVoice();
  const line = (s: string, i: number, cls?: string) => <p key={`${i}-${s}`} className={cls}>{fill(s, voice.gioi)}</p>;
  if (!spoken.length && !notes.length && !children) return null;
  return (
    <div className={`fix-words${on && here && !notes.length && !children ? " said" : ""}`}>
      {spoken.map((s, i) => line(s, i, on && here ? "said" : undefined))}
      {notes.filter(Boolean).map((s, i) => line(s, i))}
      {children}
    </div>
  );
}
