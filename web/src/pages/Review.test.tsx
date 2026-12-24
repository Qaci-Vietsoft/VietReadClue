// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { GradedAnswer, Passage } from "../api";
import { empty, load, save } from "../progress";
import { ProgressProvider } from "../store";
import { Review } from "./Review";

// Trang Ôn tập dùng cùng vòng sửa với màn luyện (task 5.5 của add-revise-loop).

const BAI: Passage = {
  id: "p1", slug: "ao-thu", title: "Áo thu", author: "Tác giả", source: null, genre: "truyen", grade: 6, level: 3, license: "cc-by",
  sentences: [{ text: "Áo thu lạnh lẽo.", para: 0 }, { text: "Mẹ đan chiếc áo len.", para: 0 }],
  questions: [{ id: "q1", kind: "mcq", skill: "nhan_biet", prompt: "Ai đan chiếc áo len?", choices: ["Mẹ", "Bà"] }],
};

const base = { evidence_ok: null, evidence: [], highlights: [], graded_by: "rule" as const, cham_y: null, skill: "nhan_biet" as const, kind: "mcq" as const, question_id: "q1" };
const wrong: GradedAnswer = { ...base, score: 0, correct: false, correct_index: null, expected_evidence: [], explanation: null, feedback: ["Chưa đúng."], choice_explanation: "Bài không nhắc tới bà.", trang_thai: "cho_sua" };
const fixed: GradedAnswer = { ...base, score: 1, correct: true, correct_index: 0, expected_evidence: [1], explanation: "Câu 2.", feedback: ["Đúng."], trang_thai: "da_sua" };

vi.mock("../api", async (orig) => {
  const mod = await orig<typeof import("../api")>();
  return {
    ...mod,
    api: {
      ...mod.api,
      passage: vi.fn(async () => BAI),
      grade: vi.fn(async () => ({ score: 0, results: [wrong], lan_lam: "ma-1" })),
      revise: vi.fn(async () => ({ results: [{ question_id: "q1", lan_dau: { score: 0, correct: false }, lan_sua: fixed }], score_lan_dau: 0, score_sau_sua: 1, lan_lam: "ma-2" })),
    },
  };
});

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;
const button = (label: string) => Array.from(host.querySelectorAll("button")).find((b) => b.textContent?.includes(label));

describe("ôn tập: sửa được một lần nhưng bước ôn theo lần đầu", () => {
  beforeEach(() => {
    localStorage.clear();
    sessionStorage.clear();
    window.scrollTo = () => {};
    window.matchMedia = ((q: string) => ({ matches: false, media: q, addEventListener: () => {}, removeEventListener: () => {} })) as unknown as typeof window.matchMedia;
    const p = empty();
    p.review = [{ questionId: "q1", passageId: "p1", title: "Áo thu", skill: "nhan_biet", step: 1, due: new Date(Date.now() - 1000).toISOString() }];
    save(p);
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
  });

  it("on_sai_roi_sua_dung_thi_cau_van_quay_lai_sau_1_ngay", async () => {
    await act(async () => {
      root.render(
        <ProgressProvider>
          <MemoryRouter initialEntries={["/on-tap"]} future={{ v7_startTransition: true, v7_relativeSplatPath: true }}>
            <Routes><Route path="/on-tap" element={<Review />} /></Routes>
          </MemoryRouter>
        </ProgressProvider>,
      );
    });
    await act(async () => button("Ôn câu này")!.click());
    await act(async () => {});
    await act(async () => button("Bà")!.click());
    await act(async () => button("Kiểm tra")!.click());
    await act(async () => {});
    expect(host.textContent).toContain("ngày mai mình ôn lại câu này");
    expect(host.querySelector(".choice.right")).toBeNull();

    await act(async () => button("Mẹ")!.click());
    await act(async () => button("Nộp lại câu này")!.click());
    await act(async () => {});
    expect(host.textContent).toContain("Lần đầu 0% → sau sửa 100%");
    expect(host.querySelector(".choice.right")).toBeTruthy();
    // Bước ôn về 0, hạn sau 1 ngày, dù lần sửa đúng.
    const item = load().review.find((r) => r.questionId === "q1")!;
    expect(item.step).toBe(0);
    const days = (new Date(item.due).getTime() - Date.now()) / 86_400_000;
    expect(days).toBeGreaterThan(0.5);
    expect(days).toBeLessThan(1.5);
    expect(host.textContent).toContain("ngày mai mình ôn lại câu này");
  });
});
