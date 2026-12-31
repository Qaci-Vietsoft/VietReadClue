import { useCallback, useEffect, useMemo, useRef, useState, type KeyboardEvent, type MouseEvent } from "react";
import type { Sentence } from "../api";
import { addSpans, coverage, MAX_SPANS, partsToSpans, removeSpan, segments, toggleSentence, type RawPart, type Span } from "../highlight";
import { moveFocus } from "./keys";
import { Eraser, Highlighter, Icon } from "./icons";
import { groupsOf, PenRing } from "./PenRing";
import { CoGiang } from "./CoGiang";
import { useCompanion } from "../companion";
import { calm } from "../gaze";
import { brief, heardIn, type Lesson } from "../chuaBai";

interface Props {
  /// Tên tác giả (và nguồn) của bài thơ: đứng dưới bài, lệch phải như trong sách. Văn xuôi thì ghi ở đầu bài.
  byline?: string | null;
  sentences: Sentence[];
  isPoem: boolean;
  /// Câu học sinh đã tô cả câu (cách cũ, dùng ở màn giáo viên, ôn tập, duyệt câu hỏi).
  picked?: number[];
  /// Câu căn cứ đúng (hiện sau khi nộp bài).
  expected?: number[];
  /// Câu căn cứ gợi ý bậc 3 (kiểu riêng, khác căn cứ đúng và phần em tô).
  hinted?: number[];
  /// Đoạn (khổ) gợi ý bậc 1: cô khoanh cả đoạn và cuộn tới.
  focusPara?: number | null;
  /// Cô đang chữa một câu: cô vào hẳn trong bài, đi tới từng câu, khoanh và nói.
  lesson?: Lesson | null;
  /// Lượt chữa (một bài, một đề): lời chung cô đã nói ở câu trước trong cùng lượt thì không nói lại.
  luot?: string;
  /// Màn một cột: đưa em từ chỗ cô về lại câu hỏi.
  onBack?: () => void;
  /// Cách cũ: bấm vào câu để tô cả câu.
  onToggle?: (index: number) => void;
  /// Cụm học sinh đã tô (hiển thị bằng `<mark>`).
  highlights?: Span[];
  /// Có thì bật tô theo cụm từ: chọn chữ rồi bấm "Tô căn cứ"; bấm vào câu (hoặc Enter, phím
  /// cách) để tô cả câu; bấm vào cụm đã tô rồi "Bỏ tô" để bỏ.
  onHighlightsChange?: (spans: Span[]) => void;
}

/// Nút nổi: "Tô căn cứ" cho vùng đang chọn, hoặc "Bỏ tô" cho cụm vừa bấm vào.
type Tool = { kind: "add"; spans: Span[]; x: number; y: number } | { kind: "remove"; span: Span; x: number; y: number };

const shortQuote = (q: string) => {
  const chars = Array.from(q);
  return chars.length > 24 ? `${chars.slice(0, 24).join("")}…` : q;
};

/// Vị trí UTF-16 của điểm (node, offset) tính từ đầu phần chữ của câu `host`.
function offsetIn(host: Element, node: Node, offset: number): number {
  const r = document.createRange();
  r.selectNodeContents(host);
  r.setEnd(node, offset);
  return r.toString().length;
}

/// Tách vùng chọn theo câu: mỗi câu giao với vùng chọn cho một phần (vị trí UTF-16).
export function rangeToParts(container: Element, range: Range): RawPart[] {
  const parts: RawPart[] = [];
  container.querySelectorAll<HTMLElement>("[data-sentence]").forEach((host) => {
    if (!range.intersectsNode(host)) return;
    const len = host.textContent?.length ?? 0;
    const start = host.contains(range.startContainer) ? offsetIn(host, range.startContainer, range.startOffset) : 0;
    const end = host.contains(range.endContainer) ? offsetIn(host, range.endContainer, range.endOffset) : len;
    if (end > start) parts.push({ i: Number(host.dataset.sentence), start, end });
  });
  return parts;
}

