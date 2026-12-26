import { ChevronLeft, ChevronRight, Icon } from "./icons";

/** Một ô trên thanh số câu: số câu (bắt đầu từ 0) hoặc chỗ rút gọn "…". */
export type NavItem = { kind: "q"; i: number } | { kind: "gap"; key: string };

/**
 * Chọn các số câu sẽ hiện. Ít câu (≤ `max`) thì hiện hết; nhiều câu thì giữ câu đầu, câu cuối và
 * vài câu quanh câu đang làm, chỗ bị bỏ thay bằng "…" (như phân trang). Luôn trả đúng tối đa `max` ô số.
 */
export function navItems(count: number, active: number, max = 7): NavItem[] {
  if (count <= 0) return [];
  if (count <= max) return Array.from({ length: count }, (_, i) => ({ kind: "q", i }));
  const middle = Math.max(1, max - 2); // số ô số giữa, trừ câu đầu và câu cuối
  let start = Math.max(1, active - Math.floor((middle - 1) / 2));
  let end = start + middle - 1;
  if (end > count - 2) {
    end = count - 2;
    start = Math.max(1, end - middle + 1);
  }
  // Dành chỗ cho "…" ở phía bị cắt.
  if (start > 1) start += 1;
  if (end < count - 2) end -= 1;
  const out: NavItem[] = [{ kind: "q", i: 0 }];
  if (start > 1) out.push({ kind: "gap", key: "dau" });
  for (let i = start; i <= end; i++) out.push({ kind: "q", i });
  if (end < count - 2) out.push({ kind: "gap", key: "cuoi" });
  out.push({ kind: "q", i: count - 1 });
  return out;
}

export interface NavDot {
  /** Lớp màu: "" | "done" | "good" | "part" | "bad". */
  state: string;
  /** Nhãn cho trình đọc màn hình, ví dụ "Câu 3, đã làm". */
  label: string;
}

/** Thanh chuyển câu gọn: ‹ · số câu (rút gọn khi nhiều) · ›. */
export function QuestionNav({ count, active, dot, onGo, max = 7 }: {
  count: number;
  active: number;
  dot: (i: number) => NavDot;
  onGo: (i: number) => void;
  max?: number;
}) {
  return (
    <div className={`qnav${count <= 5 ? " short" : ""}`} role="group" aria-label="Chuyển câu">
      <button type="button" className="btn sm qnav-arrow" onClick={() => onGo(active - 1)} disabled={active <= 0} aria-label="Câu trước" title="Câu trước">
        <Icon as={ChevronLeft} size={18} />
      </button>
      <span className="qnav-dots">
        {navItems(count, active, max).map((it) => {
          if (it.kind === "gap") return <span key={it.key} className="qnav-gap" aria-hidden="true">…</span>;
          const d = dot(it.i);
          return (
            <button
              key={it.i}
              type="button"
              className={`qdot${d.state ? ` ${d.state}` : ""}`}
              aria-label={d.label}
              aria-current={it.i === active ? "step" : undefined}
              onClick={() => onGo(it.i)}
            >
              {it.i + 1}
            </button>
          );
        })}
      </span>
      <button type="button" className="btn sm qnav-arrow" onClick={() => onGo(active + 1)} disabled={active >= count - 1} aria-label="Câu sau" title="Câu sau">
        <Icon as={ChevronRight} size={18} />
      </button>
    </div>
  );
}
