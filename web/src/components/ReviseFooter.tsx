import type { GradedAnswer, Sentence } from "../api";
import { isRight, solvedSay } from "../chuaBai";
import { pctFine } from "../labels";
import { CoChua } from "./CoChua";
import type { Explain } from "../useExplain";
import { useCompanion } from "../companion";
import { fill, useVoice } from "../voices";
import { HintPanel, type HintState } from "./HintPanel";

export interface FooterProps {
  r?: GradedAnswer;
  first?: number;
  canRevise: boolean;
  isPoem: boolean;
  /** Các câu của bài đọc, để cô nhắc đúng lời văn làm căn cứ. */
  sentences?: Sentence[];
  /** Lời hỏi, để cô hướng dẫn đúng dạng câu. */
  prompt?: string;
  /** Câu em đang mở: cô đứng ở đây. */
  here?: boolean;
  hint: HintState;
  busy: boolean;
  anyBusy: boolean;
  error: string | null;
  /** Lượt sửa hết dùng được: em làm lại bài, câu trả lời vẫn còn. */
  onRedo?: () => void;
  changed: boolean;
  onRevise: () => void;
  onSkip: () => void;
  onHint: (level: 1 | 2 | 3) => void;
  /** Sang câu kế tiếp để cô chữa; câu cuối thì không có. */
  onNext?: () => void;
  /** Câu chưa đúng: nghe cách giải thích khác. */
  explain?: Explain;
}

/** Phần chữa bài dưới mỗi thẻ câu: lời cô, gợi ý, "Nộp lại câu này", "Bỏ sửa, xem đáp án", so điểm. */
export function ReviseFooter({ r, first, canRevise, isPoem, sentences = [], prompt, here = true, hint, busy, anyBusy, error, changed, onRevise, onSkip, onHint, onNext, onRedo, explain }: FooterProps) {
  const { voice } = useVoice();
  const pal = useCompanion();
  // Bản máy chủ cũ không có `trang_thai`: thẻ câu tự hiện lời giải, không có vòng sửa.
  if (!r?.trang_thai) return null;
  if (r.trang_thai !== "cho_sua") {
    const key = (!!r.dap_an?.length || !!r.explanation) && (
      <>
        {!!r.dap_an?.length && <div className="fix-key"><b>Đáp án cần có</b><ul>{r.dap_an.map((y) => <li key={y}>{y}</li>)}</ul></div>}
        {r.explanation && <div className="fix-key"><b>Lời giải</b><p>{r.explanation}</p></div>}
      </>
    );
    return (
      <div className="revise-box">
        {r.trang_thai === "da_sua" && first !== undefined && <p className="revise-compare small">Lần đầu {pctFine(first)} → sau sửa {pctFine(r.score)}</p>}
        {/* Có đáp án hay lời giải ngay dưới thì khỏi dẫn lại bằng chữ ở từng câu. Em làm đúng thì lời giải gấp lại. */}
        {isRight(r) ? key && <details className="fix-more"><summary>Xem lời giải</summary><CoChua here={here}>{key}</CoChua></details>
          : <CoChua here={here} spoken={r.trang_thai === "da_sua" || !key ? [solvedSay(r)] : []}>{key}</CoChua>}
        {/* Lượt nghe đầu cô nói từng ý trong bài rồi, khỏi bày hết ra đây. */}
        {explain && explain.loi.length > 0 && (explain.dang > 0 || !pal.on) && (
          <div className="fix-words"><div className="fix-key"><b>{explain.dang > 0 ? "Cách giải thích khác" : "Cách nghĩ"}</b>{explain.loi.map((l, i) => <p key={i}>{l}</p>)}</div></div>
        )}
        {explain?.het && (
          <div className="explain-again" onClick={(e) => e.stopPropagation()}>
            <p className="small" role="status">{explain.so > 1 ? "Em thấy cách nào dễ hiểu hơn thì nghe lại cách đó, rồi thử nói lại bằng lời của em nhé." : "Em đọc lại câu được khoanh trong bài, rồi thử nói lại bằng lời của em nhé."}</p>
            {explain.so > 1 && <div className="row">{Array.from({ length: explain.so }, (_, k) => <button key={k} type="button" className="btn sm" aria-pressed={k === explain.dang} onClick={() => explain.replay(k)}>Cách {k + 1}</button>)}</div>}
          </div>
        )}
        {explain?.error && <p className="small bad-text" role="alert">{explain.error}</p>}
        {/* Nút có ở mọi câu đã chữa: đổi câu thì thẻ không co giãn, trang không nhảy. */}
        {(onNext || (explain && !explain.het)) && (
          <div className="row">
            {explain && !explain.het && <button type="button" className="btn sm" disabled={explain.busy} onClick={explain.again}>{explain.busy ? fill("{Cô} đang nghĩ cách khác…", voice.gioi) : "Chưa hiểu, giải thích cách khác"}</button>}
            {onNext && <button type="button" className="btn sm" onClick={(e) => { e.stopPropagation(); onNext(); }}>Chữa câu tiếp theo</button>}
          </div>
        )}
      </div>
    );
  }
  if (!canRevise) {
    return <div className="revise-box"><p className="small muted" style={{ margin: 0 }}>Không sửa được bài này nữa (mã lần làm đã hết hạn).</p></div>;
  }
  return (
    <div className="revise-box" onClick={(e) => e.stopPropagation()}>
      <HintPanel r={r} here={here} sentences={sentences} prompt={prompt} isPoem={isPoem} state={hint} busy={anyBusy} error={error} onAsk={onHint} />
      {/* Máy chủ báo cả ba lý do (hết hạn, sai mã, khác bài) bằng cùng một câu mở đầu. */}
      {onRedo && error?.startsWith("Lượt sửa này") && <div className="row"><button type="button" className="btn sm primary" onClick={onRedo}>Làm lại bài, giữ câu trả lời</button></div>}
      <div className="row revise-actions">
        <button type="button" className="btn sm primary" disabled={anyBusy || !changed} onClick={onRevise}>
          {busy ? "Đang chấm…" : "Nộp lại câu này"}
        </button>
        <button type="button" className="btn sm ghost" disabled={anyBusy} onClick={onSkip}>Bỏ sửa, xem đáp án</button>
      </div>
    </div>
  );
}
