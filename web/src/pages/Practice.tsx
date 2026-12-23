import { useEffect, useRef, useState } from "react";
import { Link, useParams, useSearchParams } from "react-router-dom";
import { api, type AnswerIn, type GradeResult } from "../api";
import { ErrorBox, GenreChip, LevelChip, Loading, useAsync } from "../components/common";
import { BottomSheet, NARROW_QUERY, useMediaQuery } from "../components/BottomSheet";
import { PassageView } from "../components/PassageView";
import { ArrowLeft, BookOpenCheck, ChevronLeft, ChevronRight, Highlighter, Icon } from "../components/icons";
import { QuestionCard, type Draft } from "../components/QuestionCard";
import { scaleStyle, TextSizeControl, useTextScale } from "../components/TextSize";
import { SplitHandle, splitStyle, useSplit } from "../components/SplitHandle";
import { sentencesOf, toAnswerEvidence, type Span } from "../highlight";
import { pct } from "../labels";
import { recordAttempt, type LevelChange } from "../progress";
import { memberCard, useProgress } from "../store";

/**
 * Màn đọc (design D6 của add-revise-loop): `doc` → `lam` → `ket_qua`.
 * - `doc`: chỉ có văn bản và nút "Đã đọc xong"; câu hỏi đã tải nhưng chưa render.
 * - `lam`: câu hỏi hiện ra, văn bản vẫn trên màn hình. Máy tính: hai cột như cũ. Điện thoại
 *   (≤ 720px): câu hỏi nằm trong ngăn kéo dưới, văn bản cuộn và tô được phía trên.
 * - `ket_qua`: đã nộp, xem kết quả từng câu.
 */
type Phase = "doc" | "lam" | "ket_qua";

/** Chờ bao lâu sau khi chọn đáp án trắc nghiệm rồi mới tự sang câu sau. */
export const AUTO_NEXT_MS = 400;

