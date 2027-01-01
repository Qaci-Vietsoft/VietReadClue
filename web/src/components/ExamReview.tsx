import { useEffect, useRef, useState } from "react";
import { api, type ExamDetail, type ExamRevision, type GradedAnswer, type RevealResult, type ReviseResult } from "../api";
import { formatPoints } from "../exam";
import type { ExamOutcome } from "../pages/Exam";
import { useCompanionPlace } from "../companion";
import { useExplain } from "../useExplain";
import { hintMarks, lessonOf } from "../chuaBai";
import { pct } from "../labels";
import { NO_HINT, withHint, type HintState } from "./HintPanel";
import { BottomSheet, NARROW_QUERY, useMediaQuery } from "./BottomSheet";
import { Highlighter, Icon } from "./icons";
import { PassageView } from "./PassageView";
import { QuestionCard, type Draft } from "./QuestionCard";
import { QuestionNav } from "./QuestionNav";
import { SplitHandle, splitStyle, useSplit } from "./SplitHandle";
import { ReviseFooter } from "./ReviseFooter";

/** Mã lần làm hết hạn sau 24 giờ nên bài đang chữa cũng chỉ giữ chừng đó. */
const TTL_MS = 24 * 60 * 60 * 1000;
const key = (examId: string) => `readclue.exam-review.${examId}`;

/** Bài đang chữa. Lưu trong phiên của trình duyệt để tải lại trang không mất lượt sửa. */
export interface ReviewState {
  outcome: ExamOutcome;
  lanLam: string | null;
  results: GradedAnswer[];
  drafts: Record<string, Draft>;
  hints: Record<string, HintState>;
  /** Điểm theo thang sau các câu đã sửa; `null` khi chưa sửa câu nào. */
  revision: ExamRevision | null;
}

const pending = (r: ReviewState) => r.results.some((x) => x.trang_thai === "cho_sua");

export function loadReview(examId: string, now = Date.now()): ReviewState | null {
  try {
    const raw = sessionStorage.getItem(key(examId));
    if (!raw) return null;
    const s = JSON.parse(raw) as { at: number; state: ReviewState };
    if (now - s.at <= TTL_MS && s.state.lanLam) return s.state;
    sessionStorage.removeItem(key(examId));
  } catch {
    /* trình duyệt chặn lưu */
  }
  return null;
}

export function saveReview(examId: string, state: ReviewState | null) {
  try {
    if (state && pending(state)) sessionStorage.setItem(key(examId), JSON.stringify({ at: Date.now(), state }));
    else sessionStorage.removeItem(key(examId));
  } catch {
    /* vẫn chữa được, chỉ mất khi tải lại trang */
  }
}

/**
 * Chữa đề thi thử: cùng thẻ câu, gợi ý ba bậc và luật "sửa một lần" với màn luyện. Điểm lần đầu đứng
 * yên, điểm sau sửa hiện cạnh.
 */
