// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from "vitest";
import { api, type ExamDetail, type GradedAnswer } from "../api";
import { clearAll, emptyStore, loadStore, recordResult, startExam } from "../exam";
import { FAKE_EXAM, fakeExam, fakeSubmit } from "../exam.fake";
import { ProgressProvider } from "../store";
import { Exam } from "./Exam";

// Test dùng đề giả (exam.fake.ts) thay cho API máy chủ chưa có (T31-1/T31-4).
(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t0 = new Date("2026-12-22T08:00:00Z");
const withMinutes = (m: number): ExamDetail => ({ ...FAKE_EXAM, mau: { ...FAKE_EXAM.mau, thoi_gian_phut: m } });

let mounted: { el: HTMLElement; unmount: () => void }[] = [];

async function mount(id = FAKE_EXAM.id) {
  const el = document.createElement("div");
  document.body.appendChild(el);
  const root = createRoot(el);
  await act(async () => {
    root.render(
      <ProgressProvider>
        <MemoryRouter initialEntries={[`/de-thi/${id}`]}>
          <Routes><Route path="/de-thi/:id" element={<Exam />} /></Routes>
        </MemoryRouter>
      </ProgressProvider>,
    );
  });
  await act(async () => {}); // chờ tải đề
  const m = { el, unmount: () => act(() => { root.unmount(); el.remove(); }) };
  mounted.push(m);
  return m;
}

/** Tải lại trang: bỏ cây React cũ, dựng lại từ đầu, chỉ còn dữ liệu trên máy. */
async function reloadPage(m: { unmount: () => void }) {
  m.unmount();
  mounted = mounted.filter((x) => x !== m);
  return mount();
}

const button = (el: HTMLElement, text: string) => {
  const b = [...el.querySelectorAll("button")].find((x) => x.textContent?.includes(text));
  if (!b) throw new Error(`không thấy nút "${text}"`);
  return b;
};
const answerBox = (el: HTMLElement, so: number) => el.querySelector<HTMLTextAreaElement>(`textarea[aria-label="Câu trả lời câu ${so}"]`)!;
const clock = (el: HTMLElement) => el.querySelector('[role="timer"]')!.textContent;
const live = (el: HTMLElement) => el.querySelector('[aria-live="polite"][role="status"]')!.textContent ?? "";

async function click(b: HTMLElement) {
  await act(async () => b.click());
}
async function type(t: HTMLTextAreaElement, value: string) {
  const setter = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value")!.set!;
  await act(async () => {
    setter.call(t, value);
    t.dispatchEvent(new Event("input", { bubbles: true }));
  });
}
async function wait(seconds: number) {
  await act(async () => {
    await vi.advanceTimersByTimeAsync(seconds * 1000);
  });
}

let submit: MockInstance<typeof api.submitExam>;

function useExam(minutes: number) {
  vi.spyOn(api, "exam").mockResolvedValue(withMinutes(minutes));
}

beforeEach(() => {
  vi.useFakeTimers({ now: t0, toFake: ["setTimeout", "clearTimeout", "setInterval", "clearInterval", "Date"] });
  localStorage.clear();
  sessionStorage.clear();
  clearAll();
  window.scrollTo = vi.fn() as unknown as typeof window.scrollTo;
  submit = vi.spyOn(api, "submitExam").mockImplementation((id, body) => fakeSubmit(id, body));
});

afterEach(() => {
  mounted.forEach((m) => m.unmount());
  mounted = [];
  vi.restoreAllMocks();
  vi.useRealTimers();
});

describe("trang làm đề", () => {
  it("gioi_thieu_ghi_ten_mau_thoi_gian_thang_va_phan_viet", async () => {
    useExam(40);
    const { el } = await mount();
    const text = el.textContent!;
    expect(text).toContain("Hà Nội · tuyển sinh 10 năm 2026");
    expect(text).toContain("40 phút");
    expect(text).toContain("Đọc hiểu (4 điểm)");
    expect(text).toContain("Đề thật còn phần Viết, ReadClue chưa chấm phần này");
    expect(el.querySelector('[role="timer"]')).toBeNull(); // chưa bấm bắt đầu thì chưa đếm
    expect(button(el, "Bắt đầu")).toBeTruthy();
    // Đề thi thử tự soạn: luôn có giờ, không có khối nguồn hay link đề gốc.
    expect(text).not.toContain("Không tính giờ");
    expect(text).not.toContain("Xem đề gốc");
  });

  it("TC_073_1_het_gio_tu_nop_cau_da_go", async () => {
    useExam(2);
    const { el } = await mount();
    await click(button(el, "Bắt đầu"));
    expect(clock(el)).toContain("02:00");
    await type(answerBox(el, 1), "Ngôi thứ nhất, người cháu kể");
    await wait(119);
    expect(submit).not.toHaveBeenCalled();
    await wait(1);
    expect(submit).toHaveBeenCalledTimes(1);
    const [, body] = submit.mock.calls[0];
    expect(body.timed_out).toBe(true);
    expect(body.elapsed_seconds).toBe(120);
    expect(body.answers.find((a) => a.question_id === "gia-q1")?.text).toBe("Ngôi thứ nhất, người cháu kể");
    expect(el.textContent).toContain("Đã nộp bài");
    expect(el.textContent).toContain("Nộp do hết giờ");
    expect(el.textContent).toMatch(/Điểm lần đầu: 0,25\/4/); // câu đã gõ được chấm (chấm giả: nửa số điểm)
    expect(localStorage.getItem("readclue.exam.v1")).toContain('"inProgress":null');
  });

  it("TC_073_2_con_5_phut_thi_nhac", async () => {
    useExam(6);
    const { el } = await mount();
    await click(button(el, "Bắt đầu"));
    expect(live(el)).not.toContain("Còn 5 phút");
    await wait(59);
    expect(live(el)).not.toContain("Còn 5 phút");
    await wait(1);
    expect(live(el)).toContain("Còn 5 phút");
    expect(clock(el)).toContain("05:00");
  });

  it("de_2_phut_khong_nhac_5_phut", async () => {
    useExam(2);
    const { el } = await mount();
    await click(button(el, "Bắt đầu"));
    await wait(30);
    expect(live(el)).not.toContain("Còn 5 phút");
  });

  it("TC_073_3_tai_lai_trang_giu_chu_va_thoi_gian", async () => {
    useExam(40);
    const first = await mount();
    await click(button(first.el, "Bắt đầu"));
    await type(answerBox(first.el, 3), "Bà là người chăm chỉ, kiên nh");
    await wait(12 * 60);
    expect(clock(first.el)).toContain("28:00");

    const { el } = await reloadPage(first);
    expect(answerBox(el, 3).value).toBe("Bà là người chăm chỉ, kiên nh");
    expect(clock(el)).toContain("28:00"); // không chạy lại từ 40:00
    await wait(1);
    expect(clock(el)).toContain("27:59");
    // Máy chỉ lưu mốc bắt đầu, không lưu số giây còn lại.
    const saved = JSON.parse(localStorage.getItem("readclue.exam.v1")!);
    expect(saved.inProgress.startedAt).toBe(t0.toISOString());
    expect(JSON.stringify(saved)).not.toMatch(/remaining|secondsLeft/);
  });

  it("mo_lai_sau_khi_het_gio_thi_tu_nop", async () => {
    useExam(40);
    const first = await mount();
    await click(button(first.el, "Bắt đầu"));
    await type(answerBox(first.el, 2), "Hạn hán kéo dài");
    first.unmount();
    mounted = [];
    await act(async () => {
      vi.setSystemTime(new Date(t0.getTime() + 45 * 60_000));
    });
    const { el } = await mount();
    await act(async () => {});
    expect(submit).toHaveBeenCalledTimes(1);
    const [, body] = submit.mock.calls[0];
    expect(body).toMatchObject({ timed_out: true, elapsed_seconds: 2400 });
    expect(el.textContent).toContain("Nộp do hết giờ");
  });

  it("TC_073_4_khong_co_goi_y_khi_lam_de", async () => {
    useExam(40);
    const { el } = await mount();
    await click(button(el, "Bắt đầu"));
    const controls = [...el.querySelectorAll("button, a")].map((x) => x.textContent ?? "");
    expect(controls.length).toBeGreaterThan(0);
    for (const c of controls) expect(c).not.toMatch(/gợi ý|đáp án|giải thích/i);
    expect(el.querySelector(".feedback")).toBeNull();
  });

  it("nop_som_khi_con_cau_trong_thi_hoi_xac_nhan", async () => {
    useExam(40);
    const { el } = await mount();
    await click(button(el, "Bắt đầu"));
    await type(answerBox(el, 1), "Ngôi thứ nhất");
    const confirm = vi.spyOn(window, "confirm").mockReturnValueOnce(false).mockReturnValueOnce(true);
    await click(button(el, "Nộp bài"));
    expect(confirm).toHaveBeenLastCalledWith("Còn 4 câu chưa làm. Em vẫn nộp bài?");
    expect(submit).not.toHaveBeenCalled();
    await click(button(el, "Nộp bài"));
    expect(submit).toHaveBeenCalledTimes(1);
    expect(submit.mock.calls[0][1].timed_out).toBe(false);
    expect(el.textContent).toContain("Đã nộp bài");
    expect(el.textContent).not.toContain("Nộp do hết giờ");
    expect(el.textContent).toContain("Điểm ước tính trên bài đã làm, không dự báo điểm thi thật.");
    expect(el.textContent).toContain("Nhận biết0,25/1");
  });

  it("nop_loi_thi_giu_bai_va_cho_nop_lai", async () => {
    useExam(40);
    submit.mockRejectedValueOnce(new Error("Không kết nối được máy chủ."));
    const { el } = await mount();
    await click(button(el, "Bắt đầu"));
    for (const so of [1, 2, 3, 4, 5]) await type(answerBox(el, so), `Câu ${so}`);
    await click(button(el, "Nộp bài"));
    expect(el.querySelector('[role="alert"]')?.textContent).toContain("Bài của em vẫn còn trên máy");
    expect(answerBox(el, 4).value).toBe("Câu 4");
    await click(button(el, "Nộp lại"));
    expect(el.textContent).toContain("Đã nộp bài");
  });
});

// Đề thật trong kho đề (add-exam-bank, spec practice/exam-bank-practice). Dữ liệu giả: examBank.fake.ts.
describe("làm đề thật trong kho đề", () => {
  const A = "kho-gia-a-2026"; // Tỉnh mẫu A 2026, đáp án tham khảo
  const B = "kho-gia-b-2025"; // Tỉnh mẫu B 2025, hướng dẫn chấm chính thức

  beforeEach(() => {
    vi.spyOn(api, "exam").mockImplementation((id) => fakeExam(id));
  });

  const guide = (el: HTMLElement) => el.querySelector<HTMLElement>(".exam-guide");
  const pickUntimed = (el: HTMLElement) => click(el.querySelector<HTMLInputElement>('input[name="che-do"][value="khong_gio"]')!);

  async function answerAll(el: HTMLElement, text = "Một câu trả lời đủ dài để chấm giả cho đủ các ý của câu.") {
    for (const so of [1, 2, 3, 4, 5]) await type(answerBox(el, so), text);
  }

  it("trang_de_co_khoi_nguon_nhan_dap_an_va_link_de_goc", async () => {
    const { el } = await mount(A);
    const text = el.textContent!;
    expect(text).toContain("Đề chính thức · Vào 10 · Tỉnh mẫu A 2026 · Sở GD&ĐT Tỉnh mẫu A");
    expect(text).toContain("Đáp án tham khảo · Trang tổng hợp đề (giả)");
    const link = [...el.querySelectorAll("a")].find((a) => a.textContent?.includes("Xem đề gốc"))!;
    expect(link.getAttribute("href")).toBe("https://example.com/de-gia/a-2026");
    expect(link.getAttribute("target")).toBe("_blank");
    expect(link.getAttribute("rel")).toContain("noopener");
    expect(text).toContain("Có giờ");
    expect(text).toContain("Không tính giờ");
  });

  it("lam_khong_gio_khong_co_dong_ho_va_diem_theo_thang_de", async () => {
    const { el } = await mount(A);
    await pickUntimed(el);
    await click(button(el, "Bắt đầu"));
    expect(el.querySelector('[role="timer"]')).toBeNull();
    expect(el.querySelector(".exam-bar")!.textContent).toContain("Không tính giờ");
    expect(JSON.parse(localStorage.getItem("readclue.exam.v1")!).inProgress.untimed).toBe(true);
    // Quá thời gian của mẫu (30 phút) vẫn không tự nộp, không nhắc.
    await wait(45 * 60);
    expect(submit).not.toHaveBeenCalled();
    expect(live(el)).not.toContain("Còn 5 phút");
    await answerAll(el);
    await click(button(el, "Nộp bài"));
    expect(submit).toHaveBeenCalledTimes(1);
    expect(submit.mock.calls[0][1].timed_out).toBe(false);
    expect(el.textContent).toMatch(/Điểm lần đầu: 4\/4/); // thang của đề
    expect(el.textContent).not.toContain("Nộp do hết giờ");
  });

  it("co_gio_thi_dong_ho_theo_mau_cua_de", async () => {
    const { el } = await mount(A);
    await click(button(el, "Bắt đầu"));
    expect(clock(el)).toContain("30:00");
  });

  it("dap_an_tham_khao_phan_chua_ghi_nguon_khong_ghi_chinh_thuc", async () => {
    const { el } = await mount(A);
    await click(button(el, "Bắt đầu"));
    await answerAll(el, "Ngắn");
    await click(button(el, "Nộp bài"));
    const g = guide(el)!;
    expect(g).toBeTruthy();
    expect(g.querySelector(".guide-label")!.textContent).toBe("Đáp án tham khảo (nguồn: Trang tổng hợp đề (giả))");
    expect(g.textContent).not.toMatch(/chính thức/i);
    expect(g.textContent).toContain("Thể thơ lục bát");
    expect(g.querySelectorAll(".guide-q")).toHaveLength(5);
    // Trang chữa vẫn có link đề gốc.
    expect([...el.querySelectorAll("a")].some((a) => a.textContent?.includes("Xem đề gốc"))).toBe(true);
  });

  it("huong_dan_cham_chinh_thuc_ghi_nhan_chinh_thuc", async () => {
    const { el } = await mount(B);
    await click(button(el, "Bắt đầu"));
    await answerAll(el);
    await click(button(el, "Nộp bài"));
    expect(guide(el)!.querySelector(".guide-label")!.textContent).toBe("Hướng dẫn chấm chính thức");
  });

  it("nop_xong_mo_duoc_man_co_chua_khong_co_luot_sua", async () => {
    submit.mockImplementation(async (id, body) => {
      const r = await fakeSubmit(id, body);
      return {
        ...r, lan_lam: "ma", cau: r.cau.map((c) => ({
          ...c, ket_qua: {
            question_id: c.question_id, kind: "short", skill: c.muc, score: 0, correct: false, feedback: [], evidence_ok: null, evidence: [], highlights: [], expected_evidence: [0], explanation: null, correct_index: null,
            graded_by: "rule", trang_thai: "bo_sua", dap_an: ["Thể thơ lục bát"], giai: 0, loi_co: [{ loi: "Cô chữa câu này nhé.", cau: null }, { loi: "Câu trả lời cần nêu: Thể thơ lục bát.", cau: null }],
          } as GradedAnswer,
        })),
      };
    });
    const { el } = await mount(A);
    await click(button(el, "Bắt đầu"));
    await answerAll(el, "Ngắn");
    await click(button(el, "Nộp bài"));
    expect(guide(el)).toBeTruthy(); // hướng dẫn chấm vẫn hiện như trước
    await click(button(el, "Nghe cô chữa từng câu"));
    expect(el.textContent).toContain("bấm vào từng câu để nghe chữa");
    expect(el.textContent).toContain("Thể thơ lục bát");
    expect([...el.querySelectorAll("button")].some((b) => /Nộp lại|Bỏ sửa|gợi ý/i.test(b.textContent!))).toBe(false);
    await click(button(el, "Kết quả"));
    expect(guide(el)).toBeTruthy();
  });

  it("tu_luyen_ghi_lich_su_tren_may_khong_gui_ma_hoc_sinh", async () => {
    const { el } = await mount(A);
    await click(button(el, "Bắt đầu"));
    await answerAll(el, "Ngắn");
    await click(button(el, "Nộp bài"));
    // Không ở trong lớp: không kèm mã học sinh, máy chủ không ghi bài làm.
    expect(submit.mock.calls[0][2]?.memberToken).toBeUndefined();
    const p = JSON.parse(localStorage.getItem("readclue.progress.v1")!);
    expect(p.bankExams).toEqual([{ ma: "vao-10-tinh-mau-a-2026-chinh-thuc", diem: 2.75, tong: 4, ngay: t0.toISOString() }]); // chấm giả: câu ngắn được nửa số ý
    expect(p.bankQuestions).toHaveLength(5);
    expect(p.bankQuestions[2]).toEqual({
      id: "kho-gia-a-2026-q3", dang: "bien_phap_tu_tu", diem: 0.75, toi_da: 1, ngay: t0.toISOString(), ma_de: "vao-10-tinh-mau-a-2026-chinh-thuc",
    });
  });
});

describe("chữa đề thi thử", () => {
  const graded = (id: string, score: number): GradedAnswer => ({
    question_id: id, kind: "short", skill: "thong_hieu", score, correct: score >= 0.6, feedback: [], evidence_ok: null, evidence: [], highlights: [], expected_evidence: [], explanation: null, correct_index: null, graded_by: "rule",
    cham_y: { y: [{ i: 0, goi_y: "Em đọc lại khổ hai.", dat: false, trich: "" }], diem: score, nhan_xet: "", goi_y: "", cach_cham: "rule", du_phong: null }, trang_thai: score >= 1 ? "chot" : "cho_sua",
  });

  it("sửa một câu thì điểm sau sửa hiện cạnh, điểm lần đầu đứng yên, tải lại trang vẫn chữa tiếp", async () => {
    useExam(20);
    submit.mockImplementation(async (id, body) => {
      const r = await fakeSubmit(id, body);
      return { ...r, lan_lam: "ma1", cau: r.cau.map((c) => ({ ...c, cham_y: graded(c.question_id, 0.5).cham_y, ket_qua: graded(c.question_id, 0.5) })) };
    });
    const q = FAKE_EXAM.cau.find((c) => c.kind === "short")!;
    const revise = vi.spyOn(api, "reviseExam").mockImplementation(async () => ({
      results: [{ question_id: q.question_id, lan_dau: { score: 0.5, correct: false }, lan_sua: graded(q.question_id, 1) }],
      score_lan_dau: 0, score_sau_sua: 0, lan_lam: "ma2", thang: 4, tong_lan_dau: 1, tong_sau_sua: 3, cau: [{ so: q.so, diem_sau_sua: 1 }],
    }));
    let m = await mount();
    await click(button(m.el, "Bắt đầu"));
    await type(answerBox(m.el, q.so), "bài lần đầu");
    vi.spyOn(window, "confirm").mockReturnValue(true);
    await click(button(m.el, "Nộp bài"));
    expect(m.el.textContent).toContain("Em đọc lại khổ hai.");
    const first = loadStore().history[0].tong;
    await click(button(m.el, "Chữa bài"));
    m = await reloadPage(m);
    expect(m.el.querySelector("h1")?.textContent).toBe("Chữa bài");
    await type(answerBox(m.el, q.so), "bài đã sửa");
    const card = answerBox(m.el, q.so).closest("section")!;
    await click(button(card as HTMLElement, "Nộp lại câu này"));
    expect(revise.mock.calls[0][1]).toBe("ma1");
    expect(m.el.textContent).toContain("sau khi sửa 3/");
    const saved = loadStore().history[0];
    expect([saved.tong, saved.tongSauSua]).toEqual([first, 3]);
  });

  it("đề lớp đã nộp một lần: máy chủ báo làm lại thì ghi là làm lại", () => {
    const s = startExam(emptyStore(), { id: "x", ten: "X", minutes: 20 }, t0, "a1");
    const r = { lan: "lam_lai" as const, tong: 2, thang: 4, theo_muc: [], cau: [], submission_id: null };
    expect(recordResult(s, { ...FAKE_EXAM, id: "x" }, r, false).history[0].lan).toBe("lam_lai");
  });
});
