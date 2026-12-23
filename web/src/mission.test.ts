import { describe, expect, it } from "vitest";
import type { Genre, PassageSummary, Question, Skill } from "./api";
import {
  applyEstimate, countSyllables, dayKey, estimateMinutes, missionFor, missionStatus, pickReviews, reasonText, todayMission, totalMinutes,
} from "./mission";
import { defaultProfile, empty, recordAttempt, recordReview, type Attempt, type Progress, type ReviewItem } from "./progress";

// Giờ máy: dùng hàm dựng theo giờ địa phương để "ngày" không lệch theo múi giờ của máy chạy test.
const now = new Date(2026, 11, 23, 8, 0); // thứ Tư 23/12/2026, 8 giờ sáng
const hours = (h: number) => new Date(now.getTime() + h * 3600e3);
const days = (d: number) => hours(24 * d);

const passage = (id: string, genre: Genre = "tho", level = 4, grade = 8): PassageSummary =>
  ({ id, slug: id, title: `Bài ${id}`, author: null, genre, grade, level, license: "", question_count: 5 });

const q = (kind: Question["kind"], skill: Skill): Pick<Question, "kind" | "skill"> => ({ kind, skill });
/// Bài mới 13 phút: 300 âm tiết (2 phút) + 3 trắc nghiệm (3) + 1 TH (3) + 1 VD (5).
const words = (n: number) => Array.from({ length: n }, () => "chữ").join(" ");
const detail13 = (id: string) => ({
  id,
  sentences: [{ text: words(150) }, { text: words(150) }],
  questions: [q("mcq", "nhan_biet"), q("mcq", "nhan_biet"), q("mcq", "thong_hieu"), q("short", "thong_hieu"), q("short", "van_dung")],
});

const reviewItem = (id: string, due: Date): ReviewItem => ({ questionId: id, passageId: "old", title: `Câu ${id}`, skill: "nhan_biet", step: 0, due: due.toISOString() });
const attempt = (passageId: string, genre: Genre, at: Date, results: [Skill, number][]): Attempt => ({
  passageId, title: passageId, genre, level: 4, at: at.toISOString(), score: 0.5,
  results: results.map(([skill, score], i) => ({ questionId: `${passageId}-${i}`, skill, score })),
});

/// Chạy đủ hai bước như trang chủ: chọn bài, rồi ước lượng khi chi tiết bài về.
function run(p: Progress, passages: PassageSummary[], at = now) {
  const first = todayMission(p, passages, at);
  let next = first.progress ?? p;
  const m = missionFor(next, dayKey(at));
  if (m?.passageId && !m.minutes) next = applyEstimate(next, detail13(m.passageId), at);
  return { progress: next, mission: missionFor(next, dayKey(at)) };
}

describe("ước lượng số phút", () => {
  it("300 âm tiết + 3 trắc nghiệm + 1 TH + 1 VD + 2 câu ôn = 17 phút (bài mới 13, ôn 4)", () => {
    const d = detail13("p");
    const m = estimateMinutes(countSyllables(d.sentences), d.questions, 2);
    expect(m).toEqual({ read: 2, questions: 11, review: 4 });
    expect(m.read + m.questions).toBe(13);
    expect(totalMinutes(m)).toBe(17);
  });
  it("làm tròn lên phần đọc; đếm âm tiết theo chữ, bỏ dấu câu đứng riêng", () => {
    expect(countSyllables([{ text: "Mặt trời   xuống biển – như hòn lửa." }])).toBe(7);
    expect(estimateMinutes(151, []).read).toBe(2);
    expect(estimateMinutes(0, [q("short", "nhan_biet")]).questions).toBe(3);
  });
});

