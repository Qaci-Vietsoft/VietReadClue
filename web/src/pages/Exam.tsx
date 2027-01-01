import { useCallback, useEffect, useRef, useState } from "react";
import { Link, useParams, useSearchParams } from "react-router-dom";
import type { ExamDetail, ExamQuestion, ExamResult, Sentence } from "../api";
import { BackLink } from "../components/forms";
import { ErrorBox, Loading, useAsync } from "../components/common";
import { PassageView } from "../components/PassageView";
import { QuestionNav } from "../components/QuestionNav";
import { ExamReview, loadReview, type ReviewState } from "../components/ExamReview";
import { Books } from "../components/Books";
import { Sec } from "../components/Sec";
import { EvidenceNote } from "../components/EvidenceNote";
import { AnswerBox } from "../components/AnswerBox";
import { CountUp } from "../components/CountUp";
import { ScoreTeacher } from "../components/ScoreTeacher";
import { momentOf, useCompanion, useCompanionPlace, type Moment } from "../companion";
import { FALLBACK_NOTICE, ItemsResult } from "../components/QuestionCard";
import { AUTO_NEXT_MS, NOT_STORED } from "./Practice";
import { scaleStyle, TextSizeControl, useTextScale } from "../components/TextSize";
import { choiceKeys, choiceTab } from "../components/keys";
import { ArrowLeft, ClockAlert, Highlighter, Icon, Timer } from "../components/icons";
import {
  aiExamNote, buildSubmit, examSource, firstResult, formatClock, formatPoints, isAnswered, loadStore, recordExamRevision, recordResult,
  remainingSeconds, saveStore, setAnswer, setEvidence, shouldWarn, spokenClock, startExam, type ExamAnswer, type ExamStore, type InProgress,
} from "../exam";
import { skillName } from "../labels";
import { usePageTitle } from "../pageTitle";
import { fill, useVoice } from "../voices";
import { memberCard, useProgress } from "../store";
import { recordBankExam, sourceLine } from "../examBank";
import { GuideItems, GuideLabel, OriginalLink, SourceBlock } from "../components/ExamSource";

/** Kết quả vừa nộp, kèm bài làm để chữa. `review` có sau khi em đã vào chữa bài. */
export interface ExamOutcome {
  r: ExamResult;
  timedOut: boolean;
  lan: "dau" | "lam_lai";
  work: InProgress;
  inClass: boolean;
  review?: ReviewState;
}

/** Bài đã làm thành bản nháp để sửa: câu căn cứ em tô được giữ nguyên. */
const draftsOf = (ip: InProgress) =>
  Object.fromEntries([...new Set([...Object.keys(ip.answers), ...Object.keys(ip.evidence)])].map((q) => [q, { ...ip.answers[q], evidence: ip.evidence[q] ?? [] }]));

/** Giờ hiện tại, cập nhật mỗi giây và ngay khi trang hiện lại (đổi tab, mở máy sau khi ngủ). */
function useNow(active: boolean): Date {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    if (!active) return;
    const tick = () => setNow(new Date());
    tick();
    const t = window.setInterval(tick, 1000);
    const onVisible = () => {
      if (document.visibilityState === "visible") tick();
    };
    document.addEventListener("visibilitychange", onVisible);
    window.addEventListener("focus", tick);
    return () => {
      window.clearInterval(t);
      document.removeEventListener("visibilitychange", onVisible);
      window.removeEventListener("focus", tick);
    };
  }, [active]);
  return now;
}

const ESTIMATE_NOTE = "Điểm ước tính trên bài đã làm, không dự báo điểm thi thật.";

