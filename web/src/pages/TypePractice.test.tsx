// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from "vitest";
import { api } from "../api";
import { BANK_QUESTIONS, fakeBankQuestions, fakeGradeBankQuestion, fakeQuestionTypes } from "../examBank.fake";
import { ProgressProvider } from "../store";
import { OUT_OF_REAL, TypePractice } from "./TypePractice";

// Luyện theo dạng (T38-4, spec practice/exam-bank-practice) với dữ liệu giả examBank.fake.ts.
// Kho giả có 2 câu "Biện pháp tu từ" trong thơ: Tỉnh mẫu A 2026 và Thành phố mẫu 2026.
(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;
let questions: MockInstance<typeof api.bankQuestions>;

async function open(url = "/luyen-dang") {
  await act(async () => {
    root.render(
      <ProgressProvider>
        <MemoryRouter initialEntries={[url]} future={{ v7_startTransition: true, v7_relativeSplatPath: true }}>
          <Routes><Route path="/luyen-dang" element={<TypePractice />} /></Routes>
        </MemoryRouter>
      </ProgressProvider>,
    );
  });
  await act(async () => {});
}

const button = (label: string) => [...host.querySelectorAll("button")].find((b) => b.textContent?.includes(label));
async function click(el: HTMLElement | undefined) {
  if (!el) throw new Error("không thấy phần tử");
  await act(async () => el.click());
  await act(async () => {});
}
async function typeAnswer(text: string) {
  const t = host.querySelector<HTMLTextAreaElement>("textarea")!;
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value")!.set!.call(t, text);
    t.dispatchEvent(new Event("input", { bubbles: true }));
  });
}
const saved = () => JSON.parse(localStorage.getItem("readclue.progress.v1") ?? "{}");

beforeEach(() => {
  localStorage.clear();
  window.scrollTo = vi.fn() as unknown as typeof window.scrollTo;
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
  vi.spyOn(api, "questionTypes").mockImplementation(() => fakeQuestionTypes());
  questions = vi.spyOn(api, "bankQuestions").mockImplementation((q) => fakeBankQuestions(q));
  vi.spyOn(api, "gradeBankQuestion").mockImplementation((id, body) => fakeGradeBankQuestion(id, body));
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.restoreAllMocks();
});

