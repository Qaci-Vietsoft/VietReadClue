import type { AnswerSource, ExamSourceInfo } from "../api";
import { answerLabel, answerTone, sourceLine } from "../examBank";
import { ExternalLink, Icon } from "./icons";

/** Link "Xem đề gốc": mở tab mới, không cho trang kia điều khiển trang này. */
export function OriginalLink({ url, className = "btn sm" }: { url: string | null; className?: string }) {
  if (!url) return null;
  return (
    <a className={className} href={url} target="_blank" rel="noopener noreferrer">
      <Icon as={ExternalLink} />
      Xem đề gốc
      <span className="sr-only"> (mở tab mới)</span>
    </a>
  );
}

/** Chip nhãn đáp án: xanh lá chính thức, vàng tham khảo, xanh dương barem AI đã duyệt. */
export function AnswerChip({ loai, nguon }: { loai: AnswerSource; nguon: string | null }) {
  return <span className={`chip ${answerTone(loai)} answer-chip`}>{answerLabel(loai, nguon, "ngan")}</span>;
}

/**
 * Khối nguồn ở đầu trang đề thật: "Đề chính thức · Vào 10 · Hà Nội 2026 · Sở GD&ĐT Hà Nội", nhãn
 * đáp án và link đề gốc. `withLink = false` khi đang làm bài (đề gốc trên trang tổng hợp thường kèm
 * đáp án gợi ý).
 */
export function SourceBlock({ nguon, withLink = true }: { nguon: ExamSourceInfo; withLink?: boolean }) {
  return (
    <div className="bank-source-block" aria-label="Nguồn đề">
      <p className="bank-source">{sourceLine(nguon)}</p>
      <div className="row bank-source-meta">
        <AnswerChip loai={nguon.dap_an_loai} nguon={nguon.dap_an_nguon} />
        {withLink && <OriginalLink url={nguon.nguon_url} />}
      </div>
    </div>
  );
}

/** Nhãn hướng dẫn chấm ở đầu phần chữa, dạng đầy đủ: "Đáp án tham khảo (nguồn: …)". */
export function GuideLabel({ loai, nguon }: { loai: AnswerSource; nguon: string | null }) {
  return <p className={`guide-label ${answerTone(loai)}`}>{answerLabel(loai, nguon, "day")}</p>;
}

/** Các ý của hướng dẫn chấm. */
export function GuideItems({ y }: { y: string[] }) {
  if (!y.length) return <p className="small muted" style={{ margin: 0 }}>Câu này chưa có ý hướng dẫn chấm.</p>;
  return (
    <ul className="guide-items">
      {y.map((t, i) => <li key={i}>{t}</li>)}
    </ul>
  );
}