/**
 * Làm một đề (`/de-thi/:id`): giới thiệu → làm bài có đồng hồ → đã nộp.
 * Bài đang làm và mốc bắt đầu lưu trên máy sau mỗi lần gõ, nên tải lại trang vẫn tiếp tục đúng chỗ.
 * Trong lúc làm không có gợi ý, đáp án hay đúng/sai.
 *
 * Đề thật trong kho đề (có `nguon`): đầu trang có khối nguồn và link đề gốc, em chọn "Có giờ" hoặc
 * "Không tính giờ" trước khi bắt đầu; nộp xong phần chữa hiện hướng dẫn chấm kèm nhãn, và điểm từng
 * câu theo dạng được ghi vào tiến độ trên máy.
 */
export function Exam() {
  const { id = "" } = useParams();
  const [search] = useSearchParams();
  const assignmentId = search.get("bai-giao");
  const { data: exam, error, loading, reload } = useAsync(() => examSource.get(id), [id]);
  const { update: updateProgress } = useProgress();
  const { react: reactNow } = useCompanion();
  const reactRef = useRef(reactNow);
  reactRef.current = reactNow;
  const react = useCallback((m: Moment) => reactRef.current(m), []);
  usePageTitle(exam?.ten);

  const [store, setStore] = useState<ExamStore>(loadStore);
  const commit = useCallback((next: ExamStore) => {
    saveStore(next);
    setStore(next);
  }, []);

  const [result, setResult] = useState<ExamOutcome | null>(null);
  const [reviewing, setReviewing] = useState<ReviewState | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const [submitError, setSubmitError] = useState<string | null>(null);
  const submittingRef = useRef(false);

  // Tải lại trang lúc đang chữa bài: mở tiếp đúng chỗ (lưu trong phiên của trình duyệt).
  useEffect(() => {
    const saved = loadReview(id);
    setReviewing(saved);
    setResult(saved?.outcome ?? null);
  }, [id]);

  const ip = store.inProgress?.examId === id ? store.inProgress : null;
  const doing = !!ip && !result;
  const untimed = !!ip?.untimed;
  const now = useNow(doing && !untimed);
  const left = ip && !untimed ? remainingSeconds(ip, now) : 0;
  const timeUp = doing && !untimed && left === 0;

  const submit = useCallback(
    async (timedOut: boolean) => {
      if (!exam || submittingRef.current) return;
      const current = loadStore();
      const work = current.inProgress?.examId === exam.id ? current.inProgress : null;
      if (!work) return;
      submittingRef.current = true;
      setSubmitting(true);
      setSubmitError(null);
      try {
        const member = work.assignmentId ? memberCard.get() : null;
        const r = await examSource.submit(exam.id, buildSubmit(exam, work, timedOut), member?.token);
        const next = recordResult(current, exam, r, timedOut);
        commit(next);
        // Đề thật: ghi điểm đề và điểm từng câu theo dạng vào tiến độ trên máy (không gửi máy chủ).
        if (exam.nguon) {
          const ma = exam.nguon.ma;
          const dangOf = Object.fromEntries(exam.cau.map((q) => [q.question_id, q.dang]));
          updateProgress((p) => recordBankExam(p, ma, r, dangOf));
        }
        react(momentOf(r.tong / (r.thang || 1)));
        setResult({ r, timedOut, lan: next.history[next.history.length - 1].lan, work, inClass: !!member });
        window.scrollTo?.({ top: 0, behavior: "smooth" });
      } catch (e) {
        // Nộp lỗi (mất mạng…): bài vẫn còn trên máy, em bấm nộp lại.
        setSubmitError((e as Error).message);
      } finally {
        submittingRef.current = false;
        setSubmitting(false);
      }
    },
    [exam, commit, updateProgress, react],
  );

  // Hết giờ thì tự nộp, kể cả khi em mở lại trang sau khi đã hết giờ. Nộp lỗi thì chờ em bấm nộp lại.
  useEffect(() => {
    if (timeUp && !submittingRef.current && !submitError) void submit(true);
  }, [timeUp, submit, submitError]);

  if (loading) return <Loading />;
  if (error || !exam) return <ErrorBox message={error ?? "Không tải được đề."} onRetry={reload} />;

  if (result) {
    if (reviewing) {
      return (
        <ExamReview
          exam={exam}
          initial={reviewing}
          memberToken={result.inClass ? memberCard.get()?.token : null}
          onRevised={(rev) => commit(recordExamRevision(loadStore(), exam.id, rev))}
          onClose={(state) => { setResult({ ...state.outcome, review: state }); setReviewing(null); window.scrollTo?.({ top: 0 }); }}
        />
      );
    }
    const review = () => setReviewing(result.review ?? { outcome: result, lanLam: result.r.lan_lam ?? null, results: result.r.cau.flatMap((c) => (c.ket_qua ? [c.ket_qua] : [])), drafts: draftsOf(result.work), hints: {}, revision: null });
    return <ExamDone exam={exam} outcome={result} first={firstResult(store, exam.id)} onReview={result.r.cau.some((c) => c.ket_qua) ? review : undefined} onRetake={() => setResult(null)} />;
  }
  if (!ip) {
    return (
      <ExamIntro
        exam={exam}
        store={store}
        onStart={(untimedStart) => {
          const other = store.inProgress;
          if (other && other.examId !== exam.id && !window.confirm(`Em đang làm dở "${other.ten}". Bỏ bài đó để bắt đầu đề này?`)) return;
          commit(startExam(store, { id: exam.id, ten: exam.ten, minutes: exam.mau.thoi_gian_phut }, new Date(), assignmentId, untimedStart));
        }}
      />
    );
  }

  const answered = exam.cau.filter((q) => isAnswered(q.kind, ip.answers[q.question_id])).length;
  const onSubmitClick = () => {
    const blank = exam.cau.length - answered;
    if (blank > 0 && !window.confirm(`Còn ${blank} câu chưa làm. Em vẫn nộp bài?`)) return;
    void submit(false);
  };

  return (
    <ExamDoing
      exam={exam}
      answers={ip.answers}
      evidence={ip.evidence}
      left={left}
      untimed={untimed}
      warn={!untimed && shouldWarn(ip, now)}
      locked={timeUp || submitting}
      timeUp={timeUp}
      submitting={submitting}
      submitError={submitError}
      answered={answered}
      inClass={!!ip.assignmentId}
      onAnswer={(qid, a) => commit(setAnswer(loadStore(), qid, a))}
      onEvidence={(qid, ev) => commit(setEvidence(loadStore(), qid, ev))}
      onSubmit={timeUp ? () => void submit(true) : onSubmitClick}
    />
  );
}

