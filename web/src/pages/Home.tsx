import { Link, Navigate } from "react-router-dom";
import { api } from "../api";
import { useAsync } from "../components/common";
import { ExamInvite } from "../components/ExamInvite";
import { LessonShelf } from "../components/LiveInvite";
import { MissionCard } from "../components/MissionCard";
import { WeekCard } from "../components/WeekCard";
import { WeekSummary } from "../components/WeekSummary";
import { PassageRow } from "../components/PassageRow";
import { verseOf, VerseCard } from "../components/VerseCard";
import { SearchBox } from "../components/SearchBox";
import { Sec } from "../components/Sec";
import { dayKey, missionFor } from "../mission";
import { currentLevel, defaultProfile, type Profile } from "../progress";
import { useProgress } from "../store";

export function Home() {
  const { progress, update } = useProgress();
  const passages = useAsync(() => api.passages(), []);

  // Máy trống (chưa hồ sơ, chưa bài, chưa mức): đưa vào làm quen 3 bước trước mọi nội dung khác.
  if (!progress.profile && progress.attempts.length === 0 && progress.level === null) {
    return <Navigate to="/lam-quen" replace />;
  }

  // Ba bài gần mức của em, chưa làm và khác bài hôm nay.
  const today = missionFor(progress, dayKey(new Date()))?.passageId;
  const read = new Set(progress.attempts.map((a) => a.passageId));
  const level = currentLevel(progress);
  const others = today === undefined ? [] : (passages.data ?? [])
    .filter((p) => p.id !== today && !read.has(p.id))
    .sort((a, b) => Math.abs(a.level - level) - Math.abs(b.level - level))
    .slice(0, 3);

  const verse = verseOf(passages.data ?? [], new Date(), progress.profile?.grade, today);

  return (
    <div className="page">
      {!progress.profile && (
        // Tiến độ từ bản cũ, chưa có hồ sơ: mời chọn lớp và mục tiêu, không bắt buộc.
        <div className="notice invite" role="region" aria-label="Lời mời chọn lớp và mục tiêu">
          <span style={{ flex: 1, minWidth: "14rem" }}>Chọn lớp và mục tiêu để ReadClue gợi ý bài vừa sức em hơn.</span>
          <Link className="btn sm primary" to="/lam-quen">Chọn lớp và mục tiêu</Link>
          <button type="button" className="btn sm" onClick={() => update((p) => ({ ...p, profile: defaultProfile(null) }))}>
            Để sau
          </button>
        </div>
      )}
      <div className="page-head">
        <div>
          <h1>Chào em, <Greeting profile={progress.profile} /></h1>
          <p>{todayText()}</p>
        </div>
        <SearchBox />
      </div>
      <div className="home-grid">
        <div className="home-main">
          <MissionCard passages={passages.data} error={passages.error} onRetry={passages.reload} />
          <LessonShelf />
          {others.length > 0 && (
            <Sec id="bai-khac" title="Bài khác vừa sức" note={<Link to="/thu-vien">Xem cả thư viện</Link>}>
              <ul className="courses">{others.map((p) => <li key={p.id}><PassageRow p={p} /></li>)}</ul>
            </Sec>
          )}
        </div>
        <div className="home-side">
          <WeekCard progress={progress} />
          {verse && <VerseCard p={verse} />}
          <ExamInvite />
          <WeekSummary />
        </div>
      </div>
    </div>
  );
}

/** "Thứ Năm, 31 tháng 12". */
function todayText() {
  const t = new Date().toLocaleDateString("vi-VN", { weekday: "long", day: "numeric", month: "long" });
  return t.charAt(0).toUpperCase() + t.slice(1);
}

/** Lời chào theo lớp và mục tiêu. */
function Greeting({ profile }: { profile?: Profile }) {
  if (profile?.goal === "on_thi_10") return <>cùng ôn đọc hiểu vào lớp 10 nhé!</>;
  if (profile?.grade === 6 || profile?.grade === 7) return <>hôm nay mình đọc gì nào?</>;
  return <>cùng luyện đọc nhé!</>;
}
