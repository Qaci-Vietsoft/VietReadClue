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

/** Bật vòng sửa: máy chủ mới trả `trang_thai` và `lan_lam` (design D2 của add-revise-loop). */
let withRevision = false;
function gradeWithRevision(): GradeResult {
  const r = gradeResult();
  return {
    score: 0,
    lan_lam: "ma-lan-lam-1",
    results: r.results.map((x) => ({ ...x, trang_thai: "cho_sua", correct_index: null, choice_explanation: x.kind === "mcq" ? "Bài không nhắc tới bà." : null })),
  };
}

const calls = vi.hoisted(() => ({ revise: [] as unknown[][], reveal: [] as unknown[][], hint: [] as unknown[][] }));

vi.mock("../api", async (orig) => {
  const mod = await orig<typeof import("../api")>();
  return {
    ...mod,
    api: {
      ...mod.api,
      passage: vi.fn(async () => BAI),
      grade: vi.fn(async () => (withRevision ? gradeWithRevision() : gradeResult())),
      revise: vi.fn(async (...args: unknown[]) => {
        calls.revise.push(args);
        const lanSua = {
          question_id: "q1", kind: "mcq", skill: "nhan_biet", score: 1, correct: true, correct_index: 0, feedback: ["Đúng rồi."],
          evidence_ok: null, evidence: [], highlights: [], expected_evidence: [1], explanation: "Câu 2: mẹ đan áo.", graded_by: "rule",
          choice_explanation: null, cham_y: null, trang_thai: "da_sua",
        };
        return { results: [{ question_id: "q1", lan_dau: { score: 0, correct: false }, lan_sua: lanSua }], score_lan_dau: 0, score_sau_sua: 0.5, lan_lam: "ma-lan-lam-2" };
      }),
      reveal: vi.fn(async (...args: unknown[]) => {
        calls.reveal.push(args);
        return {
          results: [{ question_id: "q2", trang_thai: "bo_sua", correct_index: null, explanation: null, expected_evidence: [1], cham_y_day_du: null }],
          score_lan_dau: 0, score_sau_sua: 0, lan_lam: "ma-lan-lam-3",
        };
      }),
      hint: vi.fn(async (...args: unknown[]) => {
        calls.hint.push(args);
        const level = (args[1] as { level: number }).level;
        return {
          level, doan: level === 1 ? 0 : null, cau_hoi: level === 2 ? "Ai là người ngồi đan suốt đêm?" : null,
          can_cu: level === 3 ? [1] : null, cach_goi_y: "rule", du_phong: null,
        };
      }),
    },
  };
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

describe("vòng sửa: câu chưa đúng được sửa một lần, có gợi ý ba bậc (T26-4, T26-5)", () => {
  beforeEach(() => {
    localStorage.clear();
    sessionStorage.clear();
    window.scrollTo = () => {};
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
    setNarrow(false);
    withRevision = true;
    calls.revise.length = 0;
    calls.reveal.length = 0;
    calls.hint.length = 0;
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
    withRevision = false;
  });

  const card = (i: number) => host.querySelectorAll<HTMLElement>("section.question")[i];
  const inCard = (i: number, label: string) => Array.from(card(i).querySelectorAll("button")).find((b) => b.textContent?.includes(label));

  async function submitBai() {
    await openPassage();
    await finishReading();
    await act(async () => button("Bà")!.click());
    await act(async () => button("Nộp bài")!.click());
    await act(async () => {});
  }

  it("cau_cho_sua_khong_lo_dap_an_va_van_sua_duoc", async () => {
    await submitBai();
    const mcq = card(0);
    expect(mcq.querySelector(".choice.right")).toBeNull();
    expect(mcq.querySelector<HTMLButtonElement>('[role="radio"]')!.disabled).toBe(false);
    expect(mcq.textContent).toContain("Được sửa 1 lần");
    expect(mcq.textContent).toContain("Bài không nhắc tới bà.");
    expect(inCard(0, "Nộp lại câu này")).toBeTruthy();
    expect(inCard(0, "Bỏ sửa, xem đáp án")).toBeTruthy();
    expect(host.querySelector(".card[aria-live]")!.textContent).toContain("Còn 2 câu chưa đúng");
    expect(button("Làm lại bài này")).toBeUndefined();
  });

  it("nop_xong_mo_san_cau_dau_tien_can_sua_va_khong_to_do", async () => {
    await submitBai();
    expect(card(0).classList.contains("active")).toBe(true);
    expect(card(0).querySelector(".chip.bad, .feedback.bad")).toBeNull();
    expect(host.querySelector(".qdot.bad")).toBeNull();
  });

  it("trac_nghiem_chi_co_bac_1_va_3_mo_theo_thu_tu", async () => {
    await submitBai();
    const steps = Array.from(card(0).querySelectorAll<HTMLButtonElement>(".hint-steps button"));
    expect(steps.map((b) => b.textContent)).toEqual(["1. Đoạn cần đọc lại", "2. Câu căn cứ"]);
    expect(steps[1].disabled).toBe(true);
    await act(async () => steps[0].click());
    expect(calls.hint[0]).toEqual(["q1", { lan_lam: "ma-lan-lam-1", level: 1 }, undefined]);
    expect(card(0).textContent).toContain("Em đọc lại đoạn 1");
    expect(host.querySelector(".text p.para-focus")).toBeTruthy();
    const third = card(0).querySelectorAll<HTMLButtonElement>(".hint-steps button")[1];
    expect(third.disabled).toBe(false);
    await act(async () => third.click());
    expect(host.querySelectorAll(".sentence.hinted").length).toBe(1);
  });

  it("tra_loi_ngan_bac_2_gui_ban_nhap_hien_tai", async () => {
    await submitBai();
    await act(async () => card(1).click());
    const box = card(1).querySelector<HTMLTextAreaElement>("textarea")!;
    expect(box.disabled).toBe(false);
    await act(async () => {
      const set = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value")!.set!;
      set.call(box, "Mẹ thương em");
      box.dispatchEvent(new Event("input", { bubbles: true }));
    });
    const steps = () => Array.from(card(1).querySelectorAll<HTMLButtonElement>(".hint-steps button"));
    expect(steps().map((b) => b.textContent)).toEqual(["1. Đoạn cần đọc lại", "2. Câu hỏi gợi mở", "3. Câu căn cứ"]);
    expect(steps()[1].disabled).toBe(true);
    await act(async () => steps()[0].click());
    expect(steps()[2].disabled).toBe(true);
    await act(async () => steps()[1].click());
    expect(calls.hint[1]).toEqual(["q2", { lan_lam: "ma-lan-lam-1", level: 2, draft: "Mẹ thương em" }, undefined]);
    expect(card(1).textContent).toContain("Ai là người ngồi đan suốt đêm?");
    expect(steps()[2].disabled).toBe(false);
  });

  it("nop_lai_mot_lan_thi_so_hai_diem_va_het_nut_sua", async () => {
    await submitBai();
    await act(async () => button("Mẹ")!.click());
    await act(async () => inCard(0, "Nộp lại câu này")!.click());
    await act(async () => {});
    expect(calls.revise[0][1]).toBe("ma-lan-lam-1");
    expect(calls.revise[0][2]).toEqual([{ question_id: "q1", choice: 0, text: undefined, evidence: [], highlights: [] }]);
    expect(card(0).textContent).toContain("Lần đầu 0% → sau sửa 100%");
    expect(card(0).querySelector(".choice.right")).toBeTruthy();
    expect(inCard(0, "Nộp lại câu này")).toBeUndefined();
    expect(host.querySelector(".card[aria-live] h2")!.textContent).toBe("Lần đầu 0% → sau sửa 50%");
    // Câu còn lại dùng mã lần làm mới.
    await act(async () => inCard(1, "Bỏ sửa, xem đáp án")!.click());
    await act(async () => {});
    expect(calls.reveal[0][1]).toBe("ma-lan-lam-2");
    expect(card(1).textContent).toContain("Đã xem đáp án");
    expect(inCard(1, "Nộp lại câu này")).toBeUndefined();
  });

  it("tai_lai_trang_van_giu_quyen_sua_het_cau_cho_sua_thi_xoa", async () => {
    await submitBai();
    expect(sessionStorage.getItem("readclue.revise.p1")).toContain("ma-lan-lam-1");
    act(() => root.unmount());
    root = createRoot(host);
    await openPassage();
    expect(button("Đã đọc xong")).toBeUndefined();
    expect(inCard(0, "Nộp lại câu này")).toBeTruthy();
    await act(async () => button("Mẹ")!.click());
    await act(async () => inCard(0, "Nộp lại câu này")!.click());
    await act(async () => {});
    await act(async () => inCard(1, "Bỏ sửa, xem đáp án")!.click());
    await act(async () => {});
    expect(sessionStorage.getItem("readclue.revise.p1")).toBeNull();
  });
});