describe("luyện theo dạng", () => {
  it("muoi_cau_bien_phap_tu_tu_trong_tho_moi_cau_ghi_nguon", async () => {
    // Scenario "Mười câu biện pháp tu từ trong thơ" (lối vào từ Tiến độ: dạng đã chọn sẵn trên URL).
    await open("/luyen-dang?dang=bien_phap_tu_tu&the_loai=tho&so=10");
    expect(host.querySelector<HTMLSelectElement>("#dang-cau")!.value).toBe("bien_phap_tu_tu");
    await click(button("Bắt đầu luyện"));
    expect(questions).toHaveBeenCalledWith({ dang: "bien_phap_tu_tu", the_loai: "tho", limit: 10, bo_qua: [] });

    // Câu 1: văn bản bên trái, câu hỏi bên phải kèm nguồn.
    expect(host.querySelector("article.reader")!.textContent).toContain("Lúa vàng nghiêng xuống như là cúi chào.");
    expect(host.querySelector(".bank-q-source")!.textContent).toContain("Vào 10 · Tỉnh mẫu A 2026");
    expect(host.querySelectorAll(".qnav .qdot")).toHaveLength(2);
    expect(button("Nộp câu này")!.disabled).toBe(true);

    await typeAnswer("So sánh lúa nghiêng như cúi chào, làm cánh đồng sinh động và có hồn.");
    await click(button("Nộp câu này"));
    expect(host.querySelector(".type-guide")!.textContent).toContain("Em được 1/1 điểm");
    expect(host.querySelector(".type-guide .guide-label")!.textContent).toBe("Đáp án tham khảo (nguồn: Trang tổng hợp đề (giả))");
    expect(host.querySelector(".item.got")).toBeTruthy(); // kết quả theo ý
    expect(saved().bankQuestions).toEqual([
      expect.objectContaining({ id: "kho-gia-a-2026-q3", dang: "bien_phap_tu_tu", diem: 1, toi_da: 1, ma_de: "vao-10-tinh-mau-a-2026-chinh-thuc" }),
    ]);

    await click(button("Câu tiếp"));
    expect(host.querySelector(".bank-q-source")!.textContent).toContain("Vào 10 · Thành phố mẫu 2026 · Đề minh họa");
    expect(host.querySelector("article.reader")!.textContent).toContain("Tiếng ve như sợi chỉ xanh kéo dài.");
    await typeAnswer("So sánh");
    await click(button("Nộp câu này"));
    expect(host.querySelector(".type-guide")!.textContent).toContain("Barem do AI soạn, giáo viên đã duyệt");

    // Kho chỉ có 2 câu: hết lượt là hết câu thật, không có nút luyện tiếp.
    await click(button("Xem tổng kết"));
    expect(host.textContent).toContain("Xong lượt luyện");
    expect(host.textContent).toContain(OUT_OF_REAL);
    expect(button("Luyện tiếp dạng này")).toBeUndefined();
    expect(saved().bankQuestions).toHaveLength(2);
  });

  it("het_cau_that_khi_da_lam_ca_bon_cau", async () => {
    // Scenario "Hết câu thật": mọi câu phù hợp đều đã làm trên máy.
    const ids = BANK_QUESTIONS.filter((q) => q.dang === "bien_phap_tu_tu").map((q) => q.id);
    localStorage.setItem(
      "readclue.progress.v1",
      JSON.stringify({
        version: 1, level: null, attempts: [], review: [],
        bankQuestions: ids.map((id) => ({ id, dang: "bien_phap_tu_tu", diem: 0.5, toi_da: 1, ngay: "2026-12-20T00:00:00Z", ma_de: "x" })),
      }),
    );
    await open("/luyen-dang?dang=bien_phap_tu_tu");
    await click(button("Bắt đầu luyện"));
    expect(questions).toHaveBeenCalledWith({ dang: "bien_phap_tu_tu", the_loai: undefined, limit: 10, bo_qua: ids });
    expect(host.textContent).toContain(OUT_OF_REAL);
    expect(host.querySelectorAll("section.question")).toHaveLength(0);
  });

  it("khong_hien_cau_khong_co_nhan_nguon", async () => {
    const good = BANK_QUESTIONS.find((q) => q.dang === "bien_phap_tu_tu")!;
    const bad = { ...good, id: "khong-nguon", de_bai: "Câu không rõ nguồn", nguon: undefined as unknown as typeof good.nguon };
    questions.mockResolvedValueOnce({ cau: [bad, good], het_cau_that: true });
    await open("/luyen-dang?dang=bien_phap_tu_tu");
    await click(button("Bắt đầu luyện"));
    expect(host.textContent).not.toContain("Câu không rõ nguồn");
    expect(host.querySelectorAll(".qnav .qdot")).toHaveLength(1);
    expect(host.querySelector(".bank-q-source")!.textContent).toContain("Vào 10 · Tỉnh mẫu A 2026");
  });

  it("chon_dang_the_loai_va_so_cau", async () => {
    await open();
    expect(button("Bắt đầu luyện")!.disabled).toBe(true);
    const sel = host.querySelector<HTMLSelectElement>("#dang-cau")!;
    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")!.set!.call(sel, "thong_diep_bai_hoc");
      sel.dispatchEvent(new Event("change", { bubbles: true }));
    });
    await click([...host.querySelectorAll<HTMLButtonElement>(".filters button")].find((b) => b.textContent === "Nghị luận"));
    await click(host.querySelector<HTMLInputElement>('input[name="so-cau"][value="5"]')!);
    await click(button("Bắt đầu luyện"));
    expect(questions).toHaveBeenCalledWith({ dang: "thong_diep_bai_hoc", the_loai: "nghi_luan", limit: 5, bo_qua: [] });
    expect(host.querySelector(".bank-q-source")!.textContent).toContain("Thành phố mẫu 2026");
  });

  it("thanh_chuyen_cau_xem_lai_cau_da_cham", async () => {
    await open("/luyen-dang?dang=bien_phap_tu_tu");
    await click(button("Bắt đầu luyện"));
    await typeAnswer("Một câu trả lời đủ dài để chấm giả cho đủ các ý của câu.");
    await click(button("Nộp câu này"));
    await click(button("Câu tiếp"));
    const dots = [...host.querySelectorAll<HTMLButtonElement>(".qnav .qdot")];
    expect(dots[0].className).toContain("good");
    expect(dots[0].getAttribute("aria-label")).toBe("Câu 1, 1/1 điểm");
    await click(dots[0]);
    expect(host.querySelector(".type-guide")!.textContent).toContain("Em được 1/1 điểm");
  });
});
