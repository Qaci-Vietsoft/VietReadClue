import { Link } from "react-router-dom";
import type { PassageSummary } from "../api";
import { realAuthor } from "./PassageRow";
import { ArrowRight, Icon } from "./icons";
import { Scene } from "./Scene";
import { Sec } from "./Sec";

/**
 * Hai câu mở đầu của một bài thơ trong thư viện, mỗi ngày một bài. Chỉ lấy ca dao và thơ của tác giả thật, ưu tiên bài
 * không cao hơn lớp của em.
 */
export function verseOf(passages: PassageSummary[], day: Date, grade: number | null | undefined, skip?: string | null) {
  const all = passages.filter((p) => p.genre === "tho" && p.id !== skip && p.opening?.includes(" / ") && !/readclue/i.test(p.author ?? ""));
  const fit = grade ? all.filter((p) => p.grade <= grade) : all;
  const pool = (fit.length > 0 ? fit : all).sort((a, b) => a.slug.localeCompare(b.slug));
  const n = Math.floor(Date.UTC(day.getFullYear(), day.getMonth(), day.getDate()) / 864e5);
  return pool.length > 0 ? pool[n % pool.length] : null;
}

export function VerseCard({ p }: { p: PassageSummary }) {
  return (
    <Sec id="cau-tho" className="verse" title="Câu thơ hôm nay" panel>
      <Scene genre="tho" wide />
      <blockquote>{p.opening!.split(" / ").map((l) => <span key={l}>{l}</span>)}</blockquote>
      <p className="verse-by">{[p.title, realAuthor(p)].filter(Boolean).join(", ")}</p>
      <Link to={`/luyen/${p.id}`}>Đọc cả bài<Icon as={ArrowRight} size={18} /></Link>
    </Sec>
  );
}
