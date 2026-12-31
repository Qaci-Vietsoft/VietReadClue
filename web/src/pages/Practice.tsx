import { Tip } from "../components/Tip";
import { useEffect, useRef, useState } from "react";
import { Link, useParams, useSearchParams } from "react-router-dom";
import { api, type AnswerIn, type GradedAnswer, type GradeResult, type HintResult } from "../api";
import { ErrorBox, Loading, useAsync } from "../components/common";
import { NO_HINT, withHint, type HintState } from "../components/HintPanel";
import { ReviseFooter } from "../components/ReviseFooter";
import { LiveInvite } from "../components/LiveInvite";
import { CountUp } from "../components/CountUp";
import { ScoreTeacher } from "../components/ScoreTeacher";
import { useExplain } from "../useExplain";
import { hintMarks, lessonOf } from "../chuaBai";
import { momentOf, useCompanion, useCompanionPlace } from "../companion";
import { BottomSheet, NARROW_QUERY, useMediaQuery } from "../components/BottomSheet";
import { PassageView } from "../components/PassageView";
import { ArrowLeft, BookOpenCheck, Highlighter, Icon } from "../components/icons";
import { QuestionNav } from "../components/QuestionNav";
import { QuestionCard, type Draft } from "../components/QuestionCard";
import { scaleStyle, TextSizeControl, useTextScale } from "../components/TextSize";
import { SplitHandle, splitStyle, useSplit } from "../components/SplitHandle";
import { sentencesOf, toAnswerEvidence, type Span } from "../highlight";
import { genreName, pct, pctFine, scoreTone } from "../labels";
import { recordAttempt, recordRevision, type LevelChange } from "../progress";
import { usePageTitle } from "../pageTitle";
import { reportPractice } from "../pilotEvent";
import { memberCard, useProgress } from "../store";

/**
 * Màn đọc (design D6 của add-revise-loop): `doc` → `lam` → `ket_qua`.
 * - `doc`: chỉ có văn bản và nút "Đã đọc xong"; câu hỏi đã tải nhưng chưa render.
 * - `lam`: câu hỏi hiện ra, văn bản vẫn trên màn hình. Máy tính: hai cột như cũ. Điện thoại
 *   (≤ 720px): câu hỏi nằm trong ngăn kéo dưới, văn bản cuộn và tô được phía trên.
 * - `ket_qua`: đã nộp, xem kết quả từng câu. Câu chưa đúng ở trạng thái chờ sửa: không lộ đáp án,
 *   có gợi ý ba bậc, được nộp lại một lần hoặc bỏ sửa để xem đáp án (design D3, D7). Điểm lần đầu
 *   bị khoá; tổng kết so "lần đầu → sau sửa".
 */
type Phase = "doc" | "lam" | "ket_qua";

/** Bài giao của em đang chờ phiếu của phụ huynh: chấm xong nhưng chưa lưu vào lớp. */
export const NOT_STORED = "Bài đã chấm nhưng chưa lưu vào lớp, vì thầy cô chưa nhận phiếu đồng ý của bố mẹ.";

/** Chờ bao lâu sau khi chọn đáp án trắc nghiệm rồi mới tự sang câu sau. */
export const AUTO_NEXT_MS = 400;

/** Mã lần làm hết hạn sau 24 giờ (design D1): lưu tạm quá hạn này thì bỏ. */
const SAVE_TTL_MS = 24 * 60 * 60 * 1000;

/**
 * Bài đang sửa, lưu trong `sessionStorage` theo văn bản (design D6): tải lại trang không mất quyền
 * sửa. Chỉ ở trình duyệt của em, tự xoá khi mọi câu đã chốt hoặc mã hết hạn.
 */
interface Saved {
  at: number;
  lanLam: string;
  result: GradeResult;
  firstScore: number;
  scoreAfter: number | null;
  firstScores: Record<string, number>;
  drafts: Record<string, Draft>;
  firstDrafts: Record<string, Draft>;
  hints: Record<string, HintState>;
}

