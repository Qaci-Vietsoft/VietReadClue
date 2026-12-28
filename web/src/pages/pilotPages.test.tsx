// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api, type ParentReport as Report, type PreorderState } from "../api";
import { teacherSession } from "../store";
import { button, click, mountAt, type } from "../testing";
import { addDays, ParentReport } from "./ParentReport";
import { metricText } from "./PilotStats";
import { Policy } from "./Policy";
import { Preorder } from "./Preorder";

let page: Awaited<ReturnType<typeof mountAt>> | null = null;
beforeEach(() => { localStorage.clear(); teacherSession.set("tk"); window.scrollTo = vi.fn() as unknown as typeof window.scrollTo; });
afterEach(() => { page?.unmount(); page = null; vi.restoreAllMocks(); });

const content = { diem: "Lần đầu 2,5/4, sau khi sửa 3/4.", ky_nang: "Chưa đủ dữ liệu.", viec: "Làm bài Mùa thu.", tong_cau: 7, text: "Báo cáo tuần của Mèo", next_passage_id: "p1" };
const report = (over: Partial<Report> = {}): Report => ({
  nickname: "Mèo", class_name: "9A", week: "2026-12-21", demo: false, draft: content, options: [{ id: "p1", title: "Mùa thu", da_giao: true }], pending_items: 0, can_review: true,
  has_new_data: false, versions: [], channel: "zalo", send_block_reason: null, offer_code: null, send_failed: false, ...over,
});
const openReport = async (r: Report) => {
  vi.spyOn(api, "parentReport").mockResolvedValue(r);
  return (page = await mountAt("/giao-vien/bao-cao/c1/m1", "/giao-vien/bao-cao/:lop/:hs", <ParentReport />));
};

describe("báo cáo phụ huynh", () => {
  it("còn ý chưa kiểm thì khoá nút chốt và nói số ý", async () => {
    const { el, text } = await openReport(report({ pending_items: 3, can_review: false }));
    expect(text()).toContain("Còn 3 ý");
    expect(button(el, "chốt báo cáo").disabled).toBe(true);
    expect(text()).toContain("Lần đầu 2,5/4");
  });

  it("đã chốt thì có nút chép và ghi đã gửi qua kênh gia đình chọn; không có lời mời mua", async () => {
    const sent = vi.spyOn(api, "reportSent").mockResolvedValue({});
    const { el, text } = await openReport(report({ versions: [{ id: "r1", version: 1, content, reviewed_at: "2026-12-27T00:00:00Z", sent_channel: null, sent_at: null }] }));
    button(el, "Chép nội dung");
    await click(button(el, "Đã gửi qua Zalo"));
    expect(sent).toHaveBeenCalledWith("tk", "c1", "r1", false);
    expect(text()).not.toMatch(/mua|thanh toán|đăng ký/i);
  });

  it("gia đình không nhận báo cáo thì nêu lý do thay cho nút gửi", async () => {
    const { el, text } = await openReport(report({ channel: null, send_block_reason: "Phụ huynh chọn không nhận báo cáo.", versions: [{ id: "r1", version: 1, content, reviewed_at: "2026-12-27T00:00:00Z", sent_channel: null, sent_at: null }] }));
    expect(text()).toContain("Phụ huynh chọn không nhận báo cáo.");
    expect(() => button(el, "Đã gửi qua")).toThrow();
  });

  it("chuyển tuần qua năm mới đúng ngày", () => expect([addDays("2026-12-28", 7), addDays("2027-01-04", -7)]).toEqual(["2027-01-04", "2026-12-28"]));
});

describe("trang chính sách", () => {
  it("chưa duyệt thì ghi là bản nháp; gửi yêu cầu xoá", async () => {
    vi.spyOn(api, "policy").mockResolvedValue({ version: null, approved_on: null });
    const ask = vi.spyOn(api, "requestDeletion").mockResolvedValue({});
    const { el, text } = (page = await mountAt("/chinh-sach", "/chinh-sach", <Policy />));
    expect(text()).toContain("Bản nháp, chưa có hiệu lực");
    for (const h of ["ReadClue lưu những gì", "Ai xem được", "Lưu trong bao lâu", "Quyền của gia đình"]) expect(text()).toContain(h);
    await type(el.querySelector<HTMLInputElement>("#xoa-ma")!, "k7m2qp");
    await type(el.querySelector<HTMLInputElement>("#xoa-ten")!, " Mèo ");
    await click(button(el, "Gửi yêu cầu"));
    expect(ask).toHaveBeenCalledWith("K7M2QP", "Mèo");
    expect(text()).toContain("Nếu biệt danh này có trong lớp");
  });
});

describe("trang hỏi giá", () => {
  it("nói rõ chưa thu tiền, chấp nhận rồi mới mời giữ chỗ", async () => {
    const s = (response: PreorderState["response"], preordered = false): PreorderState => ({ gia: 79000, response, preordered });
    vi.spyOn(api, "preorder").mockResolvedValue(s(null));
    const answer = vi.spyOn(api, "answerPreorder").mockResolvedValueOnce(s("chap_nhan")).mockResolvedValueOnce(s("chap_nhan", true));
    const { el, text } = (page = await mountAt("/dat-truoc/abc", "/dat-truoc/:code", <Preorder />));
    expect(text()).toContain("79.000 đồng");
    expect(text()).toContain("Chưa thu tiền");
    expect(() => button(el, "Giữ chỗ")).toThrow();
    await click(button(el, "Hợp, tôi sẽ trả"));
    await click(button(el, "Giữ chỗ trước"));
    expect(answer.mock.calls.map((c) => c[1])).toEqual(["chap_nhan", "dat_truoc"]);
    expect(text()).toContain("Đã giữ chỗ");
    expect(el.querySelector("input")).toBeNull();
  });
});

describe("số liệu lớp thử nghiệm", () => {
  it("luôn hiện tử và mẫu", () => {
    expect(metricText({ tu: 8, mau: 20, ty_le: 0.4, nguong: 0.4, thieu: 0 })).toBe("8/20 (40%) · ngưỡng 40% · thiếu dữ liệu 0");
    expect(metricText({ tu: 0, mau: 0, ty_le: null, nguong: null })).toBe("0/0, chưa có dữ liệu");
  });
});
