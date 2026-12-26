import type { KeyboardEvent } from "react";

const STEP: Record<string, number> = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 };

/**
 * Phím mũi tên, Home, End chuyển tiêu điểm giữa các mục `selector` trong nhóm; trả về mục vừa tới.
 * Chỉ chuyển tiêu điểm, không chọn: ở câu trắc nghiệm, chọn đáp án sẽ tự sang câu sau.
 */
export function moveFocus(e: KeyboardEvent<HTMLElement>, selector: string): HTMLElement | null {
  if (e.shiftKey || e.ctrlKey || e.altKey || e.metaKey) return null;
  const step = STEP[e.key];
  if (step === undefined && e.key !== "Home" && e.key !== "End") return null;
  const items = [...e.currentTarget.querySelectorAll<HTMLElement>(selector)];
  const at = items.findIndex((x) => x.contains(document.activeElement));
  if (at < 0) return null;
  e.preventDefault();
  const to = e.key === "Home" ? 0 : e.key === "End" ? items.length - 1 : (at + step + items.length) % items.length;
  items[to].focus();
  return items[to];
}

/** Nhóm lựa chọn chỉ có một điểm dừng Tab: đáp án đang chọn, chưa chọn thì đáp án đầu. */
export const choiceTab = (chosen: number | null | undefined, i: number) => (i === (chosen ?? 0) ? 0 : -1);
export const choiceKeys = (e: KeyboardEvent<HTMLElement>) => { moveFocus(e, '[role="radio"]:not(:disabled)'); };