export function Practice() {
  const { id = "" } = useParams();
  const [search] = useSearchParams();
  const assignmentId = search.get("bai-giao");
  const member = assignmentId ? memberCard.get() : null;
  const { progress, update } = useProgress();
  const { data: p, error, loading, reload } = useAsync(() => api.passage(id), [id]);

  const [drafts, setDrafts] = useState<Record<string, Draft>>({});
  const [active, setActive] = useState(0);
  const [result, setResult] = useState<GradeResult | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const [submitError, setSubmitError] = useState<string | null>(null);
  const [change, setChange] = useState<LevelChange>(null);
  const [readDone, setReadDone] = useState(false);
  const narrow = useMediaQuery(NARROW_QUERY);
  const panelHeading = useRef<HTMLHeadingElement>(null);
  const [scale, setScale] = useTextScale();
  const [left, setLeft] = useSplit();
  const splitBox = useRef<HTMLDivElement>(null);

  useEffect(() => {
    setReadDone(false);
    setDrafts({});
    setResult(null);
    setActive(0);
    setChange(null);
  }, [id]);

  if (loading) return <Loading />;
  if (error || !p) return <ErrorBox message={error ?? "Không tải được bài."} onRetry={reload} />;

  const phase: Phase = result ? "ket_qua" : readDone ? "lam" : "doc";
  const questions = p.questions;
  const draftOf = (qid: string): Draft => drafts[qid] ?? { evidence: [], highlights: [] };
  const current = questions[active];
  const currentResult = result?.results.find((r) => r.question_id === current?.id);
  const answered = questions.filter((q) => {
    const d = draftOf(q.id);
    return q.kind === "mcq" ? d.choice !== undefined : (d.text ?? "").trim().length > 0;
  }).length;

  const setHighlights = (highlights: Span[]) => {
    if (!current || phase !== "lam") return;
    setDrafts({ ...drafts, [current.id]: { ...draftOf(current.id), highlights, evidence: sentencesOf(highlights) } });
  };

  const submit = async () => {
    setSubmitting(true);
    setSubmitError(null);
    try {
      const answers: AnswerIn[] = questions.map((q) => {
        const d = draftOf(q.id);
        return { question_id: q.id, choice: d.choice, text: d.text, ...toAnswerEvidence(d.highlights ?? []) };
      });
      const r = await api.grade(p.id, answers, { memberToken: member?.token, assignmentId });
      setResult(r);
      const out = recordAttempt(progress, {
        passageId: p.id, title: p.title, genre: p.genre, level: p.level, at: new Date().toISOString(), score: r.score,
        results: r.results.map((x) => ({ questionId: x.question_id, skill: x.skill, score: x.score })),
      });
      update(() => out.progress);
      setChange(out.change);
      window.scrollTo({ top: 0, behavior: "smooth" });
    } catch (e) {
      setSubmitError((e as Error).message);
    } finally {
      setSubmitting(false);
    }
  };

  const finishReading = () => {
    setReadDone(true);
    setActive(0);
    // Chuyển tiêu điểm tới phần câu hỏi vừa hiện. Điện thoại: câu hỏi ở ngăn kéo dưới nên đưa
    // văn bản về đầu để em đọc lại khi làm bài; máy tính: cuộn tới câu hỏi nếu đang khuất.
    if (narrow) window.scrollTo({ top: 0 });
    requestAnimationFrame(() => panelHeading.current?.focus({ preventScroll: narrow }));
  };

  const memberNotice = member && <div className="notice small">Bài giao của lớp <b>{member.className}</b>. Kết quả sẽ gửi cho giáo viên.</div>;

  /** Chuyển tới câu `i` và cuộn câu đó lên đầu cột câu hỏi (hoặc ngăn kéo trên điện thoại). */
  const goTo = (i: number) => {
    if (i < 0 || i >= questions.length) return;
    setActive(i);
    const smooth = !window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
    requestAnimationFrame(() =>
      document.getElementById(`cau-${questions[i].id}`)?.scrollIntoView?.({ behavior: smooth ? "smooth" : "auto", block: "start" }),
    );
  };

  const isAnswered = (qid: string) => {
    const q = questions.find((x) => x.id === qid);
    const d = draftOf(qid);
    return q?.kind === "mcq" ? d.choice !== undefined : (d.text ?? "").trim().length > 0;
  };

  const onDraftChange = (i: number, d: Draft) => {
    const q = questions[i];
    const before = draftOf(q.id).choice;
    setDrafts({ ...drafts, [q.id]: d });
    // Chọn xong một đáp án trắc nghiệm thì tự sang câu sau (dừng một nhịp để em thấy mình đã chọn).
    // Câu trả lời ngắn không tự chuyển vì em còn đang gõ. Muốn tô căn cứ cho câu vừa chọn thì bấm
    // "Câu trước" hoặc số câu.
    if (phase === "lam" && q.kind === "mcq" && d.choice !== undefined && d.choice !== before && i < questions.length - 1) {
      window.setTimeout(() => goTo(i + 1), AUTO_NEXT_MS);
    }
  };

  const cards = questions.map((q, i) => (
    <div key={q.id} id={`cau-${q.id}`} className="qcard-anchor">
      <QuestionCard
        index={i}
        question={q}
        draft={draftOf(q.id)}
        active={i === active}
        result={result?.results.find((r) => r.question_id === q.id)}
        onActivate={() => setActive(i)}
        onChange={(d) => onDraftChange(i, d)}
      />
    </div>
  ));

  const nav = (
    <div className="qnav" role="group" aria-label="Chuyển câu">
      <button type="button" className="btn sm" onClick={() => goTo(active - 1)} disabled={active <= 0} aria-label="Câu trước">
        <Icon as={ChevronLeft} size={16} /><span className="qnav-text">Câu trước</span>
      </button>
      <span className="qnav-dots">
        {questions.map((q, i) => {
          const r = result?.results.find((x) => x.question_id === q.id);
          const state = r ? (r.correct || r.score >= 0.999 ? " good" : r.score > 0 ? " part" : " bad") : isAnswered(q.id) ? " done" : "";
          const label = `Câu ${i + 1}${r ? `, ${pct(r.score)}` : isAnswered(q.id) ? ", đã làm" : ", chưa làm"}`;
          return (
            <button key={q.id} type="button" className={`qdot${state}`} aria-label={label} aria-current={i === active ? "step" : undefined} onClick={() => goTo(i)}>
              {i + 1}
            </button>
          );
        })}
      </span>
      <button type="button" className="btn sm" onClick={() => goTo(active + 1)} disabled={active >= questions.length - 1} aria-label="Câu sau">
        <span className="qnav-text">Câu sau</span><Icon as={ChevronRight} size={16} />
      </button>
    </div>
  );

  const actions = !result ? (
    <div className="sticky-submit">
      {nav}
      <span className="spacer" />
      <span className="muted small qnav-count" style={{ alignSelf: "center" }}>Đã làm {answered}/{questions.length}</span>
      <button className="btn primary" disabled={submitting || answered === 0} onClick={submit}>
        {submitting ? "Đang chấm…" : "Nộp bài"}
      </button>
    </div>
  ) : (
    <div className="sticky-submit">
      {nav}
      <span className="spacer" />
      <Link className="btn primary" to="/thu-vien">Chọn bài tiếp theo</Link>
      <button className="btn" onClick={() => { setResult(null); setDrafts({}); setActive(0); setChange(null); }}>Làm lại bài này</button>
    </div>
  );

  const summary = result ? `Kết quả ${pct(result.score)}` : `Đã làm ${answered}/${questions.length}`;

  const summaryCard = result && (
    <ResultSummary score={result.score} change={change} inClass={!!member} fallback={result.results.some((r) => r.cham_y?.du_phong)} />
  );

  return (
    <div className="practice-page" style={{ ...scaleStyle(scale), ...splitStyle(left) }}>
      <div className="practice-tools">
        <Link className="btn sm ghost" to="/thu-vien"><Icon as={ArrowLeft} size={16} /> Thư viện</Link>
        <span className="spacer" />
        <TextSizeControl scale={scale} onChange={setScale} />
      </div>
      {narrow && summaryCard}
      <div ref={splitBox} className={`practice${phase === "doc" ? " reading" : ""}${narrow ? " narrow" : ""}`}>
        <article className="card reader" aria-label="Văn bản">
          <div className="meta">
            <GenreChip genre={p.genre} />
            <LevelChip level={p.level} />
            <span className="chip">Lớp {p.grade}</span>
          </div>
          <h1>{p.title}</h1>
          <p className="muted small">{p.author}{p.source && p.source !== p.author ? ` · ${p.source}` : ""}</p>
          {phase === "lam" && current && (
            <div className="hint-bar"><Icon as={Highlighter} /><span>Đang tô căn cứ cho <b>câu {active + 1}</b>. Chọn cụm từ rồi bấm “Tô căn cứ”, hoặc bấm vào câu để tô cả câu. Bấm vào phần đã tô để bỏ.</span></div>
          )}
          {result && currentResult && (
            <div className="hint-bar">
              <Icon as={Highlighter} />
              <span>
                Câu {active + 1}: <span className="mark-evidence">tô vàng</span> là căn cứ đúng,{" "}
                <span className="mark-pick">gạch xanh</span> là phần em đã tô.
              </span>
            </div>
          )}
          <PassageView
            sentences={p.sentences}
            isPoem={p.genre === "tho"}
            highlights={current ? draftOf(current.id).highlights : []}
            expected={currentResult?.expected_evidence ?? []}
            onHighlightsChange={phase === "lam" ? setHighlights : undefined}
          />
          {phase === "doc" && (
            <div className="read-done">
              {memberNotice}
              <p className="muted small">Đọc hết văn bản một lượt. Đọc xong em bấm nút bên dưới để xem câu hỏi.</p>
              <button type="button" className="btn primary" onClick={finishReading}>
                <Icon as={BookOpenCheck} size={18} />
                Đã đọc xong
              </button>
            </div>
          )}
        </article>

        {phase !== "doc" && (narrow ? (
          <BottomSheet title="Câu hỏi" summary={summary} footer={actions}>
            <div className="stack">
              <h2 className="sr-only" ref={panelHeading} tabIndex={-1}>Câu hỏi</h2>
              {memberNotice}
              {cards}
              {submitError && <ErrorBox message={submitError} />}
            </div>
          </BottomSheet>
        ) : (
          <>
          <SplitHandle container={splitBox} left={left} onChange={setLeft} />
          <section className="stack qpanel" aria-labelledby="cau-hoi">
            {summaryCard}
            <h2 className="panel-title" id="cau-hoi" ref={panelHeading} tabIndex={-1}>Câu hỏi</h2>
            {memberNotice}
            {cards}
            {submitError && <ErrorBox message={submitError} />}
            {actions}
          </section>
          </>
        ))}

      </div>
    </div>
  );
}

