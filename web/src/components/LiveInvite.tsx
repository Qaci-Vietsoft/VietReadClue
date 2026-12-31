import { Link } from "react-router-dom";
import { learned, LESSONS, lessonFor } from "../giang";
import { genreName } from "../labels";
import { useServerStatus } from "../serverStatus";
import { useVoice } from "../voices";
import { GenreIcon } from "./GenreIcon";
import { Check, Icon, Play } from "./icons";
import { Scene } from "./Scene";
import { Sec } from "./Sec";
import { Teacher } from "./Teacher";

/** Ở màn đọc: mời nghe thầy cô ảo giảng đúng bài này. Bài chưa duyệt chỉ hiện ở bản trình diễn. */
export function LiveInvite({ slug }: { slug: string }) {
  const { demo } = useServerStatus();
  const { voice, who } = useVoice();
  const lesson = lessonFor(slug, demo);
  if (!lesson) return null;
  return (
    <section className="live-invite" aria-labelledby="hoc-voi-co">
      <Teacher gender={voice.gioi} pose="nghi" />
      <div className="live-invite-body">
        <h2 id="hoc-voi-co">Học cùng {who.ten}</h2>
        <p>{who["Cô"]} đọc và giảng bài này, em vừa nghe vừa trả lời. Khoảng 3 phút.</p>
      </div>
      <Link className="btn primary" to={`/hoc-voi-co/${lesson.slug}`}><Icon as={Play} />Vào học</Link>
    </section>
  );
}

/** Ở trang Hôm nay: ba buổi học kế tiếp là ba thẻ màu theo thể loại, các buổi còn lại nằm trong "Xem thêm". */
export function LessonShelf() {
  const { demo } = useServerStatus();
  const { who } = useVoice();
  const done = learned();
  const open = LESSONS.filter((l) => lessonFor(l.slug, demo));
  if (open.length === 0) return null;
  const next = [...open.filter((l) => !done.includes(l.slug)), ...open.filter((l) => done.includes(l.slug))].slice(0, 3);
  return (
    <Sec id="hoc-voi-co" title={`Học cùng ${who.ten}`} tip={`${who["Cô"]} đọc và giảng từng bài, em vừa nghe vừa trả lời. Mỗi buổi khoảng 3 phút.`}>
      <ul className="lessons">
        {next.map((l) => (
          <li key={l.slug}>
            <Link to={`/hoc-voi-co/${l.slug}`} data-genre={l.the_loai} className="lesson">
              <Scene slug={l.slug} genre={l.the_loai} />
              <span className="lesson-kind"><GenreIcon genre={l.the_loai} size={18} />{genreName[l.the_loai]}</span>
              <b>{l.ten}</b>
              <span className="lesson-foot">{done.includes(l.slug) ? "Học lại" : "Khoảng 3 phút"}<span className="lesson-play"><Icon as={done.includes(l.slug) ? Check : Play} size={18} /></span></span>
            </Link>
          </li>
        ))}
      </ul>
      <LessonLinks except={next.map((l) => l.slug)} title="Xem thêm" />
    </Sec>
  );
}

/** Các buổi học còn lại, bài học rồi thì ghi "đã học". */
export function LessonLinks({ except, title }: { except: string[]; title: string }) {
  const { demo } = useServerStatus();
  const done = learned();
  const rest = LESSONS.filter((l) => !except.includes(l.slug) && lessonFor(l.slug, demo));
  if (rest.length === 0) return null;
  return (
    <details className="lesson-links">
      <summary>{title} ({rest.length})</summary>
      <ul>{rest.map((l) => <li key={l.slug}><Link to={`/hoc-voi-co/${l.slug}`}>{l.ten}</Link>{done.includes(l.slug) && <span className="muted"> đã học</span>}</li>)}</ul>
    </details>
  );
}
