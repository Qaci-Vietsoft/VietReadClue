// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter, Route, Routes, useLocation } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { PassageSummary } from "../api";
import { defaultProfile, empty, load, save, type Progress } from "../progress";
import { ProgressProvider } from "../store";
import { Home } from "./Home";
import { Onboarding } from "./Onboarding";
import { ProgressPage } from "./ProgressPage";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const PASSAGES: PassageSummary[] = [
  { id: "p6", slug: "p6", title: "Bài lớp 6", author: null, genre: "tho", grade: 6, level: 6, license: "", question_count: 3 },
  { id: "p8", slug: "p8", title: "Bài lớp 9", author: null, genre: "tho", grade: 9, level: 8, license: "", question_count: 3 },
];

let root: Root;
let host: HTMLDivElement;
let path = "/";
const fetchMock = vi.fn(async (_url: string, _init?: RequestInit) => ({ ok: true, status: 200, json: async () => PASSAGES }));

function Where() {
  path = useLocation().pathname + useLocation().search;
  return null;
}

async function open(url: string) {
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
  await act(async () => {
    root.render(
      <MemoryRouter initialEntries={[url]}>
        <ProgressProvider>
          <Where />
          <Routes>
            <Route path="/" element={<Home />} />
            <Route path="/lam-quen" element={<Onboarding />} />
            <Route path="/tien-do" element={<ProgressPage />} />
            <Route path="/xep-muc" element={<p>Bài xếp mức</p>} />
          </Routes>
        </ProgressProvider>
      </MemoryRouter>,
    );
  });
}

const text = () => host.textContent ?? "";
const button = (label: string) => {
  const b = [...host.querySelectorAll("button, a")].find((x) => x.textContent?.trim() === label);
  if (!b) throw new Error(`Không thấy nút "${label}"`);
  return b as HTMLElement;
};
const click = (label: string) => act(async () => button(label).click());
const radio = (label: string) => {
  const l = [...host.querySelectorAll("label.pick")].find((x) => x.textContent?.startsWith(label));
  return l?.querySelector("input") as HTMLInputElement;
};

beforeEach(() => {
  localStorage.clear();
  fetchMock.mockClear();
  vi.stubGlobal("fetch", fetchMock);
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.unstubAllGlobals();
});

describe("làm quen 3 bước", () => {
  it("máy trống: trang chủ đưa vào bước 1 trước mọi nội dung khác", async () => {
    await open("/");
    expect(path).toBe("/lam-quen");
    expect(host.querySelector("#lam-quen-lop")?.textContent).toBe("Em đang học lớp mấy?");
    expect(text()).toContain("Bước 1/3");
  });

  it("lần đầu có phần giới thiệu làm thử được; sang bước 2 hoặc mở lại thì không hiện", async () => {
    await open("/lam-quen");
    expect(host.querySelectorAll("h1")).toHaveLength(1);
    expect(host.querySelector("h1")?.textContent).toContain("chỉ ra câu chứng minh");
    const line = (t: string) => [...host.querySelectorAll<HTMLButtonElement>(".try-line")].find((b) => b.textContent?.includes(t))!;
    await act(async () => line("Bảy nổi").click());
    expect(host.querySelector(".try-out")?.textContent).toContain("Chưa phải câu này");
    await act(async () => line("tấm lòng son").click());
    expect(host.querySelector(".try-out")?.textContent).toContain("Đúng rồi");
    await act(async () => radio("Lớp 6").click());
    await click("Tiếp");
    expect(host.querySelector(".welcome")).toBeNull();
    expect(document.activeElement?.textContent).toBe("Em luyện để làm gì?");
  });

  it("chọn lớp 9 thì bước 2 chọn sẵn ôn thi vào 10 và 15 phút, đổi được", async () => {
    await open("/lam-quen");
    expect(button("Tiếp").hasAttribute("disabled")).toBe(true);
    await act(async () => radio("Lớp 9").click());
    await click("Tiếp");
    expect(radio("Ôn thi vào 10").checked).toBe(true);
    expect(radio("15 phút").checked).toBe(true);
    await act(async () => radio("30 phút").click());
    await click("Tiếp");
    expect(host.querySelector("h1")?.textContent).toBe("Làm bài xếp mức?");
    await act(async () => host.querySelector<HTMLButtonElement>('[aria-label="Giải thích: bài xếp mức"]')!.click());
    expect(document.querySelector('[role="tooltip"]')?.textContent).toContain("quanh mức 8");
    await click("Làm bài xếp mức");
    expect(path).toBe("/xep-muc?tu=lam-quen");
    expect(load().profile).toMatchObject({ grade: 9, goal: "on_thi_10", minutesPerDay: 30, weeklyDays: 5, status: "done" });
  });

  it("lớp 6–8 mặc định luyện mỗi ngày", async () => {
    await open("/lam-quen");
    await act(async () => radio("Lớp 7").click());
    await click("Tiếp");
    expect(radio("Luyện mỗi ngày").checked).toBe(true);
  });

  it("bấm Để sau ở cả 3 bước: về trang chủ, lưu skipped, lần sau không hỏi lại", async () => {
    await open("/");
    await click("Để sau");
    await click("Để sau");
    await click("Để sau");
    expect(path).toBe("/");
    expect(load().profile).toMatchObject({ grade: null, goal: "moi_ngay", minutesPerDay: 15, status: "skipped" });
    expect(load().level).toBeNull();
    expect(text()).toContain("Làm bài xếp mức");
  });

  it("Bỏ qua làm quen ở bước 1 cũng về trang chủ với status skipped", async () => {
    await open("/lam-quen");
    await click("Bỏ qua làm quen");
    expect(path).toBe("/");
    expect(load().profile?.status).toBe("skipped");
  });

  it("chọn lớp 8, để sau bài xếp mức: hồ sơ lưu, mức trống, gợi ý quanh mức 6", async () => {
    await open("/lam-quen");
    await act(async () => radio("Lớp 8").click());
    await click("Tiếp");
    await click("Tiếp");
    await click("Để sau");
    expect(path).toBe("/");
    expect(load()).toMatchObject({ level: null, profile: { grade: 8, status: "done" } });
    expect(text()).toContain("theo lớp 8, quanh mức 6");
  });

  it("không có ô nhập tên, tuổi, trường; không gửi lựa chọn lên máy chủ", async () => {
    await open("/lam-quen");
    const seen: string[] = [];
    const look = () => {
      expect(host.querySelectorAll('input[type="text"], input:not([type]), textarea')).toHaveLength(0);
      expect(text()).not.toMatch(/tên của em|tuổi của em|trường nào/i);
      seen.push(host.querySelector(".onboard h1, .onboard h2")?.textContent ?? "");
    };
    look();
    await act(async () => radio("Lớp 9").click());
    await click("Tiếp");
    look();
    await click("Tiếp");
    look();
    expect(seen).toEqual(["Em đang học lớp mấy?", "Em luyện để làm gì?", "Làm bài xếp mức?"]);
    await click("Để sau");
    for (const [url, init] of fetchMock.mock.calls) {
      expect(`${url} ${init?.body ?? ""}`).not.toMatch(/grade|on_thi_10|moi_ngay|minutes|lop=|phut/);
    }
  });

  it("đã có mức đọc thì chỉ 2 bước, bỏ bước xếp mức", async () => {
    save({ ...empty(), level: 5 });
    await open("/lam-quen");
    expect(text()).toContain("Bước 1/2");
    await click("Để sau");
    await click("Xong");
    expect(path).toBe("/");
  });
});

