import { Tip } from "./Tip";
import type { ReactNode } from "react";

/**
 * Một phần của trang: tiêu đề và ghi chú (hoặc link) trên một hàng, nội dung ở dưới.
 * `panel`: cả phần nằm trong một thẻ trắng; danh sách bài đã là các thẻ riêng thì không dùng.
 */
export function Sec({ id, title, note, tip, panel, className, children }: { id: string; title: string; note?: ReactNode; /** Lời giải thích thêm, gom vào nút chữ i cạnh tiêu đề. */ tip?: ReactNode; panel?: boolean; className?: string; children: ReactNode }) {
  return (
    <section className={`sec${panel ? " panel" : ""}${className ? ` ${className}` : ""}`} aria-labelledby={id}>
      <div className="sec-side">
        <div className="tip-line"><h2 id={id}>{title}</h2>{tip && <Tip about={title}>{tip}</Tip>}</div>
        {note && <p>{note}</p>}
      </div>
      <div className="sec-body">{children}</div>
    </section>
  );
}
