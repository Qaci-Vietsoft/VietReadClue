import { Tip } from "../Tip";
import { useEffect, useRef, useState } from "react";
import { api, type ReviewItem, type SubmissionAnswer, type SubmissionDetail } from "../../api";
import { formatPoints } from "../../exam";
import { dayTime, pct, pctFine, skillName } from "../../labels";
import { quoteParts } from "../../quote";
import { ErrorBox, Loading, useAsync } from "../common";
import { ArrowLeft, Check, Highlighter, Icon } from "../icons";
import { PassageView } from "../PassageView";

/** Phán định đang có hiệu lực của một ý: thầy cô đã đổi thì theo thầy cô. */
const verdict = (it: ReviewItem) => it.teacher_dat ?? it.dat;

/**
 * Kiểm một bài làm (T33): văn bản bên trái, từng câu bên phải. Câu viết có danh sách ý với phán định
 * của máy và chỗ em viết ý đó; thầy cô đổi Đạt hoặc Chưa đạt thì điểm tính lại ngay. "Đã kiểm"
 * ghi các ý còn lại là đồng ý với máy rồi mở bài chưa kiểm tiếp theo.
 */
export function SubmissionView({ token, classId, id, left, onBack, onNext }: {
  token: string;
  classId: string;
  id: string;
  /** Số bài khác còn chưa kiểm. */
  left: number;
  onBack: () => void;
  /** Đã kiểm xong bài này. */
  onNext: () => void;
}) {
  const { data: s, error, loading, reload, setData } = useAsync(() => api.submission(token, classId, id), [token, classId, id]);
  const [active, setActive] = useState(0);
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);
  const heading = useRef<HTMLHeadingElement>(null);
  const shown = s !== null && !loading;

  // Mở bài mới (kể cả bằng "bài tiếp theo"): về đầu trang để bàn phím đi từ câu 1.
  useEffect(() => {
    setActive(0);
    setSaveError(null);
    if (!shown) return;
    window.scrollTo?.({ top: 0 });
    heading.current?.focus({ preventScroll: true });
  }, [id, shown]);

  if (loading && !s) return <Loading />;
  if (error || !s) return <ErrorBox message={error ?? "Không tải được bài làm."} onRetry={reload} />;

  const change = async (a: SubmissionAnswer, attempt: 1 | 2, it: ReviewItem, dat: boolean) => {
    setSaveError(null);
    try {
      const out = await api.reviewItem(token, classId, id, { question_id: a.question_id, attempt, item_index: it.i, dat });
      setData((old) => old && applyVerdict(old, a.question_id, attempt, it.i, dat, out));
    } catch (e) {
      setSaveError((e as Error).message);
    }
  };

  const done = async () => {
    setSaving(true);
    setSaveError(null);
    try {
      await api.markReviewed(token, classId, id);
      onNext();
    } catch (e) {
      setSaveError((e as Error).message);
    } finally {
      setSaving(false);
    }
  };

  const a = s.answers[active];
  const passage = s.passages?.find((p) => p.id === a?.passage_id) ?? s;
  const total = (x: number) => (s.exam ? `${formatPoints(x * s.exam.thang)}/${formatPoints(s.exam.thang)}` : pctFine(x));
  const minutes = s.exam?.elapsed_seconds != null ? Math.max(1, Math.round(s.exam.elapsed_seconds / 60)) : null;

  return (
    <div className="stack">
      <div className="row">
        <button className="btn sm" onClick={onBack}><Icon as={ArrowLeft} />Danh sách</button>
      </div>
      <div className="grade-head mark-line">
        <h2 ref={heading} tabIndex={-1}>{s.nickname} · {s.exam?.ten ?? s.title}</h2>
        <p>
          Điểm lần đầu <b>{total(s.score)}</b>
          {s.revised_score != null && <> · sau khi sửa <b>{total(s.revised_score)}</b></>}
          {minutes !== null && <span className="muted"> · làm trong {minutes} phút{s.exam?.timed_out && ", hết giờ"}</span>}
          {s.reviewed_at && <span className="muted"> · đã kiểm {dayTime(s.reviewed_at)}</span>}
        </p>
      </div>
      <div className="practice">
        <article className="card reader" tabIndex={0} aria-label="Văn bản">
          <div className="hint-bar"><Icon as={Highlighter} /><span>Câu {active + 1}: <span className="mark-evidence">vàng</span> là căn cứ đáp án, <span className="mark-pick">gạch tím</span> là câu học sinh tô.</span></div>
          {(s.passages?.length ?? 0) > 1 && <h2>{passage.title}</h2>}
          <PassageView sentences={passage.sentences} isPoem={passage.genre === "tho"} byline={passage.author} picked={a?.evidence ?? []} expected={a?.expected_evidence ?? []} />
        </article>
        <div className="stack qpanel">
          {s.answers.map((x, i) => (
            <AnswerReview key={x.question_id} index={i} answer={x} active={i === active} inExam={!!s.exam} onActivate={() => setActive(i)} onChange={(attempt, it, dat) => void change(x, attempt, it, dat)} />
          ))}
          {saveError && <ErrorBox message={saveError} />}
          <div className="sticky-submit">
            <span className="small muted">{left > 0 ? `Còn ${left} bài khác chưa kiểm` : "Đây là bài cuối chưa kiểm"}</span>
            <span className="spacer" />
            <button className="btn primary" onClick={done} disabled={saving}><Icon as={Check} />{saving ? "Đang lưu…" : left > 0 ? "Đã kiểm, bài tiếp theo" : "Đã kiểm"}</button>
          </div>
        </div>
      </div>
    </div>
  );
}

