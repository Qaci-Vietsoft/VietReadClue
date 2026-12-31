import { useEffect, useId, useRef, useState, type KeyboardEvent, type PointerEvent, type ReactNode } from "react";
import { ChevronDown, ChevronUp, Icon } from "./icons";

/** Màn hẹp dùng ngăn kéo câu hỏi (design D6 của add-revise-loop): từ 720px trở xuống. */
export const NARROW_QUERY = "(max-width: 720px)";

/** Theo dõi một media query; trình duyệt không có `matchMedia` (môi trường test) thì coi là không khớp. */
export function useMediaQuery(query: string): boolean {
  const get = () => typeof window !== "undefined" && typeof window.matchMedia === "function" && window.matchMedia(query).matches;
  const [matches, setMatches] = useState(get);
  useEffect(() => {
    if (typeof window.matchMedia !== "function") return;
    const mql = window.matchMedia(query);
    const onChange = () => setMatches(mql.matches);
    onChange();
    mql.addEventListener("change", onChange);
    return () => mql.removeEventListener("change", onChange);
  }, [query]);
  return matches;
}

/** Cao tối đa 60% màn hình; mới mở cao 50% để đủ một câu hỏi, ô viết và dòng căn cứ. */
const MAX_RATIO = 0.6;
const OPEN_RATIO = 0.5;
/** Kéo xuống thấp hơn mức này (tính từ phần đầu ngăn) thì thu gọn. */
const COLLAPSE_SLACK = 72;
/** Di chuyển ít hơn mức này coi như bấm, không phải kéo. */
const DRAG_THRESHOLD = 6;

const viewport = () => (typeof window !== "undefined" ? window.innerHeight : 800);

interface Props {
  /** Tên vùng cho trình đọc màn hình, đồng thời là chữ trên tay nắm. */
  title: string;
  /** Dòng phụ cạnh tiêu đề (ví dụ "Đã làm 1/5"). */
  summary?: ReactNode;
  /** Mở hay thu gọn khi mới hiện. */
  defaultOpen?: boolean;
  /** Phần dưới cùng luôn nằm trong ngăn khi mở (nút nộp bài). */
  footer?: ReactNode;
  children: ReactNode;
}

/**
 * Ngăn kéo từ cạnh dưới cho điện thoại. Không chặn tương tác (non-modal): văn bản phía trên
 * vẫn cuộn và tô được khi ngăn đang mở. Một khoảng trống cùng chiều cao nằm cuối trang để phần
 * cuối văn bản cuộn lên được trên ngăn.
 *
 * - Chuột/ngón tay: kéo tay nắm để đổi chiều cao (tối đa 60% màn), kéo xuống sát đáy thì thu gọn;
 *   bấm tay nắm để mở/thu gọn.
 * - Bàn phím: tay nắm là một nút có `aria-expanded`; Enter/phím cách mở hoặc thu gọn,
 *   mũi tên lên/xuống đổi chiều cao.
 */
export function BottomSheet({ title, summary, defaultOpen = true, footer, children }: Props) {
  const bodyId = useId();
  const [open, setOpen] = useState(defaultOpen);
  const [height, setHeight] = useState(() => Math.round(viewport() * OPEN_RATIO));
  const [dragging, setDragging] = useState(false);
  const headRef = useRef<HTMLButtonElement>(null);
  const drag = useRef<{ y: number; h: number; moved: boolean } | null>(null);
  const [collapsedH, setCollapsedH] = useState(0);

  const maxH = () => Math.round(viewport() * MAX_RATIO);
  const minH = () => headRef.current?.offsetHeight ?? 56;
  const clamp = (h: number) => Math.max(minH(), Math.min(maxH(), h));

  // Chiều cao khi thu gọn (chỉ còn tay nắm), để khoảng trống cuối trang khớp.
  useEffect(() => {
    setCollapsedH(headRef.current?.offsetHeight ?? 0);
  }, [summary, title]);

  // Xoay máy hay đổi cỡ cửa sổ: giữ chiều cao trong giới hạn mới.
  useEffect(() => {
    const onResize = () => setHeight((h) => clamp(h));
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const onPointerDown = (e: PointerEvent<HTMLButtonElement>) => {
    if (e.pointerType === "mouse" && e.button !== 0) return;
    const current = open ? height : minH();
    drag.current = { y: e.clientY, h: current, moved: false };
    e.currentTarget.setPointerCapture?.(e.pointerId);
  };
  const onPointerMove = (e: PointerEvent<HTMLButtonElement>) => {
    const d = drag.current;
    if (!d) return;
    const dy = d.y - e.clientY;
    if (!d.moved && Math.abs(dy) < DRAG_THRESHOLD) return;
    if (!d.moved) {
      d.moved = true;
      setDragging(true);
      setOpen(true);
    }
    setHeight(clamp(d.h + dy));
  };
  const onPointerUp = (e: PointerEvent<HTMLButtonElement>) => {
    const d = drag.current;
    if (!d) return;
    e.currentTarget.releasePointerCapture?.(e.pointerId);
    if (d.moved) {
      setDragging(false);
      const h = clamp(d.h + (d.y - e.clientY));
      if (h < minH() + COLLAPSE_SLACK) {
        setOpen(false);
        setHeight(Math.round(viewport() * OPEN_RATIO));
      } else {
        setHeight(h);
      }
    }
    // `moved` giữ lại tới sự kiện click ngay sau để không bật/tắt nhầm sau khi kéo.
  };

  const onClick = () => {
    const d = drag.current;
    drag.current = null;
    if (d?.moved) return;
    setOpen((o) => !o);
  };

  const onKeyDown = (e: KeyboardEvent<HTMLButtonElement>) => {
    const step = Math.round(viewport() * 0.1);
    if (e.key === "ArrowUp") {
      e.preventDefault();
      if (!open) setOpen(true);
      else setHeight((h) => clamp(h + step));
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      if (!open) return;
      if (height - step < minH() + COLLAPSE_SLACK) setOpen(false);
      else setHeight((h) => clamp(h - step));
    } else if (e.key === "Escape" && open) {
      e.preventDefault();
      setOpen(false);
    }
  };

  const shown = open ? height : collapsedH;

  return (
    <>
      {/* Chừa chỗ cuối trang bằng chiều cao của ngăn để đọc được tới câu cuối. */}
      <div className="sheet-spacer" style={{ height: shown }} aria-hidden="true" />
      <section
        className={`sheet${open ? " open" : ""}${dragging ? " dragging" : ""}`}
        style={open ? { height } : undefined}
        role="region"
        aria-label={title}
      >
        <button
          ref={headRef}
          type="button"
          className="sheet-head"
          aria-expanded={open}
          aria-controls={bodyId}
          onPointerDown={onPointerDown}
          onPointerMove={onPointerMove}
          onPointerUp={onPointerUp}
          onPointerCancel={onPointerUp}
          onClick={onClick}
          onKeyDown={onKeyDown}
        >
          <span className="sheet-grip" aria-hidden="true" />
          <span className="sheet-title">
            <b>{title}</b>
            {summary && <span className="muted small">{summary}</span>}
            <span className="sr-only">{open ? "Bấm để thu gọn." : "Bấm để mở."} Mũi tên lên xuống để đổi chiều cao.</span>
            <span className="spacer" />
            <Icon as={open ? ChevronDown : ChevronUp} size={18} />
          </span>
        </button>
        <div id={bodyId} className="sheet-body" hidden={!open}>
          <div className="sheet-scroll" tabIndex={0} role="group" aria-label={title}>{children}</div>
          {footer && <div className="sheet-foot">{footer}</div>}
        </div>
      </section>
    </>
  );
}
