// @vitest-environment jsdom
import { act, useRef } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it, vi } from "vitest";
import type { Lesson, Step } from "../chuaBai";
import { CoGiang, standAt } from "./CoGiang";

const s = (at: number | null): Step => ({ say: "", at, pose: "chi" });

describe("cô đứng cạnh câu nào", () => {
  it("bước chưa chỉ vào đâu thì đứng sẵn cạnh câu sắp chỉ, hết câu sắp chỉ thì ở lại câu vừa chỉ", () => {
    const steps = [s(null), s(4), s(null)];
    expect([0, 1, 2].map((k) => standAt({ steps, ring: [] }, k))).toEqual([4, 4, 4]);
  });
  it("không bước nào chỉ thì theo chỗ khoanh; không khoanh gì thì cô ở lại thanh bên", () => {
    expect(standAt({ steps: [s(null)], ring: [2] }, 0)).toBe(2);
    expect(standAt({ steps: [s(null)], ring: [] }, 0)).toBeNull();
  });
});

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

function Bai({ lesson, onReach }: { lesson: Lesson; onReach: () => void }) {
  const box = useRef<HTMLDivElement>(null);
  return <div className="reader"><div ref={box}><p><span data-sentence={0}>Câu một.</span></p><CoGiang box={box} lesson={lesson} onReach={onReach} /></div></div>;
}

it("cô hiện cùng lúc với bài đọc (màn chữa đề) thì vẫn bắt đầu nói", async () => {
  vi.useFakeTimers();
  const host = document.body.appendChild(document.createElement("div"));
  const root = createRoot(host);
  const onReach = vi.fn();
  await act(async () => root.render(<Bai lesson={{ id: "q", steps: [s(null)], ring: [], whole: false }} onReach={onReach} />));
  await act(async () => { await vi.advanceTimersByTimeAsync(10); });
  expect(onReach).toHaveBeenCalledWith("q", 0);
  act(() => root.unmount());
  vi.useRealTimers();
});

it("tới lời phải đợi thì cô dừng, em bấm Tiếp mới nói lời sau", async () => {
  vi.useFakeTimers();
  const host = document.body.appendChild(document.createElement("div"));
  const root = createRoot(host);
  const onReach = vi.fn();
  const steps: Step[] = [{ ...s(0), say: "Chào em." }, { ...s(0), say: "Ý một.", cho: true }, { ...s(0), say: "Ý hai." }];
  await act(async () => root.render(<Bai lesson={{ id: "q", steps, ring: [], whole: false }} onReach={onReach} />));
  for (let i = 0; i < 40; i++) await act(async () => { await vi.advanceTimersByTimeAsync(500); });
  expect(onReach.mock.calls.map((c) => c[1])).toContain(1);
  expect(onReach.mock.calls.map((c) => c[1])).not.toContain(2);
  const next = [...host.querySelectorAll("button")].find((b) => b.textContent === "Tiếp")!;
  expect(next.className).toBe("co-next");
  act(() => next.click());
  await act(async () => { await vi.advanceTimersByTimeAsync(3000); });
  expect(onReach).toHaveBeenLastCalledWith("q", 2);
  act(() => root.unmount());
  vi.useRealTimers();
});