/** Ghi phán định vừa đổi và điểm máy chủ tính lại vào bài đang xem. */
export function applyVerdict(s: SubmissionDetail, questionId: string, attempt: 1 | 2, item: number, dat: boolean, out: { answer_score: number; score: number; revised_score: number | null }): SubmissionDetail {
  const mark = (y: ReviewItem[]) => y.map((it) => (it.i === item ? { ...it, teacher_dat: dat } : it));
  return {
    ...s,
    score: out.score,
    revised_score: out.revised_score,
    answers: s.answers.map((a) => {
      if (a.question_id !== questionId) return a;
      if (attempt === 1) return { ...a, score: out.answer_score, y: mark(a.y ?? []) };
      return a.lan_sua ? { ...a, lan_sua: { ...a.lan_sua, score: out.answer_score, y: mark(a.lan_sua.y) } } : a;
    }),
  };
}

function AnswerReview({ index, answer: a, active, inExam, onActivate, onChange }: {
  index: number;
  answer: SubmissionAnswer;
  active: boolean;
  inExam: boolean;
  onActivate: () => void;
  onChange: (attempt: 1 | 2, it: ReviewItem, dat: boolean) => void;
}) {
  const revised = a.lan_sua?.revised_at ? a.lan_sua : null;
  const [attempt, setAttempt] = useState<1 | 2>(1);
  const view = attempt === 2 && revised ? { choice: revised.choice, text: revised.text, y: revised.y, score: revised.score ?? 0, feedback: revised.feedback } : { choice: a.choice, text: a.text, y: a.y ?? [], score: a.score, feedback: a.feedback };
  const points = (x: number) => (inExam && a.diem_toi_da != null ? `${formatPoints(x * a.diem_toi_da)}/${formatPoints(a.diem_toi_da)} điểm` : pct(x));
  const how = view.y[0]?.cach_cham ?? a.graded_by;
  return (
    <section className={`question ${active ? "active" : ""}`} onClick={onActivate} onFocus={onActivate} aria-label={`Câu ${index + 1}`}>
      <div className="qhead">
        <strong>Câu {index + 1}</strong>
        <span className="qmeta">{skillName[a.skill]}</span>
        <b className="grade-score" aria-live="polite">{points(view.score)}</b>
        <button type="button" className="btn sm see-evidence" aria-pressed={active} aria-label={`Xem căn cứ câu ${index + 1}`} onClick={onActivate}>Xem căn cứ</button>
      </div>
      <div className="prompt">{a.prompt}</div>
      {revised && (
        <div className="filters" role="group" aria-label={`Lần làm của câu ${index + 1}`}>
          <button type="button" aria-pressed={attempt === 1} onClick={() => setAttempt(1)}>Lần đầu, {points(a.score)}</button>
          <button type="button" aria-pressed={attempt === 2} onClick={() => setAttempt(2)}>Lần sửa, {points(revised.score ?? 0)}</button>
        </div>
      )}
      {a.kind === "mcq" ? (
        <p className="grade-answer">Chọn <b>{view.choice !== null ? "ABCDEF"[view.choice] : "bỏ trống"}</b>, {view.score >= 1 ? "đúng" : "chưa đúng"}.</p>
      ) : (
        <p className="grade-answer">{view.text ? quoteParts(view.text, view.y).map((p, k) => (p.items.length ? <mark key={k} className="quote">{p.text}</mark> : <span key={k}>{p.text}</span>)) : <i className="muted">bỏ trống</i>}</p>
      )}
      {a.evidence_ok !== null && <p className="small muted grade-line">{a.evidence_ok ? "Em tô đúng câu căn cứ." : "Em tô chưa đúng câu căn cứ."}</p>}
      {a.lan_sua?.skipped_at && <p className="small muted grade-line">Em chọn xem đáp án, không sửa câu này.</p>}
      {view.y.length > 0 ? (
        <>
          <p className="small muted grade-line tip-line">{how === "model" ? "AI chấm từng ý." : "Máy chấm từng ý theo từ khoá."} Thầy cô đổi nếu chưa đúng.<Tip about="cách chấm">Chỗ gạch chân trong bài là câu chữ của em được tính cho ý đó.</Tip></p>
          <ul className="verdicts">
            {view.y.map((it) => <Verdict key={it.i} it={it} name={`${a.question_id}-${attempt}-${it.i}`} onChange={(dat) => onChange(attempt, it, dat)} />)}
          </ul>
        </>
      ) : (
        a.kind === "short" && view.feedback && <p className="small muted grade-line" style={{ whiteSpace: "pre-wrap" }}>{view.feedback}</p>
      )}
    </section>
  );
}

/** Một ý và hai ô chọn Đạt / Chưa đạt (ô chọn gốc của trình duyệt nên mũi tên trên bàn phím dùng được). */
function Verdict({ it, name, onChange }: { it: ReviewItem; name: string; onChange: (dat: boolean) => void }) {
  const now = verdict(it);
  const edited = it.teacher_dat !== null && it.teacher_dat !== it.dat;
  return (
    <li className="verdict">
      <span className="verdict-text">
        {it.y}
        {edited && <span className="small verdict-edited">Thầy cô đã sửa, máy chấm {it.dat ? "đạt" : "chưa đạt"}</span>}
      </span>
      <span className="seg" role="radiogroup" aria-label={`Ý: ${it.y}`}>
        {[true, false].map((dat) => (
          <label key={String(dat)} className={dat ? "yes" : "no"}>
            <input type="radio" name={name} checked={now === dat} onChange={() => onChange(dat)} />
            {dat ? "Đạt" : "Chưa đạt"}
          </label>
        ))}
      </span>
    </li>
  );
}