describe("trang chủ theo hồ sơ", () => {
  it("đã có tiến độ cũ chưa có hồ sơ: không bị đưa vào làm quen, có thẻ mời đóng được", async () => {
    const old: Progress = { ...empty(), level: 5, attempts: [{ passageId: "p6", title: "Bài", genre: "tho", level: 5, at: new Date().toISOString(), score: 0.8, results: [] }] };
    save(old);
    await open("/");
    expect(path).toBe("/");
    expect(text()).toContain("Chọn lớp và mục tiêu để ReadClue gợi ý bài vừa sức em hơn.");
    await click("Để sau");
    expect(text()).not.toContain("Chọn lớp và mục tiêu để ReadClue");
    expect(load().profile?.status).toBe("skipped");
    expect(load().attempts).toHaveLength(1);
  });

  it("đã làm quen: vào thẳng trang chủ, không có thẻ mời", async () => {
    save({ ...empty(), profile: defaultProfile(9) });
    await open("/");
    expect(path).toBe("/");
    expect(text()).not.toContain("Chọn lớp và mục tiêu để ReadClue");
    expect(text()).toContain("Bài lớp 9");
  });
});

describe("hồ sơ của em ở trang tiến độ", () => {
  const select = (id: string, value: string) =>
    act(async () => {
      const el = host.querySelector(`#${id}`) as HTMLSelectElement;
      el.value = value;
      el.dispatchEvent(new Event("change", { bubbles: true }));
    });

  it("đổi lớp, phút và số ngày mục tiêu tuần thì lưu ngay trên máy", async () => {
    save({ ...empty(), profile: { ...defaultProfile(9), status: "done" } });
    await open("/tien-do");
    await select("hs-lop", "8");
    await select("hs-phut", "30");
    await select("hs-ngay", "3");
    expect(load().profile).toMatchObject({ grade: 8, minutesPerDay: 30, weeklyDays: 3, goal: "on_thi_10" });
  });

  it("xoá tiến độ rồi về trang chủ thấy lại bước 1", async () => {
    save({ ...empty(), profile: defaultProfile(9) });
    vi.stubGlobal("confirm", () => true);
    await open("/tien-do");
    await click("Xoá tiến độ");
    expect(load().profile).toBeUndefined();
    act(() => root.unmount());
    host.remove();
    await open("/");
    expect(path).toBe("/lam-quen");
    expect(host.querySelector("#lam-quen-lop")?.textContent).toBe("Em đang học lớp mấy?");
  });
});
