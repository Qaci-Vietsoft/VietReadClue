import { useState } from "react";
import { Link } from "react-router-dom";
import { api, type Genre } from "../api";
import { ErrorBox, GenreChip, LevelChip, Loading, ScoreChip, useAsync } from "../components/common";
import { GENRES, genreName } from "../labels";
import { recommend } from "../progress";
import { useProgress } from "../store";

export function Library() {
  const { progress } = useProgress();
  const [genre, setGenre] = useState<Genre | null>(null);
  const [grade, setGrade] = useState<number | null>(null);
  const { data, error, loading, reload } = useAsync(() => api.passages(), []);

  const best = new Map<string, number>();
  for (const a of progress.attempts) best.set(a.passageId, Math.max(best.get(a.passageId) ?? 0, a.score));
  const list = (data ?? []).filter((p) => (!genre || p.genre === genre) && (!grade || p.grade === grade));
  const next = data ? recommend(data, progress) : null;

  return (
    <div className="stack">
      <div>
        <h1>Thư viện bài đọc</h1>
        <p className="muted">Mỗi bài 4–5 câu hỏi theo ba mức. Mức độ khó tính từ độ dài câu, từ ít gặp và độ dài văn bản.</p>
      </div>
      {progress.level === null && (
        <div className="notice row">
          <span>Chưa biết mình ở mức nào? Làm bài xếp mức để ReadClue gợi ý bài vừa sức.</span>
          <Link className="btn sm primary" to="/xep-muc">Xếp mức</Link>
        </div>
      )}
      <div className="row">
        <div className="filters" role="group" aria-label="Lọc theo thể loại">
          <button aria-pressed={genre === null} onClick={() => setGenre(null)}>Tất cả</button>
          {GENRES.map((g) => (
            <button key={g} aria-pressed={genre === g} onClick={() => setGenre(g)}>{genreName[g]}</button>
          ))}
        </div>
        <div className="filters" role="group" aria-label="Lọc theo lớp">
          {[6, 7, 8, 9].map((g) => (
            <button key={g} aria-pressed={grade === g} onClick={() => setGrade(grade === g ? null : g)}>Lớp {g}</button>
          ))}
        </div>
      </div>
      {loading && <Loading />}
      {error && <ErrorBox message={error} onRetry={reload} />}
      {data && list.length === 0 && <p className="muted">Chưa có bài nào khớp bộ lọc.</p>}
      <div className="grid">
        {list.map((p) => (
          <Link key={p.id} to={`/luyen/${p.id}`} className="card passage-card">
            <div className="row" style={{ gap: "0.4rem" }}>
              <GenreChip genre={p.genre} />
              <LevelChip level={p.level} />
              <span className="chip">Lớp {p.grade}</span>
              {best.has(p.id) && <ScoreChip score={best.get(p.id)!} />}
              {next?.id === p.id && progress.level !== null && <span className="chip good">Gợi ý cho em</span>}
            </div>
            <h3>{p.title}</h3>
            <span className="muted small">{p.author ?? "Khuyết danh"} · {p.question_count} câu hỏi</span>
          </Link>
        ))}
      </div>
    </div>
  );
}