function ExamIntro({ exam, store, onStart }: { exam: ExamDetail; store: ExamStore; onStart: (untimed: boolean) => void }) {
  const first = firstResult(store, exam.id);
  // Chỉ đề thật trong kho đề mới cho luyện không tính giờ; đề thi thử luôn có giờ như phòng thi.
  const canChoose = !!exam.nguon;
  const [mode, setMode] = useState<"co_gio" | "khong_gio">("co_gio");
  const untimed = canChoose && mode === "khong_gio";
  return (
    <div className="stack exam-intro">
      <BackLink to="/de-thi">Kho đề</BackLink>
      <div className="exam-paper">
        {exam.nguon && <SourceBlock nguon={exam.nguon} />}
        <header className="paper-head">
          <div className="paper-head-main">
            <span><b>{exam.loai === "ai_tao" ? "Đề luyện ReadClue" : exam.mau.tinh}</b>, {exam.loai === "ai_tao" ? "không phải đề của trường hay sở" : exam.mau.ten}</span>
            <h1>{exam.ten}</h1>
            <span>Môn Ngữ văn, phần Đọc hiểu, <b>{exam.mau.thoi_gian_phut} phút</b></span>
          </div>
          <Books />
        </header>
        <p className="paper-line">
          <b>Đọc hiểu ({formatPoints(exam.mau.tong)} điểm).</b> {exam.van_ban.length > 1 ? `${exam.van_ban.length} văn bản` : "Một văn bản"} và {exam.cau.length} câu hỏi{exam.cau.every((q) => q.kind === "short") && " tự luận"}. {exam.mau.phan_viet ?? "Đề thật còn phần Viết, ReadClue chưa chấm phần này."}
        </p>
        {exam.loai === "ai_tao" && <p className="paper-line muted">{aiExamNote(exam)}</p>}
        {canChoose && (
          <fieldset className="picks wide exam-mode">
            <legend>Em muốn làm thế nào?</legend>
            <label className="pick">
              <input type="radio" name="che-do" value="co_gio" checked={mode === "co_gio"} onChange={() => setMode("co_gio")} />
              <span>Có giờ<small>{exam.mau.thoi_gian_phut} phút như thi thật, hết giờ tự nộp.</small></span>
            </label>
            <label className="pick">
              <input type="radio" name="che-do" value="khong_gio" checked={mode === "khong_gio"} onChange={() => setMode("khong_gio")} />
              <span>Không tính giờ<small>Làm thong thả, không có đồng hồ. Điểm vẫn theo thang của đề.</small></span>
            </label>
          </fieldset>
        )}
        <ul className="exam-rules">
          {untimed ? (
            <>
              <li>Không có đồng hồ. Em làm xong thì bấm <b>Nộp bài</b>.</li>
              <li>Điểm vẫn tính theo thang {formatPoints(exam.mau.tong)} điểm của đề.</li>
            </>
          ) : (
            <>
              <li>Đồng hồ đếm ngược {exam.mau.thoi_gian_phut} phút ngay khi em bấm <b>Bắt đầu</b>, và vẫn chạy nếu em tải lại trang hay rời trang.</li>
              <li>Còn 5 phút sẽ có nhắc. Hết giờ, bài tự nộp với những câu em đã viết.</li>
            </>
          )}
          <li>Bài viết được lưu trên máy sau mỗi lần gõ.</li>
          <li>Trong lúc làm không có gợi ý. Nộp xong em mới xem điểm và nhận xét.</li>
        </ul>
        {first && (
          <p className="small" style={{ margin: 0 }}>
            Em đã làm đề này, điểm lần đầu <b>{formatPoints(first.tong)}/{formatPoints(first.thang)}</b>. Lần này sẽ ghi là làm lại, không thay điểm lần đầu.
          </p>
        )}
        <div className="row">
          <button className="btn primary big" onClick={() => onStart(untimed)}>
            Bắt đầu làm bài
          </button>
        </div>
      </div>
    </div>
  );
}

