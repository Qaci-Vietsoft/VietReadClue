import type { GradedAnswer, HintResult, Sentence } from "../api";
import { hintSay } from "../chuaBai";
import { CoChua } from "./CoChua";
import { useVoice } from "../voices";
import { Icon, Lightbulb } from "./icons";

/** Gợi ý đã xem của một câu: bậc cao nhất, kết quả từng bậc, và bậc em đang mở. */
export interface HintState {
  seen: number;
  byLevel: Partial<Record<1 | 2 | 3, HintResult>>;
  now?: 1 | 2 | 3;
}

export const NO_HINT: HintState = { seen: 0, byLevel: {} };

/** Vừa xin được gợi ý bậc `level`: nhớ lại và mở bậc đó. */
export const withHint = (old: HintState, level: 1 | 2 | 3, h: HintResult): HintState =>
  ({ seen: Math.max(old.seen, level), byLevel: { ...old.byLevel, [level]: h }, now: level });

const FALLBACK_TEXT: Record<string, string> = {
  het_tran_ngay: "Hôm nay AI đã hết lượt, đây là gợi ý soạn sẵn.",
  qua_nhanh: "Em xin gợi ý hơi nhanh, đây là gợi ý soạn sẵn.",
  ban: "AI đang bận, đây là gợi ý soạn sẵn.",
  loi_mo_hinh: "AI đang trục trặc, đây là gợi ý soạn sẵn.",
};

interface Props {
  r: GradedAnswer;
  here: boolean;
  sentences: Sentence[];
  prompt?: string;
  isPoem: boolean;
  state: HintState;
  busy: boolean;
  error: string | null;
  onAsk: (level: 1 | 2 | 3) => void;
}

/**
 * Cô chữa câu còn được sửa, theo ba bậc (design D7, spec practice/hints): đoạn cần đọc lại → câu hỏi gợi mở dựa trên
 * bản nháp → câu căn cứ. Em chọn bậc nào thì cô khoanh chỗ đó trong bài và hướng dẫn cách làm; bậc đã xem bấm lại
 * được. Bậc sau chỉ mở khi đã xem bậc trước; trắc nghiệm bỏ bậc 2.
 */
export function HintPanel({ r, here, sentences, prompt, isPoem, state, busy, error, onAsk }: Props) {
  const levels: (1 | 2 | 3)[] = r.kind === "mcq" ? [1, 3] : [1, 2, 3];
  const label: Record<1 | 2 | 3, string> = {
    1: isPoem ? "Khổ thơ cần đọc lại" : "Đoạn cần đọc lại",
    2: "Câu hỏi gợi mở",
    3: "Câu căn cứ",
  };
  const unit = isPoem ? "khổ" : "đoạn";
  const now = state.now ?? (state.seen as 0 | 1 | 2 | 3);
  const { who } = useVoice();
  const h = now ? state.byLevel[now] : undefined;
  // Chưa chọn gợi ý thì thẻ không ghi gì: phần còn thiếu đã ở ngay trên, lặp ở câu nào cũng vậy chỉ thêm rối.
  // Chỉ chép lại phần em cần nhìn lúc viết; "đọc lại đoạn nào", "căn cứ ở đâu" thì cô đã chỉ trong bài.
  const says = now ? hintSay(now, state, r, unit, sentences, prompt) : [];
  return (
    <div className="hint-panel" role="group" aria-label="Gợi ý">
      <CoChua here={here} spoken={says.slice(0, now === 1 ? 2 : now === 3 ? 1 : 0)} notes={now === 2 ? says : now === 3 ? says.slice(1) : []} />
      {h?.du_phong && <p className="muted small" role="status">{FALLBACK_TEXT[h.du_phong]}</p>}
      <p className="hint-label"><Icon as={Lightbulb} size={16} />Em chọn gợi ý, {who["cô"]} khoanh trong bài</p>
      <div className={`hint-steps${levels.length === 2 ? " two" : ""}`}>
        {levels.map((l, k) => {
          const before = levels[k - 1];
          const open = before === undefined || state.seen >= before;
          return (
            <button key={l} type="button" className={`btn sm${l === now ? " on" : ""}`} disabled={busy || !open} aria-pressed={l === now} onClick={() => onAsk(l)}>
              {k + 1}. {label[l]}
            </button>
          );
        })}
      </div>
      {error && <p className="small bad-text" role="alert">{error}</p>}
    </div>
  );
}
