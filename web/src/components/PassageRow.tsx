import { useEffect, useRef, useState } from "react";
import { Link } from "react-router-dom";
import { api, type PassageSummary } from "../api";
import { genreName } from "../labels";
import { keepOpening, keptOpening, opening } from "../opening";
import { PASS } from "../progress";
import { CircleCheck, Icon, RotateCcw } from "./icons";
import { Scene } from "./Scene";

/** Tên tác giả thật thì ghi; bài do nhóm tự viết hoặc kể lại thì thôi (trang đọc vẫn ghi đủ nguồn). */
export const realAuthor = (p: PassageSummary) => (p.author && !/readclue/i.test(p.author) ? p.author : null);

/**
 * Lời mở đầu của bài: danh sách có sẵn thì dùng, không thì hỏi chi tiết khi dòng này hiện trên màn
 * hình, rồi nhớ trên máy. Hỏi không được thì thôi, dòng vẫn đủ tên bài.
 */
export function useOpening(p: PassageSummary) {
  const ref = useRef<HTMLAnchorElement>(null);
  const [lines, setLines] = useState<string[]>(() => (p.opening ? [p.opening] : keptOpening(p.id)));
  const missing = lines.length === 0;
  useEffect(() => {
    if (!missing || !ref.current || typeof IntersectionObserver === "undefined") return;
    let alive = true;
    const io = new IntersectionObserver(([e]) => {
      if (!e.isIntersecting) return;
      io.disconnect();
      api.passage(p.id).then((d) => {
        const got = opening(d.sentences, d.genre);
        keepOpening(p.id, got);
        if (alive) setLines(got);
      }).catch(() => undefined);
    });
    io.observe(ref.current);
    return () => { alive = false; io.disconnect(); };
  }, [p.id, missing]);
  return { ref, lines };
}

/** Một thẻ bài: ô màu thể loại, tên bài, thể loại và lớp, câu mở đầu, kết quả cũ (nếu đã làm). */
export function PassageRow({ p, best }: { p: PassageSummary; best?: number }) {
  const author = realAuthor(p);
  const { ref, lines } = useOpening(p);
  return (
    <Link ref={ref} to={`/luyen/${p.id}`} className="course" data-genre={p.genre}>
      <span className="course-block"><Scene slug={p.slug} genre={p.genre} /></span>
      <span className="course-body">
        <span className="course-title">{p.title}</span>
        <span className="course-sub">
          <span className="genre-word">{genreName[p.genre]}</span>, lớp {p.grade}{author && <>, {author}</>}
        </span>
        {/* Dòng này luôn chiếm chỗ để danh sách không nhảy khi lời mở đầu tới sau. */}
        <span className="course-open">{p.genre === "tho" ? lines.slice(0, 2).join(" / ") : lines[0]}</span>
        {best !== undefined && (
          <span className="course-score">
            <span className="bar" aria-hidden="true"><span className={best >= PASS ? "good" : "low"} style={{ width: `${Math.max(4, best * 100)}%` }} /></span>
            <DoneNote score={best} />
          </span>
        )}
      </span>
    </Link>
  );
}

/** Bài đã làm: đạt thì ghi điểm, chưa đạt thì mời làm lại (không phô con số thấp). */
function DoneNote({ score }: { score: number }) {
  return score >= PASS
    ? <span className="done-note good"><Icon as={CircleCheck} />Đã làm, đạt {Math.round(score * 100)}%</span>
    : <span className="done-note again"><Icon as={RotateCcw} />Đã làm, thử lại nhé</span>;
}
