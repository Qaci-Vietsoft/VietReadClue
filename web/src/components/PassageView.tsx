import type { KeyboardEvent } from "react";
import type { Sentence } from "../api";

interface Props {
  sentences: Sentence[];
  isPoem: boolean;
  /// Câu học sinh đã tô cho câu hỏi đang chọn.
  picked?: number[];
  /// Câu căn cứ đúng (hiện sau khi nộp bài).
  expected?: number[];
  /// Có cho bấm vào câu để tô không.
  onToggle?: (index: number) => void;
}

/// Văn bản chia theo câu (văn xuôi) hoặc dòng (thơ). Học sinh bấm vào câu để tô làm căn cứ.
export function PassageView({ sentences, isPoem, picked = [], expected = [], onToggle }: Props) {
  const paras: { para: number; items: { s: Sentence; i: number }[] }[] = [];
  sentences.forEach((s, i) => {
    const last = paras[paras.length - 1];
    if (last && last.para === s.para) last.items.push({ s, i });
    else paras.push({ para: s.para, items: [{ s, i }] });
  });

  const key = (i: number) => (e: KeyboardEvent) => {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      onToggle?.(i);
    }
  };

  return (
    <div className={`text ${isPoem ? "poem" : ""} ${onToggle ? "selectable" : ""}`}>
      {paras.map(({ para, items }) => (
        <p key={para}>
          {items.map(({ s, i }) => {
            const cls = ["sentence", picked.includes(i) && "picked", expected.includes(i) && "expected"].filter(Boolean).join(" ");
            return onToggle ? (
              <span
                key={i}
                className={cls}
                role="checkbox"
                aria-checked={picked.includes(i)}
                aria-label={`Câu ${i + 1}: ${s.text}`}
                tabIndex={0}
                onClick={() => onToggle(i)}
                onKeyDown={key(i)}
              >
                {s.text}{" "}
              </span>
            ) : (
              <span key={i} className={cls}>{s.text} </span>
            );
          })}
        </p>
      ))}
    </div>
  );
}