export function ExamReview({ exam, initial, memberToken, onRevised, onClose }: {
  exam: ExamDetail;
  initial: ReviewState;
  memberToken?: string | null;
  onRevised: (rev: ExamRevision) => void;
  onClose: (state: ReviewState) => void;
}) {
  const [state, setState] = useState(initial);
  const [active, setActive] = useState(() => Math.max(0, exam.cau.findIndex((q) => initial.results.some((r) => r.question_id === q.question_id && r.trang_thai === "cho_sua"))));
  const [busy, setBusy] = useState<string | null>(null);
  const [errors, setErrors] = useState<Record<string, string | null>>({});
  useEffect(() => saveReview(exam.id, state), [exam.id, state]);
  useEffect(() => { window.scrollTo?.({ top: 0 }); }, []);

  const { outcome, lanLam, results, drafts, hints, revision } = state;
  const told = useExplain(lanLam, memberToken);
  const resultOf = (id: string) => results.find((r) => r.question_id === id);
  const draftOf = (id: string): Draft => drafts[id] ?? { evidence: [] };
  const firstOf = (id: string) => { const c = outcome.r.cau.find((x) => x.question_id === id); return c ? c.diem / (c.diem_toi_da || 1) : 0; };
  const current = exam.cau[active];
  const now = current && resultOf(current.question_id);
  const open = now?.trang_thai === "cho_sua";
  const hint = current && hints[current.question_id];
  const passage = exam.van_ban.find((v) => v.so === current?.van_ban) ?? exam.van_ban[0];
  const waiting = results.filter((r) => r.trang_thai === "cho_sua").length;

  useCompanionPlace(current && passage ? { o: "sua", passage: passage.passage, questionId: current.question_id, muc: current.muc, lanLam, memberToken } : null);

  const work = async (id: string, fn: () => Promise<void>) => {
    setBusy(id);
    setErrors((e) => ({ ...e, [id]: null }));
    try {
      await fn();
    } catch (e) {
      setErrors((m) => ({ ...m, [id]: (e as Error).message }));
    } finally {
      setBusy(null);
    }
  };
  const settle = (out: (ReviseResult | RevealResult) & ExamRevision, id: string, next: (r: GradedAnswer) => GradedAnswer, draft?: Draft) => {
    const rev: ExamRevision = { thang: out.thang, tong_lan_dau: out.tong_lan_dau, tong_sau_sua: out.tong_sau_sua, cau: out.cau };
    setState((s) => ({
      ...s,
      lanLam: out.lan_lam,
      revision: rev,
      results: s.results.map((r) => (r.question_id === id ? next(r) : r)),
      drafts: draft ? { ...s.drafts, [id]: draft } : s.drafts,
    }));
    onRevised(rev);
  };

  const revise = (id: string) => work(id, async () => {
    const d = draftOf(id);
    const out = await api.reviseExam(exam.id, lanLam!, [{ question_id: id, choice: d.choice, text: d.text, evidence: d.evidence }], memberToken);
    const got = out.results.find((r) => r.question_id === id);
    settle(out, id, (r) => (got ? { ...got.lan_sua, trang_thai: "da_sua" } : r));
  });
  const skip = (id: string) => work(id, async () => {
    const out = await api.revealExam(exam.id, lanLam!, [id], memberToken);
    const got = out.results.find((r) => r.question_id === id);
    const first: Draft = { ...outcome.work.answers[id], evidence: outcome.work.evidence[id] ?? [] };
    settle(out, id, (r) => (got ? { ...r, trang_thai: "bo_sua", correct_index: got.correct_index, explanation: got.explanation, dap_an: got.dap_an, loi_co: got.loi_co, giai: got.giai, expected_evidence: got.expected_evidence, cham_y: r.cham_y ?? got.cham_y_day_du } : r), first);
  });
  const ask = (id: string, level: 1 | 2 | 3) => hints[id]?.byLevel[level] ? setState((s) => ({ ...s, hints: { ...s.hints, [id]: { ...s.hints[id], now: level } } })) : work(id, async () => {
    const h = await api.hint(id, { lan_lam: lanLam!, level, ...(level === 2 ? { draft: draftOf(id).text ?? "" } : {}) }, memberToken);
    setState((s) => {
      const old = s.hints[id] ?? NO_HINT;
      return { ...s, hints: { ...s.hints, [id]: withHint(old, level, h) } };
    });
  });
  const narrow = useMediaQuery(NARROW_QUERY);
  const [left, setLeft] = useSplit();
  const splitBox = useRef<HTMLDivElement>(null);
  const goTo = (i: number, scroll = true) => {
    setActive(i);
    if (scroll) requestAnimationFrame(() => document.getElementById(`chua-${i}`)?.scrollIntoView?.({ block: "start" }));
  };
  const setDraft = (id: string, d: Draft) => setState((s) => ({ ...s, drafts: { ...s.drafts, [id]: d } }));
  const toggle = (i: number) => {
    const d = draftOf(current.question_id);
    setDraft(current.question_id, { ...d, evidence: d.evidence.includes(i) ? d.evidence.filter((x) => x !== i) : [...d.evidence, i].sort((a, b) => a - b) });
  };

  const thang = formatPoints(outcome.r.thang);
  const isPoem = passage?.passage.genre === "tho";
  const lesson = now?.trang_thai
    ? lessonOf({
      ...told(now), hint, sentences: passage.passage.sentences, isPoem, prompt: current.prompt,
    })
    : null;
  const cards = exam.cau.map((q, i) => {
    const id = q.question_id;
    const d = draftOf(id);
    const van = exam.van_ban.find((v) => v.so === q.van_ban)?.passage;
    return (
      <div key={id} id={`chua-${i}`} className={`qcard-anchor${i === active ? " on" : ""}`}>
        <QuestionCard
          index={i}
          sentences={van?.sentences}
          question={{ id, kind: q.kind, skill: q.muc, prompt: q.prompt, choices: q.choices }}
          draft={d}
          active={i === active}
          result={resultOf(id)}
          onActivate={() => { if (i !== active) goTo(i, false); }}
          onChange={(next) => setDraft(id, next)}
          footer={
            <ReviseFooter
              r={resultOf(id)}
              first={firstOf(id)}
              canRevise={!!lanLam}
              explain={resultOf(id) && told(resultOf(id)!).explain}
              isPoem={van?.genre === "tho"}
              hint={hints[id] ?? NO_HINT}
              busy={busy === id}
              anyBusy={busy !== null}
              error={errors[id] ?? null}
              changed={q.kind === "mcq" ? d.choice !== undefined : !!d.text?.trim()}
              onRevise={() => revise(id)}
              onSkip={() => skip(id)}
              sentences={van?.sentences}
              prompt={q.prompt}
              here={i === active}
              onNext={i < exam.cau.length - 1 ? () => goTo(i + 1) : undefined}
              onHint={(l) => { goTo(i, false); void ask(id, l); }}
            />
          }
        />
      </div>
    );
  });
  const nav = (
    <div className="sticky-submit">
      <QuestionNav
        count={exam.cau.length}
        active={active}
        onGo={goTo}
        dot={(i) => {
          const r = resultOf(exam.cau[i].question_id);
          return { state: !r ? "" : r.correct || r.score >= 0.999 ? "good" : r.score > 0 || r.trang_thai === "cho_sua" ? "part" : "bad", label: `Câu ${exam.cau[i].so}${r ? `, ${pct(r.score)}` : ""}` };
        }}
      />
      <span className="spacer" />
      <button type="button" className={`btn${waiting > 0 ? "" : " primary"}`} onClick={() => onClose(state)}>Kết quả</button>
    </div>
  );
  return (
    <div className="practice-page" style={splitStyle(left)}>
      <div className="practice-tools fix-head">
        <h1>Chữa bài</h1>
        <p aria-live="polite">
          Điểm lần đầu <b>{formatPoints(outcome.r.tong)}/{thang}</b>
          {revision && <> · sau khi sửa <b>{formatPoints(revision.tong_sau_sua)}/{thang}</b></>}
          <span className="muted"> · {waiting > 0 ? `còn ${waiting} câu được sửa một lần` : exam.nguon ? "bấm vào từng câu để nghe chữa" : "đã chữa xong"}</span>
        </p>
      </div>
      <div ref={splitBox} className={`practice${narrow ? " narrow" : ""}`}>
        <article className="card reader" aria-label="Văn bản" tabIndex={open ? undefined : 0}>
          <h2>{passage.passage.title}</h2>
          {!isPoem && passage.passage.author && <p className="muted small">{passage.passage.author}</p>}
          <div className="hint-bar"><Icon as={Highlighter} />
            {open ? <span>Đang sửa <b>câu {current.so}</b>. Bấm vào câu trong văn bản để tô lại căn cứ nếu cần.</span>
              : <span>Câu {current.so}: <span className="mark-evidence">tô vàng</span> là căn cứ đúng, <span className="mark-pick">gạch tím</span> là phần em đã tô.</span>}
          </div>
          <PassageView
            luot={`de|${exam.id}`}
            sentences={passage.passage.sentences}
            isPoem={isPoem}
            byline={passage.passage.author}
            picked={draftOf(current.question_id).evidence}
            expected={now?.expected_evidence ?? []}
            {...hintMarks(open ? hint : null)}
            lesson={lesson}
            onBack={narrow ? undefined : () => goTo(active)}
            onToggle={open ? toggle : undefined}
          />
        </article>
        {narrow ? <BottomSheet title="Câu hỏi" footer={nav}><div className="stack">{cards}</div></BottomSheet> : (
          <>
            <SplitHandle container={splitBox} left={left} onChange={setLeft} />
            <section className="stack qpanel" aria-label="Câu hỏi">{cards}{nav}</section>
          </>
        )}
      </div>
    </div>
  );
}
