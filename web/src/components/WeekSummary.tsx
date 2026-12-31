import { Sec } from "./Sec";
import { useProgress } from "../store";
import { summaryLines, weeklySummary } from "../weekly";

/** Thẻ tổng kết tuần trước ở trang chủ: hiện từ thứ Hai tới khi em bấm "Em đã xem". */
export function WeekSummary() {
  const { progress, update } = useProgress();
  const s = weeklySummary(progress);
  if (!s || progress.summarySeen === s.week) return null;
  return (
    <Sec id="tuan-truoc" title="Tuần trước của em" panel>
      <Lines lines={summaryLines(s)} />
      <div><button type="button" className="btn sm" onClick={() => update((p) => ({ ...p, summarySeen: s.week }))}>Em đã xem</button></div>
    </Sec>
  );
}

/** Cùng nội dung ở trang Tiến độ, để xem lại sau khi đã đóng thẻ. */
export function LastWeek() {
  const { progress } = useProgress();
  const s = weeklySummary(progress);
  if (!s) return null;
  return (
    <Sec id="tuan-truoc" title="Tuần trước" panel>
      <Lines lines={summaryLines(s)} />
    </Sec>
  );
}

const Lines = ({ lines }: { lines: string[] }) => <ul className="week-lines">{lines.map((l) => <li key={l}>{l}</li>)}</ul>;
