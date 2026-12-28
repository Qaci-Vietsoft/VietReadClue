// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { api } from "./api";
import { reportPractice } from "./pilotEvent";
import { memberCard } from "./store";

beforeEach(() => localStorage.clear());
afterEach(() => vi.restoreAllMocks());

it("chỉ báo khi em ở lớp thử nghiệm; lỗi mạng không ảnh hưởng bài làm", async () => {
  const send = vi.spyOn(api, "pilotEvent").mockRejectedValue(new Error("mất mạng"));
  reportPractice();
  memberCard.set({ token: "m", className: "9A", nickname: "Mèo", pilot: false });
  reportPractice();
  expect(send).not.toHaveBeenCalled();
  memberCard.set({ token: "m", className: "9A", nickname: "Mèo", pilot: true });
  reportPractice();
  await Promise.resolve();
  expect(send.mock.calls).toEqual([["m"]]);
});
