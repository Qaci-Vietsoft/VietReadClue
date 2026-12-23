// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter, Route, Routes, useLocation } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Passage, PassageSummary } from "../api";
import { dayKey } from "../mission";
import { defaultProfile, empty, load, recordAttempt, recordReview, save, type Progress, type ReviewItem } from "../progress";
import { ProgressProvider } from "../store";
import { Home } from "./Home";
import { Review } from "./Review";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const NOW = new Date(2026, 11, 23, 8, 0); // thứ Tư, giờ máy
const days = (d: number) => new Date(NOW.getTime() + d * 24 * 3600e3);

const summary = (id: string, genre: PassageSummary["genre"], level = 4): PassageSummary =>
  ({ id, slug: id, title: `Bài ${id}`, author: null, genre, grade: 8, level, license: "", question_count: 5 });
const KHO = [summary("tho1", "tho"), summary("nl1", "nghi_luan"), summary("tt1", "thong_tin", 6)];
const words = (n: number) => Array.from({ length: n }, () => "chữ").join(" ");
/// Chi tiết bài: 300 âm tiết, 3 trắc nghiệm, 1 TH, 1 VD → bài mới 13 phút.
const detail = (s: PassageSummary): Passage => ({
  ...s, source: null,
  sentences: [{ text: words(150), para: 0 }, { text: words(150), para: 0 }],
  questions: [
    { id: "q1", kind: "mcq", skill: "nhan_biet", prompt: "", choices: [] },
    { id: "q2", kind: "mcq", skill: "nhan_biet", prompt: "", choices: [] },
    { id: "q3", kind: "mcq", skill: "thong_hieu", prompt: "", choices: [] },
    { id: "q4", kind: "short", skill: "thong_hieu", prompt: "Câu hỏi bốn", choices: null },
    { id: "q5", kind: "short", skill: "van_dung", prompt: "", choices: null },
  ],
});

let kho: PassageSummary[] = KHO;
const fetchMock = vi.fn(async (url: string) => {
  const id = url.match(/^\/api\/passages\/([^/?]+)$/)?.[1];
  const s = id ? kho.find((x) => x.id === id) : null;
  return { ok: true, status: 200, json: async () => (id ? (s ? detail(s) : {}) : kho) };
});

let root: Root;
let host: HTMLDivElement;
let path = "/";
function Where() {
  const l = useLocation();
  path = l.pathname + l.search;
  return null;
}

async function open(url = "/") {
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
  await act(async () => {
    root.render(
      <MemoryRouter initialEntries={[url]} future={{ v7_startTransition: true, v7_relativeSplatPath: true }}>
        <ProgressProvider>
          <Where />
          <Routes>
            <Route path="/" element={<Home />} />
            <Route path="/lam-quen" element={<p>Làm quen</p>} />
            <Route path="/on-tap" element={<Review />} />
          </Routes>
        </ProgressProvider>
      </MemoryRouter>,
    );
  });
  // Đợi danh sách bài, lưu nhiệm vụ, rồi chi tiết bài để ước lượng phút.
  for (let i = 0; i < 3; i++) await act(async () => {});
}
function close() {
  act(() => root.unmount());
  host.remove();
}

