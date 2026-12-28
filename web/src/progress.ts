// Tiến độ của học sinh tự luyện, lưu ngay trên máy (localStorage), không gửi lên máy chủ.
//
// - Mức đọc 1–10, lên/xuống theo ngưỡng 90% / 70% như ReadTheory, nhưng chỉ xuống khi
//   hai bài liên tiếp dưới ngưỡng, để một bài kém không bị coi là "bị phạt".
// - Ôn câu sai theo khoảng 1, 3, 7 ngày (lặp lại ngắt quãng kiểu Anki, bản rút gọn).
// - Thống kê theo ô kỹ năng × thể loại để gợi ý bài tiếp theo vào chỗ yếu nhất.
// - Mọi thống kê, lên/xuống mức và hàng ôn dùng điểm lần đầu (`score`); điểm sau sửa
//   (`revisedScore`) chỉ để đếm câu sửa được.
// - Hồ sơ làm quen (lớp, mục tiêu, số phút) cũng chỉ lưu ở đây, không gửi lên máy chủ.

import type { Genre, PassageSummary, Skill } from "./api";

export const PASS = 0.6;
export const UP = 0.9;
export const DOWN = 0.7;
export const REVIEW_DAYS = [1, 3, 7];
const DAY = 24 * 60 * 60 * 1000;

/// Ô yếu nhất chỉ xét ô có ít nhất ngần này câu (cùng quy tắc T30 dùng cho dữ liệu lớp).
export const MIN_OBS = 3;
/// Giữ nhiệm vụ 14 ngày gần nhất và 200 lần ôn gần nhất để dữ liệu trên máy không phình.
export const KEEP_MISSION_DAYS = 14;
export const KEEP_REVIEW_LOG = 200;
/// Kho đề thật: giữ 1000 câu và 200 đề gần nhất.
export const KEEP_BANK_QUESTIONS = 1000;
export const KEEP_BANK_EXAMS = 200;

export interface AttemptResult {
  questionId: string;
  skill: Skill;
  /// Điểm lần đầu: thống kê, lên/xuống mức và hàng ôn chỉ đọc trường này.
  score: number;
  /// Điểm sau khi học sinh sửa (T26). Không làm đổi mức, thống kê hay hàng ôn.
  revisedScore?: number;
  /// Loại câu; bài cũ không có thì coi là không rõ.
  kind?: "mcq" | "short";
}

export interface Attempt {
  passageId: string;
  title: string;
  genre: Genre;
  level: number;
  at: string;
  score: number;
  results: AttemptResult[];
}

export interface ReviewItem {
  questionId: string;
  passageId: string;
  title: string;
  skill: Skill;
  step: number;
  due: string;
}

export type Grade = 6 | 7 | 8 | 9;
export type Goal = "on_thi_10" | "moi_ngay";
export type DailyMinutes = 10 | 15 | 20 | 30;

export const GRADES: Grade[] = [6, 7, 8, 9];
export const MINUTES: DailyMinutes[] = [10, 15, 20, 30];

/// Hồ sơ làm quen: không có tên, tuổi hay trường.
export interface Profile {
  grade: Grade | null;
  goal: Goal;
  minutesPerDay: DailyMinutes;
  /// Số ngày mục tiêu mỗi tuần, 3–7.
  weeklyDays: number;
  /// "done": đã chọn ít nhất một mục; "skipped": bỏ qua hết.
  status: "done" | "skipped";
  at: string;
}

/// Ô kỹ năng × thể loại cần luyện nhất và lý do: thể loại chưa thử, ô yếu (đủ câu), hoặc chưa đủ câu.
export interface WeakCell {
  genre: Genre;
  skill: Skill | null;
  reason: "chua_thu" | "o_yeu" | "chua_du";
}

/// Một câu đề thật đã làm (luyện theo dạng, hoặc trong một đề thật): điểm theo thang của câu.
export interface BankQuestionRecord {
  id: string;
  dang: string;
  diem: number;
  toi_da: number;
  /// ISO.
  ngay: string;
  ma_de: string;
}

