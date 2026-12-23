import { Link } from "react-router-dom";
import { GenreChip, ScoreChip } from "../components/common";
import { SkillGenreTable } from "../components/SkillGenreTable";
import {
  clearAll, defaultProfile, empty, GRADES, mastery, MINUTES, streak, weakestGenre,
  type DailyMinutes, type Goal, type Grade, type Profile,
} from "../progress";
import { GENRES, GOAL_NAME, genreName } from "../labels";
import { useProgress } from "../store";
import { clearAll as clearExams } from "../exam";

export function ProgressPage() {
  const { progress, update } = useProgress();
  const cells = mastery(progress);
  const weak = progress.attempts.length ? weakestGenre(progress, GENRES) : null;

  return (
    <div className="stack">
      <h1>Tiến độ của em</h1>
      <div className="grid grid-4">
        <div className="card stat"><span className="muted small">Mức đọc</span><b>{progress.level ?? "Chưa xếp"}</b></div>
        <div className="card stat"><span className="muted small">Chuỗi ngày học</span><b>{streak(progress)} ngày</b></div>
        <div className="card stat"><span className="muted small">Bài đã làm</span><b>{progress.attempts.length}</b></div>
        <div className="card stat"><span className="muted small">Câu đang ôn</span><b>{progress.review.length}</b></div>
      </div>

      <ProfileCard />

      <div className="card">
        <h2>Kỹ năng × thể loại</h2>
        <p className="muted small">Điểm trung bình từng ô. Ô trống là em chưa làm câu nào thuộc ô đó.</p>
        <SkillGenreTable cells={cells} />
        {weak && <p style={{ marginTop: "0.75rem", marginBottom: 0 }}>Nên luyện thêm: <b>{genreName[weak]}</b>. <Link to="/thu-vien">Chọn bài</Link></p>}
      </div>

      <div className="card">
        <h2>Bài gần đây</h2>
        {progress.attempts.length === 0 ? (
          <p className="muted" style={{ margin: 0 }}>Chưa có bài nào.</p>
        ) : (
          <div className="table-wrap">
            <table>
              <thead><tr><th>Ngày</th><th>Bài</th><th>Thể loại</th><th>Mức</th><th>Điểm</th></tr></thead>
              <tbody>
                {[...progress.attempts].reverse().slice(0, 20).map((a, i) => (
                  <tr key={i}>
                    <td>{new Date(a.at).toLocaleDateString("vi-VN")}</td>
                    <td><Link to={`/luyen/${a.passageId}`}>{a.title}</Link></td>
                    <td><GenreChip genre={a.genre} /></td>
                    <td>{a.level}</td>
                    <td><ScoreChip score={a.score} /></td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>

      <div className="card">
        <h3>Dữ liệu trên máy này</h3>
        <p className="small muted">Tiến độ chỉ lưu trong trình duyệt này, không gửi lên máy chủ. Xoá đi thì không khôi phục được.</p>
        <button
          className="btn sm"
          onClick={() => {
            if (confirm("Xoá toàn bộ tiến độ trên máy này?")) {
              clearAll();
              clearExams(); // bài đề thi thử dở dang và lịch sử điểm đề (khoá riêng readclue.exam.v1)
              update(() => empty());
            }
          }}
        >
          Xoá tiến độ
        </button>
      </div>
    </div>
  );
}

/// "Hồ sơ của em": sửa lớp, mục tiêu, số phút mỗi ngày và số ngày mục tiêu tuần. Lưu ngay trên máy.
function ProfileCard() {
  const { progress, update } = useProgress();
  const profile = progress.profile ?? defaultProfile(null);
  const set = (patch: Partial<Profile>) =>
    update((p) => ({ ...p, profile: { ...(p.profile ?? defaultProfile(null)), ...patch, status: "done", at: new Date().toISOString() } }));

  return (
    <div className="card stack">
      <div className="row">
        <h2 style={{ margin: 0 }}>Hồ sơ của em</h2>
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
