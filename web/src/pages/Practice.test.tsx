// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Passage } from "../api";
import { ProgressProvider } from "../store";
import { Practice } from "./Practice";

const BAI: Passage = {
  id: "p1",
  slug: "ao-thu",
  title: "Áo thu",
  author: "Tác giả",
  source: null,
  genre: "truyen",
  grade: 6,
  level: 3,
  license: "cc-by",
  sentences: [
    { text: "Áo thu lạnh lẽo.", para: 0 },
    { text: "Mẹ đan chiếc áo len.", para: 0 },
  ],
  questions: [
    { id: "q1", kind: "mcq", skill: "nhan_biet", prompt: "Ai đan chiếc áo len?", choices: ["Mẹ", "Bà"] },
    { id: "q2", kind: "short", skill: "thong_hieu", prompt: "Chiếc áo nói lên điều gì?", choices: null },
  ],
};

vi.mock("../api", async (orig) => {
  const mod = await orig<typeof import("../api")>();
  return { ...mod, api: { ...mod.api, passage: vi.fn(async () => BAI) } };
});

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;

/** Giả lập độ rộng màn hình cho `matchMedia` (jsdom không có). */
function setNarrow(narrow: boolean) {
  window.matchMedia = ((query: string) => ({
    matches: narrow && query.includes("max-width: 720px"),
    media: query,
    onchange: null,
    addEventListener: () => {},
    removeEventListener: () => {},
    addListener: () => {},
    removeListener: () => {},
    dispatchEvent: () => false,
  })) as unknown as typeof window.matchMedia;
}

async function openPassage() {
  await act(async () => {
    root.render(
      <ProgressProvider>
        <MemoryRouter initialEntries={["/luyen/p1"]} future={{ v7_startTransition: true, v7_relativeSplatPath: true }}>
          <Routes>
            <Route path="/luyen/:id" element={<Practice />} />
          </Routes>
        </MemoryRouter>
      </ProgressProvider>,
    );
  });
  // Chờ `api.passage` trả về.
  await act(async () => {});
}

const button = (label: string) => Array.from(host.querySelectorAll("button")).find((b) => b.textContent?.includes(label));

async function finishReading() {
  const b = button("Đã đọc xong");
  expect(b).toBeTruthy();
  await act(async () => b!.click());
}

describe("màn đọc: đọc trước rồi mới hiện câu hỏi (TC-064)", () => {
  beforeEach(() => {
    localStorage.clear();
    window.scrollTo = () => {};
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
  });

  it("chua_bam_da_doc_xong_thi_chi_co_van_ban_va_nut_khong_co_cau_hoi", async () => {
    setNarrow(false);
    await openPassage();
    expect(host.textContent).toContain("Mẹ đan chiếc áo len.");
    expect(button("Đã đọc xong")).toBeTruthy();
    expect(host.textContent).not.toContain("Ai đan chiếc áo len?");
    expect(host.textContent).not.toContain("Chiếc áo nói lên điều gì?");
    expect(host.querySelectorAll("section.question")).toHaveLength(0);
    expect(button("Nộp bài")).toBeUndefined();
    // Chưa có câu hỏi nào thì chưa tô căn cứ được.
    expect(host.querySelectorAll('[role="checkbox"]')).toHaveLength(0);
  });

  it("bam_da_doc_xong_thi_cau_hoi_hien_va_van_ban_van_con", async () => {
    setNarrow(false);
    await openPassage();
    await finishReading();
    expect(host.querySelectorAll("section.question")).toHaveLength(2);
    expect(host.textContent).toContain("Ai đan chiếc áo len?");
    expect(host.textContent).toContain("Mẹ đan chiếc áo len.");
    expect(button("Đã đọc xong")).toBeUndefined();
    expect(button("Nộp bài")).toBeTruthy();
    // Văn bản tô được cho câu hỏi đang chọn.
    expect(host.querySelectorAll('[role="checkbox"]')).toHaveLength(2);
  });

  it("dien_thoai_cau_hoi_nam_trong_ngan_keo_thu_gon_duoc", async () => {
    setNarrow(true);
    await openPassage();
    expect(host.querySelector(".sheet")).toBeNull();
    await finishReading();

    const sheet = host.querySelector<HTMLElement>('section.sheet[role="region"]');
    expect(sheet).toBeTruthy();
    expect(sheet!.querySelectorAll("section.question")).toHaveLength(2);
    // Văn bản nằm ngoài ngăn kéo nên luôn nhìn thấy.
    expect(sheet!.textContent).not.toContain("Mẹ đan chiếc áo len.");
    expect(host.querySelector("article.reader")!.textContent).toContain("Mẹ đan chiếc áo len.");

    const head = sheet!.querySelector<HTMLButtonElement>(".sheet-head")!;
    const body = sheet!.querySelector<HTMLElement>(".sheet-body")!;
    expect(head.getAttribute("aria-expanded")).toBe("true");
    expect(head.getAttribute("aria-controls")).toBe(body.id);
    expect(body.hidden).toBe(false);

    await act(async () => head.click());
    expect(head.getAttribute("aria-expanded")).toBe("false");
    expect(body.hidden).toBe(true);

    await act(async () => head.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowUp", bubbles: true })));
    expect(head.getAttribute("aria-expanded")).toBe("true");
  });
});
