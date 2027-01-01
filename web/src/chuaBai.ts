import type { GradedAnswer, Sentence, Skill } from "./api";
import type { HintState } from "./components/HintPanel";
import type { Pose } from "./components/Teacher";
import { sentencesOf } from "./giang";
import type { Explain } from "./useExplain";
// Máy chủ giữ tệp này vì máy đọc chỉ nhận đúng những lời trong đó (`chua_bai::may_say`).
import LOI from "../../server/crates/readclue-server/src/loi_goi_y.json";

/**
 * Lời cô khi chữa từng câu. Không gọi AI: ghép từ kết quả chấm, gợi ý và lời giải đã có trong kho. Khi em còn được
 * sửa, cô chỉ cách tìm và cách viết, không đọc hộ câu trả lời; câu đã chốt thì cô mới nói lời giải.
 */

type Kind = Skill | "ten_goi" | "tu_tu" | "tieng_viet";
const GUIDE: Record<Kind, { doc: string[]; viet: string[] }> = LOI.cach;
/** Điền chỗ trống trong lời soạn sẵn; `{cô}`, `{Cô}` để `fill` lo theo giọng đang dùng. */
const put = (lines: string[], v: Partial<Record<"phan" | "dong" | "a" | "b", string | number>> = {}) =>
  lines.join(" ").replace(/\{(phan|dong|a|b)\}/g, (_, k: "phan") => String(v[k]));
const KINDS: [RegExp, Kind][] = [
  [/biện pháp|tu từ|phép (so sánh|nhân ho|ẩn dụ|hoán dụ|điệp)/i, "tu_tu"],
  [/phương thức biểu đạt|thể thơ|thể loại|ngôi kể|kiểu văn bản/i, "ten_goi"],
  [/từ láy|từ ghép|từ Hán Việt|cụm (danh|động|tính) từ|trạng ngữ|phó từ|số từ|dấu câu|gieo vần|ngắt nhịp/i, "tieng_viet"],
];
/** Cách hướng dẫn theo dạng câu hỏi; đề không nói rõ dạng nào thì theo mức. */
const guide = (r: GradedAnswer, prompt: string) => GUIDE[KINDS.find(([re]) => re.test(prompt))?.[1] ?? r.skill];

const quote = (s: string) => {
  const t = s.trim().replace(/[,;:]$/, "");
  return t.length > 140 ? `${t.slice(0, 140).replace(/\s+\S*$/, "")}…` : t;
};

/** Lời mở đầu khi cô tới một câu em còn được sửa. */
function openingSay(r: GradedAnswer, unit: string): string {
  const y = r.cham_y?.y ?? [];
  const got = y.filter((x) => x.dat).length;
  const { mo } = LOI;
  const say = r.kind === "mcq" ? mo.chon_sai : y.length > 0 && got === y.length ? mo.du_y : got > 0 ? mo.mot_phan : mo.chua;
  return put([...say, ...mo.bam], { phan: unit, a: got, b: y.length });
}

/** Lời cô cho gợi ý bậc `level` em vừa chọn. */
export function hintSay(level: 1 | 2 | 3, state: HintState, r: GradedAnswer, unit: string, sentences: Sentence[], prompt = ""): string[] {
  const h = state.byLevel[level];
  if (!h) return [];
  if (level === 1) {
    return [h.doan !== null ? put(LOI.doc_lai, { phan: unit, a: h.doan + 1 }) : h.cau_hoi ?? "", put(guide(r, prompt).doc)];
  }
  if (level === 2) return [h.cau_hoi ?? "", put(h.cau_hoi?.includes("?") ? LOI.sau_cau_hoi : LOI.sau_viec)];
  const lines = (h.can_cu ?? []).map((i) => sentences[i]?.text).filter(Boolean).map((t) => `“${quote(t)}”`);
  const where = lines.length ? `{Cô} khoanh đúng chỗ làm căn cứ: ${lines.join(" và ")}` : "{Cô} khoanh đúng chỗ làm căn cứ trong bài rồi.";
  return [where, put(r.kind === "mcq" ? LOI.trac_nghiem : guide(r, prompt).viet)];
}

/** Câu đã chốt và em làm đúng (kể cả nhờ sửa): cô chỉ khen, không giảng lại. */
export const isRight = (r: GradedAnswer) => r.trang_thai !== "bo_sua" && (r.score >= 0.999 || (r.kind === "mcq" && r.correct));

/** Lời cô khi câu đã chốt: nhận xét một câu và chỉ căn cứ. Đáp án, lời giải hiện ngay dưới lời này. */
export function solvedSay(r: GradedAnswer): string {
  const full = isRight(r);
  const where = r.expected_evidence.length > 0;
  if (r.trang_thai === "bo_sua") return `${where ? "Căn cứ nằm ở chỗ {cô} khoanh trong bài. " : ""}Em so câu của mình với đáp án nhé.`;
  if (full) return r.trang_thai === "da_sua" ? "Em tự sửa được rồi." : "Câu này em làm đúng rồi.";
  return `Lần này vẫn còn thiếu ý.${where ? " Em đọc lại chỗ {cô} khoanh, rồi so với đáp án." : " Em so với đáp án nhé."}`;
}

