import { describe, expect, it } from "vitest";
import LOI from "../../server/crates/readclue-server/src/loi_goi_y.json";
import type { GradedAnswer, HintResult, Sentence } from "./api";
import { brief, heardIn, lessonOf, type Lesson, stopsOf } from "./chuaBai";
import { withHint, NO_HINT } from "./components/HintPanel";
import { sentencesOf } from "./giang";

const lines = (v: unknown): string[] => (typeof v === "string" ? [v] : Object.values(v as object).flatMap(lines));
const sentences: Sentence[] = [{ text: "Mưa tạnh.", para: 0 }, { text: "Tôi gấp thuyền giấy.", para: 0 }, { text: "Bin cũng gấp.", para: 1 }];
const r = { question_id: "q", kind: "short", skill: "van_dung", score: 0.5, correct: false, trang_thai: "cho_sua", expected_evidence: [], cham_y: { y: [{ dat: true }, { dat: false }] } } as unknown as GradedAnswer;
const hint = (h: Partial<HintResult>) => ({ doan: null, cau_hoi: null, can_cu: null, ...h }) as HintResult;

describe("lời cô lúc em còn được sửa", () => {
  it("mỗi lời soạn sẵn là đúng một bong bóng, vì máy chủ chỉ đọc trọn lời", () => {
    for (const l of lines(LOI)) expect(sentencesOf(l)).toEqual([l]);
  });

  it("lời nào hiện ra cũng nằm trong lời soạn sẵn hoặc gợi ý của câu, và xin tiếng bằng chính lời đó", async () => {
    const goiY = "Người kể có mặt trong truyện không?";
    const known = lines(LOI).map((l) => new RegExp(`^${l.replace(/[.?()]/g, "\\$&").replace(/\{[^}]+\}/g, "\\S+")}$`));
    const states = [undefined, withHint(NO_HINT, 1, hint({ doan: 0 })), withHint(NO_HINT, 2, hint({ cau_hoi: goiY })), withHint(NO_HINT, 3, hint({ can_cu: [0, 1, 2] }))];
    for (const h of states) {
      const asked: (number | string)[] = [];
      const lesson = lessonOf({ r, hint: h, sentences, isPoem: false, prompt: "", read: async (what) => { asked.push(what); return new Response(); } });
      for (const [i, s] of lesson.steps.entries()) {
        const loi = s.say.replace("{Cô}", "Cô").replace("{cô}", "cô");
        expect(goiY.includes(loi) || known.some((k) => k.test(loi)), loi).toBe(true);
        await lesson.read!(i, loi, "bac-nu");
        expect(asked.at(-1)).toBe(loi);
      }
    }
  });
});

describe("lời chung chỉ nói một lần trong một lượt", () => {
  const read = async () => new Response();
  const say = (l: Lesson | null) => l?.steps.map((s) => s.say) ?? null;
  const of = (id: string, more = {}, h?: Parameters<typeof lessonOf>[0]["hint"]) => lessonOf({ r: { ...r, question_id: id, ...more } as GradedAnswer, hint: h, sentences, isPoem: false, prompt: "", read });
  /** Cô nói hết `l` thì ghi sổ, như `PassageView`. */
  const speak = (luot: string, l: Lesson) => {
    const out = brief(l, new Map(heardIn(luot)));
    for (const s of out?.steps ?? []) if (s.chung && !heardIn(luot).has(s.chung)) heardIn(luot).set(s.chung, l.id);
    return out;
  };

  it("mở đầu ở câu 1 rồi thì câu 2 cô im; sang bài khác lại nói", () => {
    expect(say(speak("a", of("1")))).toHaveLength(3);
    expect(speak("a", of("2"))).toBeNull();
    expect(speak("a", of("1"))).toBeNull();
    expect(speak("b", of("1"))).not.toBeNull();
  });

  it("gợi ý ở câu sau chỉ còn phần riêng; bấm lại chính gợi ý đó thì nghe đủ", () => {
    const h1 = withHint(NO_HINT, 1, hint({ doan: 0 }));
    const h2 = withHint(NO_HINT, 2, hint({ cau_hoi: "Ai kể?" }));
    const h3 = withHint(NO_HINT, 3, hint({ can_cu: [0, 1] }));
    const first = say(speak("c", of("1", {}, h1)))!;
    expect(first.length).toBeGreaterThan(1);
    expect(say(speak("c", of("1", {}, h1)))).toEqual(first);
    expect(say(speak("c", of("2", {}, h1)))).toEqual(["{Cô} khoanh đoạn 1 trong bài rồi."]);
    speak("c", of("1", {}, h2));
    expect(say(speak("c", of("2", {}, h2)))).toEqual(["Ai kể?"]);
    speak("c", of("1", {}, h3));
    expect(say(speak("c", of("2", {}, h3)))).toEqual(["Em nhìn câu này, căn cứ nằm ở đây."]);
  });

  it("câu đã chốt: bỏ câu dẫn đã nghe, vẫn xin đúng tiếng của lời còn lại", async () => {
    const asked: (number | string)[] = [];
    const loi_co = [{ loi: "Mình cùng xem đáp án nhé.", cau: null }, { loi: "Em nhìn câu này, căn cứ nằm ở đây.", cau: 1 }, { loi: "Cả câu này nữa.", cau: 2 }, { loi: "Câu trả lời cần nêu: thuyền giấy", cau: 1 }];
    const solved = (id: string) => lessonOf({ r: { ...r, question_id: id, trang_thai: "bo_sua", expected_evidence: [1], loi_co } as unknown as GradedAnswer, sentences, isPoem: false, prompt: "", read: async (what) => { asked.push(what); return new Response(); } });
    expect(say(speak("d", solved("1")))).toHaveLength(4);
    const next = speak("d", solved("2"))!;
    expect(say(next)).toEqual(["Câu trả lời cần nêu: thuyền giấy"]);
    await next.read!(0, next.steps[0].say, "bac-nu");
    expect(asked).toEqual([3]);
  });
});

