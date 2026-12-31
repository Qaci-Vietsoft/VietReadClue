import { MonthCard } from "../components/MonthCard";
import type { ReactNode } from "react";
import type { LucideIcon } from "lucide-react";
import { Link } from "react-router-dom";
import type { Genre, Skill } from "../api";
import {
  clearAll, defaultProfile, dueReviews, empty, GRADES, lowKeyExams, mastery, MIN_OBS, MINUTES, streak, weakestGenre,
  type Attempt, type DailyMinutes, type Goal, type Grade, type Profile,
} from "../progress";
import { GENRES, GOAL_NAME, genreName, pct, scoreTone, skillName, SKILLS } from "../labels";
import { genreInText } from "../mission";
import { useProgress } from "../store";
import { clearAll as clearExams, formatPoints } from "../exam";
import { typeName, weakTypes } from "../examBank";
import { LastWeek } from "../components/WeekSummary";
import { GenreTile } from "../components/GenreIcon";
import { BookOpen, Flame, Gauge, Icon, RotateCcw } from "../components/icons";
import { Ring } from "../components/Ring";
import { Sec } from "../components/Sec";

/** Điểm trung bình thành chữ em hiểu ngay; màu đi kèm chữ, không dùng đỏ cho phần còn yếu. */
function rating(avg: number) {
  const tone = scoreTone(avg);
  return { tone, text: { good: "Tốt", mid: "Khá", low: "Cần luyện thêm" }[tone] };
}

const SKILL_HINT: Record<Skill, string> = {
  nhan_biet: "Tìm thông tin có sẵn trong bài",
  thong_hieu: "Hiểu ý nghĩa, giải thích vì sao",
  van_dung: "Nêu ý kiến, liên hệ với bản thân",
};

/** Gộp các ô kỹ năng × thể loại theo một chiều, tính theo số câu. */
export function summarize(cells: Record<string, { avg: number; n: number }>, match: (skill: string, genre: string) => boolean) {
  let sum = 0;
  let n = 0;
  for (const [k, c] of Object.entries(cells)) {
    const [skill, genre] = k.split("|");
    if (!match(skill, genre)) continue;
    sum += c.avg * c.n;
    n += c.n;
  }
  return n ? { avg: sum / n, n } : null;
}

export function ProgressPage() {
  const { progress, update } = useProgress();
  const cells = mastery(progress);
  const weak = progress.attempts.length ? weakestGenre(progress, GENRES) : null;
  const due = dueReviews(progress).length;
  const run = streak(progress);

  return (
    <div className="page progress-page">
      <h1>Tiến độ của em</h1>
      <dl className="stats">
        <div data-genre="truyen"><dt>Bài đã làm</dt><dd>{progress.attempts.length}<StatIcon as={BookOpen} /></dd></div>
        <div data-genre="nghi_luan"><dt>Số ngày học liền</dt><dd>{run}<StatIcon as={Flame} /></dd></div>
        <div data-genre="de"><dt>Mức đọc</dt><dd>{progress.level !== null ? <>{progress.level}<small> trên 10</small></> : <Link to="/xep-muc">Xếp mức</Link>}<StatIcon as={Gauge} /></dd></div>
        <div data-genre="tho"><dt>Câu cần ôn hôm nay</dt><dd>{due}{due > 0 && <Link className="stat-link" to="/on-tap">Ôn ngay</Link>}<StatIcon as={RotateCcw} /></dd></div>
      </dl>

      {progress.attempts.length === 0 ? (
        <Sec id="chua-co-bai" title="Em chưa làm bài nào" panel>
          <p>Làm xong bài đầu tiên, em sẽ thấy mình đọc tốt thể loại nào và nên luyện thêm gì.</p>
          <div><Link className="btn primary" to="/thu-vien">Chọn bài đầu tiên</Link></div>
        </Sec>
      ) : (
        <>
          <div className="progress-grid">
          <Overall attempts={progress.attempts} avg={summarize(cells, () => true)} />
          <Recent attempts={progress.attempts} />
          <MonthCard progress={progress} />
          <Sec id="theo-the-loai" title="Em đọc tốt thể loại nào?" panel>
            <ul className="ratings">
              {GENRES.map((g) => (
                <Rating key={g} genre={g} name={genreName[g]} data={summarize(cells, (_, x) => x === g)}
                  empty={<Link to={`/thu-vien?the-loai=${g}`} aria-label={`Đọc thử ${genreInText[g]}`}>Đọc thử</Link>} />
              ))}
            </ul>
            {weak && (
              <div className="notice next-step">
                <span>Tiếp theo, em nên đọc thêm <b>{genreInText[weak]}</b>.</span>
                <Link className="btn primary" to={`/thu-vien?the-loai=${weak}`}>Chọn bài</Link>
              </div>
            )}
          </Sec>
          <Sec id="theo-ky-nang" title="Em trả lời tốt loại câu nào?" panel>
            <ul className="ratings">
              {SKILLS.map((k) => (
                <Rating key={k} name={skillName[k]} hint={SKILL_HINT[k]} data={summarize(cells, (x) => x === k)} />
              ))}
            </ul>
          </Sec>
          </div>

          <LastWeek />

          <Sec id="bai-gan-day" title="Bài gần đây" panel>
            <ul className="recent">
              {[...progress.attempts].reverse().slice(0, 8).map((a, i) => {
                const m = rating(a.score);
                return (
                  <li key={i} data-genre={a.genre}>
                    <GenreTile genre={a.genre} />
                    <span className="recent-body">
                      <b>{a.title}</b>
                      <span className="muted small"><span className="genre-word">{genreName[a.genre]}</span>, ngày {new Date(a.at).toLocaleDateString("vi-VN", { day: "numeric", month: "numeric" })}</span>
                    </span>
                    <span className={`tone ${m.tone}`}>Đạt {pct(a.score)}</span>
                    <Link className="btn sm" to={`/luyen/${a.passageId}`} aria-label={`Làm lại bài ${a.title}`}>Làm lại</Link>
                  </li>
                );
              })}
            </ul>
          </Sec>
        </>
      )}

      {/* Lớp 6–7 chưa ôn thi và chưa làm câu đề nào: không mời làm đề ở đây. */}
      {!(lowKeyExams(progress) && !progress.bankQuestions?.length) && <WeakTypesCard />}

      <details className="card settings">
        <summary>Cài đặt: lớp, mục tiêu và dữ liệu</summary>
        <ProfileCard />
        <div className="settings-data">
          <h3>Dữ liệu trên máy này</h3>
          <p className="small muted">Tiến độ chỉ lưu trong trình duyệt này, không gửi lên máy chủ. Xoá đi thì không khôi phục được.</p>
          <button
            className="btn sm danger"
            onClick={() => {
              if (confirm("Xoá toàn bộ tiến độ trên máy này?")) {
                clearAll();
                clearExams(); // bài đề thi thử dở dang và lịch sử điểm đề (khoá riêng readclue.exam.v1)
                // Lịch sử kho đề (bankQuestions, bankExams) nằm trong tiến độ nên đã xoá cùng clearAll().
                update(() => empty());
              }
            }}
          >
            Xoá tiến độ
          </button>
        </div>
      </details>
    </div>
  );
}

