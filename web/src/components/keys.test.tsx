// @vitest-environment jsdom
import { act, useState } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Question } from "../api";
import { scoreTone } from "../labels";
import { QuestionCard } from "./QuestionCard";
import { Tabs } from "./Tabs";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;
beforeEach(() => {
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});
const press = (key: string) => act(() => { document.activeElement!.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true })); });

describe("phím mũi tên", () => {
  it("đáp án: mũi tên chỉ chuyển tiêu điểm, không tự chọn (chọn là sang câu sau)", () => {
    const q: Question = { id: "q", kind: "mcq", skill: "nhan_biet", prompt: "?", choices: ["một", "hai", "ba"] };
    const onChange = vi.fn();
    act(() => root.render(<QuestionCard index={0} question={q} draft={{ evidence: [] }} active onActivate={() => {}} onChange={onChange} />));
    const radios = [...host.querySelectorAll<HTMLButtonElement>('[role="radio"]')];
    expect(radios.map((r) => r.tabIndex)).toEqual([0, -1, -1]);
    act(() => radios[0].focus());
    press("ArrowDown");
    expect(document.activeElement).toBe(radios[1]);
    press("ArrowUp");
    press("ArrowUp");
    expect(document.activeElement).toBe(radios[2]);
    expect(onChange).not.toHaveBeenCalled();
  });

  it("thẻ: mũi tên đổi thẻ, nội dung gắn với thẻ đang mở", () => {
    const T = () => {
      const [v, set] = useState<"a" | "b">("a");
      return <Tabs id="t" label="Thử" tabs={[["a", "A"], ["b", "B"]]} value={v} onChange={set}>phần {v}</Tabs>;
    };
    act(() => root.render(<T />));
    act(() => host.querySelector<HTMLElement>("#t-a")!.focus());
    press("ArrowRight");
    expect(document.activeElement?.id).toBe("t-b");
    const panel = host.querySelector('[role="tabpanel"]')!;
    expect(panel.textContent).toBe("phần b");
    expect(panel.getAttribute("aria-labelledby")).toBe("t-b");
  });
});

it("một thang màu cho điểm: 80 và 60", () => {
  expect([1, 0.85, 0.8, 0.79, 0.6, 0.59, 0].map(scoreTone)).toEqual(["good", "good", "good", "mid", "mid", "low", "low"]);
});
