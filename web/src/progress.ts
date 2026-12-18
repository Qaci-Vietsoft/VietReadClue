// Tiến độ của học sinh tự luyện, lưu ngay trên máy (localStorage), không gửi lên máy chủ.
//
// - Mức đọc 1–10, lên/xuống theo ngưỡng 90% / 70% như ReadTheory, nhưng chỉ xuống khi
//   hai bài liên tiếp dưới ngưỡng, để một bài kém không bị coi là "bị phạt".
// - Ôn câu sai theo khoảng 1, 3, 7 ngày (lặp lại ngắt quãng kiểu Anki, bản rút gọn).
// - Thống kê theo ô kỹ năng × thể loại để gợi ý bài tiếp theo vào chỗ yếu nhất.

import type { Genre, PassageSummary, Skill } from "./api";

export const PASS = 0.6;
export const UP = 0.9;
export const DOWN = 0.7;
export const REVIEW_DAYS = [1, 3, 7];
const DAY = 24 * 60 * 60 * 1000;

export interface AttemptResult {
  questionId: string;
  skill: Skill;
  score: number;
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

export interface Progress {
  version: 1;
  level: number | null;
  attempts: Attempt[];
  review: ReviewItem[];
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
    localStorage.setItem(KEY, JSON.stringify(p));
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
export function recordReview(p: Progress, questionId: string, correct: boolean, now = new Date()): Progress {
  const review = p.review.flatMap((item) => {
    if (item.questionId !== questionId) return [item];
    if (!correct) return [{ ...item, step: 0, due: addDays(now, REVIEW_DAYS[0]) }];
    const step = item.step + 1;
    return step >= REVIEW_DAYS.length ? [] : [{ ...item, step, due: addDays(now, REVIEW_DAYS[step]) }];
  });
  return { ...p, review };
}

export const dueReviews = (p: Progress, now = new Date()) => p.review.filter((r) => new Date(r.due) <= now);

export interface Cell {
  avg: number;
  n: number;
}

/// Điểm trung bình theo ô `kỹ năng|thể loại`.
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

/// Thể loại cần luyện nhất: thể loại chưa làm bài nào, nếu không thì thể loại có điểm thấp nhất.
export function weakestGenre(p: Progress, genres: Genre[]): Genre | null {
  if (!genres.length) return null;
  const m = mastery(p);
  const byGenre = genres.map((g) => {
    const cells = Object.entries(m).filter(([k]) => k.endsWith(`|${g}`)).map(([, c]) => c);
    const n = cells.reduce((s, c) => s + c.n, 0);
    const score = n ? cells.reduce((s, c) => s + c.avg * c.n, 0) / n : -1;
    return { g, score };
  });
  byGenre.sort((a, b) => a.score - b.score);
  return byGenre[0].g;
}

/// Bài gợi ý tiếp theo: gần mức hiện tại, chưa làm gần đây, ưu tiên thể loại yếu nhất.
export function recommend(passages: PassageSummary[], p: Progress): PassageSummary | null {
  if (!passages.length) return null;
  const level = p.level ?? 4;
  const recent = new Set(p.attempts.slice(-5).map((a) => a.passageId));
  const weak = weakestGenre(p, [...new Set(passages.map((x) => x.genre))]);
  const ranked = [...passages].sort((a, b) => rank(a) - rank(b));
  return ranked[0];

  function rank(x: PassageSummary) {
    return Math.abs(x.level - level) * 2 + (recent.has(x.id) ? 10 : 0) + (x.genre === weak ? -1.5 : 0);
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
