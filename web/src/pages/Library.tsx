import { Link, useSearchParams } from "react-router-dom";
import { api, type Genre, type PassageSummary } from "../api";
import { ErrorBox, GenreTile, Loading, useAsync } from "../components/common";
import { Icon, ArrowRight, CircleCheck, RotateCcw } from "../components/icons";
import { GENRES, genreName } from "../labels";
import { currentLevel, lowKeyExams, PASS, recommend } from "../progress";
import { useProgress } from "../store";

/** Tên tác giả thật thì ghi; bài do nhóm tự viết hoặc kể lại thì thôi (trang đọc vẫn ghi đủ nguồn). */
const realAuthor = (p: PassageSummary) => (p.author && !/readclue/i.test(p.author) ? p.author : null);

/**
 * Thư viện chia theo độ khó so với chính em (vừa sức, khó hơn, dễ hơn) thay cho con số "Mức 3".
 * Chưa biết lớp hay mức của em thì để một danh sách. Bộ lọc nằm trên URL (`?the-loai=tho&lop=7`).
 */
export function Library() {
  const { progress } = useProgress();
  const [search, setSearch] = useSearchParams();
  const genre = GENRES.find((g) => g === search.get("the-loai")) ?? null;
  const grade = [6, 7, 8, 9].find((g) => String(g) === search.get("lop")) ?? null;
  const { data, error, loading, reload } = useAsync(() => api.passages(), []);

  const setFilter = (k: "the-loai" | "lop", v: string | null) =>
    setSearch(
      (prev) => {
        const next = new URLSearchParams(prev);
        if (v) next.set(k, v);
        else next.delete(k);
        return next;
      },
      { replace: true },
    );
  const setGenre = (g: Genre | null) => setFilter("the-loai", g);
  const setGrade = (g: number | null) => setFilter("lop", g ? String(g) : null);

  const best = new Map<string, number>();
  for (const a of progress.attempts) best.set(a.passageId, Math.max(best.get(a.passageId) ?? 0, a.score));

  // Chỉ gợi ý và chia nhóm khi biết em học lớp mấy hoặc đã xếp mức.
  const known = progress.level !== null || !!progress.profile?.grade;
  const level = currentLevel(progress);
  const list = (data ?? []).filter((p) => (!genre || p.genre === genre) && (!grade || p.grade === grade));
  const next = known ? recommend(list, progress) : null;
  const rest = list.filter((p) => p.id !== next?.id);
  const groups = known
    ? [
        { key: "vua", title: "Vừa sức em", items: rest.filter((p) => Math.abs(p.level - level) <= 1) },
        { key: "kho", title: "Khó hơn một chút", items: rest.filter((p) => p.level - level > 1) },
        { key: "de", title: "Dễ hơn, đọc nhẹ nhàng", items: rest.filter((p) => level - p.level > 1) },
      ].filter((g) => g.items.length > 0)
    : [{ key: "tat-ca", title: "Tất cả bài đọc", items: rest }];

  return (
    <div className="stack library">
      <div>
        <h1>Thư viện bài đọc</h1>
        <p className="muted" style={{ margin: 0 }}>Chọn một bài em thích. Đọc xong em trả lời vài câu hỏi ngắn.</p>
      </div>
      {progress.level === null && (
        <div className="notice row">
          <span>Chưa biết mình hợp bài nào? Làm bài xếp mức để ReadClue gợi ý bài vừa sức.</span>
          <Link className="btn sm primary" to="/xep-muc">Xếp mức</Link>
        </div>
      )}
      <div className="library-filters">
        <div className="filters" role="group" aria-labelledby="loc-the-loai">
          <span id="loc-the-loai" className="filter-label">Thể loại</span>
          <button aria-pressed={genre === null} onClick={() => setGenre(null)}>Tất cả</button>
          {GENRES.map((g) => (
            <button key={g} aria-pressed={genre === g} onClick={() => setGenre(g)}>{genreName[g]}</button>
          ))}
        </div>
        <div className="filters" role="group" aria-labelledby="loc-lop">
          <span id="loc-lop" className="filter-label">Lớp</span>
          <button aria-pressed={grade === null} onClick={() => setGrade(null)}>Tất cả</button>
          {[6, 7, 8, 9].map((g) => (
            <button key={g} aria-label={`Lớp ${g}`} aria-pressed={grade === g} onClick={() => setGrade(g)}>{g}</button>
          ))}
        </div>
      </div>
      {loading && <Loading />}
      {error && <ErrorBox message={error} onRetry={reload} />}
      {data && list.length === 0 && <p className="muted">Chưa có bài nào khớp. Em thử chọn thể loại hoặc lớp khác nhé.</p>}

      {next && (
        <Link to={`/luyen/${next.id}`} className="card pick-card">
          <GenreTile genre={next.genre} />
          <span className="book-info">
            <span className="pick-label">Gợi ý cho em</span>
            <span className="pick-title">{next.title}</span>
            <BookMeta p={next} />
          </span>
          <span className="btn primary big">Đọc bài này<Icon as={ArrowRight} size={18} /></span>
        </Link>
      )}
      {list.length > 0 && groups.map((g) => g.items.length > 0 && (
        <section key={g.key} className="book-group" aria-labelledby={`nhom-${g.key}`}>
          <h2 id={`nhom-${g.key}`}>{g.title}</h2>
          <ul className="books">
            {g.items.map((p) => (
              <li key={p.id}>
                <Link to={`/luyen/${p.id}`} className="card book">
                  <GenreTile genre={p.genre} />
                  <span className="book-info">
                    <span className="book-title">{p.title}</span>
                    <BookMeta p={p} />
                    {best.has(p.id) && <DoneNote score={best.get(p.id)!} />}
                  </span>
                </Link>
              </li>
            ))}
          </ul>
        </section>
      ))}
      {data && lowKeyExams(progress) && (
        <p className="library-exams">Muốn thử sức với đề thi thật? <Link to="/de-thi">Xem Kho đề vào lớp 10</Link></p>
      )}
    </div>
  );
}

function BookMeta({ p }: { p: PassageSummary }) {
  const author = realAuthor(p);
  return <span className="book-meta">{genreName[p.genre]} · Lớp {p.grade}{author && <> · <span className="nowrap">{author}</span></>}</span>;
}

/** Bài đã làm: đạt thì ghi điểm, chưa đạt thì mời làm lại (không phô con số thấp). */
function DoneNote({ score }: { score: number }) {
  return score >= PASS
    ? <span className="book-done good"><Icon as={CircleCheck} />Đã làm, đạt {Math.round(score * 100)}%</span>
    : <span className="book-done again"><Icon as={RotateCcw} />Đã làm, thử lại nhé</span>;
}
