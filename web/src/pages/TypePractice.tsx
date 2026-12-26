import { useRef, useState, type FormEvent } from "react";
import { Link, useSearchParams } from "react-router-dom";
import type { BankGradeResult, BankQuestion, Genre, GradedAnswer, Question } from "../api";
import { BottomSheet, NARROW_QUERY, useMediaQuery } from "../components/BottomSheet";
import { ErrorBox, GenreChip, useAsync } from "../components/common";
import { GuideItems, GuideLabel, OriginalLink } from "../components/ExamSource";
import { ArrowLeft, Highlighter, Icon, Layers } from "../components/icons";
import { PassageView } from "../components/PassageView";
import { QuestionNav } from "../components/QuestionNav";
import { QuestionCard, type Draft } from "../components/QuestionCard";
import { SplitHandle, splitStyle, useSplit } from "../components/SplitHandle";
import { scaleStyle, TextSizeControl, useTextScale } from "../components/TextSize";
import { formatPoints } from "../exam";
import { bankSource, doneQuestionIds, PRACTICE_SIZES, QUESTION_TYPE_NAME, questionSource, recordBankQuestion, typeName } from "../examBank";
import { sentencesOf, toAnswerEvidence, type Span } from "../highlight";
import { GENRES, genreName } from "../labels";
import { useProgress } from "../store";

/** Câu báo khi không còn câu thật nào cho lựa chọn (spec "Hết câu thật"). */
export const OUT_OF_REAL = "Em đã làm hết câu thật của dạng này";

interface Session {
  dang: string;
  theLoai: string;
  so: number;
  cau: BankQuestion[];
  /** Máy chủ báo không còn câu thật nào khác ngoài lượt này. */
  het: boolean;
  /** Lúc bắt đầu đã có câu làm rồi (để phân biệt "đã làm hết" với "kho chưa có câu"). */
  daLam: number;
  i: number;
  drafts: Record<string, Draft>;
  results: Record<string, BankGradeResult>;
  done: boolean;
}

/** Câu không có nhãn nguồn thì không hiện (spec: không hiện câu nào không có nhãn nguồn). */
const hasSource = (q: BankQuestion) => !!q.nguon?.ma && !!q.nguon.dia_phuong && !!q.nguon.nam;

/**
 * Luyện theo dạng câu hỏi (`/luyen-dang`): chọn dạng (và thể loại, số câu) → làm từng câu thật gom
 * từ nhiều đề, mỗi câu kèm văn bản và nguồn đề → nộp từng câu, xem kết quả theo ý và hướng dẫn
 * chấm có nhãn → "Câu tiếp". Điểm từng câu ghi vào tiến độ trên máy, không gửi lên máy chủ.
 */
