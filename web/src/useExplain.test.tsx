// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { beforeEach, expect, it, vi } from "vitest";
import { api, type GradedAnswer } from "./api";
import { lessonOf } from "./chuaBai";
import { useExplain } from "./useExplain";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
const base = { question_id: "q", kind: "short", skill: "nhan_biet", score: 0.2, correct: false, trang_thai: "bo_sua", expected_evidence: [0], giai: 1, loi_co: [{ loi: "Mở.", cau: null }, { loi: "Lời một.", cau: 0 }] } as unknown as GradedAnswer;
let view: ReturnType<ReturnType<typeof useExplain>>;
function Probe({ r }: { r: GradedAnswer }) { view = useExplain("ma")(r); return null; }
const mount = async (r: GradedAnswer) => { const root = createRoot(document.createElement("div")); await act(async () => root.render(<Probe r={r} />)); return root; };
const lesson = () => lessonOf({ ...view, sentences: [{ text: "Câu.", para: 0 }], isPoem: false, prompt: "" });
beforeEach(() => vi.restoreAllMocks());

it("bấm Chưa hiểu thì đổi lời, tiếng xin đúng lời mới; hết thì nghe lại từng cách", async () => {
  const ask = vi.spyOn(api, "explainAgain").mockResolvedValueOnce({ het: false, giai: 2, loi_co: [{ loi: "Khác.", cau: null }, { loi: "Lời hai.", cau: 0 }] }).mockResolvedValueOnce({ het: true });
  const read = vi.spyOn(api, "readSolution").mockResolvedValue(new Response());
  await mount(base);
  const before = lesson().id;
  await act(async () => view.explain!.again());
  expect(ask).toHaveBeenLastCalledWith("q", "ma", [1], undefined);
  expect(lesson().id).not.toBe(before);
  expect(lesson().steps.map((s) => s.say)).toEqual(["Khác.", "Lời hai."]);
  expect(view.explain!.loi).toEqual(["Lời hai."]);
  await lesson().read!(1, "Lời hai.", "bac-nu");
  expect(read.mock.lastCall?.at(-1)).toEqual({ giai: 2, lan: 1 });
  await act(async () => view.explain!.again());
  expect(ask).toHaveBeenLastCalledWith("q", "ma", [1, 2], undefined);
  // Hết cách mới thì vẫn nghe lại được từng cách, tiếng xin đúng cách ấy.
  expect([view.explain!.het, view.explain!.so, lesson().chuaHieu!.het]).toEqual([true, 2, true]);
  await act(async () => lesson().chuaHieu!.again());
  expect([view.explain!.dang, view.r.giai, view.lan]).toEqual([0, 1, 0]);
  await lesson().read!(1, "Lời một.", "bac-nu");
  expect(read.mock.lastCall?.at(-1)).toEqual({ giai: 1, lan: 0 });
  await act(async () => view.explain!.replay(1));
  expect(lesson().steps.map((s) => s.say)).toEqual(["Khác.", "Lời hai."]);
  expect(ask).toHaveBeenCalledTimes(2);
});

it("câu đúng không có nút Chưa hiểu; mất mạng thì giữ lời cũ và cho bấm lại", async () => {
  await mount({ ...base, trang_thai: "da_sua", score: 1 });
  expect(view.explain).toBeUndefined();
  vi.spyOn(api, "explainAgain").mockRejectedValue(new Error("Mất mạng"));
  await mount(base);
  await act(async () => view.explain!.again());
  expect([view.explain!.error, view.explain!.busy, view.r.giai]).toEqual(["Mất mạng", false, 1]);
});
