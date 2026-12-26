import { useCallback, useEffect, useRef, useState } from "react";
import { Link, useParams, useSearchParams } from "react-router-dom";
import type { ExamDetail, ExamQuestion, ExamResult } from "../api";
import { ErrorBox, Loading, SkillChip, useAsync } from "../components/common";
import { PassageView } from "../components/PassageView";
import { QuestionNav } from "../components/QuestionNav";
import { AUTO_NEXT_MS } from "./Practice";
import { scaleStyle, TextSizeControl, useTextScale } from "../components/TextSize";
import { choiceKeys, choiceTab } from "../components/keys";
import { ArrowLeft, ClockAlert, Highlighter, Icon, Timer } from "../components/icons";
import {
  buildSubmit, examSource, firstResult, formatClock, formatPoints, isAnswered, loadStore, recordResult,
  remainingSeconds, saveStore, setAnswer, setEvidence, shouldWarn, spokenClock, startExam, type ExamAnswer, type ExamStore,
} from "../exam";
import { skillName } from "../labels";
import { usePageTitle } from "../pageTitle";
import { memberCard, useProgress } from "../store";
import { recordBankExam, sourceLine } from "../examBank";
import { GuideItems, GuideLabel, OriginalLink, SourceBlock } from "../components/ExamSource";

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
  usePageTitle(exam?.ten);

  const [store, setStore] = useState<ExamStore>(loadStore);
  const commit = useCallback((next: ExamStore) => {
    saveStore(next);
    setStore(next);
  }, []);

  const [result, setResult] = useState<{ r: ExamResult; timedOut: boolean; lan: "dau" | "lam_lai" } | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const [submitError, setSubmitError] = useState<string | null>(null);
  const submittingRef = useRef(false);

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
        setResult({ r, timedOut, lan: next.history[next.history.length - 1].lan });
        window.scrollTo?.({ top: 0, behavior: "smooth" });
      } catch (e) {
        // Nộp lỗi (mất mạng…): bài vẫn còn trên máy, em bấm nộp lại.
        setSubmitError((e as Error).message);
      } finally {
        submittingRef.current = false;
        setSubmitting(false);
      }
    },
    [exam, commit, updateProgress],
  );

  // Hết giờ thì tự nộp, kể cả khi em mở lại trang sau khi đã hết giờ. Nộp lỗi thì chờ em bấm nộp lại.
  useEffect(() => {
    if (timeUp && !submittingRef.current && !submitError) void submit(true);
  }, [timeUp, submit, submitError]);

  if (loading) return <Loading />;
  if (error || !exam) return <ErrorBox message={error ?? "Không tải được đề."} onRetry={reload} />;

  if (result) {
    return <ExamDone exam={exam} result={result.r} timedOut={result.timedOut} lan={result.lan} first={firstResult(store, exam.id)} inClass={!!result.r.submission_id} onRetake={() => setResult(null)} />;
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

function TemplateChips({ exam }: { exam: ExamDetail }) {
  return (
    <div className="row" style={{ gap: "0.4rem" }}>
      <span className="chip level">{exam.mau.thoi_gian_phut} phút</span>
      <span className="chip">{exam.cau.length} câu</span>
      <span className="chip">Thang Đọc hiểu: {formatPoints(exam.mau.tong)} điểm</span>
    </div>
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
      <p className="small" style={{ margin: 0 }}><Link to="/de-thi">← Kho đề</Link></p>
      <div className="card stack">
        {exam.nguon && <SourceBlock nguon={exam.nguon} />}
        <div>
          <h1>{exam.ten}</h1>
          <p className="muted" style={{ margin: 0 }}>{exam.mau.ten}</p>
        </div>
        <TemplateChips exam={exam} />
        <div className="notice warn">{exam.mau.phan_viet ?? "Đề thật còn phần Viết, ReadClue chưa chấm phần này."}</div>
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
          <button className="btn primary" onClick={() => onStart(untimed)}>
            <Icon as={Timer} />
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

        <div className="stack">
          {inClass && <div className="notice small">Đề giao của lớp. Kết quả sẽ gửi cho giáo viên.</div>}
          {exam.cau.map((q, i) => (
            <div key={q.question_id} id={`cau-${q.question_id}`} className="qcard-anchor">
              <ExamQuestionCard
                question={q}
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
  question: q, answer, evidence, active, locked, multiPassage, onActivate, onChange,
}: {
  question: ExamQuestion;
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
        <SkillChip skill={q.muc} />
        <span className="chip">{formatPoints(q.diem)} điểm</span>
        {multiPassage && <span className="chip">Văn bản {q.van_ban}</span>}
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
        <textarea
          aria-label={`Câu trả lời câu ${q.so}`}
          placeholder="Viết câu trả lời của em…"
          value={answer.text ?? ""}
          disabled={locked}
          maxLength={4000}
          onChange={(e) => onChange({ ...answer, text: e.target.value })}
        />
      )}
      <div className="evidence-line">
        {active && !locked ? (
          <span>Bấm vào câu trong văn bản để tô <b>câu căn cứ</b> cho câu trả lời này.</span>
        ) : (
          <span>Câu căn cứ đã tô: {evidence.length ? evidence.map((i) => i + 1).join(", ") : "chưa có"}</span>
        )}
      </div>
    </section>
  );
}

/**
 * Trạng thái đã nộp. Nhận xét từng ý của câu là phần của trang kết quả (task 5.3, cần T31-4).
 * Đề thật: thêm khối nguồn, link đề gốc và phần chữa theo hướng dẫn chấm có nhãn.
 */
function ExamDone({
  exam, result, timedOut, lan, first, inClass, onRetake,
}: {
  exam: ExamDetail;
  result: ExamResult;
  timedOut: boolean;
  lan: "dau" | "lam_lai";
  first: ReturnType<typeof firstResult>;
  inClass: boolean;
  onRetake: () => void;
}) {
  const scale = formatPoints(result.thang);
  return (
    <div className="stack">
      <div className="card stack" aria-live="polite">
        <div className="row">
          <h1 style={{ margin: 0 }}>Đã nộp bài</h1>
          <span className="spacer" />
          {timedOut && <span className="chip warn">Nộp do hết giờ</span>}
          {lan === "lam_lai" && <span className="chip">Làm lại</span>}
          {inClass && <span className="chip good">Đã gửi cho giáo viên</span>}
        </div>
        <p className="muted" style={{ margin: 0 }}>{exam.ten} · {exam.mau.ten}</p>
        {exam.nguon && <SourceBlock nguon={exam.nguon} />}
        <p className="exam-score" style={{ margin: 0 }}>
          {lan === "dau" ? "Điểm lần đầu" : "Điểm lần này"}: <b>{formatPoints(result.tong)}/{scale}</b>
        </p>
        {lan === "lam_lai" && first && (
          <p className="small" style={{ margin: 0 }}>Điểm lần đầu vẫn giữ: <b>{formatPoints(first.tong)}/{formatPoints(first.thang)}</b>.</p>
        )}
        <p className="small muted" style={{ margin: 0 }}>{ESTIMATE_NOTE} Đây chỉ là phần Đọc hiểu; đề thật còn phần Viết.</p>
      </div>

      {result.theo_muc.length > 0 && (
        <div className="card">
          <h2>Điểm theo mức</h2>
          <div className="table-wrap">
            <table>
              <thead><tr><th scope="col">Mức</th><th scope="col">Điểm</th></tr></thead>
              <tbody>
                {result.theo_muc.map((m) => (
                  <tr key={m.muc}><th scope="row">{skillName[m.muc]}</th><td>{formatPoints(m.diem)}/{formatPoints(m.toi_da)}</td></tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}

      <div className="card">
        <h2>Từng câu</h2>
        <div className="table-wrap">
          <table>
            <thead><tr><th scope="col">Câu</th><th scope="col">Mức</th><th scope="col">Điểm</th></tr></thead>
            <tbody>
              {result.cau.map((c) => (
                <tr key={c.question_id}><th scope="row">Câu {c.so}</th><td>{skillName[c.muc]}</td><td>{formatPoints(c.diem)}/{formatPoints(c.diem_toi_da)}</td></tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>

      {result.huong_dan && result.huong_dan.length > 0 && <GuideSection exam={exam} result={result} />}

      <div className="row">
        <Link className="btn primary" to="/de-thi">Về Kho đề</Link>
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
    <section className="card stack exam-guide" aria-labelledby="huong-dan-cham">
      <h2 id="huong-dan-cham" style={{ margin: 0 }}>Chữa bài theo hướng dẫn chấm</h2>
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
              {c && <span className="chip">{formatPoints(c.diem)}/{formatPoints(c.diem_toi_da)} điểm</span>}
            </div>
            <p className="guide-prompt">{q.prompt}</p>
            {own && <GuideLabel loai={g.loai} nguon={g.nguon} />}
            <GuideItems y={g.y} />
          </div>
        );
      })}
    </section>
  );
}