/// Văn bản chia theo câu (văn xuôi) hoặc dòng (thơ). Học sinh tô căn cứ theo cụm từ hoặc cả câu.
export function PassageView({ byline, sentences, isPoem, picked = [], expected = [], hinted = [], focusPara = null, lesson: full = null, luot = "", onBack, onToggle, highlights = [], onHighlightsChange }: Props) {
  const box = useRef<HTMLDivElement>(null);
  // Khung hỏi đang mở thì cô nói chuyện ở đó; trong bài chỉ còn nét khoanh.
  const pal = useCompanion();
  // Chốt lúc cô bắt đầu một lời chữa, để lời đang nói không tự biến mất.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const said = useMemo(() => new Map(heardIn(luot)), [luot, full?.id]);
  const lesson = full && brief(full, said);
  const guided = !!lesson && pal.on && !pal.open;
  const [reached, setReached] = useState({ id: "", k: -1 });
  const now = useRef(lesson);
  now.current = lesson;
  const onReach = useCallback((id: string, k: number) => {
    setReached({ id, k });
    const chung = now.current?.id === id && now.current.steps[k]?.chung;
    const noi = heardIn(luot);
    if (chung && !noi.has(chung)) noi.set(chung, id);
  }, [luot]);
  const step = !lesson || !guided ? Infinity : reached.id === lesson.id ? reached.k : -1;
  const last = (lesson?.steps.length ?? 0) - 1;
  // Cô tới đâu khoanh tới đó; tới bước cuối thì đủ mọi vòng.
  const rings = !lesson?.ring.length || step < 0 ? []
    : lesson.one ? [lesson.ring]
    : groupsOf(lesson.ring, (i) => sentences[i]?.para).filter((g) => step >= last || lesson.steps.slice(0, step + 1).some((s) => s.at !== null && g.includes(s.at)));
  const pointed = guided && step >= 0 ? lesson.steps[step]?.at : null;
  const ringAt = !guided && rings.length > 0 ? rings[0][0] : null;
  useEffect(() => {
    if (ringAt === null) return;
    box.current?.querySelector(`[data-sentence="${ringAt}"]`)?.scrollIntoView?.({ behavior: calm() ? "auto" : "smooth", block: "start" });
  }, [ringAt, lesson?.id]);
  const [tool, setTool] = useState<Tool | null>(null);
  /// Cả văn bản là một điểm dừng Tab; mũi tên lên/xuống chuyển câu, Enter hoặc phím cách để tô.
  const [cursor, setCursor] = useState(0);
  const [notice, setNotice] = useState<string | null>(null);
  /// Lúc nhấn xuống đang có vùng chọn thì cú bấm đó chỉ để bỏ chọn, không tô cả câu.
  const hadSelection = useRef(false);
  const editable = !!onHighlightsChange;

  const paras: { para: number; items: { s: Sentence; i: number }[] }[] = [];
  sentences.forEach((s, i) => {
    const last = paras[paras.length - 1];
    if (last && last.para === s.para) last.items.push({ s, i });
    else paras.push({ para: s.para, items: [{ s, i }] });
  });

  /// Vị trí nút nổi: ngay dưới vùng chọn (trên điện thoại, menu Sao chép của hệ điều hành nằm phía trên).
  const placeBelow = useCallback((rect: DOMRect | null) => {
    const outer = box.current?.getBoundingClientRect();
    if (!rect || !outer) return { x: 0, y: 0 };
    const x = Math.min(Math.max(rect.left + rect.width / 2 - outer.left, 60), Math.max(outer.width - 60, 60));
    return { x, y: rect.bottom - outer.top + 8 };
  }, []);

  const readSelection = useCallback(() => {
    const container = box.current;
    const sel = document.getSelection();
    if (!container || !sel || sel.rangeCount === 0 || sel.isCollapsed) {
      setTool((t) => (t?.kind === "add" ? null : t));
      return;
    }
    const range = sel.getRangeAt(0);
    if (!container.contains(range.commonAncestorContainer)) {
      setTool((t) => (t?.kind === "add" ? null : t));
      return;
    }
    const spans = partsToSpans(sentences, rangeToParts(container, range));
    if (spans.length === 0) {
      setTool(null);
      return;
    }
    const rect = typeof range.getBoundingClientRect === "function" ? range.getBoundingClientRect() : null;
    setTool({ kind: "add", spans, ...placeBelow(rect) });
  }, [sentences, placeBelow]);

  useEffect(() => {
    if (!editable) return;
    let frame = 0;
    const onChange = () => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(readSelection);
    };
    document.addEventListener("selectionchange", onChange);
    return () => {
      cancelAnimationFrame(frame);
      document.removeEventListener("selectionchange", onChange);
    };
  }, [editable, readSelection]);

  // Nút "Bỏ tô" chỉ hiện khi cụm đó còn trong danh sách (đổi câu hỏi thì danh sách đổi).
  const shown =
    tool && (tool.kind === "add" || highlights.some((s) => s.i === tool.span.i && s.start === tool.span.start && s.end === tool.span.end))
      ? tool
      : null;

  const commit = (next: Span[]) => {
    if (next.length > MAX_SPANS) {
      setNotice(`Mỗi câu hỏi tô tối đa ${MAX_SPANS} cụm. Bỏ bớt cụm cũ rồi tô tiếp nhé.`);
      return;
    }
    setNotice(null);
    onHighlightsChange?.(next);
  };

  const addSelected = () => {
    if (tool?.kind !== "add") return;
    commit(addSpans(sentences, highlights, tool.spans));
    document.getSelection()?.removeAllRanges();
    setTool(null);
  };

  const removeTool = () => {
    if (tool?.kind !== "remove") return;
    commit(removeSpan(highlights, tool.span));
    setTool(null);
  };

  const clickSentence = (i: number) => (e: MouseEvent) => {
    if (!editable) return onToggle?.(i);
    const sel = document.getSelection();
    if (hadSelection.current || (sel && !sel.isCollapsed)) return;
    const mark = (e.target as Element).closest<HTMLElement>("mark[data-start]");
    if (mark) {
      const span = highlights.find((s) => s.i === i && s.start === Number(mark.dataset.start));
      if (span) setTool({ kind: "remove", span, ...placeBelow(mark.getBoundingClientRect()) });
      return;
    }
    setTool(null);
    commit(toggleSentence(sentences, highlights, i));
  };

  const key = (i: number) => (e: KeyboardEvent) => {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      if (editable) {
        setTool(null);
        commit(toggleSentence(sentences, highlights, i));
      } else {
        onToggle?.(i);
      }
    }
  };

  const interactive = editable || !!onToggle;
  // Giữ vùng chọn khi nhấn nút nổi (không để trình duyệt bỏ chọn trước khi bấm xong).
  const keepSelection = (e: { preventDefault: () => void }) => e.preventDefault();

  return (
    <>
    <div
      ref={box}
      role={interactive ? "group" : undefined}
      aria-label={interactive ? "Tô câu trong văn bản. Mũi tên lên xuống để chuyển câu, Enter để tô" : undefined}
      className={`text ${isPoem ? "poem" : ""} ${interactive ? "selectable" : ""} ${editable ? "phrase" : ""}`}
      onPointerDown={() => {
        const sel = document.getSelection();
        hadSelection.current = !!sel && !sel.isCollapsed;
      }}
      onMouseUp={editable ? readSelection : undefined}
      onTouchEnd={editable ? () => setTimeout(readSelection, 0) : undefined}
      onKeyDown={(e) => {
        if (e.key === "Escape" && shown) setTool(null);
        if (interactive) moveFocus(e, ".sentence");
      }}
    >
      {paras.map(({ para, items }) => (
        <p key={para} data-para={para} className={para === focusPara ? "para-focus" : undefined}>
          {items.map(({ s, i }) => {
            const mine = highlights.filter((h) => h.i === i);
            const cov = editable ? coverage(sentences, highlights, i) : picked.includes(i) ? "full" : "none";
            const cls = ["sentence", !editable && picked.includes(i) && "picked", expected.includes(i) && "expected", hinted.includes(i) && "hinted", pointed === i && "pointed"].filter(Boolean).join(" ");
            const body = (
              <span data-sentence={i}>
                {segments(s.text, mine).map((seg, k) =>
                  seg.span ? (
                    <mark key={k} className="hl" data-start={seg.span.start}>{seg.text}</mark>
                  ) : (
                    <span key={k}>{seg.text}</span>
                  ),
                )}
              </span>
            );
            return interactive ? (
              <span
                key={i}
                className={cls}
                role="checkbox"
                aria-checked={cov === "full" ? true : cov === "partial" ? "mixed" : false}
                aria-label={`Câu ${i + 1}: ${s.text}${cov === "partial" ? ` (đã tô: ${mine.map((m) => m.quote).join("; ")})` : ""}`}
                tabIndex={i === Math.min(cursor, sentences.length - 1) ? 0 : -1}
                onFocus={() => setCursor(i)}
                onClick={clickSentence(i)}
                onKeyDown={key(i)}
              >
                {body}{" "}
              </span>
            ) : (
              <span key={i} className={cls}>{body} </span>
            );
          })}
        </p>
      ))}
      <PenRing box={box} groups={rings} whole={!!lesson?.whole} />
      {guided && <CoGiang box={box} lesson={lesson} onReach={onReach} onBack={onBack} />}
      {shown && (
        <div className="passage-tool" style={{ left: shown.x, top: shown.y }} role="toolbar" aria-label="Tô căn cứ">
          {shown.kind === "add" ? (
            <button type="button" className="btn primary sm" onPointerDown={keepSelection} onMouseDown={keepSelection} onClick={addSelected}>
              <Icon as={Highlighter} /> Tô căn cứ
            </button>
          ) : (
            <button type="button" className="btn sm" onPointerDown={keepSelection} onMouseDown={keepSelection} onClick={removeTool} autoFocus>
              <Icon as={Eraser} /> Bỏ tô “{shortQuote(shown.span.quote)}”
            </button>
          )}
        </div>
      )}
      {notice && <div className="notice warn small" role="status">{notice}</div>}
    </div>
    {isPoem && byline && <p className="small muted poem-by">{byline}</p>}
    </>
  );
}
