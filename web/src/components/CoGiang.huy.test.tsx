// @vitest-environment jsdom
import { act, useRef } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import type { Lesson } from "../chuaBai";
import { CoGiang } from "./CoGiang";

vi.mock("../serverStatus", () => ({ useServerStatus: () => ({ readsAloud: true }) }));
(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

function Bai({ lesson }: { lesson: Lesson }) {
  const box = useRef<HTMLDivElement>(null);
  return <div className="reader"><div ref={box}><p><span data-sentence={0}>Câu một.</span></p><CoGiang box={box} lesson={lesson} onReach={() => {}} /></div></div>;
}

it("em bấm Tiếp hoặc sang câu khác thì tiếng đang tải dở bị huỷ", async () => {
  vi.useFakeTimers();
  const asked: { id: string; i: number; huy: AbortSignal }[] = [];
  const lesson = (id: string): Lesson => ({
    id, ring: [0], whole: false, steps: ["Một.", "Hai.", "Ba."].map((say) => ({ say, at: 0, pose: "chi" })),
    read: (i, _loi, _giong, huy) => { asked.push({ id, i, huy: huy! }); return new Promise((_, no) => huy!.addEventListener("abort", () => no(new Error("huỷ")))); },
  });
  const open = () => asked.filter((a) => !a.huy.aborted).map((a) => `${a.id}${a.i}`);
  const host = document.body.appendChild(document.createElement("div"));
  const root = createRoot(host);
  const settle = () => act(async () => { await vi.advanceTimersByTimeAsync(10); });
  await act(async () => root.render(<Bai lesson={lesson("a")} />));
  await settle();
  expect(open()).toEqual(["a0"]);
  await act(async () => [...host.querySelectorAll("button")].find((b) => b.textContent === "Tiếp")!.click());
  await settle();
  expect(open()).toEqual(["a1"]);
  await act(async () => root.render(<Bai lesson={lesson("b")} />));
  await settle();
  expect(open()).toEqual(["b0"]);
  act(() => root.unmount());
  expect(open()).toEqual([]);
  vi.useRealTimers();
});