export function TypePractice() {
  const [search, setSearch] = useSearchParams();
  const { progress, update } = useProgress();
  const types = useAsync(() => bankSource.types(), []);
  const typeList = types.data ?? Object.entries(QUESTION_TYPE_NAME).map(([ma, ten]) => ({ ma, ten, mo_ta: null }));

  const [dang, setDang] = useState(search.get("dang") ?? "");
  const [theLoai, setTheLoai] = useState(search.get("the_loai") ?? "");
  const soParam = Number(search.get("so"));
  const [so, setSo] = useState<number>((PRACTICE_SIZES as readonly number[]).includes(soParam) ? soParam : 10);

  const [session, setSession] = useState<Session | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const start = async (opts: { dang: string; theLoai: string; so: number }) => {
    if (!opts.dang) return;
    setLoading(true);
    setError(null);
    const next = new URLSearchParams();
    next.set("dang", opts.dang);
    if (opts.theLoai) next.set("the_loai", opts.theLoai);
    next.set("so", String(opts.so));
    setSearch(next, { replace: true });
    try {
      const boQua = doneQuestionIds(progress, opts.dang);
      const r = await bankSource.questions({ dang: opts.dang, the_loai: opts.theLoai || undefined, limit: opts.so, bo_qua: boQua });
      setSession({ ...opts, cau: r.cau.filter(hasSource).slice(0, opts.so), het: r.het_cau_that, daLam: boQua.length, i: 0, drafts: {}, results: {}, done: false });
      window.scrollTo?.({ top: 0 });
    } catch (e) {
      setError((e as Error).message);
    } finally {
      setLoading(false);
    }
  };

  const onSubmit = (e: FormEvent) => {
    e.preventDefault();
    void start({ dang, theLoai, so });
  };

  if (session && session.cau.length > 0 && !session.done) {
    return (
      <QuestionStep
        session={session}
        types={typeList}
        onChange={setSession}
        onGraded={(q, r) =>
          update((p) => recordBankQuestion(p, { id: q.id, dang: q.dang, diem: r.diem, toi_da: r.toi_da, ngay: new Date().toISOString(), ma_de: q.nguon.ma }))
        }
        onQuit={() => setSession(null)}
      />
    );
  }

  if (session) {
    return (
      <SessionEnd
        session={session}
        types={typeList}
        loading={loading}
        error={error}
        onMore={() => void start({ dang: session.dang, theLoai: session.theLoai, so: session.so })}
        onChoose={() => setSession(null)}
      />
    );
  }

  const doneOfType = dang ? doneQuestionIds(progress, dang).length : 0;
  return (
    <div className="stack type-setup">
      <p className="small" style={{ margin: 0 }}><Link to="/de-thi">← Kho đề</Link></p>
      <div>
        <h1 className="title-icon" style={{ margin: 0 }}><Icon as={Layers} size={22} /> Luyện theo dạng</h1>
        <p className="muted" style={{ margin: 0 }}>
          Chọn một dạng câu hỏi. ReadClue gom các câu thật thuộc dạng đó từ nhiều đề vào 10, mỗi câu kèm văn bản và nguồn đề.
        </p>
      </div>
      <form className="card stack" onSubmit={onSubmit} aria-label="Chọn dạng để luyện">
        <div className="field">
          <label htmlFor="dang-cau">Dạng câu hỏi</label>
          <select id="dang-cau" value={dang} required onChange={(e) => setDang(e.target.value)}>
            <option value="">Chọn dạng…</option>
            {typeList.map((t) => <option key={t.ma} value={t.ma}>{t.ten}</option>)}
          </select>
          {dang && (
            <span className="small muted">
              {typeList.find((t) => t.ma === dang)?.mo_ta ?? null}
              {doneOfType > 0 ? ` Em đã làm ${doneOfType} câu dạng này, lượt mới sẽ bỏ qua các câu đó.` : ""}
            </span>
          )}
        </div>
        <div className="field">
          <span className="field-label" id="the-loai-label">Thể loại (tuỳ chọn)</span>
          <div className="filters" role="group" aria-labelledby="the-loai-label">
            <button type="button" aria-pressed={theLoai === ""} onClick={() => setTheLoai("")}>Tất cả</button>
            {GENRES.map((g) => (
              <button type="button" key={g} aria-pressed={theLoai === g} onClick={() => setTheLoai(g)}>{genreName[g]}</button>
            ))}
          </div>
        </div>
        <fieldset className="picks">
          <legend>Số câu</legend>
          {PRACTICE_SIZES.map((n) => (
            <label key={n} className="pick">
              <input type="radio" name="so-cau" value={n} checked={so === n} onChange={() => setSo(n)} />
              {n} câu
            </label>
          ))}
        </fieldset>
        {error && <ErrorBox message={error} />}
        <div className="row">
          <button type="submit" className="btn primary" disabled={!dang || loading}>
            {loading ? "Đang lấy câu…" : "Bắt đầu luyện"}
          </button>
        </div>
      </form>
    </div>
  );
}

const toQuestion = (q: BankQuestion): Question => ({ id: q.id, kind: "short", skill: q.muc, prompt: q.de_bai, choices: null });

function toGraded(q: BankQuestion, d: Draft, r: BankGradeResult): GradedAnswer {
  const score = r.toi_da > 0 ? r.diem / r.toi_da : 0;
  return {
    question_id: q.id, kind: "short", skill: q.muc, score, correct: score >= 0.9, feedback: r.feedback, evidence_ok: null,
    evidence: d.evidence, highlights: d.highlights ?? [], expected_evidence: r.expected_evidence, explanation: null, correct_index: null,
    graded_by: r.cham_y?.cach_cham === "model" ? "model" : "rule", cham_y: r.cham_y,
  };
}

