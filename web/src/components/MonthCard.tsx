import { useState } from "react";
import { dayKey } from "../mission";
import type { Progress } from "../progress";
import { ChevronLeft, ChevronRight, Icon } from "./icons";
import { Sec } from "./Sec";

const WEEK = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];

/** Mỗi ngày trong tháng: số việc em đã làm (bài đọc, câu ôn). `lead`: số ô trống trước ngày 1, tuần bắt đầu thứ Hai. */
export function monthDays(p: Progress, year: number, month: number) {
  const count = new Map<string, number>();
  for (const x of [...p.attempts, ...(p.reviewLog ?? [])]) {
    const k = dayKey(new Date(x.at));
    count.set(k, (count.get(k) ?? 0) + 1);
  }
  const lead = (new Date(year, month, 1).getDay() + 6) % 7;
  const days = Array.from({ length: new Date(year, month + 1, 0).getDate() }, (_, i) => {
    const key = dayKey(new Date(year, month, i + 1));
    return { day: i + 1, key, n: count.get(key) ?? 0 };
  });
  return { lead, days };
}

const shade = (n: number) => (n === 0 ? 0 : n === 1 ? 1 : n <= 3 ? 2 : 3);

/** Lịch tháng tô ngày đã học, càng làm nhiều màu càng đậm. Số liệu lấy từ bài em làm trên máy này. */
export function MonthCard({ progress, now = new Date() }: { progress: Progress; now?: Date }) {
  const [back, setBack] = useState(0);
  const first = new Date(now.getFullYear(), now.getMonth() - back, 1);
  const { lead, days } = monthDays(progress, first.getFullYear(), first.getMonth());
  const today = dayKey(now);
  const learned = days.filter((d) => d.n > 0).length;
  const name = `Tháng ${first.getMonth() + 1}, ${first.getFullYear()}`;
  return (
    <Sec id="lich-hoc" title="Lịch học" tip="Ngày nào em làm bài hoặc ôn câu thì được tô, làm càng nhiều màu càng đậm." panel>
      <div className="month-head">
        <button type="button" className="icon-button theme-button" aria-label="Tháng trước" onClick={() => setBack(back + 1)}><Icon as={ChevronLeft} size={20} /></button>
        <p aria-live="polite"><b>{name}</b><span>{learned > 0 ? `Em học ${learned} ngày` : "Chưa có ngày học"}</span></p>
        <button type="button" className="icon-button theme-button" aria-label="Tháng sau" disabled={back === 0} onClick={() => setBack(back - 1)}><Icon as={ChevronRight} size={20} /></button>
      </div>
      <div className="month-week" aria-hidden="true">{WEEK.map((w) => <span key={w}>{w}</span>)}</div>
      <ol className="month" aria-label={name}>
        {days.map((d) => (
          <li key={d.key} data-shade={shade(d.n)} className={d.key === today ? "today" : undefined} style={d.day === 1 ? { gridColumnStart: lead + 1 } : undefined}>
            {d.day}
            {(d.n > 0 || d.key === today) && <span className="sr-only">{d.key === today ? ", hôm nay" : ""}{d.n > 0 ? `, làm ${d.n} lượt` : ""}</span>}
          </li>
        ))}
      </ol>
    </Sec>
  );
}
