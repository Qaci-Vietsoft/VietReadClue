import { Link } from "react-router-dom";
import { dayKey } from "../mission";
import { currentLevel, streak, type Progress } from "../progress";
import { Check, Flame, Icon } from "./icons";

const NAMES = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];

/** Bảy ngày của tuần này (thứ Hai trước): ngày nào có làm bài hoặc ôn câu thì đánh dấu. */
export function weekDays(p: Progress, now = new Date()) {
  const did = new Set([...p.attempts, ...(p.reviewLog ?? [])].map((x) => dayKey(new Date(x.at))));
  const monday = now.getDate() - ((now.getDay() + 6) % 7);
  return NAMES.map((name, i) => {
    const key = dayKey(new Date(now.getFullYear(), now.getMonth(), monday + i));
    return { name, done: did.has(key), today: key === dayKey(now) };
  });
}

/** Thẻ "Tuần này" cạnh nhiệm vụ: ngày đã học so với mục tiêu tuần em chọn, chuỗi ngày và mức đọc. */
export function WeekCard({ progress }: { progress: Progress }) {
  const days = weekDays(progress);
  const done = days.filter((d) => d.done).length;
  const goal = progress.profile?.weeklyDays ?? 5;
  const run = streak(progress);
  const grade = progress.profile?.grade;
  return (
    <section className="card stack week-card" aria-labelledby="tuan-nay">
      <div>
        <h2 id="tuan-nay">Tuần này</h2>
        <p className="week-note">
          {done >= goal ? <>Em đã đạt mục tiêu <b>{goal} ngày</b>. Giỏi lắm!</> : <>Em đã học <b>{done}/{goal} ngày</b>.</>}
        </p>
      </div>
      <ol className="week">
        {days.map((d) => (
          <li key={d.name} className={`week-day${d.done ? " done" : ""}${d.today ? " today" : ""}`}>
            <span>{d.name}</span>
            <span className="week-mark">{d.done && <Icon as={Check} size={18} />}</span>
            <span className="sr-only">{d.done ? "đã học" : "chưa học"}{d.today ? ", hôm nay" : ""}</span>
          </li>
        ))}
      </ol>
      {run > 1 && <p className="week-streak"><Icon as={Flame} size={18} /> <span>Em học liền <b>{run} ngày</b> rồi!</span></p>}
      <div className="week-level">
        {progress.level !== null ? (
          <span>Mức đọc của em: <b>{progress.level}</b></span>
        ) : (
          <>
            <span>Em chưa xếp mức. Bài đang gợi ý {grade ? `theo lớp ${grade}, ` : ""}quanh mức {currentLevel(progress)}.</span>
            <Link className="btn sm" to="/xep-muc">Làm bài xếp mức (8 câu)</Link>
          </>
        )}
      </div>
    </section>
  );
}