describe("câu ôn vừa số phút", () => {
  const four = [
    reviewItem("a", days(-1)),
    reviewItem("b", days(-5)), // quá hạn lâu nhất
    reviewItem("c", hours(10)), // đến hạn tối nay vẫn tính
    reviewItem("d", days(-2)),
  ];
  it("15 phút, bài mới 13 phút, 4 câu đến hạn: chỉ lấy 1 câu quá hạn lâu nhất", () => {
    expect(pickReviews(four, now, 15, 13).map((r) => r.questionId)).toEqual(["b"]);
  });
  it("lấy câu hạn không muộn hơn cuối hôm nay, xếp quá hạn lâu nhất trước", () => {
    const later = [...four, reviewItem("e", days(1))];
    expect(pickReviews(later, now, 60, 0).map((r) => r.questionId)).toEqual(["b", "d", "a", "c"]);
  });
  it("bài mới đã vượt số phút thì không có câu ôn, bài mới vẫn có", () => {
    expect(pickReviews(four, now, 10, 13)).toEqual([]);
    const { mission } = run({ ...empty(), profile: { ...defaultProfile(8), minutesPerDay: 10 }, review: four }, [passage("p1")]);
    expect(mission).toMatchObject({ passageId: "p1", reviewIds: [], minutes: { read: 2, questions: 11, review: 0 } });
  });
});

describe("nhiệm vụ hôm nay", () => {
  const kho = [passage("p1", "tho"), passage("p2", "truyen"), passage("p3", "nghi_luan"), passage("p4", "thong_tin")];

  it("có 2 câu đến hạn và còn bài chưa làm: 1 bài mới có lý do, 2 câu ôn, tổng phút", () => {
    const p: Progress = { ...empty(), level: 4, profile: { ...defaultProfile(8), minutesPerDay: 20 }, review: [reviewItem("a", days(-1)), reviewItem("b", days(-3))] };
    const { mission } = run(p, kho);
    expect(mission?.passageId).toBeTruthy();
    expect(reasonText(mission!.reason)).not.toBe("");
    expect(mission?.reviewIds).toEqual(["b", "a"]);
    expect(totalMinutes(mission!.minutes!)).toBe(17);
  });

  it("gọi hai lần trong ngày cho cùng bài mới và cùng câu ôn, lần sau không cần lưu", () => {
    const p: Progress = { ...empty(), level: 4, review: [reviewItem("a", days(-1))] };
    const once = run(p, kho);
    const again = todayMission(once.progress, kho, hours(5));
    expect(again.progress).toBeNull();
    expect(again.mission).toEqual(once.mission);
    // Thêm câu đến hạn giữa ngày cũng không đổi nhiệm vụ đã chọn.
    const more = { ...once.progress, review: [...once.progress.review, reviewItem("z", days(-9))] };
    expect(run(more, kho, hours(6)).mission).toEqual(once.mission);
  });

  it("chưa ước lượng xong thì chưa chọn câu ôn; tải lại trước khi ước lượng vẫn cùng bài", () => {
    const p: Progress = { ...empty(), level: 4, review: [reviewItem("a", days(-1))] };
    const first = todayMission(p, kho, now);
    expect(first.mission).toMatchObject({ reviewIds: [], minutes: null });
    const reload = todayMission(first.progress!, kho, hours(1));
    expect(reload.progress).toBeNull();
    expect(reload.mission?.passageId).toBe(first.mission?.passageId);
  });

  it("bài mới bị gỡ khỏi kho thì được thay bài khác, giữ câu ôn và ước lượng lại", () => {
    const p: Progress = { ...empty(), level: 4, review: [reviewItem("a", days(-1))] };
    const once = run(p, kho);
    const gone = once.mission!.passageId!;
    const smaller = kho.filter((x) => x.id !== gone);
    const replaced = todayMission(once.progress, smaller, hours(2));
    expect(replaced.mission?.passageId).not.toBe(gone);
    expect(smaller.some((x) => x.id === replaced.mission?.passageId)).toBe(true);
    expect(replaced.mission).toMatchObject({ reviewIds: ["a"], minutes: null });
    const est = applyEstimate(replaced.progress!, detail13(replaced.mission!.passageId!), hours(2));
    expect(missionFor(est, dayKey(now))).toMatchObject({ reviewIds: ["a"], minutes: { review: 2 } });
  });

  it("sang ngày mới thì chọn nhiệm vụ mới, không chọn lại bài đã làm hôm qua", () => {
    const p: Progress = { ...empty(), level: 4 };
    const once = run(p, kho);
    const id = once.mission!.passageId!;
    const done = recordAttempt(once.progress, attempt(id, kho.find((x) => x.id === id)!.genre, hours(1), [["nhan_biet", 1]]), hours(1)).progress;
    const tomorrow = run(done, kho, days(1));
    expect(tomorrow.mission?.day).toBe(dayKey(days(1)));
    expect(tomorrow.mission?.passageId).not.toBe(id);
    expect(missionFor(tomorrow.progress, dayKey(now))?.passageId).toBe(id); // ngày cũ còn lưu
  });

  it("đổi số phút từ 15 sang 30 thì nhiệm vụ ngày mới dùng 30", () => {
    const due = ["a", "b", "c", "d", "e", "f", "g", "h"].map((id, i) => reviewItem(id, days(-1 - i)));
    const p: Progress = { ...empty(), level: 4, profile: defaultProfile(8), review: due };
    const today = run(p, kho);
    expect(today.mission?.reviewIds).toHaveLength(1); // 13 + 2 ≤ 15
    const changed = { ...today.progress, profile: { ...today.progress.profile!, minutesPerDay: 30 as const } };
    expect(run(changed, kho).mission?.reviewIds).toHaveLength(1); // trong ngày giữ nguyên
    expect(run(changed, kho, days(1)).mission?.reviewIds).toHaveLength(8); // 13 + 16 ≤ 30
  });

  it("kho trống thì không có nhiệm vụ", () => {
    expect(todayMission(empty(), [], now)).toEqual({ mission: null, progress: null });
  });

  it("chỉ giữ nhiệm vụ 14 ngày gần nhất", () => {
    let p: Progress = { ...empty(), level: 4 };
    for (let d = 0; d < 20; d++) p = run(p, kho, days(d)).progress;
    expect(p.missions).toHaveLength(14);
    expect(p.missions?.[13].day).toBe(dayKey(days(19)));
  });
});

