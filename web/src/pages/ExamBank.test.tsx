// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter, Route, Routes, useLocation } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from "vitest";
import { api } from "../api";
import { fakeExamList } from "../exam.fake";
import { fakeExamBank } from "../examBank.fake";
import { ProgressProvider } from "../store";
import { ExamBank } from "./ExamBank";

// Trang Kho đề (T38-3, spec practice/exam-bank-practice) với dữ liệu giả examBank.fake.ts.
(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;
let list: MockInstance<typeof api.examBank>;

function Probe() {
  return <output data-testid="url">{useLocation().search}</output>;
}

async function open(url = "/de-thi") {
  await act(async () => {
    root.render(
      <ProgressProvider>
        <MemoryRouter initialEntries={[url]}>
          <Routes><Route path="/de-thi" element={<><ExamBank /><Probe /></>} /></Routes>
        </MemoryRouter>
      </ProgressProvider>,
    );
  });
  await act(async () => {});
}

const cards = () => [...host.querySelectorAll<HTMLElement>(".bank-card")];
const card = (place: string) => cards().find((c) => c.querySelector(".bank-source")!.textContent!.includes(place))!;
const url = () => host.querySelector('[data-testid="url"]')!.textContent ?? "";

async function select(id: string, value: string) {
  const el = host.querySelector<HTMLSelectElement>(`#${id}`)!;
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")!.set!.call(el, value);
    el.dispatchEvent(new Event("change", { bubbles: true }));
  });
  await act(async () => {});
}

beforeEach(() => {
  localStorage.clear();
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
  list = vi.spyOn(api, "examBank").mockImplementation((q) => fakeExamBank(q));
  vi.spyOn(api, "exams").mockImplementation(() => fakeExamList());
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.restoreAllMocks();
});

