// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { BankQuestionRecord } from "../progress";
import { ProgressProvider } from "../store";
import { ProgressPage } from "./ProgressPage";

// Bảng "Dạng hay mất điểm" ở trang Tiến độ (T38-4).
(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;

const rec = (id: string, dang: string, diem: number): BankQuestionRecord => ({ id, dang, diem, toi_da: 1, ngay: "2026-12-20T00:00:00Z", ma_de: "x" });

function seed(bankQuestions: BankQuestionRecord[]) {
  localStorage.setItem("readclue.progress.v1", JSON.stringify({ version: 1, level: null, attempts: [], review: [], bankQuestions }));
}

async function open() {
  await act(async () => {
    root.render(
      <ProgressProvider>
        <MemoryRouter future={{ v7_startTransition: true, v7_relativeSplatPath: true }}>
          <ProgressPage />
        </MemoryRouter>
      </ProgressProvider>,
    );
  });
}

beforeEach(() => {
  localStorage.clear();
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe("em đọc tốt ở đâu", () => {
  const attempt = (genre: string, scores: number[]) => ({
    passageId: genre, title: `Bài ${genre}`, genre, level: 4, at: new Date().toISOString(), score: 0.5,
    results: scores.map((score, i) => ({ questionId: `${genre}${i}`, skill: i === 0 ? "nhan_biet" : "van_dung", score })),
  });

  it("noi_bang_chu_theo_the_loai_va_ky_nang_the_loai_chua_lam_co_loi_vao", async () => {
    localStorage.setItem("readclue.progress.v1", JSON.stringify({ version: 1, level: 4, review: [], attempts: [attempt("tho", [1, 0, 0]), attempt("truyen", [1, 1, 1])] }));
    await open();
    const row = (name: string) => [...host.querySelectorAll(".rating")].find((r) => r.querySelector("b")!.textContent === name)!;
    expect(row("Thơ").textContent).toContain("Cần luyện thêm");
    expect(row("Thơ").textContent).toContain("Đạt 33% điểm · 3 câu");
    expect(row("Truyện").textContent).toContain("Tốt");
    expect(row("Nhận biết").textContent).toContain("Đạt 100% điểm · 2 câu");
    expect(row("Vận dụng").textContent).toContain("Đạt 50% điểm · 4 câu");
    expect(row("Nghị luận").textContent).toContain("Chưa làm");
    expect(row("Nghị luận").querySelector("a")!.getAttribute("href")).toBe("/thu-vien?the-loai=nghi_luan");
  });
});

describe("Dạng hay mất điểm", () => {
  it("bien_phap_tu_tu_40_phan_tram_dung_dau_kem_nut_luyen_dang_nay", async () => {
    // Scenario: 5 câu "Biện pháp tu từ" đạt 40%, 4 câu "Thông điệp" đạt 90%; dạng chỉ 2 câu không tính.
    seed([
      ...Array.from({ length: 5 }, (_, i) => rec(`bp${i}`, "bien_phap_tu_tu", 0.4)),
      ...Array.from({ length: 4 }, (_, i) => rec(`td${i}`, "thong_diep_bai_hoc", 0.9)),
      rec("nk1", "ngoi_ke_diem_nhin", 0),
      rec("nk2", "ngoi_ke_diem_nhin", 0),
    ]);
    await open();
    const rows = [...host.querySelectorAll<HTMLElement>(".weak-type")];
    expect(rows).toHaveLength(2);
    expect(rows[0].textContent).toContain("Biện pháp tu từ và tác dụng");
    expect(rows[0].querySelector(".weak-pct")!.textContent).toBe("40%");
    expect(rows[0].textContent).toContain("5 câu · 2/5 điểm");
    const go = rows[0].querySelector<HTMLAnchorElement>("a")!;
    expect(go.textContent).toBe("Luyện dạng này");
    expect(go.getAttribute("href")).toBe("/luyen-dang?dang=bien_phap_tu_tu");
    expect(rows[1].textContent).toContain("Thông điệp, bài học rút ra");
    expect(host.textContent).not.toContain("Ngôi kể");
  });

  it("chua_lam_cau_de_that_thi_co_loi_vao", async () => {
    await open();
    expect(host.querySelectorAll(".weak-type")).toHaveLength(0);
    expect(host.textContent).toContain("Em chưa làm câu đề thật nào.");
    expect(host.querySelector('a[href="/luyen-dang"]')).toBeTruthy();
  });
});
