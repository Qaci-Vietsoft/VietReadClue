import { Link, useSearchParams } from "react-router-dom";
import { api, type Genre, type PassageSummary } from "../api";
import { ErrorBox, Loading, useAsync } from "../components/common";
import { Books } from "../components/Books";
import { GenreIcon } from "../components/GenreIcon";
import { ArrowRight, BookOpenCheck, Icon, Search } from "../components/icons";
import { PassageRow, realAuthor, useOpening } from "../components/PassageRow";
import { Sec } from "../components/Sec";
import { fold } from "../examBank";
import { GENRES, genreName } from "../labels";
import { currentLevel, lowKeyExams, recommend } from "../progress";
import { useProgress } from "../store";
import { TEXTBOOK_APPROVED } from "../giang";
import { useServerStatus } from "../serverStatus";

/**
 * Thư viện chia theo độ khó so với chính em (vừa sức, khó hơn, dễ hơn) thay cho con số "Mức 3".
 * Chưa biết lớp hay mức của em thì để một danh sách. Bộ lọc nằm trên URL (`?the-loai=tho&lop=7`).
 */
export function Library() {
  const { progress } = useProgress();
  const { demo } = useServerStatus();
  const [search, setSearch] = useSearchParams();
  const genre = GENRES.find((g) => g === search.get("the-loai")) ?? null;
  const grade = [6, 7, 8, 9].find((g) => String(g) === search.get("lop")) ?? null;
  const text = search.get("tim") ?? "";
  const { data, error, loading, reload } = useAsync(() => api.passages(), []);

  const setFilter = (k: "the-loai" | "lop" | "tim", v: string | null) =>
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
  const list = (data ?? []).filter((p) => (!genre || p.genre === genre) && (!grade || p.grade === grade) && matches(p, text));
  // Đang tìm theo tên thì để một danh sách kết quả, không chen bài gợi ý.
  const next = known && !text.trim() ? recommend(list, progress) : null;
  const rest = list.filter((p) => p.id !== next?.id);
  const groups = known && !text.trim()
    ? [
        { key: "vua", title: "Vừa sức em", items: rest.filter((p) => Math.abs(p.level - level) <= 1) },
        { key: "kho", title: "Khó hơn một chút", items: rest.filter((p) => p.level - level > 1) },
        { key: "de", title: "Dễ hơn, đọc nhẹ nhàng", items: rest.filter((p) => level - p.level > 1) },
      ].filter((g) => g.items.length > 0)
    : [{ key: "tat-ca", title: text.trim() ? "Bài tìm được" : "Tất cả bài đọc", items: rest }];

  return (
    <div className="page library">
      <div className="page-head">
        <div>
          <h1>Thư viện bài đọc</h1>
          <p>Chọn một bài em thích. Đọc xong em viết câu trả lời cho vài câu hỏi.</p>
        </div>
        <div className="search-box" role="search">
          <Icon as={Search} size={18} />
          <input type="search" aria-label="Tìm bài đọc theo tên bài hoặc tác giả" placeholder="Tìm bài đọc…" autoComplete="off" value={text} onChange={(e) => setFilter("tim", e.target.value)} />
        </div>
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
            <button key={g} data-genre={g} aria-pressed={genre === g} onClick={() => setGenre(g)}><GenreIcon genre={g} size={18} />{genreName[g]}</button>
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
      {(demo || TEXTBOOK_APPROVED) && !text.trim() && (grade ?? progress.profile?.grade ?? 6) === 6 && (
        <Link className="textbook-link" to="/thu-vien/sach-lop-6">
          <span className="tile-icon"><Icon as={BookOpenCheck} size={22} /></span>
          <span><b>Theo sách Ngữ văn 6</b><span className="muted">Chọn bài theo đúng thứ tự học trên lớp</span></span>
          <Icon as={ArrowRight} size={20} />
        </Link>
      )}
      {loading && <Loading />}
      {error && <ErrorBox message={error} onRetry={reload} />}
      {data && list.length === 0 && <p className="muted">Chưa có bài nào khớp. Em thử từ khác, thể loại hoặc lớp khác nhé.</p>}

      {next && (
        <Sec id="goi-y" title="Gợi ý cho em" note={known && progress.level !== null ? <>Hợp với mức đọc {level} của em.</> : <>Hợp với lớp em đang học.</>}>
          <Pick key={next.id} p={next} />
        </Sec>
      )}
      {list.length > 0 && groups.map((g) => g.items.length > 0 && (
        <Sec key={g.key} id={`nhom-${g.key}`} title={g.title} note={`${g.items.length} bài`}>
          <ul className="courses two">
            {g.items.map((p) => <li key={p.id}><PassageRow p={p} best={best.get(p.id)} /></li>)}
          </ul>
        </Sec>
      ))}
      {data && lowKeyExams(progress) && (
        <p className="library-exams">Muốn thử sức với một đề kiểm tra? <Link to="/de-thi">Xem Kho đề</Link></p>
      )}
    </div>
  );
}

/** Tìm theo tên bài hoặc tác giả, gõ không dấu cũng ra. */
function matches(p: PassageSummary, text: string) {
  const words = fold(text).split(/\s+/).filter(Boolean);
  const hay = fold(`${p.title} ${realAuthor(p) ?? ""}`);
  return words.every((w) => hay.includes(w));
}

/** Bài hợp nhất với em lúc này: thẻ tím kèm lời mở đầu của chính văn bản. */
function Pick({ p }: { p: PassageSummary }) {
  const { ref, lines } = useOpening(p);
  return (
    <Link ref={ref} to={`/luyen/${p.id}`} className="opener pick-card">
      <span className="opener-main">
      <span className="opener-kind">{genreName[p.genre]} lớp {p.grade}{realAuthor(p) && <>, {realAuthor(p)}</>}</span>
      <span className="opener-title">{p.title}</span>
      {lines.length > 0 && <span className="opener-text">{lines.map((l, i) => <span key={i}>{l}</span>)}</span>}
      <span className="btn">Đọc bài này</span>
      </span>
      <Books />
    </Link>
  );
}
