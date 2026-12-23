// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { GradeResult, GradedAnswer, Passage } from "../api";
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

/** Kết quả chấm giả theo mẫu `cham_y` (design D1); `du_phong` đổi theo từng test. */
let duPhong: "het_tran_ngay" | null = null;
function gradeResult(): GradeResult {
  const base = { evidence_ok: null, evidence: [], highlights: [], expected_evidence: [], explanation: null, graded_by: "rule" as const };
  const mcq: GradedAnswer = {
    ...base, question_id: "q1", kind: "mcq", skill: "nhan_biet", score: 0, correct: false, correct_index: 0,
    feedback: ["Chưa đúng."], choice_explanation: "Bài không nhắc tới bà.", cham_y: null,
  };
  const short: GradedAnswer = {
    ...base, question_id: "q2", kind: "short", skill: "thong_hieu", score: 0, correct: false, correct_index: null,
    feedback: ["Em chưa viết câu trả lời.", "Chiếc áo do ai đan?"], choice_explanation: null,
    cham_y: { y: [{ i: 0, goi_y: "Chiếc áo do ai đan?", dat: false, trich: "" }], diem: 0, nhan_xet: "Em chưa viết câu trả lời.", goi_y: "Chiếc áo do ai đan?", cach_cham: "rule", du_phong: duPhong },
  };
  return { score: 0, results: [mcq, short] };
}

vi.mock("../api", async (orig) => {
  const mod = await orig<typeof import("../api")>();
  return { ...mod, api: { ...mod.api, passage: vi.fn(async () => BAI), grade: vi.fn(async () => gradeResult()) } };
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

describe("màn kết quả: báo chấm theo từ khoá (task 6.3, TC-015-3)", () => {
  beforeEach(() => {
    localStorage.clear();
    window.scrollTo = () => {};
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
    setNarrow(false);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
    duPhong = null;
  });

  async function submitBai() {
    await openPassage();
    await finishReading();
    await act(async () => button("Bà")!.click());
    await act(async () => button("Nộp bài")!.click());
    await act(async () => {});
  }

  it("het_tran_ngay_thi_dau_ket_qua_co_nhan_cham_theo_tu_khoa", async () => {
    duPhong = "het_tran_ngay";
    await submitBai();
    const summary = host.querySelector(".card[aria-live]")!;
    expect(summary.textContent).toContain("Kết quả");
    expect(summary.querySelector('[role="status"]')?.textContent).toContain("Chấm theo từ khoá.");
    expect(summary.textContent).toContain("AI chấm đang tạm nghỉ");
    // Câu trả lời ngắn có thông báo riêng; câu trắc nghiệm hiện giải thích phương án đã chọn.
    expect(host.textContent).toContain("AI chấm đang tạm nghỉ, câu này được chấm theo từ khoá.");
    expect(host.querySelector(".choice-why")?.textContent).toContain("Bài không nhắc tới bà.");
    expect(host.querySelector(".item.missing")?.textContent).toBe("Chiếc áo do ai đan?");
  });

  it("khong_du_phong_thi_khong_co_thong_bao", async () => {
    await submitBai();
    expect(host.textContent).toContain("Kết quả");
    expect(host.textContent).not.toContain("AI chấm đang tạm nghỉ");
    expect(host.textContent).not.toContain("Chấm theo từ khoá");
  });
});

describe("chuyển câu: Câu trước, số câu, tự sang câu sau khi chọn đáp án", () => {
  beforeEach(() => {
    localStorage.clear();
    window.scrollTo = () => {};
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    vi.useRealTimers();
    act(() => root.unmount());
    host.remove();
  });

  const activeIndex = () => Array.from(host.querySelectorAll("section.question")).findIndex((s) => s.classList.contains("active"));
  const navButton = (label: string) => host.querySelector<HTMLButtonElement>(`.qnav button[aria-label="${label}"]`);

  it("chon_dap_an_trac_nghiem_thi_tu_sang_cau_sau", async () => {
    setNarrow(false);
    await openPassage();
    await finishReading();
    vi.useFakeTimers();
    expect(activeIndex()).toBe(0);
    const choice = host.querySelector<HTMLButtonElement>('section.question [role="radio"]');
    await act(async () => choice!.click());
    expect(activeIndex()).toBe(0); // dừng một nhịp để em thấy mình đã chọn
    await act(async () => vi.advanceTimersByTime(1000));
    expect(activeIndex()).toBe(1);
  });

  it("nut_cau_truoc_cau_sau_va_so_cau", async () => {
    setNarrow(false);
    await openPassage();
    await finishReading();
    expect(navButton("Câu trước")!.disabled).toBe(true);
    await act(async () => navButton("Câu sau")!.click());
    expect(activeIndex()).toBe(1);
    expect(navButton("Câu sau")!.disabled).toBe(true);
    await act(async () => navButton("Câu trước")!.click());
    expect(activeIndex()).toBe(0);
    const dot2 = Array.from(host.querySelectorAll<HTMLButtonElement>(".qdot")).find((b) => b.textContent === "2");
    await act(async () => dot2!.click());
    expect(activeIndex()).toBe(1);
    expect(dot2!.getAttribute("aria-current")).toBe("step");
  });

  it("cau_tra_loi_ngan_khong_tu_chuyen", async () => {
    setNarrow(false);
    await openPassage();
    await finishReading();
    await act(async () => navButton("Câu sau")!.click());
    vi.useFakeTimers();
    const box = host.querySelector<HTMLTextAreaElement>("section.question textarea")!;
    await act(async () => {
      const set = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value")!.set!;
      set.call(box, "Tình yêu của mẹ");
      box.dispatchEvent(new Event("input", { bubbles: true }));
    });
    await act(async () => vi.advanceTimersByTime(1000));
    expect(activeIndex()).toBe(1);
  });
});
