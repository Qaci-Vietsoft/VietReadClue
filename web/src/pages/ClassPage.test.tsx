// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api, ApiError, type StudentAssignment, type StudentHome } from "../api";
import { memberCard } from "../store";
import { mountAt } from "../testing";
import { ClassPage } from "./ClassPage";

const a = (over: Partial<StudentAssignment> = {}): StudentAssignment => ({ id: "a1", passage_id: "p1", title: "Mùa thu", genre: "tho", level: 6, due_at: null, best_score: null, exam_id: null, thang: null, ...over });
const home = (over: Partial<StudentHome> = {}): StudentHome => ({ nickname: "Mèo", class_name: "9A", assignments: [a()], cho_xac_nhan: false, han_xac_nhan: null, pilot: null, ...over });
let page: Awaited<ReturnType<typeof mountAt>> | null = null;
const open = async (path = "/lop") => (page = await mountAt(path, path.startsWith("/vao-lop") ? "/vao-lop/:code" : "/lop", <ClassPage />));

beforeEach(() => localStorage.clear());
afterEach(() => { page?.unmount(); page = null; vi.restoreAllMocks(); });

describe("trang lớp của học sinh", () => {
  it("bài giao là đề thì mở đúng đề và hiện điểm theo thang", async () => {
    memberCard.set({ token: "m", className: "9A", nickname: "Mèo" });
    vi.spyOn(api, "me").mockResolvedValue(home({ assignments: [a({ id: "a2", exam_id: "e1", thang: 4, best_score: 0.625 }), a()] }));
    const { el, text } = await open();
    expect([...el.querySelectorAll("a")].map((x) => x.getAttribute("href"))).toEqual(expect.arrayContaining(["/de-thi/e1?bai-giao=a2", "/luyen/p1?bai-giao=a1"]));
    expect(text()).toContain("2,5/4 điểm");
    expect(memberCard.get()?.pilot).toBe(false);
  });

  it("em chờ phiếu thấy lời báo và hạn", async () => {
    memberCard.set({ token: "m", className: "9A", nickname: "Mèo" });
    vi.spyOn(api, "me").mockResolvedValue(home({ cho_xac_nhan: true, han_xac_nhan: "2027-01-04T05:00:00Z" }));
    const { text } = await open();
    expect(text()).toContain("Đang chờ thầy cô xác nhận phiếu của bố mẹ");
    expect(text()).toContain("4/1");
  });

  it("nhóm tự chọn thấy lối vào việc hôm nay, đề cuối ghi ngày mở", async () => {
    memberCard.set({ token: "m", className: "9A", nickname: "Mèo" });
    const exam = (id: string, dang_mo: boolean) => ({ assignment: a({ id, exam_id: id, thang: 4 }), mo_ngay: dang_mo ? "2027-01-01" : "2027-01-14", dang_mo });
    vi.spyOn(api, "me").mockResolvedValue(home({ assignments: [], pilot: { nhom: "tu_chon", de_truoc: exam("e1", true), de_sau: exam("e2", false) } }));
    const { el, text } = await open();
    expect(text()).toContain("Em tự chọn bài để luyện");
    expect(text()).toContain("Mở từ ngày 14/1");
    expect(el.querySelector('a[href="/de-thi/e2?bai-giao=e2"]')).toBeNull();
    expect(memberCard.get()?.pilot).toBe(true);
  });

  it("bị xoá khỏi lớp thì bỏ thẻ lớp, giữ tiến độ tự luyện", async () => {
    localStorage.setItem("readclue.progress.v1", '{"version":1,"level":4,"attempts":[],"review":[]}');
    memberCard.set({ token: "m", className: "9A", nickname: "Mèo" });
    vi.spyOn(api, "me").mockRejectedValue(new ApiError(401, "Không đúng"));
    const { text } = await open();
    expect(text()).toContain("Em không còn trong lớp này");
    expect(memberCard.get()).toBeNull();
    expect(localStorage.getItem("readclue.progress.v1")).toContain('"level":4');
  });

  it("mở bằng liên kết thì điền sẵn mã và hiện tên lớp; mã cũ thì báo", async () => {
    vi.spyOn(api, "lookupClass").mockResolvedValueOnce({ name: "9A" }).mockRejectedValueOnce(new ApiError(404, "Không tìm thấy lớp."));
    const { el, text } = await open("/vao-lop/k7m2qp");
    expect(text()).toContain("Vào lớp 9A");
    expect(el.querySelector<HTMLInputElement>("#code")!.value).toBe("K7M2QP");
    page!.unmount();
    expect((await open("/vao-lop/CU1234")).text()).toContain("Không tìm thấy lớp.");
  });
});