function ResultSummary({ score, change, inClass, fallback }: { score: number; change: LevelChange; inClass: boolean; fallback: boolean }) {
  return (
    <div className="card stack" aria-live="polite">
      <div className="row">
        <h2 style={{ margin: 0 }}>Kết quả: {pct(score)}</h2>
        <span className="spacer" />
        {inClass && <span className="chip good">Đã gửi cho giáo viên</span>}
      </div>
      <div className="scorebar" aria-hidden><span style={{ width: pct(score) }} /></div>
      {fallback && (
        <div className="notice warn" role="status">
          <b>Chấm theo từ khoá.</b> AI chấm đang tạm nghỉ, các câu trả lời ngắn lần này được chấm theo từ khoá.
        </div>
      )}
      {change && change.to > change.from && <div className="notice">Lên mức {change.to}! Bài tiếp theo sẽ khó hơn một chút.</div>}
      {change && change.to < change.from && (
        <div className="notice warn">
          Mình củng cố lại ở mức {change.to} vài bài nhé. Đọc chắc ở mức này sẽ giúp em lên lại nhanh hơn.
        </div>
      )}
      <p className="small muted" style={{ margin: 0 }}>Bấm vào từng câu bên dưới để xem căn cứ đúng được tô vàng trong văn bản.</p>
    </div>
  );
}
