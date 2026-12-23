// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from "vitest";
import { api, type ExamDetail } from "../api";
import { clearAll } from "../exam";
import { FAKE_EXAM, fakeSubmit } from "../exam.fake";
import { Exam } from "./Exam";

// Test dùng đề giả (exam.fake.ts) thay cho API máy chủ chưa có (T31-1/T31-4).
(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t0 = new Date("2026-12-22T08:00:00Z");
const withMinutes = (m: number): ExamDetail => ({ ...FAKE_EXAM, mau: { ...FAKE_EXAM.mau, thoi_gian_phut: m } });

let mounted: { el: HTMLElement; unmount: () => void }[] = [];

async function mount() {
  const el = document.createElement("div");
  document.body.appendChild(el);
  const root = createRoot(el);
  await act(async () => {
    root.render(
      <MemoryRouter initialEntries={[`/de-thi/${FAKE_EXAM.id}`]} future={{ v7_startTransition: true, v7_relativeSplatPath: true }}>
        <Routes><Route path="/de-thi/:id" element={<Exam />} /></Routes>
      </MemoryRouter>,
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
    expect(text).toContain("Thang Đọc hiểu: 4 điểm");
    expect(text).toContain("Đề thật còn phần Viết, ReadClue chưa chấm phần này");
    expect(el.querySelector('[role="timer"]')).toBeNull(); // chưa bấm bắt đầu thì chưa đếm
    expect(button(el, "Bắt đầu")).toBeTruthy();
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