/// Một đề thật đã làm: điểm theo thang của đề.
export interface BankExamRecord {
  ma: string;
  diem: number;
  tong: number;
  ngay: string;
}

/// Nhiệm vụ của một ngày (T34-2 điền).
export interface MissionDay {
  day: string;
  passageId: string | null;
  reason: WeakCell | null;
  reviewIds: string[];
  minutes: { read: number; questions: number; review: number } | null;
}

/// Một lần ôn câu sai: đúng/sai, và câu đã thuộc (rời hàng ôn) hay chưa.
export interface ReviewLog {
  questionId: string;
  at: string;
  correct: boolean;
  graduated: boolean;
}

export interface Progress {
  version: 1;
  level: number | null;
  attempts: Attempt[];
  review: ReviewItem[];
  // Các trường dưới đây là tuỳ chọn: tiến độ lưu từ bản cũ không có vẫn đọc được.
  profile?: Profile;
  missions?: MissionDay[];
  reviewLog?: ReviewLog[];
  /// Tuần (ngày thứ Hai) mà học sinh đã đóng thẻ tổng kết.
  summarySeen?: string;
  /// Kho đề thật (T38-4): câu đã làm theo dạng và đề thật đã làm. Chỉ lưu trên máy.
  bankQuestions?: BankQuestionRecord[];
  bankExams?: BankExamRecord[];
}

export type LevelChange = { from: number; to: number } | null;

export const empty = (): Progress => ({ version: 1, level: null, attempts: [], review: [] });

const KEY = "readclue.progress.v1";

export function load(): Progress {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return empty();
    const p = JSON.parse(raw) as Progress;
    return p.version === 1 ? p : empty();
  } catch {
    return empty();
  }
}

export function save(p: Progress): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(trim(p)));
  } catch {
    // Trình duyệt chặn lưu (chế độ riêng tư): vẫn luyện được, chỉ không nhớ tiến độ.
  }
}

export function clearAll(): void {
  try {
    localStorage.removeItem(KEY);
  } catch {
    /* bỏ qua */
  }
}

/// Cắt phần lịch sử phụ trước khi ghi: 14 ngày nhiệm vụ, 200 lần ôn, 1000 câu và 200 đề thật gần nhất.
export function trim(p: Progress): Progress {
  const out = { ...p };
  if (p.missions && p.missions.length > KEEP_MISSION_DAYS) out.missions = p.missions.slice(-KEEP_MISSION_DAYS);
  if (p.reviewLog && p.reviewLog.length > KEEP_REVIEW_LOG) out.reviewLog = p.reviewLog.slice(-KEEP_REVIEW_LOG);
  if (p.bankQuestions && p.bankQuestions.length > KEEP_BANK_QUESTIONS) out.bankQuestions = p.bankQuestions.slice(-KEEP_BANK_QUESTIONS);
  if (p.bankExams && p.bankExams.length > KEEP_BANK_EXAMS) out.bankExams = p.bankExams.slice(-KEEP_BANK_EXAMS);
  return out;
}

export const defaultGoal = (grade: Grade | null): Goal => (grade === 9 ? "on_thi_10" : "moi_ngay");

/// Hồ sơ mặc định khi học sinh bỏ qua: luyện mỗi ngày (lớp 9 thì ôn thi vào 10), 15 phút, 5 ngày/tuần.
export function defaultProfile(grade: Grade | null = null, now = new Date()): Profile {
  return { grade, goal: defaultGoal(grade), minutesPerDay: 15, weeklyDays: 5, status: "skipped", at: now.toISOString() };
}

/// Lớp 6–7 chưa ôn thi vào 10 thì giao diện bớt nhắc đề thi (Kho đề vẫn mở được). Em nào tự chọn mục
/// tiêu "Ôn thi vào 10" thì hiện đủ như lớp 8–9.
export function lowKeyExams(p: Progress): boolean {
  const grade = p.profile?.grade;
  return (grade === 6 || grade === 7) && p.profile?.goal !== "on_thi_10";
}