const saveKey = (id: string) => `readclue.revise.${id}`;

export function loadSaved(id: string, now = Date.now()): Saved | null {
  try {
    const raw = sessionStorage.getItem(saveKey(id));
    if (!raw) return null;
    const s = JSON.parse(raw) as Saved;
    if (!s.lanLam || now - s.at > SAVE_TTL_MS) {
      sessionStorage.removeItem(saveKey(id));
      return null;
    }
    return s;
  } catch {
    return null;
  }
}

function writeSaved(id: string, s: Saved | null) {
  try {
    if (s) sessionStorage.setItem(saveKey(id), JSON.stringify(s));
    else sessionStorage.removeItem(saveKey(id));
  } catch {
    // Trình duyệt chặn lưu: vẫn sửa được, chỉ mất khi tải lại trang.
  }
}

const pendingOf = (r: GradeResult | null) => (r?.results ?? []).filter((x) => x.trang_thai === "cho_sua");

export function Practice() {
  const { id = "" } = useParams();
  const [search] = useSearchParams();
  const assignmentId = search.get("bai-giao");
  const member = assignmentId ? memberCard.get() : null;
  const { progress, update } = useProgress();
  const { data: p, error, loading, reload } = useAsync(() => api.passage(id, member?.token), [id, member?.token]);

  usePageTitle(p?.title);

  const [drafts, setDrafts] = useState<Record<string, Draft>>({});
  const [active, setActive] = useState(0);
  const [result, setResult] = useState<GradeResult | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const [submitError, setSubmitError] = useState<string | null>(null);
  const [change, setChange] = useState<LevelChange>(null);
  const [readDone, setReadDone] = useState(false);
  // Vòng sửa: mã lần làm, điểm lần đầu (khoá), điểm sau sửa, bài lần đầu (để hiện lại khi bỏ sửa).
  const [lanLam, setLanLam] = useState<string | null>(null);
  const [firstScore, setFirstScore] = useState(0);
  const [scoreAfter, setScoreAfter] = useState<number | null>(null);
  const [firstScores, setFirstScores] = useState<Record<string, number>>({});
  const [firstDrafts, setFirstDrafts] = useState<Record<string, Draft>>({});
  const [hints, setHints] = useState<Record<string, HintState>>({});
  /** Em đã bắt đầu để cô chữa từng câu: cô rời thẻ điểm, tới đứng ở câu đang mở. */
  const [walk, setWalk] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const [cardError, setCardError] = useState<Record<string, string | null>>({});
  const told = useExplain(lanLam, member?.token);
  const narrow = useMediaQuery(NARROW_QUERY);
  const panelHeading = useRef<HTMLHeadingElement>(null);
  const [scale, setScale] = useTextScale();
  const [left, setLeft] = useSplit();
  const splitBox = useRef<HTMLDivElement>(null);
  const justGraded = useRef(false);

  useEffect(() => {
    const saved = loadSaved(id);
    setReadDone(!!saved);
    setDrafts(saved?.drafts ?? {});
    setResult(saved?.result ?? null);
    setLanLam(saved?.lanLam ?? null);
    setFirstScore(saved?.firstScore ?? 0);
    setScoreAfter(saved?.scoreAfter ?? null);
    setFirstScores(saved?.firstScores ?? {});
    setFirstDrafts(saved?.firstDrafts ?? {});
    setHints(saved?.hints ?? {});
    setCardError({});
    setActive(0);
    setChange(null);
    setWalk(!!saved);
  }, [id]);

  // Ghi lại bài đang sửa sau mỗi thay đổi; hết câu chờ sửa thì xoá.
  useEffect(() => {
    if (!result || !lanLam || pendingOf(result).length === 0) {
      if (result) writeSaved(id, null);
      return;
    }
    writeSaved(id, { at: Date.now(), lanLam, result, firstScore, scoreAfter, firstScores, drafts, firstDrafts, hints });
  }, [id, result, lanLam, firstScore, scoreAfter, firstScores, drafts, firstDrafts, hints]);

  // Vừa nộp bài: đưa thẻ kết quả vào tầm mắt (cột câu hỏi, trang và ngăn kéo cuộn riêng nhau).
  useEffect(() => {
    if (!result || !justGraded.current) return;
    justGraded.current = false;
    window.scrollTo({ top: 0 });
    document.querySelector(".sheet-scroll")?.scrollTo?.({ top: 0 });
    // Điện thoại: thẻ kết quả đã nằm đầu trang.
    if (!narrow) document.getElementById("ket-qua")?.scrollIntoView?.({ block: "start" });
  }, [result, narrow]);

  // Người đi cùng biết em đang đọc, đang làm câu nào hay đang sửa.
  const { react } = useCompanion();
  const q0 = p?.questions[active];
  useCompanionPlace(p ? {
    o: result ? "sua" : readDone ? "lam" : "doc", passage: p, muc: q0?.skill, memberToken: member?.token,
    questionId: readDone ? q0?.id : undefined, lanLam: result ? lanLam : null,
  } : null);

  if (loading) return <Loading />;
  if (error || !p) return <ErrorBox message={error ?? "Không tải được bài."} onRetry={reload} />;

  const byline = [p.author, p.source !== p.author && p.source].filter(Boolean).join(" · ");
  const phase: Phase = result ? "ket_qua" : readDone ? "lam" : "doc";
  const questions = p.questions;
  const draftOf = (qid: string): Draft => drafts[qid] ?? { evidence: [], highlights: [] };
  const current = questions[active];
  const resultOf = (qid: string) => result?.results.find((r) => r.question_id === qid);
  const currentResult = current ? resultOf(current.id) : undefined;
  const currentPending = currentResult?.trang_thai === "cho_sua";
  const pendingCount = pendingOf(result).length;
  const canEdit = phase === "lam" || (phase === "ket_qua" && currentPending);
  const answered = questions.filter((q) => {
    const d = draftOf(q.id);
    return q.kind === "mcq" ? d.choice !== undefined : (d.text ?? "").trim().length > 0;
  }).length;

  const setHighlights = (highlights: Span[]) => {
    if (!current || !canEdit) return;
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
      if (!member) reportPractice();
      justGraded.current = true;
      react(momentOf(r.score));
      setResult(r);
      setWalk(false);
      // Mở sẵn câu đầu tiên còn được sửa; đúng hết thì về câu 1.
      setActive(Math.max(0, questions.findIndex((q) => r.results.some((x) => x.question_id === q.id && x.trang_thai === "cho_sua"))));
      setLanLam(r.lan_lam ?? null);
      setFirstScore(r.score);
      setScoreAfter(null);
      setFirstScores(Object.fromEntries(r.results.map((x) => [x.question_id, x.score])));
      setFirstDrafts(drafts);
      setHints({});
      const out = recordAttempt(progress, {
        passageId: p.id, title: p.title, genre: p.genre, level: p.level, at: new Date().toISOString(), score: r.score,
        results: r.results.map((x) => ({ questionId: x.question_id, skill: x.skill, score: x.score, kind: x.kind })),
      });
      update(() => out.progress);
      setChange(out.change);
    } catch (e) {
      setSubmitError((e as Error).message);
    } finally {
      setSubmitting(false);
    }
  };

  const replaceResult = (qid: string, next: (old: GradedAnswer) => GradedAnswer) =>
    setResult((r) => (r ? { ...r, results: r.results.map((x) => (x.question_id === qid ? next(x) : x)) } : r));

  const failCard = (qid: string, e: unknown) => setCardError((m) => ({ ...m, [qid]: (e as Error).message }));

  /** Nộp lại một câu chờ sửa (một lần). Điểm lần đầu không đổi; lần sửa có đủ đáp án. */
  const revise = async (qid: string) => {
    if (!lanLam) return;
    setBusy(qid);
    setCardError((m) => ({ ...m, [qid]: null }));
    try {
      const d = draftOf(qid);
      const r = await api.revise(p.id, lanLam, [{ question_id: qid, choice: d.choice, text: d.text, ...toAnswerEvidence(d.highlights ?? []) }], member?.token);
      const got = r.results.find((x) => x.question_id === qid);
      if (got) {
        replaceResult(qid, () => ({ ...got.lan_sua, trang_thai: "da_sua" }));
        setWalk(true);
        update((pr) => recordRevision(pr, p.id, qid, got.lan_sua.score));
      }
      setLanLam(r.lan_lam);
      setScoreAfter(r.score_sau_sua);
    } catch (e) {
      failCard(qid, e);
    } finally {
      setBusy(null);
    }
  };

  /** Bỏ sửa: xem đáp án ngay, câu giữ điểm lần đầu và bài làm lần đầu. */
  const skip = async (qid: string) => {
    if (!lanLam) return;
    setBusy(qid);
    setCardError((m) => ({ ...m, [qid]: null }));
    try {
      const r = await api.reveal(p.id, lanLam, [qid], member?.token);
      const got = r.results.find((x) => x.question_id === qid);
      if (got) {
        replaceResult(qid, (old) => ({
          ...old,
          trang_thai: "bo_sua",
          correct_index: got.correct_index,
          explanation: got.explanation,
          dap_an: got.dap_an,
          loi_co: got.loi_co,
          giai: got.giai,
          expected_evidence: got.expected_evidence,
          cham_y: old.cham_y ?? got.cham_y_day_du,
        }));
        setDrafts((m) => ({ ...m, [qid]: firstDrafts[qid] ?? m[qid] }));
        setWalk(true);
      }
      setLanLam(r.lan_lam);
      setScoreAfter(r.score_sau_sua);
    } catch (e) {
      failCard(qid, e);
    } finally {
      setBusy(null);
    }
  };

  /** Xin gợi ý bậc `level` cho câu chờ sửa. Bậc 2 gửi kèm bản nháp hiện tại (máy chủ không lưu). */
  const askHint = async (qid: string, level: 1 | 2 | 3) => {
    if (!lanLam) return;
    // Bậc đã xem: cô khoanh lại chỗ đó, không hỏi máy chủ lần nữa.
    if (hints[qid]?.byLevel[level]) return setHints((m) => ({ ...m, [qid]: { ...m[qid], now: level } }));
    setBusy(qid);
    setCardError((m) => ({ ...m, [qid]: null }));
    try {
      const body = level === 2 ? { lan_lam: lanLam, level, draft: draftOf(qid).text ?? "" } : { lan_lam: lanLam, level };
      const h: HintResult = await api.hint(qid, body, member?.token);
      setHints((m) => {
        const old = m[qid] ?? NO_HINT;
        return { ...m, [qid]: withHint(old, level, h) };
      });
    } catch (e) {
      failCard(qid, e);
    } finally {
      setBusy(null);
    }
  };

  /** Lượt sửa không dùng được nữa: về lúc chưa nộp, giữ nguyên câu trả lời đã viết. */
  const redo = () => {
    writeSaved(id, null);
    setResult(null);
    setLanLam(null);
    setHints({});
    setCardError({});
    setWalk(false);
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
    if (result) setWalk(true);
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
    <div key={q.id} id={`cau-${q.id}`} className={`qcard-anchor${i === active ? " on" : ""}`}>
      <QuestionCard
        index={i}
        question={q}
        sentences={p.sentences}
        draft={draftOf(q.id)}
        active={i === active}
        result={resultOf(q.id)}
        onActivate={() => { if (i !== active && result) setWalk(true); setActive(i); }}
        onChange={(d) => onDraftChange(i, d)}
        footer={<ReviseFooter
          r={resultOf(q.id)}
          first={firstScores[q.id]}
          canRevise={!!lanLam}
          explain={resultOf(q.id) && told(resultOf(q.id)!).explain}
          isPoem={p.genre === "tho"}
          hint={hints[q.id] ?? NO_HINT}
          busy={busy === q.id}
          anyBusy={busy !== null}
          error={cardError[q.id] ?? null}
          changed={isAnswered(q.id)}
          onRevise={() => revise(q.id)}
          onSkip={() => skip(q.id)}
          sentences={p.sentences}
          prompt={q.prompt}
          here={walk && i === active}
          onNext={i < questions.length - 1 ? () => goTo(i + 1) : undefined}
          onRedo={redo}
          onHint={(l) => { setActive(i); setWalk(true); void askHint(q.id, l); }}
        />}
      />
    </div>
  ));

  const nav = (
    <QuestionNav
      count={questions.length}
      active={active}
      onGo={goTo}
      dot={(i) => {
        const q = questions[i];
        const r = result?.results.find((x) => x.question_id === q.id);
        const state = r ? (r.correct || r.score >= 0.999 ? "good" : r.score > 0 || r.trang_thai === "cho_sua" ? "part" : "bad") : isAnswered(q.id) ? "done" : "";
        return { state, label: `Câu ${i + 1}${r ? `, ${pct(r.score)}` : isAnswered(q.id) ? ", đã làm" : ", chưa làm"}` };
      }}
    />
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
      {pendingCount > 0 && <span className="muted small qnav-count" style={{ alignSelf: "center" }}>Còn {pendingCount} câu được sửa</span>}
      <Link className={`btn${pendingCount > 0 ? "" : " primary"}`} to="/thu-vien">{pendingCount > 0 ? "Bài khác" : "Chọn bài tiếp theo"}</Link>
    </div>
  );

  const summary = result ? `Kết quả ${pctFine(firstScore)}${scoreAfter !== null ? ` → ${pctFine(scoreAfter)}` : ""}` : `Đã làm ${answered}/${questions.length}`;

  const summaryCard = result && (
    <ResultSummary
      score={firstScore}
      after={scoreAfter}
      pending={pendingCount}
      change={change}
      inClass={!!member}
      stored={result.stored !== false}
      fallback={result.results.some((r) => r.cham_y?.du_phong)}
      onWalk={walk || !result.results.some((r) => r.trang_thai) ? undefined : () => goTo(0)}
    />
  );
  const currentHint = current ? hints[current.id] : undefined;
  const lesson = walk && current && currentResult?.trang_thai
    ? lessonOf({
      ...told(currentResult), hint: currentHint, sentences: p.sentences, isPoem: p.genre === "tho", prompt: current.prompt,
    })
    : null;

  return (
    <div className="practice-page" style={{ ...scaleStyle(scale), ...splitStyle(left) }}>
      <div className="practice-tools">
        <Link className="btn sm ghost" to="/thu-vien"><Icon as={ArrowLeft} size={16} /> Thư viện</Link>
        <span className="spacer" />
        <TextSizeControl scale={scale} onChange={setScale} />
      </div>
      {narrow && summaryCard}
      <div ref={splitBox} className={`practice${phase === "doc" ? " reading" : ""}${narrow ? " narrow" : ""}`}>
        <article className="card reader" aria-label="Văn bản" tabIndex={canEdit ? undefined : 0}>
          <p className="reader-kind" data-genre={p.genre}><span className="genre-word">{genreName[p.genre]}</span> lớp {p.grade}, mức {p.level}</p>
          <h1>{p.title}</h1>
          {p.genre !== "tho" && byline && <p className="muted small">{byline}</p>}
          {phase === "lam" && current && (
            <div className="hint-bar"><Icon as={Highlighter} /><span>Bấm vào câu văn làm căn cứ cho <b>câu {active + 1}</b>.</span><Tip about="cách tô căn cứ">Bấm vào câu để tô cả câu, hoặc chọn một cụm từ rồi bấm “Tô căn cứ”. Bấm vào phần đã tô để bỏ.</Tip></div>
          )}
          {result && currentPending && (
            <div className="hint-bar"><Icon as={Highlighter} /><span>Em đang sửa câu {active + 1}, được sửa một lần.</span><Tip about="cách sửa">Em sửa câu trả lời, tô lại căn cứ nếu cần, rồi bấm “Nộp lại câu này”.</Tip></div>
          )}
          {result && currentResult && !currentPending && (
            <div className="hint-bar">
              <Icon as={Highlighter} />
              <span>
                Câu {active + 1}: <span className="mark-evidence">tô vàng</span> là căn cứ đúng,{" "}
                <span className="mark-pick">gạch tím</span> là phần em đã tô.
              </span>
            </div>
          )}
          <PassageView
            luot={`bai|${p.id}`}
            sentences={p.sentences}
            isPoem={p.genre === "tho"}
            byline={byline}
            highlights={current ? draftOf(current.id).highlights : []}
            expected={currentResult?.expected_evidence ?? []}
            {...hintMarks(currentPending ? currentHint : null)}
            lesson={lesson}
            onBack={narrow ? undefined : () => goTo(active)}
            onHighlightsChange={canEdit ? setHighlights : undefined}
          />
          {phase === "doc" && (
            <div className="read-done">
              {memberNotice}
              {!member && <LiveInvite slug={p.slug} />}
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

/** Lời nhắn theo điểm: khen khi tốt, chỉ việc tiếp theo khi chưa, không chê. */
const cheer = (score: number) =>
  ({ good: "Tuyệt vời! Em đọc rất chắc bài này.", mid: "Tốt lắm! Em đã nắm được phần lớn bài.", low: "Em đã làm xong bài. Mình xem lại từng câu nhé." })[scoreTone(score)];

function ResultSummary({ score, after, pending, change, inClass, stored, fallback, onWalk }: { score: number; after: number | null; pending: number; change: LevelChange; inClass: boolean; stored: boolean; fallback: boolean; /** Mời cô chữa từng câu; đã chữa rồi thì thôi. */ onWalk?: () => void }) {
  return (
    <div className="card mark-box" id="ket-qua" aria-live="polite">
      <h2 className="mark-score">
        {onWalk && <ScoreTeacher score={after ?? score} />}
        {after !== null
          ? <><span className="mark-cap">Lần đầu {pctFine(score)} → sau sửa </span><span className="mark-num"><CountUp value={after} format={pctFine} /></span></>
          : <><span className="mark-cap">Kết quả: </span><span className="mark-num"><CountUp value={score} format={pct} /></span></>}
      </h2>
      <div className="mark-note">
        <p className="mark-cap">{cheer(after ?? score)}</p>
        {pending > 0 ? (
          <p className="tip-line"><span>Còn <b>{pending} câu</b> chưa đúng, em sửa nhé.</span><Tip about="sửa bài">Mỗi câu được sửa một lần, có gợi ý từng bước. Điểm lần đầu được giữ nguyên.</Tip></p>
        ) : (
          <p>Chọn từng câu để xem căn cứ đúng được tô vàng trong bài đọc.</p>
        )}
        {onWalk && <div><button type="button" className="btn primary" onClick={onWalk}>Chữa từng câu</button></div>}
        {change && change.to > change.from && <p><b>Lên mức {change.to}!</b> Bài tiếp theo sẽ khó hơn một chút.</p>}
        {change && change.to < change.from && <p>Mình củng cố lại ở mức {change.to} vài bài nhé. Đọc chắc ở mức này sẽ giúp em lên lại nhanh hơn.</p>}
        <p className="small muted">Điểm ước tính, do máy chấm.</p>
        {inClass && stored && <p>Bài đã gửi cho giáo viên.</p>}
        {inClass && !stored && <p className="notice warn small">{NOT_STORED}</p>}
        {fallback && (
          <div className="notice warn small" role="status">
            <b>Chấm theo từ khoá.</b> AI chấm đang tạm nghỉ, các câu trả lời ngắn lần này được chấm theo từ khoá.
          </div>
        )}
      </div>
    </div>
  );
}
