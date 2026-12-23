import { describe, expect, it } from "vitest";
import type { PassageSummary } from "./api";
import {
  adjustLevel, dueReviews, empty, mastery, nextPlacementIndex, placementLevel, recommend, recordAttempt, recordReview, streak, weakestGenre,
  type Attempt, type Progress,
} from "./progress";

const now = new Date("2026-12-18T08:00:00Z");
const attempt = (score: number, level = 4, extra: Partial<Attempt> = {}): Attempt => ({
  passageId: "p1", title: "Bài", genre: "tho", level, at: now.toISOString(), score,
  results: [{ questionId: "q1", skill: "nhan_biet", score }], ...extra,
});
const at = (level: number, ...scores: number[]): Progress => ({ ...empty(), level, attempts: scores.map((s) => attempt(s, level)) });

describe("lên xuống mức", () => {
  it("lên mức khi hai bài gần nhất trung bình từ 90%", () => {
    expect(adjustLevel(at(4, 0.9, 1))).toBe(5);
    expect(adjustLevel(at(4, 1))).toBe(4); // một bài chưa đủ
  });
  it("một bài kém rồi một bài khá không làm xuống mức (ghi lần lượt)", () => {
    let p: Progress = { ...empty(), level: 4 };
    p = recordAttempt(p, attempt(0.5), now).progress;
    const { progress, change } = recordAttempt(p, attempt(0.8), now);
    expect(progress.level).toBe(4);
    expect(change).toBeNull();
  });
  it("chỉ xuống mức khi hai bài liên tiếp dưới 70%", () => {
    expect(adjustLevel(at(4, 0.5))).toBe(4);
    expect(adjustLevel(at(4, 0.5, 0.8))).toBe(4);
    expect(adjustLevel(at(4, 0.5, 0.6))).toBe(3);
  });
  it("không vượt khoảng 1–10", () => {
    expect(adjustLevel(at(10, 1, 1))).toBe(10);
    expect(adjustLevel(at(1, 0, 0))).toBe(1);
  });
  it("báo thay đổi mức khi ghi bài", () => {
    const { progress, change } = recordAttempt(at(4, 0.95), attempt(1), now);
    expect(change).toEqual({ from: 4, to: 5 });
    expect(progress.level).toBe(5);
  });
  it("chưa xếp mức thì không tự gán mức", () => {
    expect(recordAttempt(empty(), attempt(1), now).progress.level).toBeNull();
  });
});

describe("ôn câu sai 1 → 3 → 7 ngày", () => {
  it("câu sai vào hàng ôn, đến hạn sau 1 ngày", () => {
    const { progress } = recordAttempt(empty(), attempt(0.3), now);
    expect(progress.review).toHaveLength(1);
    expect(dueReviews(progress, now)).toHaveLength(0);
    expect(dueReviews(progress, new Date(now.getTime() + 24 * 3600e3))).toHaveLength(1);
  });
  it("đúng thì giãn khoảng, đúng đủ ba lần thì rời hàng ôn; sai thì về đầu", () => {
    let p = recordAttempt(empty(), attempt(0), now).progress;
    p = recordReview(p, "q1", true, now);
    expect(p.review[0].step).toBe(1);
    expect(new Date(p.review[0].due).getTime() - now.getTime()).toBe(3 * 24 * 3600e3);
    p = recordReview(p, "q1", false, now);
    expect(p.review[0].step).toBe(0);
    p = recordReview(recordReview(recordReview(p, "q1", true, now), "q1", true, now), "q1", true, now);
    expect(p.review).toHaveLength(0);
  });
  it("ôn đúng hai lần rồi sai thì quay về đầu, đến hạn sau 1 ngày", () => {
    let p = recordAttempt(empty(), attempt(0), now).progress;
    p = recordReview(recordReview(p, "q1", true, now), "q1", true, now);
    expect(p.review[0].step).toBe(2);
    const later = new Date(now.getTime() + 10 * 24 * 3600e3);
    p = recordReview(p, "q1", false, later);
    expect(p.review).toHaveLength(1);
    expect(p.review[0].step).toBe(0);
    expect(new Date(p.review[0].due).getTime() - later.getTime()).toBe(24 * 3600e3);
  });
});

describe("kỹ năng × thể loại", () => {
  it("tính trung bình từng ô và tìm thể loại yếu", () => {
    const p: Progress = {
      ...empty(),
      attempts: [
        attempt(1, 4, { genre: "tho" }),
        attempt(0.2, 4, { genre: "nghi_luan", results: [{ questionId: "q2", skill: "thong_hieu", score: 0.2 }] }),
      ],
    };
    expect(mastery(p)["thong_hieu|nghi_luan"]).toEqual({ avg: 0.2, n: 1 });
    expect(weakestGenre(p, ["tho", "nghi_luan"])).toBe("nghi_luan");
    expect(weakestGenre(p, ["tho", "nghi_luan", "truyen"])).toBe("truyen"); // chưa làm bài nào
  });
  it("gợi ý bài gần mức và chưa làm gần đây", () => {
    const ps = [4, 5, 9].map((level, i) => ({ id: `p${i}`, level, genre: "tho" }) as PassageSummary);
    const p: Progress = { ...empty(), level: 4, attempts: [attempt(1, 4, { passageId: "p0" })] };
    expect(recommend(ps, p)?.id).toBe("p1");
  });
});

describe("đề xếp mức", () => {
  const levels = [2, 3, 4, 5, 6, 7, 8];
  it("bắt đầu ở giữa, đúng thì lên, sai thì xuống, không lặp câu", () => {
    expect(nextPlacementIndex(levels, [])).toBe(3);
    expect(nextPlacementIndex(levels, [{ index: 3, correct: true }])).toBe(5);
    expect(nextPlacementIndex(levels, [{ index: 3, correct: false }])).toBe(2);
    expect(nextPlacementIndex([1, 2], [{ index: 0, correct: true }, { index: 1, correct: true }])).toBeNull();
  });
  it("mức là bậc cao nhất còn đúng từ 70%", () => {
    expect(placementLevel([{ level: 3, correct: true }, { level: 5, correct: true }, { level: 7, correct: false }])).toBe(5);
    expect(placementLevel([{ level: 4, correct: false }])).toBe(3);
  });
});

it("đếm chuỗi ngày học liên tiếp", () => {
  const day = (d: number) => attempt(1, 4, { at: new Date(now.getTime() - d * 24 * 3600e3).toISOString() });
  expect(streak({ ...empty(), attempts: [day(0), day(1), day(2), day(4)] }, now)).toBe(3);
  expect(streak({ ...empty(), attempts: [day(1)] }, now)).toBe(1);
  expect(streak(empty(), now)).toBe(0);
});