/// Mức mặc định theo lớp khi chưa xếp mức: lớp 6 → 2, 7 → 4, 8 → 6, 9 → 8 (cùng ánh xạ của T25).
export const defaultLevelForGrade = (grade: Grade) => 2 * (grade - 5);

/// Mức dùng để gợi ý: mức đã xếp; chưa có thì mức mặc định theo lớp; chưa chọn lớp thì mức chung 4.
export function currentLevel(p: Progress): number {
  if (p.level !== null) return p.level;
  const grade = p.profile?.grade;
  return grade ? defaultLevelForGrade(grade) : 4;
}

const addDays = (now: Date, days: number) => new Date(now.getTime() + days * DAY).toISOString();

/// Ghi một bài luyện: thêm câu sai vào hàng ôn, rồi xét lên/xuống mức.
export function recordAttempt(p: Progress, attempt: Attempt, now = new Date()): { progress: Progress; change: LevelChange } {
  let review = [...p.review];
  for (const r of attempt.results) {
    if (r.score < PASS) {
      review = review.filter((x) => x.questionId !== r.questionId);
      review.push({ questionId: r.questionId, passageId: attempt.passageId, title: attempt.title, skill: r.skill, step: 0, due: addDays(now, REVIEW_DAYS[0]) });
    }
  }
  const attempts = [...p.attempts, attempt].slice(-200);
  const next: Progress = { ...p, attempts, review };
  const level = adjustLevel(next);
  const change = p.level !== null && level !== p.level ? { from: p.level, to: level } : null;
  return { progress: { ...next, level: next.level === null ? null : level }, change };
}

/// Mức mới sau bài vừa làm. Chỉ xét các bài ở đúng mức hiện tại.
export function adjustLevel(p: Progress): number {
  if (p.level === null) return 0;
  const atLevel = p.attempts.filter((a) => a.level === p.level);
  const last = atLevel.slice(-3);
  if (last.length >= 2 && avg(last.map((a) => a.score)) >= UP) return Math.min(10, p.level + 1);
  const lastTwo = atLevel.slice(-2);
  if (lastTwo.length === 2 && lastTwo.every((a) => a.score < DOWN)) return Math.max(1, p.level - 1);
  return p.level;
}

/// Ghi một lần ôn: đúng thì giãn khoảng (1 → 3 → 7 ngày, xong thì bỏ khỏi hàng ôn), sai thì về đầu.
/// Ghi thêm vào nhật ký ôn để nhiệm vụ và tổng kết tuần biết câu nào đã ôn, câu nào đã thuộc.
export function recordReview(p: Progress, questionId: string, correct: boolean, now = new Date()): Progress {
  let graduated = false;
  const review = p.review.flatMap((item) => {
    if (item.questionId !== questionId) return [item];
    if (!correct) return [{ ...item, step: 0, due: addDays(now, REVIEW_DAYS[0]) }];
    const step = item.step + 1;
    if (step >= REVIEW_DAYS.length) {
      graduated = true;
      return [];
    }
    return [{ ...item, step, due: addDays(now, REVIEW_DAYS[step]) }];
  });
  const log: ReviewLog = { questionId, at: now.toISOString(), correct, graduated };
  return { ...p, review, reviewLog: [...(p.reviewLog ?? []), log].slice(-KEEP_REVIEW_LOG) };
}

/// Ghi điểm sau sửa của một câu ở lần làm gần nhất của bài. Không đổi điểm lần đầu, mức hay hàng ôn.
export function recordRevision(p: Progress, passageId: string, questionId: string, revisedScore: number): Progress {
  const i = p.attempts.map((a) => a.passageId).lastIndexOf(passageId);
  if (i < 0) return p;
  const attempts = [...p.attempts];
  attempts[i] = {
    ...attempts[i],
    results: attempts[i].results.map((r) => (r.questionId === questionId ? { ...r, revisedScore } : r)),
  };
  return { ...p, attempts };
}

