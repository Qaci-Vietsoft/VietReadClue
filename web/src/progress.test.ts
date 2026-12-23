// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import type { PassageSummary } from "./api";
import { GENRES } from "./labels";
import {
  adjustLevel, clearAll, currentLevel, defaultLevelForGrade, defaultProfile, dueReviews, empty, fixedCount, load, mastery, nextPlacementIndex,
  placementLevel, recommend, recordAttempt, recordReview, recordRevision, save, streak, weakestCell, weakestGenre,
  type Attempt, type AttemptResult, type Progress,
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

describe("hồ sơ làm quen và dữ liệu mới trên máy", () => {
  beforeEach(() => localStorage.clear());

  it("nạp tiến độ v1 cũ (không có trường mới) giữ nguyên bài và hàng ôn", () => {
    const old = {
      version: 1, level: 5, attempts: [attempt(0.3)],
      review: [{ questionId: "q1", passageId: "p1", title: "Bài", skill: "nhan_biet", step: 0, due: now.toISOString() }],
    };
    localStorage.setItem("readclue.progress.v1", JSON.stringify(old));
    const p = load();
    expect(p).toEqual(old);
    expect(p.profile).toBeUndefined();
    expect(recommend([{ id: "x", level: 5, genre: "tho", grade: 7 } as PassageSummary], p)?.id).toBe("x");
  });

  it("xoá tiến độ xoá luôn hồ sơ làm quen", () => {
    save({ ...empty(), profile: defaultProfile(9, now) });
    expect(load().profile?.grade).toBe(9);
    clearAll();
    expect(load().profile).toBeUndefined();
  });

  it("khi ghi chỉ giữ 14 ngày nhiệm vụ và 200 lần ôn", () => {
    const missions = Array.from({ length: 20 }, (_, i) => ({ day: `2026-12-${i + 1}`, passageId: null, reason: null, reviewIds: [], minutes: null }));
    const reviewLog = Array.from({ length: 250 }, (_, i) => ({ questionId: `q${i}`, at: now.toISOString(), correct: true, graduated: false }));
    save({ ...empty(), missions, reviewLog });
    const p = load();
    expect(p.missions).toHaveLength(14);
    expect(p.missions?.[0].day).toBe("2026-12-7");
    expect(p.reviewLog).toHaveLength(200);
    expect(p.reviewLog?.[199].questionId).toBe("q249");
  });

  it("mặc định theo lớp: lớp 9 ôn thi vào 10, lớp khác luyện mỗi ngày, 15 phút, 5 ngày", () => {
    expect(defaultProfile(9, now)).toMatchObject({ grade: 9, goal: "on_thi_10", minutesPerDay: 15, weeklyDays: 5 });
    expect(defaultProfile(7, now).goal).toBe("moi_ngay");
    expect(defaultProfile(null, now)).toMatchObject({ grade: null, goal: "moi_ngay", status: "skipped" });
  });

  it("ôn câu ghi nhật ký ôn: đúng/sai và câu đã thuộc", () => {
    let p = recordAttempt(empty(), attempt(0), now).progress;
    p = recordReview(p, "q1", false, now);
    p = recordReview(recordReview(recordReview(p, "q1", true, now), "q1", true, now), "q1", true, now);
    expect(p.reviewLog?.map((l) => [l.correct, l.graduated])).toEqual([[false, false], [true, false], [true, false], [true, true]]);
  });
});

describe("tiến độ dùng điểm lần đầu", () => {
  // TC-101-2: câu sai lần đầu, sửa thành đúng vẫn tính là sai.
  it("sai lần đầu, sửa đạt: vào hàng ôn sau 1 ngày, ô tính 30%, đếm 1 câu sửa được", () => {
    const first = attempt(0.3, 4, { genre: "nghi_luan", results: [{ questionId: "q1", skill: "thong_hieu", score: 0.3, kind: "short" }] });
    let p = recordAttempt(empty(), first, now).progress;
    p = recordRevision(p, "p1", "q1", 0.8);
    expect(p.attempts[0].results[0]).toMatchObject({ score: 0.3, revisedScore: 0.8 });
    expect(mastery(p)["thong_hieu|nghi_luan"]).toEqual({ avg: 0.3, n: 1 });
    expect(p.review).toHaveLength(1);
    expect(new Date(p.review[0].due).getTime() - now.getTime()).toBe(24 * 3600e3);
    expect(fixedCount(p.attempts)).toBe(1);
  });

  it("điểm sửa có sẵn lúc ghi bài cũng không đổi hàng ôn", () => {
    const first = attempt(0.3, 4, { results: [{ questionId: "q1", skill: "thong_hieu", score: 0.3, revisedScore: 0.9 }] });
    expect(recordAttempt(empty(), first, now).progress.review).toHaveLength(1);
  });

  it("bài có sửa không làm lên mức", () => {
    const revised = (score: number) => attempt(score, 4, { results: [{ questionId: "q1", skill: "nhan_biet", score, revisedScore: 0.95 }] });
    const p: Progress = { ...empty(), level: 4, attempts: [revised(0.7)] };
    const out = recordAttempt(p, revised(0.75), now);
    expect(out.progress.level).toBe(4);
    expect(out.change).toBeNull();
  });

  it("sửa bài không có trong lịch sử thì không đổi gì", () => {
    const p = recordAttempt(empty(), attempt(0.3), now).progress;
    expect(recordRevision(p, "khong-co", "q1", 1)).toBe(p);
  });
});

describe("ô kỹ năng × thể loại yếu nhất", () => {
  const cell = (genre: Attempt["genre"], skill: AttemptResult["skill"], scores: number[], id = genre + skill): Attempt =>
    attempt(0, 4, { passageId: id, genre, results: scores.map((score, i) => ({ questionId: `${id}-${i}`, skill, score })) });

  // TC-101-1: ô A có 2 câu sai cả 2, ô B có 3 câu đúng 1 → ô B.
  it("ô yếu nhất cần đủ 3 câu", () => {
    const p: Progress = { ...empty(), attempts: [cell("tho", "thong_hieu", [0, 0]), cell("nghi_luan", "van_dung", [1, 0, 0])] };
    expect(weakestCell(p, ["tho", "nghi_luan"])).toEqual({ genre: "nghi_luan", skill: "van_dung", reason: "o_yeu" });
  });

  it("đủ 4 thể loại: thơ 2 câu 20% bị bỏ qua, vận dụng × nghị luận 40% là yếu nhất và được gợi ý", () => {
    const p: Progress = {
      ...empty(),
      level: 4,
      attempts: [
        cell("tho", "thong_hieu", [0.2, 0.2]),
        cell("tho", "nhan_biet", [0.9, 0.9, 0.9]),
        cell("nghi_luan", "van_dung", [0.4, 0.4, 0.4, 0.4]),
        cell("nghi_luan", "nhan_biet", [0.8, 0.8, 0.8]),
        cell("truyen", "thong_hieu", [0.7, 0.7, 0.7]),
        cell("thong_tin", "nhan_biet", [0.9, 0.9, 0.9]),
      ],
    };
    expect(weakestCell(p, GENRES)).toEqual({ genre: "nghi_luan", skill: "van_dung", reason: "o_yeu" });
    const ps = (["tho", "nghi_luan", "truyen"] as const).map((genre) => ({ id: genre, level: 4, genre, grade: 7 }) as PassageSummary);
    expect(recommend(ps, p)?.id).toBe("nghi_luan");
  });

  it("hoà điểm: ô nhiều câu hơn, rồi vận dụng → thông hiểu → nhận biết", () => {
    const tie: Progress = {
      ...empty(),
      attempts: [cell("tho", "nhan_biet", [0.5, 0.5, 0.5]), cell("tho", "van_dung", [0.5, 0.5, 0.5]), cell("tho", "thong_hieu", [0.5, 0.5, 0.5])],
    };
    expect(weakestCell(tie, ["tho"])?.skill).toBe("van_dung");
    const more: Progress = { ...empty(), attempts: [cell("tho", "van_dung", [0.5, 0.5, 0.5]), cell("tho", "nhan_biet", [0.5, 0.5, 0.5, 0.5])] };
    expect(weakestCell(more, ["tho"])?.skill).toBe("nhan_biet");
  });

  it("thể loại chưa thử đứng trước, theo thứ tự nghị luận → thông tin → truyện → thơ", () => {
    expect(weakestCell(empty(), GENRES)).toEqual({ genre: "nghi_luan", skill: null, reason: "chua_thu" });
    const p: Progress = { ...empty(), attempts: [cell("nghi_luan", "van_dung", [0, 0, 0])] };
    expect(weakestCell(p, ["tho", "truyen", "nghi_luan"])).toEqual({ genre: "truyen", skill: null, reason: "chua_thu" });
  });

  it("chưa ô nào đủ 3 câu: thể loại ít câu nhất, lý do chưa đủ", () => {
    const p: Progress = { ...empty(), attempts: [cell("tho", "thong_hieu", [0, 0]), cell("nghi_luan", "van_dung", [1])] };
    expect(weakestCell(p, ["tho", "nghi_luan"])).toEqual({ genre: "nghi_luan", skill: null, reason: "chua_du" });
  });

  it("chưa xếp mức nhưng đã chọn lớp: dùng mức mặc định của lớp", () => {
    expect(([6, 7, 8, 9] as const).map((g) => defaultLevelForGrade(g))).toEqual([2, 4, 6, 8]);
    const p7: Progress = { ...empty(), profile: defaultProfile(7, now) };
    expect(currentLevel(p7)).toBe(4);
    expect(currentLevel(empty())).toBe(4); // chưa chọn lớp: mức chung như trước
    const ps = [2, 4, 6, 8].map((level) => ({ id: `m${level}`, level, genre: "tho", grade: 7 }) as PassageSummary);
    expect(recommend(ps, p7)?.id).toBe("m4");
    expect(recommend(ps, { ...empty(), profile: defaultProfile(8, now) })?.id).toBe("m6");
    expect(recommend(ps, { ...empty(), level: 2, profile: defaultProfile(8, now) })?.id).toBe("m2"); // đã xếp mức thì theo mức
  });

  it("điểm phụ theo mục tiêu: ôn thi vào 10 ưu tiên văn bản lớp 9, luyện mỗi ngày ưu tiên đúng lớp", () => {
    const ps = [7, 9].map((grade) => ({ id: `g${grade}`, level: 4, genre: "tho", grade }) as PassageSummary);
    const base = { ...empty(), level: 4 };
    expect(recommend(ps, { ...base, profile: { ...defaultProfile(7, now), goal: "on_thi_10" } })?.id).toBe("g9");
    expect(recommend(ps, { ...base, profile: defaultProfile(7, now) })?.id).toBe("g7");
  });
});
