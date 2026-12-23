import { Link } from "react-router-dom";
import { GenreChip, ScoreChip } from "../components/common";
import { SkillGenreTable } from "../components/SkillGenreTable";
import { clearAll, empty, mastery, streak, weakestGenre } from "../progress";
import { GENRES, genreName } from "../labels";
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