/// Câu sửa được: lần đầu chưa đạt, sau khi sửa thì đạt.
export const isFixed = (r: AttemptResult) => r.score < PASS && (r.revisedScore ?? 0) >= PASS;
export const fixedCount = (attempts: Attempt[]) => attempts.reduce((n, a) => n + a.results.filter(isFixed).length, 0);

export const dueReviews = (p: Progress, now = new Date()) => p.review.filter((r) => new Date(r.due) <= now);

export interface Cell {
  avg: number;
  n: number;
}

/// Điểm trung bình theo ô `kỹ năng|thể loại`, tính bằng điểm lần đầu.
export function mastery(p: Progress): Record<string, Cell> {
  const sums: Record<string, { s: number; n: number }> = {};
  for (const a of p.attempts) {
    for (const r of a.results) {
      const k = `${r.skill}|${a.genre}`;
      sums[k] ??= { s: 0, n: 0 };
      sums[k].s += r.score;
      sums[k].n += 1;
    }
  }
  return Object.fromEntries(Object.entries(sums).map(([k, v]) => [k, { avg: v.s / v.n, n: v.n }]));
}

/// Thứ tự khi nhiều thể loại chưa thử: dạng gặp nhiều ở đề vào 10 trước, để kết quả ổn định.
const UNTRIED_ORDER: Genre[] = ["nghi_luan", "thong_tin", "truyen", "tho"];
/// Khi hoà điểm và số câu: vận dụng trước, rồi thông hiểu, nhận biết.
const SKILL_ORDER: Skill[] = ["van_dung", "thong_hieu", "nhan_biet"];

/// Ô kỹ năng × thể loại cần luyện nhất trong các thể loại có trong kho:
/// 1. Thể loại chưa làm câu nào → "chua_thu".
/// 2. Ô có ít nhất MIN_OBS câu, điểm lần đầu trung bình thấp nhất (hoà thì nhiều câu hơn,
///    rồi vận dụng → thông hiểu → nhận biết) → "o_yeu".
/// 3. Chưa ô nào đủ câu → thể loại có ít câu nhất (hoà thì điểm thấp hơn) → "chua_du".
export function weakestCell(p: Progress, genres: Genre[]): WeakCell | null {
  if (!genres.length) return null;
  const inKho = new Set(genres);
  const cells = Object.entries(mastery(p))
    .map(([k, c]) => {
      const [skill, genre] = k.split("|") as [Skill, Genre];
      return { skill, genre, ...c };
    })
    .filter((c) => inKho.has(c.genre));

  const tried = new Set(cells.map((c) => c.genre));
  const untried = [...inKho].filter((g) => !tried.has(g)).sort((a, b) => UNTRIED_ORDER.indexOf(a) - UNTRIED_ORDER.indexOf(b));
  if (untried.length) return { genre: untried[0], skill: null, reason: "chua_thu" };

  const enough = cells.filter((c) => c.n >= MIN_OBS);
  if (enough.length) {
    enough.sort((a, b) => a.avg - b.avg || b.n - a.n || SKILL_ORDER.indexOf(a.skill) - SKILL_ORDER.indexOf(b.skill));
    return { genre: enough[0].genre, skill: enough[0].skill, reason: "o_yeu" };
  }

  const byGenre = [...inKho].map((g) => {
    const cs = cells.filter((c) => c.genre === g);
    const n = cs.reduce((s, c) => s + c.n, 0);
    return { g, n, avg: cs.reduce((s, c) => s + c.avg * c.n, 0) / n };
  });
  byGenre.sort((a, b) => a.n - b.n || a.avg - b.avg || UNTRIED_ORDER.indexOf(a.g) - UNTRIED_ORDER.indexOf(b.g));
  return { genre: byGenre[0].g, skill: null, reason: "chua_du" };
}

