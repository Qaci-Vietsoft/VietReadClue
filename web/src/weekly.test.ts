import { describe, expect, it } from "vitest";
import { empty, type Attempt, type Progress } from "./progress";
import { summaryLines, weekKey, weeklySummary } from "./weekly";

const now = new Date(2026, 11, 28, 9); // thứ Hai
const attempt = (d: number, scores: number[], revised?: number): Attempt => ({
  passageId: `p${d}`, title: "T", genre: "nghi_luan", level: 3, at: new Date(2026, 11, d, 20).toISOString(), score: 0,
  results: scores.map((score, i) => ({ questionId: `${d}-${i}`, skill: "van_dung", score, ...(revised !== undefined ? { revisedScore: revised } : {}) })),
});
const progress = (attempts: Attempt[]): Progress => ({ ...empty(), attempts });

describe("tổng kết tuần", () => {
  it("tuần bắt đầu từ thứ Hai, Chủ nhật thuộc tuần trước đó", () => {
    expect(weekKey(now)).toBe("2026-12-28");
    expect(weekKey(new Date(2026, 11, 27, 23, 59))).toBe("2026-12-21");
    expect(weekKey(now, 2)).toBe("2026-12-14");
  });
  it("tuần trước không có bài thì không có thẻ", () => {
    expect(weeklySummary(progress([attempt(15, [1, 1, 1])]), now)).toBeNull();
    expect(weeklySummary(progress([attempt(28, [1])]), now)).toBeNull();
  });
  it("nêu ô tiến bộ nhất kèm hai con số", () => {
    const s = weeklySummary(progress([attempt(15, [0.4, 0.4, 0.4]), attempt(22, [0.65, 0.65, 0.65])]), now)!;
    expect([s.days, s.passages, s.questions]).toEqual([1, 1, 3]);
    expect(summaryLines(s).join(" ")).toContain("từ 40% lên 65%");
  });
  it("ít câu thì ghi chưa đủ bài, đếm câu tự sửa được", () => {
    const s = weeklySummary(progress([attempt(23, [0.3, 0.3], 0.8)]), now)!;
    expect(s.fixed).toBe(2);
    expect(summaryLines(s).join(" ")).toContain("chưa đủ bài để nhận xét");
  });
});
