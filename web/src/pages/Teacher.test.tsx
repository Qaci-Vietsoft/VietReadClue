// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api, type ClassMember, type Gradebook, type SubmissionDetail, type TeacherClass } from "../api";
import { teacherSession } from "../store";
import { button, click, mountAt, type } from "../testing";
import { Teacher } from "./Teacher";

const member = (id: string, over: Partial<ClassMember> = {}): ClassMember => ({ id, nickname: `Bạn ${id}`, joined_at: "2026-12-20T00:00:00Z", submission_count: 1, confirmed_at: null, consent_due_at: "2026-12-30T00:00:00Z", ...over });
const cls = (over: Partial<TeacherClass> = {}): TeacherClass => ({
  id: "c1", name: "9A", code: "K7M2QP", members: [member("1", { confirmed_at: "2026-12-21T00:00:00Z", form_kind: "giay", report_channel: "zalo" }), member("2")], assignments: [],
  dong_y: { bat_buoc: true, chinh_sach: "1.0", da_xac_nhan: 1, tong: 2, yeu_cau_xoa: [] }, pilot: null, ...over,
});
const sub = (id: string, reviewed: boolean) => ({ id, nickname: `Bạn ${id}`, title: "Mùa thu", score: 0.5, created_at: "2026-12-22T00:00:00Z", reviewed });
const book = (reviewed: string[] = []): Gradebook => ({
  assignment: null, members: [], submissions: ["s1", "s2"].map((id) => sub(id, reviewed.includes(id))),
  attention: { weakest: { cell: null, min_questions: 10, min_students: 3 }, unsubmitted: null, declining: { students: [], min_assignments: 3, min_drop: 0.15 } },
});
const detail = (id: string): SubmissionDetail => ({
  id: "p1", slug: "x", title: "Mùa thu", author: null, genre: "tho", grade: 9, level: 6, license: "original", source: null, sentences: [{ text: "Câu một.", para: 0 }],
  nickname: `Bạn ${id}`, score: 0.5, revised_score: null, reviewed_at: null, exam: null,
  answers: [{
    question_id: "q1", passage_id: "p1", kind: "short", skill: "thong_hieu", prompt: "Vì sao?", choice: null, text: "Em thay bien phap so sanh.", evidence: [], expected_evidence: [0], score: 0.5, evidence_ok: null, feedback: null, graded_by: "rule",
    y: [{ i: 0, y: "Nêu biện pháp", trong_so: 1, dat: true, trich: "biện pháp so sánh", cach_cham: "rule", teacher_dat: null }, { i: 1, y: "Nêu tác dụng", trong_so: 1, dat: false, trich: "", cach_cham: "rule", teacher_dat: null }],
    lan_sua: null,
  }],
});

let page: Awaited<ReturnType<typeof mountAt>> | null = null;
const open = async (search: string) => (page = await mountAt(`/giao-vien?lop=c1${search}`, "/giao-vien", <Teacher />));

beforeEach(() => {
  localStorage.clear();
  teacherSession.set("tk");
  window.scrollTo = vi.fn() as unknown as typeof window.scrollTo;
  vi.spyOn(api, "health").mockResolvedValue({ ok: true, model: false, auth: "google" });
  vi.spyOn(api, "authMe").mockResolvedValue({ id: "t", email: "x", display_name: "Cô Lan" });
  vi.spyOn(api, "teacherClass").mockResolvedValue(cls());
  vi.spyOn(api, "agreement").mockResolvedValue({ model: { checked: 0, edited: 0 }, rule: { checked: 20, edited: 3 }, checked: 20, total: 30, questions: [] });
  vi.spyOn(api, "submission").mockImplementation(async (_t, _c, id) => detail(id));
});
afterEach(() => {
  page?.unmount();
  page = null;
  vi.restoreAllMocks();
});

describe("giáo viên kiểm bài", () => {
  it("đổi một ý thì điểm cập nhật, đã kiểm thì mở bài chưa kiểm tiếp theo", async () => {
    const gradebook = vi.spyOn(api, "gradebook").mockResolvedValue(book());
    const review = vi.spyOn(api, "reviewItem").mockResolvedValue({ answer_score: 1, score: 1, revised_score: null });
    const done = vi.spyOn(api, "markReviewed").mockResolvedValue({ reviewed_at: "2026-12-28T00:00:00Z" });
    const { el, text } = await open("&phan=bai-lam");
    expect(text()).toContain("Chưa kiểm (2)");
    await click(button(el, "Kiểm bài Mùa thu của Bạn s1"));
    // Em gõ không dấu, cụm máy trích có dấu vẫn được gạch đúng chỗ.
    expect(el.querySelector("mark.quote")?.textContent).toBe("bien phap so sanh");
    const yes = el.querySelectorAll<HTMLInputElement>('.verdict:nth-child(2) input[type="radio"]')[0];
    await click(yes);
    expect(review).toHaveBeenCalledWith("tk", "c1", "s1", { question_id: "q1", attempt: 1, item_index: 1, dat: true });
    expect(text()).toContain("Điểm lần đầu 100%");
    expect(text()).toContain("Thầy cô đã sửa, máy chấm chưa đạt");
    gradebook.mockResolvedValue(book(["s1"]));
    await click(button(el, "Đã kiểm, bài tiếp theo"));
    expect(done).toHaveBeenCalledWith("tk", "c1", "s1");
    expect(text()).toContain("Bạn s2 · Mùa thu");
    expect(text()).toContain("Đây là bài cuối chưa kiểm");
  });

  it("cho biết thầy cô phải sửa bao nhiêu ý của máy", async () => {
    vi.spyOn(api, "gradebook").mockResolvedValue(book());
    expect((await open("")).text()).toContain("Phần chấm theo từ khoá phải sửa 3/20 ý (15%)");
  });
});

