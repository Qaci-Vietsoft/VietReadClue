import type { HintResult } from "../api";
import { Icon, Lightbulb } from "./icons";

/** Gợi ý đã xem của một câu: bậc cao nhất và kết quả từng bậc. */
export interface HintState {
  seen: number;
  byLevel: Partial<Record<1 | 2 | 3, HintResult>>;
}

export const NO_HINT: HintState = { seen: 0, byLevel: {} };

const FALLBACK_TEXT: Record<string, string> = {
  het_tran_ngay: "Hôm nay AI đã hết lượt, đây là gợi ý soạn sẵn.",
  qua_nhanh: "Em xin gợi ý hơi nhanh, đây là gợi ý soạn sẵn.",
  ban: "AI đang bận, đây là gợi ý soạn sẵn.",
  loi_mo_hinh: "AI đang trục trặc, đây là gợi ý soạn sẵn.",
};

interface Props {
  kind: "mcq" | "short";
  isPoem: boolean;
  state: HintState;
  busy: boolean;
  error: string | null;
  onAsk: (level: 1 | 2 | 3) => void;
}

/**
 * Gợi ý ba bậc cho câu chờ sửa (design D7, spec practice/hints): đoạn cần đọc lại → câu hỏi gợi mở
 * dựa trên bản nháp → câu căn cứ. Bậc sau chỉ mở khi đã xem bậc trước; trắc nghiệm bỏ bậc 2.
 */
export function HintPanel({ kind, isPoem, state, busy, error, onAsk }: Props) {
  const levels: (1 | 2 | 3)[] = kind === "mcq" ? [1, 3] : [1, 2, 3];
  const label: Record<1 | 2 | 3, string> = {
    1: isPoem ? "Khổ thơ cần đọc lại" : "Đoạn cần đọc lại",
    2: "Câu hỏi gợi mở",
    3: "Câu căn cứ",
  };
  const prev = (l: 1 | 2 | 3) => levels[levels.indexOf(l) - 1];
  const one = state.byLevel[1];
  const two = state.byLevel[2];
  const three = state.byLevel[3];
  const unit = isPoem ? "khổ" : "đoạn";
  return (
    <div className="hint-panel" aria-label="Gợi ý">
      <div className="row hint-steps">
        <Icon as={Lightbulb} size={16} />
        <span className="small muted">Gợi ý:</span>
        {levels.map((l, k) => {
          const p = prev(l);
          const open = p === undefined || state.seen >= p;
          const seen = !!state.byLevel[l];
          return (
            <button
              key={l}
              type="button"
              className={`btn sm${seen ? " ghost" : ""}`}
              disabled={busy || !open || seen}
              aria-pressed={seen}
              onClick={() => onAsk(l)}
            >
              {k + 1}. {label[l]}
            </button>
          );
        })}
      </div>
      {one && <p className="small hint-out">{one.doan !== null ? `Em đọc lại ${unit} ${one.doan + 1} (đã viền trong văn bản).` : one.cau_hoi}</p>}
      {two && <p className="small hint-out">{two.cau_hoi}</p>}
      {three && (
        <p className="small hint-out">
          Câu căn cứ được tô <span className="mark-hint">viền cam</span> trong văn bản: câu {(three.can_cu ?? []).map((i) => i + 1).join(", ")}.
        </p>
      )}
      {[one, two, three].map((h) => h?.du_phong && (
        <p key={h.level} className="small muted hint-out" role="status">{FALLBACK_TEXT[h.du_phong]}</p>
      ))}
      {error && <p className="small bad-text" role="alert">{error}</p>}
    </div>
  );
}
