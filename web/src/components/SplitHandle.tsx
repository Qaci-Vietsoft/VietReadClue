import { useCallback, useRef, useState, type CSSProperties, type KeyboardEvent, type PointerEvent, type RefObject } from "react";

/**
 * Thanh kéo giữa cột văn bản và cột câu hỏi (màn rộng). Tỉ lệ cột trái tính theo %, lưu trên máy,
 * áp qua biến CSS `--rc-left` nên màn hẹp (một cột) không bị ảnh hưởng.
 */
const KEY = "readclue.splitLeft";
const MIN = 28;
const MAX = 72;
const DEFAULT = 50;

const clamp = (v: number) => Math.min(MAX, Math.max(MIN, Math.round(v * 10) / 10));

function load(): number {
  try {
    const v = Number(localStorage.getItem(KEY));
    return Number.isFinite(v) && v >= MIN && v <= MAX ? v : DEFAULT;
  } catch {
    return DEFAULT;
  }
}

function save(v: number) {
  try {
    localStorage.setItem(KEY, String(v));
  } catch {
    /* chế độ riêng tư: vẫn kéo được trong phiên này */
  }
}

export function useSplit() {
  const [left, setLeft] = useState(load);
  const set = useCallback((v: number) => {
    const c = clamp(v);
    setLeft(c);
    save(c);
  }, []);
  return [left, set] as const;
}

export function splitStyle(left: number): CSSProperties {
  return { "--rc-left": left } as CSSProperties;
}

export function SplitHandle({ container, left, onChange }: { container: RefObject<HTMLElement>; left: number; onChange: (v: number) => void }) {
  const [dragging, setDragging] = useState(false);
  const latest = useRef(left);
  latest.current = left;

  const fromPointer = (clientX: number) => {
    const box = container.current?.getBoundingClientRect();
    if (!box || box.width === 0) return;
    onChange(((clientX - box.left) / box.width) * 100);
  };

  const onPointerDown = (e: PointerEvent<HTMLDivElement>) => {
    if (e.button !== 0) return;
    e.preventDefault();
    try {
      e.currentTarget.setPointerCapture(e.pointerId);
    } catch {
      /* trình duyệt không cho giữ con trỏ: vẫn kéo được khi con trỏ còn trên thanh */
    }
    setDragging(true);
    document.body.classList.add("rc-resizing");
  };
  const onPointerMove = (e: PointerEvent<HTMLDivElement>) => {
    if (dragging) fromPointer(e.clientX);
  };
  const stop = (e: PointerEvent<HTMLDivElement>) => {
    if (!dragging) return;
    try {
      e.currentTarget.releasePointerCapture?.(e.pointerId);
    } catch {
      /* đã nhả */
    }
    setDragging(false);
    document.body.classList.remove("rc-resizing");
  };
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    const step = e.shiftKey ? 10 : 2;
    if (e.key === "ArrowLeft") onChange(latest.current - step);
    else if (e.key === "ArrowRight") onChange(latest.current + step);
    else if (e.key === "Home") onChange(MIN);
    else if (e.key === "End") onChange(MAX);
    else if (e.key === "Enter") onChange(DEFAULT);
    else return;
    e.preventDefault();
  };

  return (
    <div
      className={`split-handle${dragging ? " dragging" : ""}`}
      role="separator"
      aria-orientation="vertical"
      aria-label="Kéo để chia lại bề rộng văn bản và câu hỏi"
      aria-valuemin={MIN}
      aria-valuemax={MAX}
      aria-valuenow={Math.round(left)}
      aria-valuetext={`Văn bản chiếm ${Math.round(left)}% bề ngang`}
      tabIndex={0}
      title="Kéo để chia lại bề rộng · bấm đúp để về giữa"
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={stop}
      onPointerCancel={stop}
      onDoubleClick={() => onChange(DEFAULT)}
      onKeyDown={onKeyDown}
    >
      <span className="split-grip" aria-hidden="true" />
    </div>
  );
}
