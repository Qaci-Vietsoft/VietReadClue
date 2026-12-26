// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import { defaultProfile, empty, save, type Goal, type Grade } from "./progress";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;
async function open(url: string, grade: Grade, goal?: Goal) {
  const profile = defaultProfile(grade);
  save({ ...empty(), profile: { ...profile, goal: goal ?? profile.goal, status: "done" } });
  await act(async () => {
    root.render(<MemoryRouter initialEntries={[url]} future={{ v7_startTransition: true, v7_relativeSplatPath: true }}><App /></MemoryRouter>);
  });
  await act(async () => {});
}
beforeEach(() => {
  localStorage.clear();
  vi.stubGlobal("fetch", vi.fn(async () => ({ ok: true, status: 200, json: async () => [] })));
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.unstubAllGlobals();
});
const labels = (sel: string) => [...host.querySelectorAll(sel)].map((a) => a.textContent);

describe("Kho đề theo lớp", () => {
  it("lớp 7: cuối thanh bên, không có ở thanh dưới, có lối vào ở Thư viện, vẫn mở được", async () => {
    await open("/thu-vien", 7);
    expect(labels(".side-nav:first-of-type .side-item").at(-1)).toBe("Kho đề");
    expect(labels(".nav a")).not.toContain("Kho đề");
    expect(host.querySelector('.library-exams a[href="/de-thi"]')).toBeTruthy();
  });

  it("lớp 9, và lớp 7 tự chọn ôn thi vào 10: hiện đủ", async () => {
    await open("/", 9);
    expect(labels(".nav a")).toContain("Kho đề");
    expect(host.querySelector("h1")!.textContent).toBe("Chào em, cùng ôn đọc hiểu vào lớp 10 nhé!");
    act(() => root.unmount());
    root = createRoot(host);
    await open("/", 7, "on_thi_10");
    expect(labels(".nav a")).toContain("Kho đề");
  });

  it("lớp 6: lời chào không nhắc thi, trang Tiến độ không mời làm đề", async () => {
    await open("/", 6);
    expect(host.querySelector("h1")!.textContent).toBe("Chào em, hôm nay mình đọc gì nào?");
    act(() => root.unmount());
    root = createRoot(host);
    await open("/tien-do", 6);
    expect(host.querySelector("#dang-hay-mat-diem")).toBeNull();
  });
});