/** Biểu tượng của ô số liệu, đặt trong <dd> để danh sách vẫn đúng cấu trúc dt/dd. */
const StatIcon = ({ as }: { as: LucideIcon }) => <span className="tile-icon"><Icon as={as} size={22} /></span>;

/** Điểm trung bình mọi câu đã làm, kèm chữ đánh giá. */
function Overall({ attempts, avg }: { attempts: Attempt[]; avg: { avg: number; n: number } | null }) {
  if (!avg) return null;
  const m = rating(avg.avg);
  return (
    <Sec id="diem-chung" title="Điểm chung" tip="Trung bình mọi câu em đã làm. Điểm do máy chấm, chỉ là ước tính." panel>
      <div className="overall">
        <Ring value={avg.avg} size={128}><b>{pct(avg.avg)}</b>trung bình</Ring>
        <div className="overall-say">
          <p className={`tone ${m.tone}`}>{m.text}</p>
          <p className="muted">{avg.n} câu, {attempts.length} lần làm bài.</p>
        </div>
      </div>
    </Sec>
  );
}

/** Điểm tám bài làm gần nhất, bài mới nhất ở bên phải. */
function Recent({ attempts }: { attempts: Attempt[] }) {
  return (
    <Sec id="diem-gan-day" title="Điểm các bài gần đây" panel>
      <ol className="columns">
        {attempts.slice(-8).map((a, i) => (
          <li key={i}>
            <span className="sr-only">{a.title}: </span>
            <b>{pct(a.score)}</b>
            <span className="columns-track" aria-hidden="true"><span style={{ height: `${Math.max(6, a.score * 100)}%` }} /></span>
            <span>{new Date(a.at).toLocaleDateString("vi-VN", { day: "numeric", month: "numeric" })}</span>
          </li>
        ))}
      </ol>
    </Sec>
  );
}

/** Một dòng: tên, thước đo và chữ đánh giá. Chưa có câu nào thì ghi "Chưa làm" kèm lối vào. */
function Rating({ genre, name, hint, data, empty }: { genre?: Genre; name: string; hint?: string; data: { avg: number; n: number } | null; empty?: ReactNode }) {
  const m = data && rating(data.avg);
  return (
    <li className="rating" data-genre={genre}>
      {genre && <GenreTile genre={genre} />}
      <span className="rating-name"><b className={genre && "genre-word"}>{name}</b>{hint && <small>{hint}</small>}</span>
      <span className="rating-say">
        {m ? <span className={`tone ${m.tone}`}>{m.text}</span> : <span className="muted">Chưa làm{empty && <>. {empty}</>}</span>}
        {data && <small>Đạt {pct(data.avg)} điểm, {data.n} câu</small>}
      </span>
      <span className="bar" aria-hidden="true">{data && m && <span className={m.tone} style={{ width: `${Math.max(4, data.avg * 100)}%` }} />}</span>
    </li>
  );
}

