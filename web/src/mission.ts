// "Nhiệm vụ hôm nay" của học sinh tự luyện: một bài mới theo ô kỹ năng × thể loại yếu nhất và các
// câu sai đến hạn ôn, vừa số phút em chọn. Mọi thứ tính trên máy từ `Progress`, không gửi lên máy chủ.
//
// - Hàm thuần nhận `now` để test được ngày; "ngày" là ngày lịch theo giờ máy (YYYY-MM-DD).
// - Nhiệm vụ chọn một lần mỗi ngày và lưu trong `Progress.missions`, nên tải lại trang không đổi.
// - Trạng thái xong suy ra từ `attempts` và `reviewLog`, không lưu cờ: Practice/Review không phải sửa.
// - Chọn làm hai bước vì danh sách bài không có số âm tiết hay loại câu: `todayMission` chọn bài,
//   `applyEstimate` nhận chi tiết bài để ước lượng phút rồi mới chọn câu ôn vừa thời gian.
// - Mọi chữ hiện cho học sinh nằm ở cuối tệp để rà một chỗ: giọng khích lệ, không chê, không xếp hạng.

import type { Genre, PassageSummary, Question, Sentence, Skill } from "./api";
import { genreName, skillName } from "./labels";
import { KEEP_MISSION_DAYS, recommend, weakestCell, type MissionDay, type Progress, type ReviewItem, type WeakCell } from "./progress";

/// Hằng số ước lượng phút, một chỗ.
export const READ_SYLLABLES_PER_MIN = 150;
export const MCQ_MIN = 1;
export const SHORT_MIN = 3;
export const SHORT_VAN_DUNG_MIN = 5;
export const REVIEW_MIN = 2;
/// Số phút mỗi ngày khi học sinh chưa có hồ sơ (cùng mặc định của làm quen).
export const DEFAULT_MINUTES = 15;

export type Minutes = NonNullable<MissionDay["minutes"]>;

/// Ngày lịch theo giờ máy, dạng YYYY-MM-DD.
export function dayKey(d: Date): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

const endOfDay = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate(), 23, 59, 59, 999);

/// Số âm tiết của bài: tiếng Việt viết mỗi âm tiết một chữ, nên đếm các chữ tách theo khoảng trắng
/// (bỏ dấu câu đứng riêng như "–").
export function countSyllables(sentences: Pick<Sentence, "text">[]): number {
  return sentences.reduce((n, s) => n + s.text.split(/\s+/).filter((w) => /[\p{L}\p{N}]/u.test(w)).length, 0);
}

/// Phút cho một câu hỏi: trắc nghiệm 1, trả lời ngắn nhận biết/thông hiểu 3, trả lời ngắn vận dụng 5.
export const questionMinutes = (q: Pick<Question, "kind" | "skill">) =>
  q.kind === "mcq" ? MCQ_MIN : q.skill === "van_dung" ? SHORT_VAN_DUNG_MIN : SHORT_MIN;

/// Ước lượng phút, làm tròn lên ở từng phần: đọc, câu hỏi của bài mới, ôn.
export function estimateMinutes(syllables: number, questions: Pick<Question, "kind" | "skill">[], reviews = 0): Minutes {
  return {
    read: Math.ceil(syllables / READ_SYLLABLES_PER_MIN),
    questions: Math.ceil(questions.reduce((s, q) => s + questionMinutes(q), 0)),
    review: Math.ceil(reviews * REVIEW_MIN),
  };
}

export const totalMinutes = (m: Minutes) => m.read + m.questions + m.review;

/// Câu ôn cho nhiệm vụ: hạn ôn không muộn hơn cuối hôm nay, quá hạn lâu nhất trước, thêm từng câu khi
/// tổng phút (bài mới + ôn) chưa vượt số phút mỗi ngày. Bài mới luôn có nên không bị bỏ dù đã vượt.
export function pickReviews(review: ReviewItem[], now: Date, minutesPerDay: number, newMinutes: number): ReviewItem[] {
  const end = endOfDay(now).getTime();
  const due = review.filter((r) => new Date(r.due).getTime() <= end).sort((a, b) => a.due.localeCompare(b.due));
  const out: ReviewItem[] = [];
  for (const r of due) {
    if (newMinutes + REVIEW_MIN * (out.length + 1) > minutesPerDay) break;
    out.push(r);
  }
  return out;
}

export const minutesPerDay = (p: Progress) => p.profile?.minutesPerDay ?? DEFAULT_MINUTES;

export const missionFor = (p: Progress, day: string) => p.missions?.find((m) => m.day === day) ?? null;

function putMission(p: Progress, m: MissionDay): Progress {
  const rest = (p.missions ?? []).filter((x) => x.day !== m.day);
  return { ...p, missions: [...rest, m].sort((a, b) => a.day.localeCompare(b.day)).slice(-KEEP_MISSION_DAYS) };
}

/// Bài mới cho hôm nay: bài gợi ý theo ô yếu nhất, bỏ bài đã làm hôm nay và bài vừa bị gỡ.
/// Lý do chỉ giữ khi bài đúng thể loại của ô yếu nhất (bài có thể khác thể loại khi không có bài gần mức).
function pickNew(p: Progress, passages: PassageSummary[], today: string): { passageId: string | null; reason: WeakCell | null } {
  const doneToday = new Set(p.attempts.filter((a) => dayKey(new Date(a.at)) === today).map((a) => a.passageId));
  const fresh = passages.filter((x) => !doneToday.has(x.id));
  const pick = recommend(fresh.length ? fresh : passages, p);
  if (!pick) return { passageId: null, reason: null };
  const weak = weakestCell(p, [...new Set(passages.map((x) => x.genre))]);
  return { passageId: pick.id, reason: weak && weak.genre === pick.genre ? weak : null };
}