const card = () => host.querySelector("section.mission") as HTMLElement;
const cardText = () => card()?.textContent ?? "";
const items = () => [...card().querySelectorAll(".mission-item")] as HTMLElement[];
const review = (id: string, due: Date): ReviewItem => ({ questionId: id, passageId: "cu", title: `Câu cũ ${id}`, skill: "thong_hieu", step: 0, due: due.toISOString() });
const ready = (extra: Partial<Progress> = {}): Progress => ({ ...empty(), level: 4, profile: { ...defaultProfile(8), status: "done", minutesPerDay: 20 }, ...extra });

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(NOW);
  localStorage.clear();
  kho = KHO;
  fetchMock.mockClear();
  vi.stubGlobal("fetch", fetchMock);
});
afterEach(() => {
  close();
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

describe("thẻ Nhiệm vụ hôm nay", () => {
  it("có bài mới và 2 câu đến hạn: bài mới kèm lý do, 2 câu ôn, tổng phút", async () => {
    save(ready({ review: [review("a", days(-1)), review("b", days(-3))] }));
    await open();
    expect(card().querySelector("h2")?.textContent).toBe("Nhiệm vụ hôm nay");
    expect(cardText()).toContain("Khoảng 17 phút");
    const [first, ...rest] = items();
    expect(first.textContent).toContain("Bài mới");
    expect(first.textContent).toContain("Bài nl1");
    expect(first.textContent).toContain("Văn nghị luận là thể loại em chưa thử.");
    expect(first.textContent).toContain("khoảng 13 phút");
    expect(first.querySelector("a")?.getAttribute("href")).toBe("/luyen/nl1");
    expect(rest.map((li) => li.querySelector("b")?.textContent)).toEqual(["Câu cũ b", "Câu cũ a"]);
    expect(rest[0].querySelector("a")?.getAttribute("href")).toBe("/on-tap?cau=b");
    expect(cardText()).not.toContain("Hôm nay chưa có câu cần ôn");
  });

  it("không có câu đến hạn: chỉ bài mới và ghi Hôm nay chưa có câu cần ôn", async () => {
    save(ready({ review: [review("sau", days(2))] }));
    await open();
    expect(items()).toHaveLength(1);
    expect(cardText()).toContain("Hôm nay chưa có câu cần ôn.");
    expect(cardText()).toContain("Khoảng 13 phút");
  });

  it("tải lại trang hai lần trong ngày: cùng bài mới, cùng câu ôn, chỉ hỏi chi tiết bài một lần", async () => {
    save(ready({ review: [review("a", days(-1))] }));
    await open();
    const first = items().map((li) => li.textContent);
    close();
    await open();
    expect(items().map((li) => li.textContent)).toEqual(first);
    const detailCalls = fetchMock.mock.calls.filter(([u]) => /^\/api\/passages\/[^/]+$/.test(u));
    expect(detailCalls).toHaveLength(1);
    expect(load().missions?.map((m) => m.day)).toEqual([dayKey(NOW)]);
  });

  it("nộp bài mới rồi quay lại: bài mới có dấu xong, không đổi sang bài khác", async () => {
    save(ready({ review: [review("a", days(-1))] }));
    await open();
    close();
    const p = load();
    save(recordAttempt(p, { passageId: "nl1", title: "Bài nl1", genre: "nghi_luan", level: 4, at: new Date().toISOString(), score: 0.8, results: [] }).progress);
    await open();
    const [first, second] = items();
    expect(first.textContent).toContain("Bài nl1");
    expect(first.classList.contains("done")).toBe(true);
    expect(first.textContent).toContain("Đã xong");
    expect(first.querySelector("a")).toBeNull();
    expect(second.classList.contains("done")).toBe(false);
    expect(cardText()).not.toContain("Đã xong nhiệm vụ hôm nay");
  });

  it("xong bài mới và mọi câu ôn: Đã xong nhiệm vụ hôm nay kèm luyện thêm không bắt buộc", async () => {
    save(ready({ review: [review("a", days(-1))] }));
    await open();
    close();
    let p = load();
    p = recordAttempt(p, { passageId: "nl1", title: "Bài nl1", genre: "nghi_luan", level: 4, at: new Date().toISOString(), score: 0.8, results: [] }).progress;
    p = recordReview(p, "a", true);
    save(p);
    await open();
    expect(items().every((li) => li.classList.contains("done"))).toBe(true);
    expect(cardText()).toContain("Đã xong nhiệm vụ hôm nay.");
    expect(cardText()).toContain("không bắt buộc");
    expect([...card().querySelectorAll("a")].map((a) => a.getAttribute("href"))).toEqual(["/thu-vien"]);
  });

  it("kho chưa có bài: trạng thái rỗng thay cho nhiệm vụ, không lưu nhiệm vụ", async () => {
    kho = [];
    save(ready());
    await open();
    expect(cardText()).toContain("Kho chưa có bài đọc nào.");
    expect(items()).toHaveLength(0);
    expect(load().missions).toBeUndefined();
  });

  it("không có thứ hạng, điểm của bạn khác hay nút chia sẻ; không gửi tiến độ lên máy chủ", async () => {
    save(ready({ review: [review("a", days(-1))] }));
    await open();
    expect(cardText()).not.toMatch(/hạng|bạn khác|chia sẻ|chuỗi/i);
    for (const [url, init] of fetchMock.mock.calls as unknown as [string, RequestInit | undefined][]) {
      expect(init?.method ?? "GET").toBe("GET");
      expect(url).toMatch(/^\/api\/passages(\/[^/?]+)?$/);
    }
  });
});

it("câu ôn trong nhiệm vụ mở thẳng đúng câu ở trang ôn tập, kể cả câu đến hạn tối nay", async () => {
  const tonight: ReviewItem = { questionId: "q4", passageId: "nl1", title: "Bài nl1", skill: "thong_hieu", step: 0, due: new Date(2026, 11, 23, 20, 0).toISOString() };
  save(ready({ review: [tonight] }));
  await open();
  const link = items()[1].querySelector("a") as HTMLAnchorElement;
  expect(link.getAttribute("href")).toBe("/on-tap?cau=q4");
  await act(async () => link.click());
  for (let i = 0; i < 2; i++) await act(async () => {});
  expect(path).toBe("/on-tap?cau=q4");
  expect(host.textContent).toContain("Câu hỏi bốn");
});