function QuestionStep({
  session: s, types, onChange, onGraded, onQuit,
}: {
  session: Session;
  types: { ma: string; ten: string }[];
  onChange: (s: Session) => void;
  onGraded: (q: BankQuestion, r: BankGradeResult) => void;
  onQuit: () => void;
}) {
  const narrow = useMediaQuery(NARROW_QUERY);
  const [scale, setScale] = useTextScale();
  const [left, setLeft] = useSplit();
  const splitBox = useRef<HTMLDivElement>(null);
  const [grading, setGrading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const q = s.cau[s.i];
  const draft: Draft = s.drafts[q.id] ?? { evidence: [], highlights: [] };
  const result = s.results[q.id];
  const last = s.i === s.cau.length - 1;
  const sentences = [...q.van_ban.sentences].sort((a, b) => a.i - b.i);

  const byline = [q.van_ban.tac_gia, q.van_ban.xuat_xu].filter(Boolean).join(" · ");

  const setDraft = (d: Draft) => onChange({ ...s, drafts: { ...s.drafts, [q.id]: d } });
  const setHighlights = (highlights: Span[]) => setDraft({ ...draft, highlights, evidence: sentencesOf(highlights) });

  const grade = async () => {
    setGrading(true);
    setError(null);
    try {
      const r = await bankSource.grade(q.id, { text: draft.text ?? "", ...toAnswerEvidence(draft.highlights ?? []) });
      onChange({ ...s, results: { ...s.results, [q.id]: r } });
      onGraded(q, r);
    } catch (e) {
      setError((e as Error).message);
    } finally {
      setGrading(false);
    }
  };

  const next = () => {
    onChange(last ? { ...s, done: true } : { ...s, i: s.i + 1 });
    window.scrollTo?.({ top: 0 });
  };

  /** Chuyển tới câu `i` của lượt (xem lại câu đã chấm, hoặc bỏ qua câu đang làm rồi quay lại). */
  const goTo = (i: number) => {
    if (i < 0 || i >= s.cau.length || i === s.i) return;
    setError(null);
    onChange({ ...s, i });
    window.scrollTo?.({ top: 0 });
  };

  const nav = (
    <QuestionNav
      count={s.cau.length}
      active={s.i}
      onGo={goTo}
      dot={(i) => {
        const c = s.cau[i];
        const r = s.results[c.id];
        const written = (s.drafts[c.id]?.text ?? "").trim().length > 0;
        const ratio = r && r.toi_da > 0 ? r.diem / r.toi_da : 0;
        const state = r ? (ratio >= 0.999 ? "good" : ratio > 0 ? "part" : "bad") : written ? "done" : "";
        const what = r ? `, ${formatPoints(r.diem)}/${formatPoints(r.toi_da)} điểm` : written ? ", đang viết" : ", chưa làm";
        return { state, label: `Câu ${i + 1}${what}` };
      }}
    />
  );

  const source = (
    <p className="bank-q-source">
      <span className="chip level">{questionSource(q.nguon)}</span>
      <span className="muted small">Câu {q.so} trong đề · {formatPoints(q.diem)} điểm</span>
    </p>
  );

  const answered = (draft.text ?? "").trim().length > 0;
  const actions = result ? (
    <div className="sticky-submit">
      {nav}
      <span className="spacer" />
      <button type="button" className="btn primary" onClick={next}>{last ? "Xem tổng kết" : "Câu tiếp"}</button>
    </div>
  ) : (
    <div className="sticky-submit">
      {nav}
      <span className="spacer" />
      <button type="button" className="btn primary" disabled={grading || !answered} onClick={() => void grade()}>
        {grading ? "Đang chấm…" : "Nộp câu này"}
      </button>
    </div>
  );

  const panel = (
    <>
      {source}
      <QuestionCard
        index={s.i}
        question={toQuestion(q)}
        draft={draft}
        active={!result}
        result={result ? toGraded(q, draft, result) : undefined}
        onActivate={() => {}}
        onChange={setDraft}
      />
      {result && <ResultGuide q={q} r={result} />}
      {error && <ErrorBox message={error} onRetry={() => void grade()} />}
    </>
  );

  return (
    <div className="practice-page type-practice" style={{ ...scaleStyle(scale), ...splitStyle(left) }}>
      <div className="practice-tools">
        <button type="button" className="btn sm ghost" onClick={onQuit}><Icon as={ArrowLeft} size={16} /> Chọn dạng khác</button>
        <span className="chip">{typeName(s.dang, types)}</span>
        {s.theLoai && <span className="chip">{genreName[s.theLoai as Genre] ?? s.theLoai}</span>}
        <span className="spacer" />
        <TextSizeControl scale={scale} onChange={setScale} />
      </div>
      <div ref={splitBox} className={`practice${narrow ? " narrow" : ""}`}>
        <article className="card reader" aria-label="Văn bản">
          <div className="meta">
            <GenreChip genre={q.van_ban.the_loai} />
            <span className="chip">{questionSource(q.nguon)}</span>
          </div>
          <h1>{q.van_ban.ten}</h1>
          {!q.van_ban.is_poem && <p className="muted small">{byline}</p>}
          {!result ? (
            <div className="hint-bar"><Icon as={Highlighter} /><span>Chọn cụm từ rồi bấm “Tô căn cứ”, hoặc bấm vào câu để tô cả câu. Bấm vào phần đã tô để bỏ.</span></div>
          ) : (
            <div className="hint-bar">
              <Icon as={Highlighter} />
              <span><span className="mark-evidence">tô vàng</span> là căn cứ đúng, <span className="mark-pick">gạch xanh</span> là phần em đã tô.</span>
            </div>
          )}
          <PassageView
            key={q.id}
            sentences={sentences}
            isPoem={q.van_ban.is_poem}
            byline={byline}
            highlights={draft.highlights ?? []}
            expected={result?.expected_evidence ?? []}
            onHighlightsChange={result ? undefined : setHighlights}
          />
        </article>
        {narrow ? (
          <BottomSheet title="Câu hỏi" summary={`Câu ${s.i + 1}/${s.cau.length}`} footer={actions}>
            <div className="stack">{panel}</div>
          </BottomSheet>
        ) : (
          <>
            <SplitHandle container={splitBox} left={left} onChange={setLeft} />
            <section className="stack qpanel" aria-label="Câu hỏi">
              {panel}
              {actions}
            </section>
          </>
        )}
      </div>
    </div>
  );
}

/** Điểm của câu theo thang trong đề gốc, rồi hướng dẫn chấm kèm nhãn. */
function ResultGuide({ q, r }: { q: BankQuestion; r: BankGradeResult }) {
  return (
    <div className="card stack type-guide" aria-live="polite">
      <p className="exam-score" style={{ margin: 0 }}>Em được <b>{formatPoints(r.diem)}/{formatPoints(r.toi_da)}</b> điểm</p>
      <div className="stack" style={{ gap: "0.5rem" }}>
        <h2 style={{ margin: 0 }}>Hướng dẫn chấm</h2>
        <GuideLabel loai={r.huong_dan.loai} nguon={r.huong_dan.nguon} />
        <GuideItems y={r.huong_dan.y} />
      </div>
      <div className="row"><OriginalLink url={q.nguon.nguon_url} /></div>
    </div>
  );
}

function SessionEnd({
  session: s, types, loading, error, onMore, onChoose,
}: {
  session: Session;
  types: { ma: string; ten: string }[];
  loading: boolean;
  error: string | null;
  onMore: () => void;
  onChoose: () => void;
}) {
  const graded = s.cau.filter((q) => s.results[q.id]);
  const diem = graded.reduce((n, q) => n + s.results[q.id].diem, 0);
  const toiDa = graded.reduce((n, q) => n + s.results[q.id].toi_da, 0);
  const name = typeName(s.dang, types);
  const empty = s.cau.length === 0;
  return (
    <div className="stack type-setup">
      <p className="small" style={{ margin: 0 }}><Link to="/de-thi">← Kho đề</Link></p>
      <div className="card stack" aria-live="polite">
        <h1 style={{ margin: 0 }}>{empty ? name : "Xong lượt luyện"}</h1>
        {!empty && (
          <>
            <p className="muted" style={{ margin: 0 }}>{name}{s.theLoai ? ` · ${genreName[s.theLoai as Genre] ?? s.theLoai}` : ""}</p>
            <p className="exam-score" style={{ margin: 0 }}>Tổng: <b>{formatPoints(diem)}/{formatPoints(toiDa)}</b> điểm · {graded.length} câu</p>
          </>
        )}
        {/*
          Hết câu thật. Phase 2 (AI Question Generator) sẽ nối vào đây: đề nghị câu tương đương do AI
          tạo, luôn mang nhãn "Do AI tạo, giáo viên đã duyệt". Phase 1 không trộn câu không có nhãn nguồn.
        */}
        {s.het && (empty && s.daLam === 0 ? (
          <div className="notice">Kho chưa có câu thật nào cho lựa chọn này. Em thử bỏ thể loại hoặc chọn dạng khác nhé.</div>
        ) : (
          <div className="notice warn" role="status">
            <b>{OUT_OF_REAL}.</b>
            {s.theLoai ? ` (thể loại ${genreName[s.theLoai as Genre] ?? s.theLoai})` : ""} Em có thể chọn dạng khác, hoặc làm cả một đề trong Kho đề.
          </div>
        ))}
        {!s.het && empty && <div className="notice">Chưa lấy được câu nào. Em thử lại nhé.</div>}
        {graded.length > 0 && (
          <div className="table-wrap">
            <table>
              <thead><tr><th scope="col">Câu</th><th scope="col">Nguồn</th><th scope="col">Điểm</th></tr></thead>
              <tbody>
                {graded.map((q, i) => (
                  <tr key={q.id}>
                    <th scope="row">{i + 1}</th>
                    <td>{questionSource(q.nguon)}</td>
                    <td>{formatPoints(s.results[q.id].diem)}/{formatPoints(s.results[q.id].toi_da)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
        {error && <ErrorBox message={error} />}
        <div className="row">
          {!s.het && <button type="button" className="btn primary" disabled={loading} onClick={onMore}>{loading ? "Đang lấy câu…" : "Luyện tiếp dạng này"}</button>}
          <button type="button" className={`btn${s.het ? " primary" : ""}`} onClick={onChoose}>Chọn dạng khác</button>
          <Link className="btn ghost" to="/tien-do">Xem tiến độ</Link>
        </div>
      </div>
    </div>
  );
}