/// Nhiệm vụ hôm nay. Có rồi và bài vẫn còn trong kho thì trả lại nguyên; bài đã bị gỡ thì chọn bài
/// khác, giữ câu ôn. Chưa có thì chọn bài mới (câu ôn chọn sau ở `applyEstimate`).
/// `progress` khác null khi cần lưu. Kho trống thì không có nhiệm vụ.
export function todayMission(p: Progress, passages: PassageSummary[], now = new Date()): { mission: MissionDay | null; progress: Progress | null } {
  if (!passages.length) return { mission: null, progress: null };
  const today = dayKey(now);
  const old = missionFor(p, today);
  if (old && old.passageId && passages.some((x) => x.id === old.passageId)) return { mission: old, progress: null };

  const pick = pickNew(p, passages, today);
  const mission: MissionDay = old
    ? { ...old, ...pick, minutes: null } // bài bị gỡ: giữ câu ôn, ước lượng lại phần bài mới
    : { day: today, ...pick, reviewIds: [], minutes: null };
  return { mission, progress: putMission(p, mission) };
}

/// Ghi ước lượng phút khi chi tiết bài mới về. Lần ước lượng đầu tiên trong ngày cũng chọn câu ôn vừa
/// số phút; bài bị thay giữa ngày thì giữ câu ôn đã chọn.
export function applyEstimate(
  p: Progress,
  detail: { id: string; sentences: Pick<Sentence, "text">[]; questions: Pick<Question, "kind" | "skill">[] },
  now = new Date(),
): Progress {
  const m = missionFor(p, dayKey(now));
  if (!m || m.passageId !== detail.id || m.minutes) return p;
  const base = estimateMinutes(countSyllables(detail.sentences), detail.questions);
  const reviewIds = m.reviewIds.length
    ? m.reviewIds
    : pickReviews(p.review, now, minutesPerDay(p), base.read + base.questions).map((r) => r.questionId);
  return putMission(p, { ...m, reviewIds, minutes: { ...base, review: reviewIds.length * REVIEW_MIN } });
}

export interface MissionStatus {
  newDone: boolean;
  /// Câu ôn của nhiệm vụ còn cần hiện (bỏ câu đã gỡ khỏi hàng ôn mà chưa ôn hôm nay).
  reviews: { item: ReviewItem | null; questionId: string; done: boolean }[];
  allDone: boolean;
  /// Bài mới đã làm từ trước hôm nay: hiện "Làm lại để củng cố".
  redo: boolean;
}

/// Trạng thái xong suy ra: bài mới xong khi có lần làm bài đó trong ngày; câu ôn xong khi nhật ký ôn
/// có câu đó trong ngày.
export function missionStatus(p: Progress, m: MissionDay): MissionStatus {
  const sameDay = (at: string) => dayKey(new Date(at)) === m.day;
  const newDone = !!m.passageId && p.attempts.some((a) => a.passageId === m.passageId && sameDay(a.at));
  const redo = !!m.passageId && p.attempts.some((a) => a.passageId === m.passageId && dayKey(new Date(a.at)) < m.day);
  const reviewed = new Set((p.reviewLog ?? []).filter((l) => sameDay(l.at)).map((l) => l.questionId));
  const reviews = m.reviewIds
    .map((id) => ({ questionId: id, item: p.review.find((r) => r.questionId === id) ?? null, done: reviewed.has(id) }))
    .filter((r) => r.done || r.item);
  return { newDone, reviews, allDone: newDone && reviews.every((r) => r.done), redo };
}

// ---- Chữ hiện cho học sinh (rà một chỗ: khích lệ, không chê, không xếp hạng hay so sánh) ----

/// Tên thể loại đứng sau "trong"/"thử": "văn nghị luận", "văn bản thông tin", "truyện", "thơ".
export const genreInText: Record<Genre, string> = {
  nghi_luan: "văn nghị luận",
  thong_tin: "văn bản thông tin",
  truyen: "truyện",
  tho: "thơ",
};
const skillInText = (s: Skill) => skillName[s].toLowerCase();

/// Lý do chọn bài mới.
export function reasonText(reason: WeakCell | null): string {
  if (!reason) return "Bài vừa mức đọc của em.";
  const g = genreInText[reason.genre];
  if (reason.reason === "chua_thu") return `${g[0].toUpperCase()}${g.slice(1)} là thể loại em chưa thử.`;
  if (reason.reason === "o_yeu" && reason.skill) return `Em còn yếu ở câu ${skillInText(reason.skill)} trong ${g}.`;
  return `Em mới làm ít bài ${genreName[reason.genre].toLowerCase()}, thêm một bài để gợi ý sát hơn.`;
}

export const MISSION_TEXT = {
  title: "Nhiệm vụ hôm nay",
  estimating: "Đang ước lượng thời gian…",
  noEstimate: "Chưa ước lượng được thời gian.",
  about: (n: number) => `Khoảng ${n} phút`,
  newPassage: "Bài mới",
  redo: "Làm lại để củng cố",
  review: "Ôn lại",
  noReview: "Hôm nay chưa có câu cần ôn.",
  start: "Bắt đầu",
  reviewThis: "Ôn câu này",
  done: "Đã xong",
  allDone: "Đã xong nhiệm vụ hôm nay.",
  more: "Muốn luyện thêm thì chọn một bài, không bắt buộc.",
  moreLink: "Luyện thêm",
  emptyKho: "Kho chưa có bài đọc nào. Thầy cô sẽ thêm bài sớm.",
  loading: "Đang chuẩn bị nhiệm vụ…",
} as const;
