// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { empty } from "../progress";
import { monthDays } from "./MonthCard";
import { Tip } from "./Tip";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

describe("chú thích gom vào nút chữ i", () => {
  let host: HTMLDivElement;
  let root: Root;
  const tip = () => document.querySelector('[role="tooltip"]');
  const btn = () => host.querySelector("button")!;
  const fire = (el: EventTarget, e: Event) => act(async () => { el.dispatchEvent(e); });
  beforeEach(async () => {
    host = document.body.appendChild(document.createElement("div"));
    root = createRoot(host);
    await act(async () => root.render(<Tip about="lịch ôn">Quay lại sau 1 ngày.</Tip>));
  });
  afterEach(() => { act(() => root.unmount()); host.remove(); });

  it("bấm thì hiện và nối với nút, bấm lại thì đóng", async () => {
    expect(tip()).toBeNull();
    expect(btn().getAttribute("aria-label")).toBe("Giải thích: lịch ôn");
    await fire(btn(), new MouseEvent("click", { bubbles: true }));
    expect(tip()?.textContent).toBe("Quay lại sau 1 ngày.");
    expect(btn().getAttribute("aria-describedby")).toBe(tip()!.id);
    await fire(btn(), new MouseEvent("click", { bubbles: true }));
    expect(tip()).toBeNull();
  });

  it("Esc hoặc bấm chỗ khác thì đóng", async () => {
    await fire(btn(), new MouseEvent("click", { bubbles: true }));
    await fire(document, new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    expect(tip()).toBeNull();
    await fire(btn(), new MouseEvent("click", { bubbles: true }));
    await fire(document.body, new Event("pointerdown", { bubbles: true }));
    expect(tip()).toBeNull();
  });
});

describe("lịch tháng", () => {
  it("đếm đúng ngày em làm bài, tuần bắt đầu thứ Hai", () => {
    const at = (d: number) => new Date(2026, 11, d, 20).toISOString();
    const p = { ...empty(), attempts: [at(3), at(3), at(31)].map((x) => ({ at: x })) } as unknown as Parameters<typeof monthDays>[0];
    const { lead, days } = monthDays(p, 2026, 11);
    expect(lead).toBe(1); // 1/12/2026 là thứ Ba
    expect(days).toHaveLength(31);
    expect(days.filter((d) => d.n).map((d) => [d.day, d.n])).toEqual([[3, 2], [31, 1]]);
  });
});