describe("trang Kho đề", () => {
  it("the_de_ghi_nguon_tac_pham_tac_gia_va_nhan_dap_an", async () => {
    await open();
    expect(host.querySelector("h1")!.textContent).toBe("Kho đề");
    expect(cards()).toHaveLength(5);

    const a = card("Tỉnh mẫu A");
    expect(a.querySelector(".bank-source")!.textContent).toBe("Đề chính thức · Vào 10 · Tỉnh mẫu A 2026 · Sở GD&ĐT Tỉnh mẫu A");
    expect(a.querySelector("h3")!.textContent).toBe("Đồng chiều");
    expect(a.textContent).toContain("Văn bản giả");
    expect(a.querySelector(".answer-chip")!.textContent).toBe("Đáp án tham khảo · Trang tổng hợp đề (giả)");
    expect(a.querySelector<HTMLAnchorElement>('a[href="/de-thi/kho-gia-a-2026"]')!.textContent).toBe("Làm đề");

    expect(card("Tỉnh mẫu B").querySelector(".answer-chip")!.textContent).toBe("Hướng dẫn chấm chính thức");
    expect(card("Thành phố mẫu").querySelector(".answer-chip")!.textContent).toBe("Barem AI soạn, GV đã duyệt");
    expect(card("Thành phố mẫu").querySelector(".bank-source")!.textContent).toMatch(/^Đề minh họa · Vào 10/);

    const link = [...a.querySelectorAll("a")].find((x) => x.textContent?.includes("Xem đề gốc"))!;
    expect(link.getAttribute("target")).toBe("_blank");
    expect(link.getAttribute("rel")).toContain("noopener");
    // Không lọc: đề luyện ReadClue làm được ngay nên đứng trên kho đề đã công bố.
    const h2 = [...host.querySelectorAll("h2")].map((h) => h.textContent);
    expect(h2.indexOf("Đề luyện ReadClue")).toBeGreaterThanOrEqual(0);
    expect(h2.indexOf("Đề luyện ReadClue")).toBeLessThan(h2.indexOf("Đề thi đã công bố"));
    expect(host.textContent).toContain("Đề giả Hà Nội (40 phút)");
  });

  it("de_lam_duoc_xep_tren_de_chua_lam_duoc_xep_duoi", async () => {
    await open();
    const groups = [...host.querySelectorAll<HTMLElement>(".bank-group")];
    expect(groups.map((g) => g.querySelector("h2")!.textContent)).toEqual([
      expect.stringMatching(/^Làm được ngay/),
      expect.stringMatching(/^Chưa làm được/),
    ]);
    const [ready, waiting] = groups.map((g) => [...g.querySelectorAll<HTMLElement>(".bank-card")]);
    expect(ready.length).toBeGreaterThan(0);
    expect(waiting.length).toBeGreaterThan(0);
    expect(ready.every((c) => !c.classList.contains("info-only"))).toBe(true);
    expect(waiting.every((c) => c.classList.contains("info-only"))).toBe(true);
    expect(host.querySelector(".bank-count")!.textContent).toContain(`${ready.length} làm được`);
  });

  it("de_dung_lop_len_truoc_ghi_lop_va_de_chuong_trinh_cu_xuong_sau", async () => {
    localStorage.setItem("readclue.progress.v1", JSON.stringify({ version: 1, level: null, attempts: [], review: [], profile: { grade: 7, goal: "doc_hieu", minutesPerDay: 10, weeklyDays: 5, status: "done", at: "2026-12-31" } }));
    list.mockImplementation(async (q) => {
      const r = await fakeExamBank(q);
      const x = r.de.find((d) => d.co_the_lam)!;
      const de = (ma: string, dia_phuong: string, ky_thi: string, khoi: number, nam: number) => ({ ...x, ma, exam_id: ma, dia_phuong, ky_thi, khoi, nam });
      return { ...r, de: [de("a", "Tỉnh cũ", "vao_10", 9, 2023), de("b", "Tỉnh mới", "vao_10", 9, 2026), de("c", "Trường lớp 7", "cuoi_ky", 7, 2025)] };
    });
    await open();
    expect(cards().map((c) => c.querySelector(".bank-source")!.textContent)).toEqual([
      expect.stringContaining("Cuối kỳ lớp 7 · Trường lớp 7 2025"),
      expect.not.stringContaining("Chương trình cũ"),
      expect.stringMatching(/Tỉnh cũ 2023.*Chương trình cũ$/),
    ]);
    expect(host.textContent).not.toContain("Đây là đề dành cho lớp 9");
  });

  it("de_chua_lam_duoc_chi_co_the_thong_tin_va_ly_do", async () => {
    await open();
    const hn = card("Hà Nội 2026");
    expect(hn.classList.contains("info-only")).toBe(true);
    expect(hn.querySelector("h3")!.textContent).toBe("Trăng trong rừng và những đứa trẻ");
    expect(hn.textContent).toContain("Thanh Thảo");
    expect(hn.querySelector(".bank-reason")!.textContent).toContain("Chưa xác nhận quyền sử dụng văn bản");
    expect([...hn.querySelectorAll("a, button")].some((x) => /Làm đề/.test(x.textContent ?? ""))).toBe(false);
    expect([...hn.querySelectorAll("a")].some((x) => x.textContent?.includes("Xem đề gốc"))).toBe(true);
  });

  it("de_chua_co_huong_dan_cham_khong_mang_nhan_gv_da_duyet_va_thieu_diem_ghi_chua_ro", async () => {
    list.mockImplementation(async (q) => {
      const r = await fakeExamBank(q);
      const hn = r.de.find((d) => d.dia_phuong.includes("Hà Nội"))!;
      return { ...r, de: [{ ...hn, ma: "khong-dap-an", dia_phuong: "Đắk Lắk", dap_an_loai: "ai_soan_da_duyet", dap_an_nguon: null, tong_diem: 0, co_the_lam: false, exam_id: null }] };
    });
    await open();
    const c = card("Đắk Lắk");
    expect(c.textContent).toContain("Chưa có hướng dẫn chấm");
    expect(c.textContent).not.toContain("đã duyệt");
    expect(c.textContent).toContain("chưa rõ điểm");
    expect(c.textContent).not.toContain("0 điểm");
  });

  it("loc_tho_2026_tu_link_chia_se", async () => {
    // Scenario "Lọc thơ năm 2026".
    await open("/de-thi?nam=2026&the_loai=tho");
    expect(list).toHaveBeenLastCalledWith({ nam: "2026", the_loai: "tho" });
    expect(host.querySelector<HTMLSelectElement>("#kho-nam")!.value).toBe("2026");
    expect(host.querySelector<HTMLSelectElement>("#kho-the_loai")!.value).toBe("tho");
    expect(cards().length).toBeGreaterThan(0);
    for (const c of cards()) {
      const line = c.querySelector(".bank-source")!.textContent!;
      expect(line).toMatch(/ · Vào 10 · .+ 2026/);
      expect([...c.querySelectorAll(".genre-word")].some((x) => x.textContent === "Thơ")).toBe(true);
    }
    const official = cards().filter((c) => c.querySelector(".bank-source")!.textContent!.startsWith("Đề chính thức"));
    expect(official.map((c) => c.querySelector(".bank-source")!.textContent!.split(" · Sở")[0]).sort((x, y) => x.localeCompare(y, "vi"))).toEqual([
      "Đề chính thức · Vào 10 · Hà Nội 2026",
      "Đề chính thức · Vào 10 · Huế 2026",
      "Đề chính thức · Vào 10 · Tỉnh mẫu A 2026",
    ]);
    // Đang lọc: phần đề luyện ẩn, có nút xoá lọc.
    expect(host.textContent).not.toContain("Đề luyện ReadClue");
  });

  it("doi_bo_loc_ghi_len_url_va_xoa_loc", async () => {
    await open();
    await select("kho-nam", "2025");
    expect(url()).toBe("?nam=2025");
    expect(list).toHaveBeenLastCalledWith({ nam: "2025" });
    expect(cards().map((c) => c.querySelector(".bank-source")!.textContent)).toEqual(["Đề chính thức · Vào 10 · Tỉnh mẫu B 2025 · Sở GD&ĐT Tỉnh mẫu B"]);
    await select("kho-dang", "bien_phap_tu_tu");
    expect(url()).toBe("?nam=2025&dang=bien_phap_tu_tu");
    expect(host.textContent).toContain("Không có đề nào khớp bộ lọc");
    const clear = [...host.querySelectorAll("button")].find((b) => b.textContent === "Xoá lọc")!;
    await act(async () => clear.click());
    await act(async () => {});
    expect(url()).toBe("");
    expect(cards()).toHaveLength(5);
  });

  it("tim_khong_dau_thanh_thao", async () => {
    // Scenario "Tìm không dấu".
    await open();
    const input = host.querySelector<HTMLInputElement>("#kho-tim")!;
    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(input, "thanh thao");
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    await act(async () => {
      await new Promise((r) => setTimeout(r, 350));
    });
    await act(async () => {});
    expect(url()).toBe("?q=thanh+thao");
    expect(list).toHaveBeenLastCalledWith({ q: "thanh thao" });
    expect(cards().map((c) => c.querySelector(".bank-source")!.textContent)).toContain("Đề chính thức · Vào 10 · Hà Nội 2026 · Sở GD&ĐT Hà Nội");
  });

  it("de_da_lam_tren_may_hien_diem", async () => {
    localStorage.setItem(
      "readclue.progress.v1",
      JSON.stringify({ version: 1, level: null, attempts: [], review: [], bankExams: [{ ma: "vao-10-tinh-mau-a-2026-chinh-thuc", diem: 2.5, tong: 4, ngay: "2026-12-20T00:00:00Z" }] }),
    );
    await open();
    const a = card("Tỉnh mẫu A");
    expect(a.textContent).toContain("Đã làm 2,5/4");
    expect(a.querySelector('a[href="/de-thi/kho-gia-a-2026"]')!.textContent).toBe("Làm lại đề");
  });
});
