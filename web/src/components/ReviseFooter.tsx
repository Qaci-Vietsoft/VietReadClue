import type { GradedAnswer } from "../api";
import { pctFine } from "../labels";
import { HintPanel, type HintState } from "./HintPanel";

export interface FooterProps {
  r?: GradedAnswer;
  first?: number;
  canRevise: boolean;
  isPoem: boolean;
  hint: HintState;
  busy: boolean;
  anyBusy: boolean;
  error: string | null;
  changed: boolean;
  onRevise: () => void;
  onSkip: () => void;
  onHint: (level: 1 | 2 | 3) => void;
}

/** Phần vòng sửa dưới mỗi thẻ câu: gợi ý, "Nộp lại câu này", "Bỏ sửa, xem đáp án", so điểm. */
export function ReviseFooter({ r, first, canRevise, isPoem, hint, busy, anyBusy, error, changed, onRevise, onSkip, onHint }: FooterProps) {
  if (!r) return null;
  if (r.trang_thai === "da_sua" && first !== undefined) {
    return <div className="revise-box"><p className="revise-compare small">Lần đầu {pctFine(first)} → sau sửa {pctFine(r.score)}</p></div>;
  }
  if (r.trang_thai !== "cho_sua") return null;
  if (!canRevise) {
    return <div className="revise-box"><p className="small muted" style={{ margin: 0 }}>Không sửa được bài này nữa (mã lần làm đã hết hạn).</p></div>;
  }
  return (
    <div className="revise-box" onClick={(e) => e.stopPropagation()}>
      <HintPanel kind={r.kind} isPoem={isPoem} state={hint} busy={anyBusy} error={error} onAsk={onHint} />
      <div className="row revise-actions">
        <button type="button" className="btn sm primary" disabled={anyBusy || !changed} onClick={onRevise}>
          {busy ? "Đang chấm…" : "Nộp lại câu này"}
        </button>
        <button type="button" className="btn sm ghost" disabled={anyBusy} onClick={onSkip}>Bỏ sửa, xem đáp án</button>
      </div>
    </div>
  );
}