it("câu em làm đúng thì cô chỉ khen một lời từ thanh bên, không giảng lại", () => {
  const loi_co = [{ loi: "Câu này em làm đúng rồi!", cau: null }, { loi: "Em nhìn câu này, căn cứ nằm ở đây.", cau: 1 }, { loi: "Vì bài nói vậy.", cau: 1 }];
  const of = (more: object) => lessonOf({ r: { ...r, score: 1, expected_evidence: [1], loi_co, ...more } as unknown as GradedAnswer, sentences, isPoem: false, prompt: "" });
  for (const trang_thai of ["chot", "da_sua"]) expect(of({ trang_thai })).toMatchObject({ steps: [{ say: "Câu này em làm đúng rồi!", at: null, pose: "khen" }], ring: [] });
  expect(of({ trang_thai: "bo_sua" }).steps).toHaveLength(3);
  expect(of({ trang_thai: "da_sua", score: 0.5 }).steps).toHaveLength(3);
});

it("ngoặc đóng đi liền câu trước, không thành một lời riêng", () => {
  // Cùng ví dụ với `tach_loi_giong_het_web` ở máy chủ: lệch nhau thì tiếng thu sẵn không khớp lời.
  const same: [string, string[]][] = [
    ["Một câu. Hai câu? Ba!", ["Một câu.", "Hai câu?", "Ba!"]],
    ["“Theo em …, vì trong bài có chi tiết …. Nếu là em, em sẽ …”.", ["“Theo em …, vì trong bài có chi tiết ….", "Nếu là em, em sẽ …”."]],
    ["Vì sao?! Em nghĩ xem", ["Vì sao?!", "Em nghĩ xem"]],
    ["Ai nói “không?” vậy", ["Ai nói “không?”", "vậy"]],
    ["Vì sao gọi là “bà?”. Em nghĩ xem.", ["Vì sao gọi là “bà?”.", "Em nghĩ xem."]],
    ["\n .Dòng một\nDòng hai", [".", "Dòng một", "Dòng hai"]],
    ["", []],
  ];
  for (const [text, want] of same) expect(sentencesOf(text)).toEqual(want);
});

describe("cô dừng sau mỗi ý, đợi em bấm Tiếp", () => {
  const nhom = (says: string[]) => stopsOf(says).reduce<string[][]>((g, stop, i) => { g[g.length - 1].push(says[i]); if (stop) g.push([]); return g; }, [[]]);
  it("cách hỏi dẫn: hỏi xong thì dừng, chỉ câu văn rồi kết luận mới nói liền", () => {
    expect(nhom([
      "Mình cùng xem đáp án nhé.", "Em thử tự hỏi: Chuột Cống làm gì?", "Trong bài viết: “Tôi đây”.", "Vậy em cần nêu: Kẻ thiếu trách nhiệm.",
      "Em so lời lúc trước với lúc sau.", "Trong bài viết: “Tôi xin cử anh Nhắt”.", "Vậy em cần nêu: Nêu đủ ba nét, ví dụ: huênh hoang,", "sĩ diện, đùn đẩy.",
    ]).map((g) => g.length)).toEqual([2, 2, 1, 3]);
  });
  it("đọc đáp án: mỗi ý một lượt, lời giải không quá hai lời một lượt", () => {
    expect(nhom([
      "Mình cùng xem đáp án nhé.", "Em nhìn dòng này, căn cứ nằm ở đây.", "Câu trả lời cần đủ 2 ý.", "Ý 1: Phép nối.", "Ý 2: Phép lặp: từ “tôi”.", "Một.", "Hai.", "Ba.",
    ]).map((g) => g.length)).toEqual([2, 2, 2, 2]);
  });
  it("một lời thì không dừng", () => expect(stopsOf(["Em làm đúng rồi."])).toEqual([false]));
});