describe("lý do chọn bài mới", () => {
  it("học sinh mới chưa làm bài nào, kho đủ 4 thể loại: thể loại em chưa thử", () => {
    const kho = [passage("p1", "tho"), passage("p2", "truyen"), passage("p3", "nghi_luan"), passage("p4", "thong_tin")];
    const { mission } = run({ ...empty(), profile: { ...defaultProfile(7), status: "done" } }, kho);
    expect(mission?.passageId).toBe("p3");
    expect(mission?.reason).toMatchObject({ genre: "nghi_luan", reason: "chua_thu" });
    expect(reasonText(mission!.reason)).toBe("Văn nghị luận là thể loại em chưa thử.");
  });

  it("ô yếu nhất vận dụng × nghị luận: bài nghị luận, lý do nêu kỹ năng và thể loại", () => {
    const kho = [passage("p1", "tho"), passage("p2", "truyen"), passage("p3", "nghi_luan"), passage("p4", "thong_tin")];
    const old = days(-3);
    const p: Progress = {
      ...empty(),
      level: 4,
      attempts: [
        attempt("a1", "tho", old, [["nhan_biet", 0.9], ["thong_hieu", 0.8], ["van_dung", 0.8]]),
        attempt("a2", "truyen", old, [["nhan_biet", 0.9], ["thong_hieu", 0.8], ["van_dung", 0.7]]),
        attempt("a3", "thong_tin", old, [["nhan_biet", 1], ["thong_hieu", 0.9], ["van_dung", 0.8]]),
        attempt("a4", "nghi_luan", old, [["van_dung", 0.3], ["van_dung", 0.5], ["van_dung", 0.4], ["nhan_biet", 0.9]]),
      ],
    };
    const { mission } = run(p, kho);
    expect(mission?.passageId).toBe("p3");
    expect(mission?.reason).toMatchObject({ genre: "nghi_luan", skill: "van_dung", reason: "o_yeu" });
    expect(reasonText(mission!.reason)).toBe("Em còn yếu ở câu vận dụng trong văn nghị luận.");
  });

  it("bài gợi ý khác thể loại của ô yếu nhất thì không mượn lý do sai", () => {
    // Chỉ có bài nghị luận ở mức 9, xa mức 4: gợi ý chọn bài thơ mức 4, lý do chung.
    const kho = [passage("p1", "tho", 4), passage("p3", "nghi_luan", 9)];
    const p: Progress = { ...empty(), level: 4, attempts: [attempt("a1", "tho", days(-2), [["nhan_biet", 1]])] };
    const { mission } = run(p, kho);
    expect(mission?.passageId).toBe("p1");
    expect(mission?.reason).toBeNull();
    expect(reasonText(null)).toBe("Bài vừa mức đọc của em.");
  });

  it("chưa ô nào đủ 3 câu: lý do mời làm thêm, không chê", () => {
    expect(reasonText({ genre: "tho", skill: null, reason: "chua_du" })).toBe("Em mới làm ít bài thơ, thêm một bài để gợi ý sát hơn.");
  });
});

