// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import { reviewerKey } from "./store";
import { defaultProfile, empty, save, type Goal, type Grade } from "./progress";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;
async function open(url: string, grade: Grade, goal?: Goal) {
  const profile = defaultProfile(grade);
  save({ ...empty(), profile: { ...profile, goal: goal ?? profile.goal, status: "done" } });
  await act(async () => {
    root.render(<MemoryRouter initialEntries={[url]}><App /></MemoryRouter>);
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

  it("giới thiệu nằm ở thanh bên, không còn ở trang Hôm nay", async () => {
    await open("/", 9);
    expect(host.textContent).not.toContain("ReadClue giúp em luyện đọc thế nào?");
    expect(host.querySelector('.side a[href="/gioi-thieu"]')?.textContent).toBe("Về ReadClue");
    act(() => root.unmount());
    root = createRoot(host);
    await open("/gioi-thieu", 9);
    expect(host.querySelector("h1")!.textContent).toBe("ReadClue giúp em luyện đọc thế nào?");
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

describe("khung trang", () => {
  const teacherLinks = () => labels(".side-item").filter((t) => t === "Giáo viên" || t === "Duyệt câu");

  it("máy học sinh không thấy mục giáo viên, chỉ một lối vào nhỏ; máy đã có khoá thì thấy đủ", async () => {
    await open("/", 8);
    expect(teacherLinks()).toEqual([]);
    expect(host.querySelector(".topbar-link")).toBeNull();
    expect(host.querySelector('.side-foot a[href="/giao-vien"]')?.textContent).toBe("Dành cho thầy cô");
    act(() => root.unmount());
    root = createRoot(host);
    reviewerKey.set("khoa-duyet-thu");
    await open("/", 8);
    expect(teacherLinks()).toEqual(["Giáo viên", "Duyệt câu"]);
  });

  it("đổi trang thì đổi tên trang và đưa tiêu điểm về nội dung", async () => {
    window.scrollTo = vi.fn() as unknown as typeof window.scrollTo;
    await open("/", 8);
    expect(document.title).toBe("Hôm nay – ReadClue");
    expect(document.activeElement).toBe(document.body);
    await act(async () => host.querySelector<HTMLElement>('.side-item[href="/tien-do"]')!.click());
    expect(document.title).toBe("Tiến độ – ReadClue");
    expect(document.activeElement?.id).toBe("noi-dung");
  });

  it("đường dẫn lạ có tiêu đề và lối về", async () => {
    await open("/khong-co", 8);
    expect(host.querySelector("main h1")!.textContent).toBe("Không tìm thấy trang này");
  });
});