/** Chỗ cô đang khoanh, theo gợi ý em chọn gần nhất. */
export function hintMarks(state: HintState | null | undefined): { hinted: number[]; focusPara: number | null } {
  const now = state?.now ?? state?.seen;
  if (state && now === 3) return { hinted: state.byLevel[3]?.can_cu ?? [], focusPara: null };
  return { hinted: [], focusPara: now ? state?.byLevel[1]?.doan ?? null : null };
}

/** Một bước của cô trong bài: đi tới câu `at` (hoặc đứng yên), chỉ vào đó và nói một lời ngắn. */
export interface Step { say: string; at: number | null; pose: Pose; /** Lời chung, câu hỏi nào cũng giống nhau (`brief`). */ chung?: string; /** Nói xong lời này thì đợi em bấm "Tiếp". */ cho?: boolean }
export interface Lesson {
  /** Đổi `id` là cô bắt đầu lại từ bước đầu. */
  id: string;
  steps: Step[];
  /** Các câu cô khoanh; `whole`: vòng là một khung chữ nhật, không gấp khúc theo chữ. */
  ring: number[];
  whole: boolean;
  /** Khoanh cả đoạn bằng một vòng (gợi ý "đoạn cần đọc lại"). */
  one?: boolean;
  /** Em bấm "Chưa hiểu" ở cuối lời giải: cô nói cách khác. */
  chuaHieu?: { again: () => void; busy: boolean; /** Kho không còn cách mới: nút chuyển sang nghe lại cách khác. */ het?: boolean };
  /** Tải tiếng cho bước thứ `i`, lời là `loi`; không có thì bước đó chỉ hiện chữ. `huy`: cô đã đi tiếp, thôi tải. */
  read?: (i: number, loi: string, giong: string, huy?: AbortSignal) => Promise<Response>;
}

const talk = (says: string[]) => says.flatMap(sentencesOf);

/** Lời mở sang phần khác: nghỉ trước lời này cho em kịp nghĩ. */
const TURN = /^(Ý \d+:|Em thử tự hỏi:|Trong bài viết:|Câu trả lời cần)/;
/**
 * Lời giải nói từng ý một, xong một ý thì cô đợi em. Trả những lời mà cô dừng sau khi nói. Câu dẫn đầu tiên và lời bị cắt
 * giữa chừng (hết bằng dấu phẩy) thì nói liền; câu hỏi thì luôn dừng; còn lại không quá hai lời một lượt.
 */
