// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api, type BankExam, type ExamSummary } from "../api";
import { saveStore, type ExamStore } from "../exam";
import { ExamBank } from "../pages/ExamBank";
import { defaultProfile, empty, save, type Goal, type Grade } from "../progress";
import { ProgressProvider } from "../store";
import { ExamInvite } from "./ExamInvite";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const de = (id: string, khoi: number, ky_thi: string): ExamSummary => ({
  id, slug: id, ten: `Đề ${id}`, khoi, ky_thi, loai: "ai_tao", nguon: null,
  mau: { code: "m", ten: "Mẫu", tinh: "Hà Nội", nam_thi: 2026, thoi_gian_phut: 40, tong: 5, so_cau: 7 },
});
const KHO = [de("v10", 9, "vao_10"), de("l6a", 6, "cuoi_ky"), de("l6b", 6, "cuoi_ky"), de("l7", 7, "cuoi_ky")];
/// Kho đề của máy chủ trả cả đề tự soạn, cùng mã với `/api/exams`.
const the = (e: ExamSummary): BankExam => ({
  ma: e.id, exam_id: e.id, ky_thi: e.ky_thi!, loai: "ai_tao", nam: 2026, dia_phuong: "Hà Nội", don_vi: null, nguon_url: null,
  dap_an_loai: "ai_soan_da_duyet", dap_an_nguon: null, van_ban: [{ ten: `Bài ${e.id}`, tac_gia: null, the_loai: "tho" }],
  so_cau: 7, tong_diem: 5, dang: [], co_the_lam: true, ly_do: null,
});
const done = (examId: string): ExamStore["history"][number] => ({ examId, ten: examId, thang: 5, at: "2026-12-28T00:00:00Z", lan: "dau", tong: 3, theoMuc: [], cau: [], timedOut: false });

let host: HTMLDivElement;
let root: Root;
async function open(node: React.ReactNode, grade: Grade | null, goal?: Goal) {
  if (grade) save({ ...empty(), profile: { ...defaultProfile(grade), goal: goal ?? defaultProfile(grade).goal, status: "done" } });
  await act(async () => {
    root.render(<ProgressProvider><MemoryRouter>{node}</MemoryRouter></ProgressProvider>);
  });
  await act(async () => {});
}
const link = () => host.querySelector(".exam-invite a")?.getAttribute("href") ?? null;

beforeEach(() => {
  localStorage.clear();
  saveStore({ inProgress: null, history: [] });
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
  vi.spyOn(api, "exams").mockResolvedValue(KHO);
  vi.spyOn(api, "examBank").mockResolvedValue({ de: KHO.map(the), bo_loc: { nam: [], dia_phuong: [], ky_thi: [], loai: [], the_loai: [], dang: [] } });
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.restoreAllMocks();
});

describe("mời làm đề ở trang chủ", () => {
  it("lớp nào mời đề lớp đó, lớp 7 ôn vào 10 thì mời đề vào 10", async () => {
    await open(<ExamInvite />, 6);
    expect(link()).toBe("/de-thi/l6a");
    expect(host.textContent).toContain("Đề l6a7 câu, 40 phút, 5 điểm");
    act(() => root.unmount());
    root = createRoot(host);
    await open(<ExamInvite />, 7, "on_thi_10");
    expect(link()).toBe("/de-thi/v10");
  });

  it("đề đã làm thì mời đề kế tiếp, làm hết thì thôi", async () => {
    saveStore({ inProgress: null, history: [done("l6a")] });
    await open(<ExamInvite />, 6);
    expect(link()).toBe("/de-thi/l6b");
    act(() => root.unmount());
    root = createRoot(host);
    saveStore({ inProgress: null, history: [done("l6a"), done("l6b")] });
    await open(<ExamInvite />, 6);
    expect(link()).toBeNull();
  });

  it("đang làm dở thì mời làm tiếp, kể cả đề khác lớp", async () => {
    saveStore({ inProgress: { examId: "v10", ten: "Đề v10", startedAt: new Date().toISOString(), minutes: 40, answers: {}, evidence: {} }, history: [] });
    await open(<ExamInvite />, 6);
    expect(link()).toBe("/de-thi/v10");
    expect(host.querySelector(".exam-invite a")!.textContent).toBe("Làm tiếp");
  });

  it("lớp chưa có đề, chưa có hồ sơ hoặc máy chủ lỗi: không hiện gì", async () => {
    await open(<ExamInvite />, 8);
    expect(host.textContent).toBe("");
    act(() => root.unmount());
    root = createRoot(host);
    vi.spyOn(api, "exams").mockRejectedValue(new Error("lỗi"));
    await open(<ExamInvite />, 6);
    expect(host.textContent).toBe("");
  });
});

describe("đề luyện trong Kho đề", () => {
  it("đề đúng lớp hiện sẵn, đề lớp khác gập lại, có nhãn AI, không còn câu 'dành cho lớp 9'", async () => {
    await open(<ExamBank />, 7);
    expect([...host.querySelectorAll(".mock-rows .course-title")].map((h) => h.textContent)).toEqual(["Đề l7", "Đề v10", "Đề l6a", "Đề l6b"]);
    expect(host.textContent).toContain("Bài đọc và câu hỏi do AI soạn, giáo viên đã duyệt.");
    expect([...host.querySelectorAll("details .mock-rows a")]).toHaveLength(3);
    expect(host.querySelectorAll(".bank-card")).toHaveLength(0);
    expect(host.textContent).not.toContain("Đây là đề dành cho lớp 9");
  });

  it("chưa có đề của lớp mình thì vẫn báo đề dành cho lớp 9", async () => {
    vi.spyOn(api, "exams").mockResolvedValue([]);
    await open(<ExamBank />, 6);
    expect(host.textContent).toContain("Đây là đề dành cho lớp 9");
    expect(host.textContent).toContain("Chưa có đề luyện ReadClue nào mở");
  });
});
