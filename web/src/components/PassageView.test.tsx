// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Sentence } from "../api";
import type { Span } from "../highlight";
import { PassageView } from "./PassageView";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const BANH_TROI: Sentence[] = [
  "Thân em vừa trắng lại vừa tròn,",
  "Bảy nổi ba chìm với nước non.",
  "Rắn nát mặc dầu tay kẻ nặn,",
  "Mà em vẫn giữ tấm lòng son.",
].map((text) => ({ text, para: 0 }));

let host: HTMLDivElement;
let root: Root;
let spans: Span[];

/// Dựng PassageView có trạng thái cụm tô như màn luyện tập.
function Harness() {
  return <PassageView sentences={BANH_TROI} isPoem highlights={spans} onHighlightsChange={(s) => { spans = s; render(); }} />;
}
function render() {
  act(() => root.render(<Harness />));
}

/// Nút trong vùng văn bản có nhãn chứa `label`.
const button = (label: string) => [...host.querySelectorAll("button")].find((b) => b.textContent?.includes(label));
const sentenceEl = (i: number) => host.querySelector<HTMLElement>(`[data-sentence="${i}"]`)!.parentElement!;

/// Chọn chữ từ (câu a, vị trí ka) đến (câu b, vị trí kb) như người dùng kéo chọn, rồi nhả chuột.
function select(a: number, ka: number, b: number, kb: number) {
  const textNode = (i: number) => host.querySelector(`[data-sentence="${i}"]`)!.firstChild!.firstChild!;
  const range = document.createRange();
  range.setStart(textNode(a), ka);
  range.setEnd(textNode(b), kb);
  const sel = document.getSelection()!;
  sel.removeAllRanges();
  sel.addRange(range);
  act(() => {
    host.querySelector(".text")!.dispatchEvent(new MouseEvent("mouseup", { bubbles: true }));
  });
}

beforeEach(() => {
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
  spans = [];
  render();
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
  document.getSelection()?.removeAllRanges();
});

describe("PassageView tô theo cụm từ", () => {
  it("chọn “tấm lòng son” rồi bấm Tô căn cứ thì tô đúng cụm", () => {
    const k = BANH_TROI[3].text.indexOf("tấm lòng son");
    select(3, k, 3, k + "tấm lòng son".length);
    act(() => button("Tô căn cứ")!.click());
    expect(spans).toEqual([{ i: 3, start: 14, end: 26, quote: "tấm lòng son" }]);
    expect(host.querySelector("mark")?.textContent).toBe("tấm lòng son");
    expect(sentenceEl(3).getAttribute("aria-checked")).toBe("mixed");
  });

  it("vùng chọn vắt hai câu được tách thành hai cụm", () => {
    select(1, BANH_TROI[1].text.indexOf("nước non"), 2, "Rắn nát".length);
    act(() => button("Tô căn cứ")!.click());
    expect(spans).toEqual([
      { i: 1, start: 20, end: 28, quote: "nước non" },
      { i: 2, start: 0, end: 7, quote: "Rắn nát" },
    ]);
  });

  it("bấm vào phần đã tô rồi Bỏ tô thì bỏ được", () => {
    spans = [{ i: 3, start: 14, end: 26, quote: "tấm lòng son" }];
    render();
    act(() => host.querySelector("mark")!.click());
    act(() => button("Bỏ tô")!.click());
    expect(spans).toEqual([]);
    expect(host.querySelector("mark")).toBeNull();
  });

  it("cả văn bản là một điểm dừng Tab; mũi tên tới câu rồi Enter thì tô cả câu, Enter lần nữa thì bỏ", () => {
    const stops = () => BANH_TROI.map((_, i) => sentenceEl(i).tabIndex);
    const press = (key: string) => act(() => { document.activeElement!.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true })); });
    expect(stops()).toEqual([0, -1, -1, -1]);
    act(() => sentenceEl(0).focus());
    press("ArrowDown");
    expect(document.activeElement).toBe(sentenceEl(1));
    press("End");
    const el = sentenceEl(3);
    expect(document.activeElement).toBe(el);
    expect(stops()).toEqual([-1, -1, -1, 0]);
    const enter = () => act(() => { el.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true })); });
    enter();
    expect(spans).toEqual([{ i: 3, start: 0, end: 27, quote: "Mà em vẫn giữ tấm lòng son." }]);
    expect(sentenceEl(3).getAttribute("aria-checked")).toBe("true");
    enter();
    expect(spans).toEqual([]);
  });

  it("bấm vào câu chưa tô thì tô cả câu", () => {
    act(() => sentenceEl(0).click());
    expect(spans.map((s) => s.i)).toEqual([0]);
  });
});