interface DoingProps {
  exam: ExamDetail;
  answers: Record<string, ExamAnswer>;
  evidence: Record<string, number[]>;
  left: number;
  untimed: boolean;
  warn: boolean;
  locked: boolean;
  timeUp: boolean;
  submitting: boolean;
  submitError: string | null;
  answered: number;
  inClass: boolean;
  onAnswer: (questionId: string, a: ExamAnswer) => void;
  onEvidence: (questionId: string, evidence: number[]) => void;
  onSubmit: () => void;
}

function ExamDoing(props: DoingProps) {
  const { exam, answers, evidence, left, untimed, warn, locked, timeUp, submitting, submitError, answered, inClass, onAnswer, onEvidence, onSubmit } = props;
  const [active, setActive] = useState(0);
  const [scale, setScale] = useTextScale();
  const current = exam.cau[active];
  const [viewSo, setViewSo] = useState(current?.van_ban ?? 1);
  useEffect(() => {
    if (current) setViewSo(current.van_ban);
  }, [current]);
  const passage = exam.van_ban.find((v) => v.so === viewSo) ?? exam.van_ban[0];
  const canMark = !locked && !!current && passage?.so === current.van_ban;

  /** Chuyển tới câu `i` và cuộn câu đó vào tầm mắt (như màn luyện). */
  const goTo = (i: number) => {
    if (i < 0 || i >= exam.cau.length) return;
    setActive(i);
    const smooth = !window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
    requestAnimationFrame(() =>
      document.getElementById(`cau-${exam.cau[i].question_id}`)?.scrollIntoView?.({ behavior: smooth ? "smooth" : "auto", block: "start" }),
    );
  };

  const change = (i: number, a: ExamAnswer) => {
    const q = exam.cau[i];
    const before = answers[q.question_id]?.choice;
    onAnswer(q.question_id, a);
    // Chọn xong đáp án trắc nghiệm thì tự sang câu sau, dừng một nhịp để em thấy mình đã chọn.
    if (q.kind === "mcq" && a.choice !== undefined && a.choice !== before && i < exam.cau.length - 1) {
      window.setTimeout(() => goTo(i + 1), AUTO_NEXT_MS);
    }
  };

  const toggle = (i: number) => {
    if (!current) return;
    const ev = evidence[current.question_id] ?? [];
    onEvidence(current.question_id, ev.includes(i) ? ev.filter((x) => x !== i) : [...ev, i].sort((a, b) => a - b));
  };

  return (
    <div className="stack exam-page" style={scaleStyle(scale)}>
      {/* Thanh dính trên đầu: đồng hồ và lời nhắc luôn trong tầm mắt dù em cuộn tới đâu. */}
      <div className="exam-bar card">
        {/* Điện thoại ẩn hết menu khi làm đề, nên cần một lối ra ngay trên thanh này. */}
        <Link className="btn ghost icon-button exam-exit" to="/de-thi" aria-label="Ra Kho đề, bài làm vẫn được lưu" title="Ra Kho đề, bài làm vẫn được lưu"><Icon as={ArrowLeft} size={20} /></Link>
        <div className="exam-bar-title">
          <h1>{exam.ten}</h1>
          {exam.nguon && <span className="muted small exam-bar-source">{sourceLine(exam.nguon)}</span>}
          <span className="muted small">Đã làm {answered}/{exam.cau.length}</span>
        </div>
        {/* Vùng thông báo luôn có trong trang để trình đọc màn hình đọc ngay khi nhắc xuất hiện. */}
        <div role="status" aria-live="polite" className="exam-live">
          {warn && (
            <div className="notice warn exam-warn">
              <Icon as={ClockAlert} size={18} />
              <span><b>Còn 5 phút.</b> Em đọc lại các câu và nộp bài nhé.</span>
            </div>
          )}
          {timeUp && <div className="notice warn exam-warn">Hết giờ. {submitting ? "Đang nộp bài của em…" : "Bài sẽ được nộp với những câu em đã viết."}</div>}
        </div>
        <TextSizeControl scale={scale} onChange={setScale} />
        {untimed ? (
          <span className="chip exam-untimed">Không tính giờ</span>
        ) : (
          <div
            className={`exam-clock${left <= 300 ? " low" : ""}`}
            role="timer"
            aria-label={`Thời gian còn lại: ${spokenClock(left)}`}
          >
            <Icon as={Timer} size={18} />
            <span aria-hidden="true">{formatClock(left)}</span>
          </div>
        )}
      </div>

      <div className="exam-tools"><TextSizeControl scale={scale} onChange={setScale} /></div>

      <div className="practice">
        <article className="card reader" aria-label="Văn bản">
          {exam.van_ban.length > 1 && (
            <div className="filters" role="group" aria-label="Chọn văn bản" style={{ marginBottom: "0.75rem" }}>
              {exam.van_ban.map((v) => (
                <button key={v.so} aria-pressed={v.so === passage?.so} onClick={() => setViewSo(v.so)}>Văn bản {v.so}</button>
              ))}
            </div>
          )}
          {passage && (
            <>
              <h2>{passage.passage.title}</h2>
              {passage.passage.genre !== "tho" && passage.passage.author && <p className="muted small">{passage.passage.author}</p>}
              {canMark && (
                <div className="hint-bar"><Icon as={Highlighter} /><span>Đang tô căn cứ cho <b>câu {current.so}</b>. Bấm lại vào câu đã tô để bỏ.</span></div>
              )}
              <PassageView
                sentences={passage.passage.sentences}
                isPoem={passage.passage.genre === "tho"}
                byline={passage.passage.author}
                picked={current && passage.so === current.van_ban ? evidence[current.question_id] ?? [] : []}
                onToggle={canMark ? toggle : undefined}
              />
            </>
          )}
        </article>

        <div className="stack qpanel">
          {inClass && <div className="notice small">Đề giao của lớp. Kết quả sẽ gửi cho giáo viên.</div>}
          {exam.cau.map((q, i) => (
            <div key={q.question_id} id={`cau-${q.question_id}`} className="qcard-anchor">
              <ExamQuestionCard
                question={q}
                sentences={exam.van_ban.find((v) => v.so === q.van_ban)?.passage.sentences}
                answer={answers[q.question_id] ?? {}}
                evidence={evidence[q.question_id] ?? []}
                active={i === active}
                locked={locked}
                multiPassage={exam.van_ban.length > 1}
                onActivate={() => setActive(i)}
                onChange={(a) => change(i, a)}
              />
            </div>
          ))}
          {submitError && (
            <div className="error row" role="alert">
              <span>Chưa nộp được: {submitError} Bài của em vẫn còn trên máy.</span>
              <button className="btn sm" onClick={onSubmit} disabled={submitting}>Nộp lại</button>
            </div>
          )}
          <div className="sticky-submit">
            <QuestionNav
              count={exam.cau.length}
              active={active}
              onGo={goTo}
              dot={(i) => {
                const q = exam.cau[i];
                const done = isAnswered(q.kind, answers[q.question_id]);
                return { state: done ? "done" : "", label: `Câu ${q.so}${done ? ", đã làm" : ", chưa làm"}` };
              }}
            />
            <span className="spacer" />
            <span className="muted small qnav-count">Đã làm {answered}/{exam.cau.length}</span>
            <button className="btn primary" disabled={submitting || (timeUp && !submitError)} onClick={onSubmit}>
              {submitting ? "Đang nộp…" : "Nộp bài"}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

const KEYS = ["A", "B", "C", "D", "E", "F"];

/** Một câu của đề lúc đang làm: chỉ có đề bài, ô trả lời và câu căn cứ đã tô, không gợi ý. */
function ExamQuestionCard({
  question: q, sentences, answer, evidence, active, locked, multiPassage, onActivate, onChange,
}: {
  question: ExamQuestion;
  sentences?: Sentence[];
  answer: ExamAnswer;
  evidence: number[];
  active: boolean;
  locked: boolean;
  multiPassage: boolean;
  onActivate: () => void;
  onChange: (a: ExamAnswer) => void;
}) {
  return (
    <section className={`question ${active ? "active" : ""}`} onClick={onActivate} onFocus={onActivate} aria-label={`Câu ${q.so}`}>
      <div className="qhead">
        <strong>Câu {q.so}</strong>
        <span className="qmeta">{formatPoints(q.diem)} điểm, {skillName[q.muc].toLowerCase()}{multiPassage && `, văn bản ${q.van_ban}`}</span>
      </div>
      <div className="prompt">{q.prompt}</div>
      {q.kind === "mcq" && q.choices ? (
        <div className="choices" role="radiogroup" aria-label={`Lựa chọn câu ${q.so}`} onKeyDown={choiceKeys}>
          {q.choices.map((c, i) => (
            <button
              type="button"
              key={i}
              className="choice"
              role="radio"
              aria-checked={answer.choice === i}
              tabIndex={choiceTab(answer.choice, i)}
              disabled={locked}
              onClick={() => onChange({ ...answer, choice: i })}
            >
              <span className="key">{KEYS[i]}</span>
              <span>{c}</span>
            </button>
          ))}
        </div>
      ) : (
        <AnswerBox
          label={`Câu trả lời câu ${q.so}`}
          value={answer.text ?? ""}
          disabled={locked}
          onChange={(text) => onChange({ ...answer, text })}
        />
      )}
      <div className="evidence-line">
        {active && !locked ? (
          <><Icon as={Highlighter} /><EvidenceNote picked={evidence} sentences={sentences} empty="Em chưa tô căn cứ. Bấm vào câu trong bài đọc để tô." /></>
        ) : (
          <EvidenceNote picked={evidence} sentences={sentences} empty="Em chưa tô căn cứ." />
        )}
      </div>
    </section>
  );
}

/** Lời nhắc máy chủ gắn vào từng câu chưa tô căn cứ; trang kết quả chỉ nhắc một lần cho cả bài. */
const EVIDENCE_TIP = "Lần sau hãy tô câu trong văn bản làm căn cứ cho câu trả lời.";

/**
 * Kết quả: điểm lần đầu, điểm theo mức, từng câu. Đề tự soạn có nhận xét theo từng ý (chỉ gợi ý, không
 * lộ đáp án) và lối vào "Chữa bài"; đề thật có khối nguồn, hướng dẫn chấm có nhãn và lối nghe cô chữa từng câu.
 */
function ExamDone({ exam, outcome, first, onReview, onRetake }: {
  exam: ExamDetail;
  outcome: ExamOutcome;
  first: ReturnType<typeof firstResult>;
  onReview?: () => void;
  onRetake: () => void;
}) {
  const { r: result, timedOut, lan, review } = outcome;
  // Đang làm đề thì không có người đi cùng; nộp xong mới quay lại.
  useCompanionPlace({ o: "sua" });
  const { voice } = useVoice();
  const scale = formatPoints(result.thang);
  const after = review?.revision;
  const left = (review?.results ?? result.cau.flatMap((c) => (c.ket_qua ? [c.ket_qua] : []))).filter((x) => x.trang_thai === "cho_sua").length;
  const fallback = result.cau.some((c) => c.cham_y?.du_phong);
  const noEvidence = result.cau.some((c) => c.ket_qua?.feedback.includes(EVIDENCE_TIP));
  return (
    <div className="page">
      <div>
        <h1 style={{ margin: 0 }}>Đã nộp bài</h1>
        <p className="muted" style={{ margin: "0.25rem 0 0" }}>{exam.ten}{exam.loai !== "ai_tao" && `, ${exam.mau.ten}`}</p>
      </div>
      <div className="stack" aria-live="polite">
        <div className="mark-box">
          <p className="mark-score">
            <ScoreTeacher score={result.tong / (result.thang || 1)} />
            <span className="mark-cap">{lan === "dau" ? "Điểm lần đầu" : "Điểm lần này"}: </span>
            <span className="mark-num"><CountUp value={result.tong} format={formatPoints} /><small>/{scale}</small></span>
            {after && <span className="exam-after">sau khi sửa <b>{formatPoints(after.tong_sau_sua)}/{scale}</b></span>}
          </p>
          <div className="mark-note">
            {timedOut && <p><b>Nộp do hết giờ.</b> Máy chấm các câu em đã viết.</p>}
            {lan === "lam_lai" && first && (
              <p>Điểm lần đầu vẫn giữ: <b>{formatPoints(first.tong)}/{formatPoints(first.thang)}</b>.{outcome.inClass && " Lớp chỉ ghi lần nộp đầu."}</p>
            )}
            {result.submission_id && <p>Bài đã gửi cho giáo viên.</p>}
            {result.stored === false && <p className="notice warn small">{NOT_STORED}</p>}
            {fallback && <p className="notice warn small">{FALLBACK_NOTICE.replace("câu này được", "một số câu được")}</p>}
            {left > 0 && <p>Còn <b>{left} câu</b> được sửa một lần, có gợi ý từng bước.</p>}
            <p className="small muted">{ESTIMATE_NOTE} Đây chỉ là phần Đọc hiểu; đề thật còn phần Viết.</p>
          </div>
        </div>
        {onReview && <div><button className="btn primary big" onClick={onReview}>{exam.nguon ? fill("Nghe {cô} chữa từng câu", voice.gioi) : left === 0 ? "Xem lại từng câu" : review ? "Chữa bài tiếp" : "Chữa bài"}</button></div>}
      </div>

      {result.theo_muc.length > 0 && (
        <Sec id="theo-muc" title="Điểm theo mức" panel>
          <dl className="ledger">
            {result.theo_muc.map((m) => <div key={m.muc}><dt>{skillName[m.muc]}</dt><dd>{formatPoints(m.diem)}/{formatPoints(m.toi_da)}</dd></div>)}
          </dl>
        </Sec>
      )}

      <Sec id="tung-cau" title="Từng câu" note={noEvidence ? EVIDENCE_TIP : undefined} panel>
        <ul className="exam-lines">
          {result.cau.map((c) => {
            const s = after?.cau.find((x) => x.so === c.so)?.diem_sau_sua;
            return (
              <li key={c.question_id}>
                <div className="exam-line">
                  <b>Câu {c.so}</b>
                  <span className="muted">{skillName[c.muc]}</span>
                  <span className="exam-line-score">{formatPoints(c.diem)}/{formatPoints(c.diem_toi_da)}{s !== undefined && s !== c.diem && ` → ${formatPoints(s)}`}</span>
                </div>
                {c.cham_y && !exam.nguon && <ItemsResult cy={c.cham_y} feedback={(c.ket_qua?.feedback ?? []).filter((f) => f !== EVIDENCE_TIP)} />}
              </li>
            );
          })}
        </ul>
      </Sec>

      {result.huong_dan && result.huong_dan.length > 0 && <GuideSection exam={exam} result={result} />}

      {exam.nguon && <SourceBlock nguon={exam.nguon} withLink={false} />}
      <div className="row">
        <Link className={`btn${onReview ? "" : " primary"}`} to={outcome.inClass ? "/lop" : "/de-thi"}>{outcome.inClass ? "Về lớp của em" : "Về Kho đề"}</Link>
        <button className="btn" onClick={onRetake}>Làm lại đề này</button>
        {exam.nguon && <OriginalLink url={exam.nguon.nguon_url} className="btn" />}
      </div>
    </div>
  );
}

/**
 * Phần chữa của đề thật: nhãn hướng dẫn chấm ở đầu (chính thức / tham khảo kèm nguồn / barem AI đã
 * duyệt), rồi từng câu với điểm em được và các ý của hướng dẫn chấm. Câu có nhãn khác nhãn của đề
 * thì ghi nhãn riêng.
 */
function GuideSection({ exam, result }: { exam: ExamDetail; result: ExamResult }) {
  const guides = result.huong_dan ?? [];
  const head = exam.nguon ? { loai: exam.nguon.dap_an_loai, nguon: exam.nguon.dap_an_nguon } : { loai: guides[0].loai, nguon: guides[0].nguon };
  return (
    <Sec id="huong-dan-cham" title="Chữa bài theo hướng dẫn chấm" className="exam-guide" panel>
      <GuideLabel loai={head.loai} nguon={head.nguon} />
      {exam.cau.map((q) => {
        const g = guides.find((x) => x.question_id === q.question_id);
        const c = result.cau.find((x) => x.question_id === q.question_id);
        if (!g) return null;
        const own = g.loai !== head.loai || g.nguon !== head.nguon;
        return (
          <div key={q.question_id} className="guide-q">
            <div className="qhead">
              <strong>Câu {q.so}</strong>
              {c && <span className="exam-line-score">{formatPoints(c.diem)}/{formatPoints(c.diem_toi_da)} điểm</span>}
            </div>
            <p className="guide-prompt">{q.prompt}</p>
            {own && <GuideLabel loai={g.loai} nguon={g.nguon} />}
            <GuideItems y={g.y} />
          </div>
        );
      })}
    </Sec>
  );
}