export function stopsOf(says: string[]): boolean[] {
  let run = 0;
  let ended = false;
  return says.map((say, i) => {
    const next = says[i + 1];
    if (next === undefined || i === 0 || /^Câu trả lời cần đủ/.test(say)) return false;
    run += 1;
    ended ||= say.startsWith("Vậy em cần nêu:");
    if (!/[.?!…][”)"]*$|[”)]$/.test(say)) return false;
    const stop = say.endsWith("?") || ended || run > 1 || TURN.test(next) || (next.startsWith("Vậy em cần nêu:") && !say.startsWith("Trong bài viết:"));
    if (stop) { run = 0; ended = false; }
    return stop;
  });
}

const MO = "mo";
/** Lời dặn không nói gì riêng về câu đang chữa: nghe một lần là đủ. */
const COMMON = [LOI.doc_lai[1], ...LOI.sau_cau_hoi, ...LOI.sau_viec, ...LOI.trac_nghiem, ...Object.values(LOI.cach).flatMap((c) => [...c.doc, ...c.viet])]
  .map((mau) => ({ mau, re: new RegExp(`^${mau.replace(/[.*+?^$()|[\]\\]/g, "\\$&").replace(/\{\w+\}/g, "\\S+")}$`) }));
const POINT = LOI.chi.map((l) => l.replace("{dong}", "dòng"));
/** Các câu "nhìn dòng này", "cả dòng này nữa" đi liền nhau nên tính là một: bỏ thì bỏ cả. */
const common = (say: string) => (POINT.includes(say.replace("câu này", "dòng này")) ? LOI.chi[0] : COMMON.find(({ re }) => re.test(say))?.mau);

/** Những lời chung cô đã nói trong lượt này, và nói ở lời chữa nào (`Lesson.id`). */
export type Heard = Map<string, string>;
let heard: { luot: string; noi: Heard } = { luot: "", noi: new Map() };
/** Sổ lời chung của lượt đang chữa; sang bài, đề khác thì bắt đầu lại. */
export function heardIn(luot: string): Heard {
  if (heard.luot !== luot) heard = { luot, noi: new Map() };
  return heard.noi;
}

/**
 * Bỏ những lời chung em đã nghe ở câu trước, chỉ giữ phần riêng của câu này. Lời mở đầu chỉ có một lần: sang câu sau thì
 * cô im (`null`) tới khi em chọn gợi ý. Em đã bấm gợi ý hay xem đáp án thì luôn còn ít nhất một lời.
 */
export function brief(lesson: Lesson, noi: ReadonlyMap<string, string>): Lesson | null {
  if (lesson.steps[0]?.chung === MO) return noi.has(MO) ? null : lesson;
  const old = (s: Step) => !!s.chung && noi.has(s.chung) && noi.get(s.chung) !== lesson.id;
  const keep = lesson.steps.flatMap((s, i) => (old(s) ? [] : [i]));
  if (keep.length === lesson.steps.length) return lesson;
  if (!keep.length) keep.push(0);
  const { read } = lesson;
  return { ...lesson, steps: keep.map((i) => lesson.steps[i]), read: read && ((k, loi, giong, huy) => read(keep[k], loi, giong, huy)) };
}

/** Cô chữa câu `r` ngay trong bài đọc: đi tới đâu, chỉ câu nào, nói gì. */
export function lessonOf({ r, lan = 0, explain, hint, sentences, isPoem, prompt, read }: {
  r: GradedAnswer; /** Em đã nghe mấy cách giải thích trước cách này (`useExplain`). */ lan?: number; explain?: Explain; hint?: HintState; sentences: Sentence[]; isPoem: boolean; prompt: string;
  /** Xin tiếng: câu đã chốt gọi theo số thứ tự lời, câu còn chờ sửa gọi theo chính lời đang hiện. */
  read?: (what: number | string, giong: string, huy?: AbortSignal) => Promise<Response>;
}): Lesson {
  const unit = isPoem ? "khổ" : "đoạn";
  if (r.trang_thai !== "cho_sua") {
    const ring = r.expected_evidence;
    const id = `${r.question_id}|${r.trang_thai}${lan ? `|${lan}` : ""}`;
    // Khen thì cô đứng ngay ở thanh bên, không ra khoanh. Bài lưu từ bản trước còn kèm lời giảng: chỉ lấy lời đầu.
    if (isRight(r)) return { id, steps: [{ say: r.loi_co?.[0]?.loi ?? solvedSay(r), at: null, pose: "khen" }], ring: [], whole: false, read: r.loi_co?.length ? read && ((i, _, giong, huy) => read(i, giong, huy)) : undefined };
    // Bài lưu từ bản trước chưa có `loi_co`.
    if (!r.loi_co?.length) return { id, steps: talk([solvedSay(r)]).map((say) => ({ say, at: ring[0] ?? null, pose: "chi" })), ring, whole: isPoem };
    const stops = stopsOf(r.loi_co.map((l) => l.loi));
    const steps = r.loi_co.map((l, i): Step => ({ cho: stops[i], say: l.loi, at: l.cau, pose: i === 0 ? "hoi" : l.cau === null ? "y" : "chi", chung: i > 0 ? common(l.loi) : r.trang_thai === "da_sua" ? undefined : l.loi }));
    return { id, steps, ring, whole: isPoem, chuaHieu: !explain?.het ? explain : explain.so > 1 ? { again: () => explain.replay((explain.dang + 1) % explain.so), busy: false, het: true } : undefined, read: read && ((i, _, giong, huy) => read(i, giong, huy)) };
  }
  const aloud: Lesson["read"] = read && ((_, loi, giong, huy) => read(loi, giong, huy));
  const now = hint?.now ?? (hint?.seen as 0 | 1 | 2 | 3 | undefined);
  const id = `${r.question_id}|goi-y-${now ?? 0}`;
  if (!hint || !now) return { id, steps: talk([openingSay(r, unit)]).map((say) => ({ say, at: null, pose: "hoi", chung: MO })), ring: [], whole: false, read: aloud };
  const { hinted, focusPara } = hintMarks(hint);
  if (now === 3) {
    const says = talk(hintSay(3, hint, r, unit, sentences, prompt).slice(1));
    const line = isPoem ? "dòng" : "câu";
    const steps: Step[] = hinted.slice(0, 4).map((at, k) => ({ say: put([LOI.chi[Math.min(k, 2)]], { dong: line }), at, pose: "chi", chung: LOI.chi[0] }));
    return { id, steps: [...steps, ...says.map((say, k): Step => ({ say, at: hinted[k % hinted.length] ?? null, pose: "chi", chung: common(say) }))], ring: hinted, whole: isPoem, read: aloud };
  }
  // Cô đi dọc đoạn cần đọc lại, từ câu đầu tới câu cuối.
  const para = sentences.flatMap((s, i) => (s.para === focusPara ? [i] : []));
  const says = talk(hintSay(now, hint, r, unit, sentences, prompt));
  const at = (k: number) => para[Math.round((k * (para.length - 1)) / Math.max(1, says.length - 1))] ?? null;
  return { id, steps: says.map((say, k) => ({ say, at: at(k), pose: para.length ? "chi" : "hoi", chung: common(say) })), ring: para, whole: true, one: true, read: aloud };
}
