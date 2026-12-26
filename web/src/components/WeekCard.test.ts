import { describe, expect, it } from "vitest";
import { empty, type Progress } from "../progress";
import { weekDays } from "./WeekCard";

const at = (d: number) => new Date(2026, 11, d, 9).toISOString();
const attempt = (d: number) => ({ passageId: "p", title: "", genre: "tho" as const, level: 4, at: at(d), score: 1, results: [] });

describe("tuần này", () => {
  const p: Progress = { ...empty(), attempts: [attempt(20), attempt(21)], reviewLog: [{ questionId: "q", at: at(23), correct: true, graduated: false }] };

  it("bắt đầu từ thứ Hai, tính cả ngày chỉ ôn câu, bỏ ngày của tuần trước", () => {
    const days = weekDays(p, new Date(2026, 11, 25, 8)); // thứ Sáu; 20/12 là Chủ nhật tuần trước
    expect(days.filter((d) => d.done).map((d) => d.name)).toEqual(["T2", "T4"]);
    expect(days.find((d) => d.today)?.name).toBe("T6");
  });

  it("Chủ nhật vẫn thuộc tuần bắt đầu từ thứ Hai trước đó", () => {
    const days = weekDays(p, new Date(2026, 11, 27, 8));
    expect(days.find((d) => d.today)?.name).toBe("CN");
    expect(days[0].done).toBe(true);
  });
});
