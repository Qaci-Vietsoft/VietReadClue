// Tổng kết tuần, tính trọn trên máy từ tiến độ đã lưu. Tuần từ thứ Hai đến Chủ nhật theo giờ máy.
import { genreInText, dayKey } from "./mission";
import { PASS, type Progress } from "./progress";
import { pct, skillName } from "./labels";
import type { Genre, Skill } from "./api";

/** Ô kỹ năng × thể loại có ít câu hơn ngưỡng này thì chưa nhận xét. */
const MIN_CELL = 3;

/** Ngày thứ Hai (`YYYY-MM-DD`) của tuần chứa `d`; `back` lùi số tuần. */
export function weekKey(d: Date, back = 0): string {
  return dayKey(new Date(d.getFullYear(), d.getMonth(), d.getDate() - ((d.getDay() + 6) % 7) - 7 * back));
}

export interface WeeklySummary {
  week: string;
  days: number;
  goal: number;
  passages: number;
  questions: number;
  fixed: number;
  mastered: number;
  best: { skill: Skill; genre: Genre; from: number; to: number } | null;
  weakest: { skill: Skill; genre: Genre; avg: number } | null;
}

type Cells = Map<string, { sum: number; n: number }>;

function cellsOf(p: Progress, week: string): Cells {
  const out: Cells = new Map();
  for (const a of p.attempts) {
    if (weekKey(new Date(a.at)) !== week) continue;
    for (const r of a.results) {
      const k = `${r.skill}|${a.genre}`;
      const c = out.get(k) ?? { sum: 0, n: 0 };
      out.set(k, { sum: c.sum + r.score, n: c.n + 1 });
    }
  }
  return out;
}

const enough = (c: Cells) => [...c].filter(([, v]) => v.n >= MIN_CELL).map(([k, v]) => ({ k, avg: v.sum / v.n }));
const split = (k: string) => { const [skill, genre] = k.split("|"); return { skill: skill as Skill, genre: genre as Genre }; };

/** Tổng kết tuần trước tuần chứa `now`; `null` khi tuần đó không làm bài nào. */
export function weeklySummary(p: Progress, now = new Date()): WeeklySummary | null {
  const week = weekKey(now, 1);
  const inWeek = (at: string) => weekKey(new Date(at)) === week;
  const attempts = p.attempts.filter((a) => inWeek(a.at));
  if (attempts.length === 0) return null;
  const reviews = (p.reviewLog ?? []).filter((r) => inWeek(r.at));
  const cells = enough(cellsOf(p, week));
  const before = new Map(enough(cellsOf(p, weekKey(now, 2))).map((c) => [c.k, c.avg]));
  const gains = cells.flatMap((c) => { const from = before.get(c.k); return from !== undefined && c.avg > from ? [{ ...split(c.k), from, to: c.avg }] : []; });
  const low = [...cells].sort((a, b) => a.avg - b.avg)[0];
  const results = attempts.flatMap((a) => a.results);
  return {
    week,
    days: new Set([...attempts, ...reviews].map((x) => dayKey(new Date(x.at)))).size,
    goal: p.profile?.weeklyDays ?? 5,
    passages: attempts.length,
    questions: results.length,
    fixed: results.filter((r) => r.score < PASS && (r.revisedScore ?? 0) >= PASS).length,
    mastered: reviews.filter((r) => r.graduated).length,
    best: gains.sort((a, b) => b.to - b.from - (a.to - a.from))[0] ?? null,
    weakest: low && low.avg < 0.8 ? { ...split(low.k), avg: low.avg } : null,
  };
}

/** Lời tổng kết ghép từ số liệu. Không chê, không xếp hạng, không so với bạn khác. */
export function summaryLines(s: WeeklySummary): string[] {
  const cell = (c: { skill: Skill; genre: Genre }) => `${skillName[c.skill].toLowerCase()} khi đọc ${genreInText[c.genre]}`;
  const lines = [`Em học ${s.days}/${s.goal} ngày, làm ${s.passages} bài với ${s.questions} câu hỏi.`];
  if (s.fixed > 0) lines.push(`Em tự sửa đúng ${s.fixed} câu sau khi làm chưa đạt.`);
  if (s.mastered > 0) lines.push(`Em đã thuộc ${s.mastered} câu ôn.`);
  if (s.best) lines.push(`Em tiến bộ nhất ở câu ${cell(s.best)}: từ ${pct(s.best.from)} lên ${pct(s.best.to)}.`);
  if (s.weakest) lines.push(`Tuần này em thử luyện thêm câu ${cell(s.weakest)} nhé.`);
  if (!s.best && !s.weakest) lines.push("Phần kỹ năng chưa đủ bài để nhận xét.");
  return lines;
}
