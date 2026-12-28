import { useProgress } from "../store";
import { summaryLines, weeklySummary } from "../weekly";

/** Thẻ tổng kết tuần trước ở trang chủ: hiện từ thứ Hai tới khi em bấm "Em đã xem". */
export function WeekSummary() {
  const { progress, update } = useProgress();
  const s = weeklySummary(progress);
  if (!s || progress.summarySeen === s.week) return null;
  return (
    <section className="card stack week-summary" aria-labelledby="tuan-truoc">
      <h2 id="tuan-truoc">Tuần trước của em</h2>
      <Lines lines={summaryLines(s)} />
      <div><button type="button" className="btn sm" onClick={() => update((p) => ({ ...p, summarySeen: s.week }))}>Em đã xem</button></div>
    </section>
  );
}

/** Cùng nội dung ở trang Tiến độ, để xem lại sau khi đã đóng thẻ. */
export function LastWeek() {
  const { progress } = useProgress();
  const s = weeklySummary(progress);
  if (!s) return null;
  return (
    <section className="card" aria-labelledby="tuan-truoc">
      <h2 id="tuan-truoc">Tuần trước</h2>
      <Lines lines={summaryLines(s)} />
    </section>
  );
}

const Lines = ({ lines }: { lines: string[] }) => <ul className="week-lines">{lines.map((l) => <li key={l}>{l}</li>)}</ul>;
