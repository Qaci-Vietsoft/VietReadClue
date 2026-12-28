// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { api } from "../api";
import { teacherSession } from "../store";
import { button, click, mountAt, type } from "../testing";
import { Import } from "./Import";

let page: Awaited<ReturnType<typeof mountAt>> | null = null;
beforeEach(() => {
  localStorage.clear();
  teacherSession.set("tk");
  vi.spyOn(api, "authMe").mockResolvedValue({ id: "t", email: "x", display_name: "Cô Lan" });
});
afterEach(() => { page?.unmount(); page = null; vi.restoreAllMocks(); });

it("bấm lưu khi còn thiếu thì ghi lỗi dưới từng ô và đưa con trỏ tới ô đầu tiên", async () => {
  const send = vi.spyOn(api, "importPassage").mockResolvedValue({ passage_id: "p9", drafted: 5, draft_error: null });
  const { el, text } = (page = await mountAt("/giao-vien/nhap", "/giao-vien/nhap", <Import />));
  await click(button(el, "Lưu và soạn câu hỏi"));
  expect(send).not.toHaveBeenCalled();
  expect(document.activeElement?.id).toBe("body");
  for (const t of ["Dán văn bản hoặc chọn tệp PDF.", "Ghi tên văn bản.", "Chọn thể loại.", "Chọn lớp.", "xác nhận được dùng văn bản"]) expect(text()).toContain(t);
  await type(el.querySelector<HTMLTextAreaElement>("#body")!, "Con đường làng chạy dài giữa hai hàng tre xanh mát. Sáng nào tôi cũng đi học.");
  await type(el.querySelector<HTMLInputElement>("#title")!, "Con đường");
  await type(el.querySelector<HTMLSelectElement>("#genre")!, "truyen");
  await type(el.querySelector<HTMLSelectElement>("#grade")!, "7");
  expect(text()).not.toContain("Ghi tên văn bản.");
  await click(el.querySelector<HTMLInputElement>("#rights")!);
  await click(button(el, "Lưu và soạn câu hỏi"));
  expect(send.mock.calls[0][1]).toMatchObject({ title: "Con đường", genre: "truyen", grade: 7, confirm_rights: true });
  expect(text()).toContain("trang khác");
});
