import { useCallback, useEffect, useId, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { Icon, Info } from "./icons";

const GAP = 10;
const EDGE = 12;

/**
 * Chú thích dài gom vào nút chữ i: rê chuột, bấm hoặc Tab tới thì hiện, Esc hoặc bấm chỗ khác thì đóng.
 * Chỉ dùng cho lời giải thích thêm. Cảnh báo, lỗi, việc cần làm ngay thì vẫn viết thẳng ra trang.
 */
export function Tip({ about, children }: { /** Nút này giải thích điều gì, cho trình đọc màn hình. */ about: string; children: ReactNode }) {
  const id = useId();
  const btn = useRef<HTMLButtonElement>(null);
  const box = useRef<HTMLSpanElement>(null);
  const [open, setOpen] = useState(false);
  // Đã bấm thì giữ mở tới khi bấm lại, để điện thoại không có chuột vẫn đọc được.
  const pinned = useRef(false);
  const later = useRef<ReturnType<typeof setTimeout>>();
  const close = useCallback(() => { clearTimeout(later.current); pinned.current = false; setOpen(false); }, []);
  useEffect(() => () => clearTimeout(later.current), []);

  useLayoutEffect(() => {
    const b = box.current;
    const a = btn.current?.getBoundingClientRect();
    if (!open || !b || !a) return;
    const w = b.offsetWidth;
    const h = b.offsetHeight;
    const mid = a.left + a.width / 2;
    const left = Math.max(EDGE, Math.min(mid - w / 2, window.innerWidth - w - EDGE));
    const below = a.top - h - GAP < EDGE;
    b.style.left = `${left}px`;
    b.style.top = `${below ? a.bottom + GAP : a.top - h - GAP}px`;
    b.style.setProperty("--at", `${mid - left}px`);
    b.classList.toggle("below", below);
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.stopPropagation();
      close();
    };
    const onDown = (e: Event) => { if (!btn.current?.contains(e.target as Node) && !box.current?.contains(e.target as Node)) close(); };
    document.addEventListener("keydown", onKey, true);
    document.addEventListener("pointerdown", onDown);
    window.addEventListener("scroll", close, { capture: true, passive: true });
    window.addEventListener("resize", close);
    return () => {
      document.removeEventListener("keydown", onKey, true);
      document.removeEventListener("pointerdown", onDown);
      window.removeEventListener("scroll", close, true);
      window.removeEventListener("resize", close);
    };
  }, [open, close]);

  // Chờ một nhịp để em rê chuột sang chính hộp chú thích mà không bị đóng.
  const enter = () => { clearTimeout(later.current); setOpen(true); };
  const leave = () => { later.current = setTimeout(() => { if (!pinned.current) setOpen(false); }, 160); };
  return (
    <>
      <button
        ref={btn} type="button" className="tip" aria-label={`Giải thích: ${about}`} aria-describedby={open ? id : undefined}
        onPointerEnter={(e) => { if (e.pointerType === "mouse") enter(); }}
        onPointerLeave={(e) => { if (e.pointerType === "mouse") leave(); }}
        onFocus={(e) => { if (e.currentTarget.matches(":focus-visible")) setOpen(true); }}
        onBlur={close}
        onClick={() => { pinned.current = !pinned.current; setOpen(pinned.current); }}
      >
        <Icon as={Info} size={18} />
      </button>
      {open && createPortal(<span ref={box} id={id} role="tooltip" className="tip-box" onPointerEnter={enter} onPointerLeave={leave}>{children}</span>, document.body)}
    </>
  );
}
