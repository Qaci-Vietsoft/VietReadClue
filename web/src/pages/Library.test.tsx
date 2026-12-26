// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter } from "react-router-dom";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { PassageSummary } from "../api";
import { defaultProfile, empty, save } from "../progress";
import { ProgressProvider } from "../store";
import { Library } from "./Library";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const p = (id: string, level: number, genre: PassageSummary["genre"] = "truyen", author = "Nhóm ReadClue"): PassageSummary =>
  ({ id, slug: id, title: `Bài ${id}`, author, genre, grade: 7, level, license: "", question_count: 5 });
const KHO = [p("de", 1), p("vua1", 4), p("vua2", 5), p("kho", 8, "tho", "Nguyễn Khuyến")];

let host: HTMLDivElement;
let root: Root;
async function open(url = "/thu-vien") {
  await act(async () => {
    root.render(
      <MemoryRouter initialEntries={[url]} future={{ v7_startTransition: true, v7_relativeSplatPath: true }}>
        <ProgressProvider><Library /></ProgressProvider>
      </MemoryRouter>,
    );
  });
  await act(async () => {});
}
beforeEach(() => {
  localStorage.clear();
  vi.stubGlobal("fetch", vi.fn(async () => ({ ok: true, status: 200, json: async () => KHO })));
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.unstubAllGlobals();
});
const headings = () => [...host.querySelectorAll("h2")].map((h) => h.textContent);
const links = () => [...host.querySelectorAll('a[href^="/luyen/"]')].map((a) => a.getAttribute("href"));

it("biết mức của em: chia nhóm theo độ khó, mỗi bài hiện đúng một lần", async () => {
  save({ ...empty(), level: 4, profile: defaultProfile(7) });
  await open();
  expect(headings()).toEqual(["Vừa sức em", "Khó hơn một chút", "Dễ hơn, đọc nhẹ nhàng"]);
  expect(host.querySelector(".pick-card")).toBeTruthy();
  expect(links().sort()).toEqual(["/luyen/de", "/luyen/kho", "/luyen/vua1", "/luyen/vua2"]);
});

it("chưa biết lớp hay mức: một danh sách, không gợi ý; chỉ ghi tên tác giả thật", async () => {
  await open();
  expect(headings()).toEqual(["Tất cả bài đọc"]);
  expect(host.querySelector(".pick-card")).toBeNull();
  expect(host.textContent).toContain("Nguyễn Khuyến");
  expect(host.textContent).not.toContain("Nhóm ReadClue");
});

it("mở từ link có thể loại thì lọc sẵn", async () => {
  await open("/thu-vien?the-loai=tho");
  expect(links()).toEqual(["/luyen/kho"]);
});