/// "Hồ sơ của em": sửa lớp, mục tiêu, số phút mỗi ngày và số ngày mục tiêu tuần. Lưu ngay trên máy.
function ProfileCard() {
  const { progress, update } = useProgress();
  const profile = progress.profile ?? defaultProfile(null);
  const set = (patch: Partial<Profile>) =>
    update((p) => ({ ...p, profile: { ...(p.profile ?? defaultProfile(null)), ...patch, status: "done", at: new Date().toISOString() } }));

  return (
    <div className="stack settings-profile">
      <div className="row">
        <h3 style={{ margin: 0 }}>Hồ sơ của em</h3>
        <span className="spacer" />
        <Link className="btn sm" to="/lam-quen">Làm lại các bước làm quen</Link>
      </div>
      <p className="muted small" style={{ margin: 0 }}>Chỉ lưu trên máy này. ReadClue dùng để chọn bài gợi ý vừa sức em.</p>
      <div className="grid grid-4">
        <div className="field">
          <label htmlFor="hs-lop">Lớp</label>
          <select id="hs-lop" value={profile.grade ?? ""} onChange={(e) => set({ grade: e.target.value ? (Number(e.target.value) as Grade) : null })}>
            <option value="">Chưa chọn</option>
            {GRADES.map((g) => <option key={g} value={g}>Lớp {g}</option>)}
          </select>
        </div>
        <div className="field">
          <label htmlFor="hs-muc-tieu">Mục tiêu</label>
          <select id="hs-muc-tieu" value={profile.goal} onChange={(e) => set({ goal: e.target.value as Goal })}>
            {(Object.keys(GOAL_NAME) as Goal[]).map((g) => <option key={g} value={g}>{GOAL_NAME[g]}</option>)}
          </select>
        </div>
        <div className="field">
          <label htmlFor="hs-phut">Mỗi ngày</label>
          <select id="hs-phut" value={profile.minutesPerDay} onChange={(e) => set({ minutesPerDay: Number(e.target.value) as DailyMinutes })}>
            {MINUTES.map((m) => <option key={m} value={m}>{m} phút</option>)}
          </select>
        </div>
        <div className="field">
          <label htmlFor="hs-ngay">Mục tiêu mỗi tuần</label>
          <select id="hs-ngay" value={profile.weeklyDays} onChange={(e) => set({ weeklyDays: Number(e.target.value) })}>
            {[3, 4, 5, 6, 7].map((d) => <option key={d} value={d}>{d} ngày</option>)}
          </select>
        </div>
      </div>
    </div>
  );
}

/**
 * "Dạng hay mất điểm" (T38-4): tỉ lệ điểm theo dạng câu hỏi trong các câu đề thật đã làm trên máy
 * (luyện theo dạng và đề thật). Chỉ xét dạng đã làm từ MIN_OBS câu, thấp nhất ở trên, mỗi dòng có
 * nút luyện tiếp dạng đó.
 */
function WeakTypesCard() {
  const { progress } = useProgress();
  const stats = weakTypes(progress);
  const total = progress.bankQuestions?.length ?? 0;
  return (
    <Sec id="dang-hay-mat-diem" title="Dạng câu hỏi em hay mất điểm" panel>
      {stats.length === 0 ? (
        <p className="muted">
          {total === 0 ? "Em chưa làm câu đề thật nào." : `Chưa dạng nào đủ ${MIN_OBS} câu.`} Làm một đề trong <Link to="/de-thi">Kho đề</Link>, ReadClue sẽ chỉ ra dạng em cần luyện.
        </p>
      ) : (
        <ul className="weak-types">
          {stats.map((t) => {
            const name = typeName(t.dang);
            const m = rating(t.ti_le);
            return (
              <li key={t.dang} className="weak-type">
                <span className="weak-body">
                  <b>{name}</b>
                  <span className="muted small">{t.n} câu · {formatPoints(t.diem)}/{formatPoints(t.toi_da)} điểm</span>
                </span>
                <span className={`weak-pct tone ${m.tone}`}>{Math.round(t.ti_le * 100)}%</span>
                <Link className="btn sm" to={`/luyen-dang?dang=${encodeURIComponent(t.dang)}`} aria-label={`Luyện dạng này: ${name}`}>Luyện dạng này</Link>
              </li>
            );
          })}
        </ul>
      )}
      <div><Link className="btn sm" to="/luyen-dang">Luyện theo dạng</Link></div>
    </Sec>
  );
}