/// Thể loại cần luyện nhất: thể loại của ô yếu nhất (giữ cho chỗ gọi cũ).
export function weakestGenre(p: Progress, genres: Genre[]): Genre | null {
  return weakestCell(p, genres)?.genre ?? null;
}

/// Bài gợi ý tiếp theo: gần mức hiện tại (hoặc mức mặc định theo lớp), chưa làm gần đây, ưu tiên
/// thể loại của ô yếu nhất; thêm điểm phụ nhỏ theo mục tiêu: ôn thi vào 10 → văn bản lớp 9,
/// luyện mỗi ngày → văn bản đúng lớp đã chọn.
export function recommend(passages: PassageSummary[], p: Progress): PassageSummary | null {
  if (!passages.length) return null;
  const level = currentLevel(p);
  const recent = new Set(p.attempts.slice(-5).map((a) => a.passageId));
  const weak = weakestGenre(p, [...new Set(passages.map((x) => x.genre))]);
  const goalGrade = p.profile ? (p.profile.goal === "on_thi_10" ? 9 : p.profile.grade) : null;
  const ranked = [...passages].sort((a, b) => rank(a) - rank(b));
  return ranked[0];

  function rank(x: PassageSummary) {
    return (
      Math.abs(x.level - level) * 2 +
      (recent.has(x.id) ? 10 : 0) +
      (x.genre === weak ? -1.5 : 0) +
      (goalGrade !== null && x.grade === goalGrade ? -0.5 : 0)
    );
  }
}

/// Đề xếp mức kiểu bậc thang: đúng thì nhảy lên khó hơn, sai thì lùi xuống dễ hơn.
/// `items` đã xếp theo độ khó tăng dần. Trả về chỉ số câu tiếp theo, hoặc null khi xong.
export function nextPlacementIndex(levels: number[], answered: { index: number; correct: boolean }[], maxItems = 8): number | null {
  if (answered.length >= Math.min(maxItems, levels.length)) return null;
  const used = new Set(answered.map((a) => a.index));
  if (!answered.length) return pickNear(Math.floor((levels.length - 1) / 2));
  const last = answered[answered.length - 1];
  return pickNear(last.correct ? last.index + 2 : last.index - 1, last.correct ? 1 : -1);

  function pickNear(target: number, prefer: 1 | -1 = 1): number | null {
    const t = Math.max(0, Math.min(levels.length - 1, target));
    for (let d = 0; d < levels.length; d++) {
      for (const i of [t + prefer * d, t - prefer * d]) {
        if (i >= 0 && i < levels.length && !used.has(i)) return i;
      }
    }
    return null;
  }
}

/// Mức sau đề xếp mức: mức cao nhất L mà ở các câu có mức ≤ L học sinh đúng ít nhất 70%.
export function placementLevel(results: { level: number; correct: boolean }[]): number {
  if (!results.length) return 3;
  const levels = [...new Set(results.map((r) => r.level))].sort((a, b) => a - b);
  let best = Math.max(1, levels[0] - 1);
  for (const L of levels) {
    const upTo = results.filter((r) => r.level <= L);
    if (upTo.filter((r) => r.correct).length / upTo.length >= DOWN) best = L;
  }
  return best;
}

/// Số ngày liên tiếp (tính tới hôm nay hoặc hôm qua) có làm bài.
export function streak(p: Progress, now = new Date()): number {
  const days = new Set(p.attempts.map((a) => dayKey(new Date(a.at))));
  let d = new Date(now);
  if (!days.has(dayKey(d))) d = new Date(d.getTime() - DAY);
  let n = 0;
  while (days.has(dayKey(d))) {
    n++;
    d = new Date(d.getTime() - DAY);
  }
  return n;
}

const dayKey = (d: Date) => `${d.getFullYear()}-${d.getMonth()}-${d.getDate()}`;
const avg = (xs: number[]) => xs.reduce((s, x) => s + x, 0) / xs.length;