describe("trạng thái xong", () => {
  const kho = [passage("p1", "tho")];
  const base = (): Progress => run({ ...empty(), level: 4, review: [reviewItem("a", days(-1)), reviewItem("b", days(-2))], profile: { ...defaultProfile(8), minutesPerDay: 20 } }, kho).progress;

  it("chưa làm gì: chưa xong phần nào", () => {
    const p = base();
    const s = missionStatus(p, missionFor(p, dayKey(now))!);
    expect(s).toMatchObject({ newDone: false, allDone: false, redo: false });
    expect(s.reviews.map((r) => [r.questionId, r.done])).toEqual([["b", false], ["a", false]]);
  });

  it("nộp bài mới rồi quay lại: bài mới xong, nhiệm vụ không đổi bài", () => {
    let p = base();
    p = recordAttempt(p, attempt("p1", "tho", hours(1), [["nhan_biet", 1]]), hours(1)).progress;
    const m = todayMission(p, kho, hours(2));
    expect(m.progress).toBeNull();
    expect(m.mission?.passageId).toBe("p1");
    expect(missionStatus(p, m.mission!)).toMatchObject({ newDone: true, allDone: false });
  });

  it("xong bài mới và mọi câu ôn thì xong nhiệm vụ", () => {
    let p = base();
    p = recordAttempt(p, attempt("p1", "tho", hours(1), [["nhan_biet", 1]]), hours(1)).progress;
    p = recordReview(p, "a", true, hours(2));
    p = recordReview(p, "b", false, hours(3)); // ôn sai vẫn tính đã ôn hôm nay
    const s = missionStatus(p, missionFor(p, dayKey(now))!);
    expect(s.reviews.every((r) => r.done)).toBe(true);
    expect(s.allDone).toBe(true);
  });

  it("câu bị gỡ khỏi hàng ôn mà chưa ôn thì không chặn chữ Đã xong", () => {
    let p = base();
    p = recordAttempt(p, attempt("p1", "tho", hours(1), [["nhan_biet", 1]]), hours(1)).progress;
    p = recordReview(p, "a", true, hours(2));
    p = { ...p, review: p.review.filter((r) => r.questionId !== "b") };
    expect(missionStatus(p, missionFor(p, dayKey(now))!).allDone).toBe(true);
  });

  it("bài đã làm hôm trước được chọn lại thì đánh dấu làm lại để củng cố", () => {
    const p: Progress = { ...empty(), level: 4, attempts: [attempt("p1", "tho", days(-3), [["nhan_biet", 0.4]])] };
    const { progress, mission } = run(p, kho);
    expect(missionStatus(progress, mission!)).toMatchObject({ redo: true, newDone: false });
  });
});
