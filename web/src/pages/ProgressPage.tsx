import type { ReactNode } from "react";
import { Link } from "react-router-dom";
import type { Skill } from "../api";
import { GenreTile } from "../components/common";
import {
  clearAll, defaultProfile, dueReviews, empty, GRADES, lowKeyExams, mastery, MIN_OBS, MINUTES, streak, weakestGenre,
  type DailyMinutes, type Goal, type Grade, type Profile,
} from "../progress";
import { GENRES, GOAL_NAME, genreName, pct, scoreTone, skillName, SKILLS } from "../labels";
import { genreInText } from "../mission";
import { useProgress } from "../store";
import { clearAll as clearExams, formatPoints } from "../exam";
import { typeName, weakTypes } from "../examBank";
import { LastWeek } from "../components/WeekSummary";
import { Icon, Layers } from "../components/icons";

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
    <div className="stack progress-page">
      <h1>Tiến độ của em</h1>
      <dl className="card stats">
        <div className="stat"><dt>Bài đã làm</dt><dd>{progress.attempts.length}</dd></div>
        <div className="stat"><dt>Số ngày học liền</dt><dd>{run}</dd></div>
        <div className="stat"><dt>Mức đọc</dt><dd>{progress.level !== null ? <>{progress.level}<small> trên 10</small></> : <Link className="stat-link" to="/xep-muc">Xếp mức</Link>}</dd></div>
        <div className="stat"><dt>Câu cần ôn hôm nay</dt><dd>{due}{due > 0 && <Link className="stat-link" to="/on-tap">Ôn ngay</Link>}</dd></div>
      </dl>

      {progress.attempts.length === 0 ? (
        <div className="card stack progress-empty">
          <h2>Em chưa làm bài nào</h2>
          <p>Làm xong bài đầu tiên, em sẽ thấy mình đọc tốt thể loại nào và nên luyện thêm gì.</p>
          <Link className="btn primary" to="/thu-vien">Chọn bài đầu tiên</Link>
        </div>
      ) : (
        <>
          {weak && (
            <div className="notice next-step">
              <span>Tiếp theo, em nên đọc thêm <b>{genreInText[weak]}</b>.</span>
              <Link className="btn primary" to={`/thu-vien?the-loai=${weak}`}>Chọn bài</Link>
            </div>
          )}
          <div className="ratings-grid">
            <section className="card" aria-labelledby="theo-the-loai">
              <h2 id="theo-the-loai">Em đọc tốt thể loại nào?</h2>
              <ul className="ratings">
                {GENRES.map((g) => (
                  <Rating key={g} lead={<GenreTile genre={g} />} name={genreName[g]} data={summarize(cells, (_, x) => x === g)}
                    empty={<Link to={`/thu-vien?the-loai=${g}`} aria-label={`Đọc thử ${genreInText[g]}`}>Đọc thử</Link>} />
                ))}
              </ul>
            </section>
            <section className="card" aria-labelledby="theo-ky-nang">
              <h2 id="theo-ky-nang">Em trả lời tốt loại câu nào?</h2>
              <ul className="ratings">
                {SKILLS.map((k) => (
                  <Rating key={k} name={skillName[k]} hint={SKILL_HINT[k]} data={summarize(cells, (x) => x === k)} />
                ))}
              </ul>
            </section>
          </div>

          <LastWeek />

          <section className="card" aria-labelledby="bai-gan-day">
            <h2 id="bai-gan-day">Bài gần đây</h2>
            <ul className="recent">
              {[...progress.attempts].reverse().slice(0, 8).map((a, i) => {
                const m = rating(a.score);
                return (
                  <li key={i}>
                    <GenreTile genre={a.genre} />
                    <span className="recent-body">
                      <b>{a.title}</b>
                      <span className="muted small">{genreName[a.genre]} · {new Date(a.at).toLocaleDateString("vi-VN", { day: "numeric", month: "numeric" })}</span>
                    </span>
                    <span className={`tone ${m.tone}`}>Đạt {pct(a.score)}</span>
                    <Link className="btn sm" to={`/luyen/${a.passageId}`} aria-label={`Làm lại bài ${a.title}`}>Làm lại</Link>
                  </li>
                );
              })}
            </ul>
          </section>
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

/** Một dòng: tên, thanh và chữ đánh giá. Chưa có câu nào thì ghi "Chưa làm" kèm lối vào. */
function Rating({ lead, name, hint, data, empty }: { lead?: ReactNode; name: string; hint?: string; data: { avg: number; n: number } | null; empty?: ReactNode }) {
  const m = data && rating(data.avg);
  return (
    <li className="rating">
      {lead}
      <div className="rating-body">
        <div className="rating-head">
          <b>{name}</b>
          {m ? <span className={`tone ${m.tone}`}>{m.text}</span> : <span className="muted">Chưa làm{empty && <> · {empty}</>}</span>}
        </div>
        {hint && <span className="muted small">{hint}</span>}
        <div className="rating-bar" aria-hidden="true">{data && m && <span className={m.tone} style={{ width: `${Math.max(4, data.avg * 100)}%` }} />}</div>
        {data && <span className="muted small">Đạt {pct(data.avg)} điểm · {data.n} câu</span>}
      </div>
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
    <div className="card stack" aria-labelledby="dang-hay-mat-diem">
      <div className="row">
        <h2 id="dang-hay-mat-diem" style={{ margin: 0 }}>Dạng câu hỏi em hay mất điểm</h2>
        <span className="spacer" />
        <Link className="btn sm" to="/luyen-dang"><Icon as={Layers} /> Luyện theo dạng</Link>
      </div>
      {stats.length === 0 ? (
        <p className="muted" style={{ margin: 0 }}>
          {total === 0 ? "Em chưa làm câu đề thật nào." : `Chưa dạng nào đủ ${MIN_OBS} câu.`} Làm một đề trong <Link to="/de-thi">Kho đề</Link>, ReadClue sẽ chỉ ra dạng em cần luyện.
        </p>
      ) : (
        <ul className="weak-types">
          {stats.map((t) => {
            const name = typeName(t.dang);
            const m = rating(t.ti_le);
            return (
              <li key={t.dang} className="weak-type">
                <span className={`weak-pct tone ${m.tone}`}>{Math.round(t.ti_le * 100)}%</span>
                <span className="weak-body">
                  <b>{name}</b>
                  <span className="muted small">{t.n} câu · {formatPoints(t.diem)}/{formatPoints(t.toi_da)} điểm</span>
                </span>
                <Link className="btn sm" to={`/luyen-dang?dang=${encodeURIComponent(t.dang)}`} aria-label={`Luyện dạng này: ${name}`}>Luyện dạng này</Link>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}