describe("danh sách bài làm và giao bài", () => {
  it("mở sẵn bài chưa kiểm, hiện 30 bài một lần", async () => {
    vi.spyOn(api, "gradebook").mockResolvedValue({ ...book(), submissions: Array.from({ length: 45 }, (_, i) => sub(`b${i}`, i < 5)) });
    const { el, text } = await open("&phan=bai-lam");
    const rows = () => el.querySelectorAll(".submission-row").length;
    expect(text()).toContain("Chưa kiểm (40)");
    expect(rows()).toBe(30);
    await click(button(el, "Xem thêm 10 bài"));
    expect(rows()).toBe(40);
    await click(button(el, "Tất cả (45)"));
    expect(rows()).toBe(30);
  });

  it("tìm bài không cần gõ dấu và lọc theo lớp", async () => {
    vi.spyOn(api, "gradebook").mockResolvedValue(book());
    const p = (id: string, title: string, grade: number) => ({ id, title, grade, slug: id, genre: "tho", level: 4, author: null }) as unknown as Awaited<ReturnType<typeof api.passages>>[number];
    vi.spyOn(api, "passages").mockResolvedValue([p("1", "Thu điếu", 8), p("2", "Qua Đèo Ngang", 9), ...[3, 4, 5, 6, 7].map((i) => p(String(i), `Bài ${i}`, 6))]);
    const { el } = await open("&phan=giao-bai");
    const names = () => [...el.querySelectorAll(".assign-list b")].map((x) => x.textContent);
    await type(el.querySelector<HTMLInputElement>("#tim-bai")!, "deo ngang");
    expect(names()).toEqual(["Qua Đèo Ngang"]);
    await type(el.querySelector<HTMLSelectElement>("#loc-lop")!, "6");
    await click(button(el, "Bỏ lọc"));
    expect(names()).toHaveLength(7);
  });
});

describe("phiếu đồng ý của phụ huynh", () => {
  beforeEach(() => { vi.spyOn(api, "gradebook").mockResolvedValue(book()); });

  it("đếm phiếu và bắt chọn kênh báo cáo trước khi xác nhận", async () => {
    const confirm = vi.spyOn(api, "confirmConsent").mockResolvedValue({});
    const { el, text } = await open("&phan=hoc-sinh");
    expect(text()).toContain("1/2 em đã có phiếu");
    expect(text()).toContain("Đang chờ phiếu");
    await click(button(el, "Xác nhận phiếu của Bạn 2"));
    await click(button(el, "Tôi đã có phiếu này"));
    expect(confirm).not.toHaveBeenCalled();
    expect(text()).toContain("Chọn cách gia đình ghi trong phiếu.");
    expect(document.activeElement?.id).toBe("k-2");
    await type(el.querySelector<HTMLSelectElement>("#k-2")!, "khong");
    await click(button(el, "Tôi đã có phiếu này"));
    expect(confirm).toHaveBeenCalledWith("tk", "c1", "2", { form_kind: "giay", report_channel: "khong" });
  });

  it("chính sách chưa duyệt thì không có nút xác nhận", async () => {
    vi.spyOn(api, "teacherClass").mockResolvedValue(cls({ dong_y: { bat_buoc: true, chinh_sach: null, da_xac_nhan: 0, tong: 2, yeu_cau_xoa: [] } }));
    const { el, text } = await open("&phan=hoc-sinh");
    expect(text()).toContain("chưa được duyệt");
    expect(() => button(el, "Xác nhận phiếu")).toThrow();
  });

  it("rút đồng ý thì hỏi lại và báo máy chủ đúng loại xoá", async () => {
    vi.spyOn(window, "confirm").mockReturnValueOnce(false).mockReturnValue(true);
    const del = vi.spyOn(api, "deleteMember").mockResolvedValue({ nickname: "Bạn 1", deleted_submissions: 1 });
    const { el } = await open("&phan=hoc-sinh");
    // Lối xoá không nằm sẵn trên dòng: thầy cô mở phần phiếu của em đó trước.
    expect(() => button(el, "Rút đồng ý và xoá")).toThrow();
    await click(button(el, "Phiếu của Bạn 1"));
    await click(button(el, "Rút đồng ý và xoá Bạn 1 khỏi lớp"));
    expect(del).not.toHaveBeenCalled();
    await click(button(el, "Rút đồng ý và xoá Bạn 1 khỏi lớp"));
    expect(del).toHaveBeenCalledWith("tk", "c1", "1", true);
  });
});
