// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { MemoryRouter } from "react-router-dom";
import { beforeEach, expect, it, vi } from "vitest";
import { api, type ExplainVariant } from "../api";
import { ExplainQueue } from "./ExplainQueue";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const v = (id: string, over: Partial<ExplainVariant> = {}): ExplainVariant => ({
  id, bai_id: "b1", bai: "Chiếc áo len", lop: 8, cau_id: "c1", cau_so: 1, cau: "Truyện kể theo ngôi nào?", dap_an: ["Ngôi thứ ba"], loi_giai: null,
  loi: [`Lời ${id}.`], ai_sinh: false, hien: 0, chua_hieu: 0, trang_thai: "cho_duyet", doi_dap_an: false, ...over,
});
const KEY = { key: "k" };

let host: HTMLDivElement;
const button = (name: string) => [...host.querySelectorAll("button")].find((b) => (b.getAttribute("aria-label") ?? b.textContent) === name);
const press = (name: string) => act(async () => button(name)!.click());
const type = (text: string) => act(async () => {
  const el = host.querySelector("textarea")!;
  Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value")!.set!.call(el, text);
  el.dispatchEvent(new Event("input", { bubbles: true }));
});
const open = async (list: ExplainVariant[]) => {
  vi.spyOn(api, "explainVariants").mockResolvedValue(list);
  host = document.createElement("div");
  await act(async () => createRoot(host).render(<MemoryRouter><ExplainQueue reviewer={KEY} /></MemoryRouter>));
};
beforeEach(() => vi.restoreAllMocks());

it("duyệt từng lời tại chỗ, sửa thì lưu kèm duyệt", async () => {
  const send = vi.spyOn(api, "reviewVariants").mockResolvedValue({ ok: true });
  await open([v("a"), v("b"), v("c", { trang_thai: "dung" })]);
  expect(button("Chờ duyệt (2)")).toBeTruthy();
  expect(host.textContent).not.toContain("Lời c.");

  await press("Duyệt cách 1, câu 1");
  expect(send).toHaveBeenLastCalledWith(KEY, ["a"], true, undefined);
  expect(button("Chờ duyệt (1)")).toBeTruthy();
  expect(host.textContent).toContain("Lời a.");

  await press("Sửa cách 2, câu 1");
  await type("Dòng một.\n\n Dòng hai. ");
  await press("Lưu và duyệt");
  expect(send).toHaveBeenLastCalledWith(KEY, ["b"], true, ["Dòng một.", "Dòng hai."]);
  expect(host.textContent).toContain("Dòng một. Dòng hai.");
});

it("duyệt cả câu một lượt, không động tới lời đã ẩn", async () => {
  const send = vi.spyOn(api, "reviewVariants").mockResolvedValue({ ok: true });
  await open([v("a"), v("b"), v("c")]);
  await press("Ẩn cách 1, câu 1");
  await press("Duyệt cả 2 cách của câu 1");
  expect(send).toHaveBeenLastCalledWith(KEY, ["b", "c"], true, undefined);
});

it("lưu hỏng thì báo lỗi và giữ chữ đang sửa", async () => {
  vi.spyOn(api, "reviewVariants").mockRejectedValue(new Error("Mất mạng rồi."));
  await open([v("a")]);
  await press("Sửa cách 1, câu 1");
  await type("Chữ mới.");
  await press("Lưu và duyệt");
  expect(host.querySelector("[role=alert]")!.textContent).toBe("Mất mạng rồi.");
  expect(host.querySelector("textarea")!.value).toBe("Chữ mới.");
});
