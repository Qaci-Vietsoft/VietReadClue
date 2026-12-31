import { Tip } from "../components/Tip";
import { useRef, useState } from "react";
import { Link, useNavigate, useSearchParams } from "react-router-dom";
import { api, type GradedAnswer } from "../api";
import { ErrorBox, Loading, useAsync } from "../components/common";
import { useExplain } from "../useExplain";
import { hintMarks, lessonOf } from "../chuaBai";
import { NO_HINT, withHint, type HintState } from "../components/HintPanel";
import { BottomSheet, NARROW_QUERY, useMediaQuery } from "../components/BottomSheet";
import { ArrowLeft, Icon } from "../components/icons";
import { SplitHandle, splitStyle, useSplit } from "../components/SplitHandle";
import { ReviseFooter } from "../components/ReviseFooter";
import { PassageView } from "../components/PassageView";
import { Sec } from "../components/Sec";
import { QuestionCard, type Draft } from "../components/QuestionCard";
import { skillName } from "../labels";
import { dueReviews, recordReview, type ReviewItem } from "../progress";
import { reportPractice } from "../pilotEvent";
import { useProgress } from "../store";

/// Ôn câu sai: mỗi lần một câu, kèm văn bản gốc. Đúng thì câu quay lại sau 3 rồi 7 ngày.
export function Review() {
  const { progress } = useProgress();
  const due = dueReviews(progress);
  const upcoming = progress.review.filter((r) => !due.includes(r)).sort((a, b) => a.due.localeCompare(b.due));
  // `?cau=` từ "Nhiệm vụ hôm nay": mở thẳng câu đó (câu đến hạn tối nay cũng mở được), xong thì về trang chủ.
  const [params] = useSearchParams();
  const navigate = useNavigate();
  const fromMission = params.get("cau");
  const [current, setCurrent] = useState<ReviewItem | null>(() => progress.review.find((r) => r.questionId === fromMission) ?? null);

  if (current) {
    return fromMission === current.questionId
      ? <ReviewOne item={current} from="Hôm nay" backLabel="Về nhiệm vụ hôm nay" onDone={() => navigate("/")} />
      : <ReviewOne item={current} onDone={() => setCurrent(null)} />;
  }

  return (
    <div className="page">
      <div>
        <h1>Ôn tập</h1>
        <p className="muted tip-line" style={{ margin: 0 }}>Câu làm chưa đạt sẽ quay lại để em làm lại.<Tip about="lịch ôn">Câu quay lại sau 1 ngày. Làm đúng thì giãn ra 3 ngày, rồi 7 ngày. Đúng đủ ba lần là thuộc.</Tip></p>
      </div>
      <Sec id="on-hom-nay" title="Hôm nay" note={due.length > 0 ? `${due.length} câu cần ôn` : undefined} panel>
        {due.length === 0 ? (
          <>
            <p>Hôm nay chưa có câu nào đến hạn ôn.</p>
            <div><Link className="btn" to="/thu-vien">Luyện bài mới</Link></div>
          </>
        ) : (
          <ul className="assign-list">
            {due.map((r) => (
              <li key={r.questionId}>
                <span className="assign-main work"><b>{r.title}</b><span className="muted small">{skillName[r.skill]}, lần ôn thứ {r.step + 1}/3</span></span>
                <button className={`btn${r === due[0] ? " primary" : ""}`} aria-label={`Ôn câu này: ${r.title}, ${skillName[r.skill]}`} onClick={() => setCurrent(r)}>Ôn câu này</button>
              </li>
            ))}
          </ul>
        )}
      </Sec>
      {upcoming.length > 0 && (
        <Sec id="sap-den-han" title="Sắp đến hạn" panel>
          <dl className="ledger">
            {upcoming.slice(0, 10).map((r) => (
              <div key={r.questionId}><dt>{r.title}, {skillName[r.skill].toLowerCase()}</dt><dd>{new Date(r.due).toLocaleDateString("vi-VN", { day: "numeric", month: "numeric" })}</dd></div>
            ))}
          </dl>
        </Sec>
      )}
    </div>
  );
}

function ReviewOne({ item, onDone, from = "Ôn tập", backLabel = "Về danh sách ôn" }: { item: ReviewItem; onDone: () => void; from?: string; backLabel?: string }) {
  const { update } = useProgress();
  const { data: p, error, loading, reload } = useAsync(() => api.passage(item.passageId), [item.passageId]);
  const [draft, setDraft] = useState<Draft>({ evidence: [] });
  const [result, setResult] = useState<GradedAnswer | null>(null);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);
  // Vòng sửa như màn luyện (task 5.5): bước ôn tính theo lần đầu, sửa chỉ để so hai điểm.
  const [lanLam, setLanLam] = useState<string | null>(null);
  const told = useExplain(lanLam);
  const [first, setFirst] = useState<number | undefined>(undefined);
  const [firstDraft, setFirstDraft] = useState<Draft | null>(null);
  const [hint, setHint] = useState<HintState>(NO_HINT);
  const narrow = useMediaQuery(NARROW_QUERY);
  const [left, setLeft] = useSplit();
  const splitBox = useRef<HTMLDivElement>(null);

  if (loading) return <Loading />;
  if (error || !p) return <ErrorBox message={error ?? "Không tải được bài."} onRetry={reload} />;
  const q = p.questions.find((x) => x.id === item.questionId);
  if (!q) {
    return (
      <div className="card stack">
        <h1>Câu này không còn trong kho</h1>
        <p>Câu hỏi đã được thay hoặc gỡ, nên em không cần ôn nữa.</p>
        <button className="btn" onClick={() => { update((pr) => ({ ...pr, review: pr.review.filter((r) => r.questionId !== item.questionId) })); onDone(); }}>Bỏ khỏi hàng ôn</button>
      </div>
    );
  }

  const submit = async () => {
    setBusy(true);
    setErr(null);
    try {
      const r = await api.grade(p.id, [{ question_id: q.id, choice: draft.choice, text: draft.text, evidence: draft.evidence }]);
      reportPractice();
      const res = r.results[0];
      setResult(res);
      setLanLam(r.lan_lam ?? null);
      setFirst(res.score);
      setFirstDraft(draft);
      setHint(NO_HINT);
      update((pr) => recordReview(pr, q.id, res.score >= 0.6));
    } catch (e) {
      setErr((e as Error).message);
    } finally {
      setBusy(false);
    }
  };

  const pending = result?.trang_thai === "cho_sua";
  const answered = q.kind === "mcq" ? draft.choice !== undefined : (draft.text ?? "").trim().length > 0;

  const revise = async () => {
    if (!lanLam) return;
    setBusy(true);
    setErr(null);
    try {
      const r = await api.revise(p.id, lanLam, [{ question_id: q.id, choice: draft.choice, text: draft.text, evidence: draft.evidence }]);
      const got = r.results[0];
      if (got) setResult({ ...got.lan_sua, trang_thai: "da_sua" });
      setLanLam(r.lan_lam);
    } catch (e) {
      setErr((e as Error).message);
    } finally {
      setBusy(false);
    }
  };

  const skip = async () => {
    if (!lanLam || !result) return;
    setBusy(true);
    setErr(null);
    try {
      const r = await api.reveal(p.id, lanLam, [q.id]);
      const got = r.results[0];
      if (got) {
        setResult({ ...result, trang_thai: "bo_sua", correct_index: got.correct_index, explanation: got.explanation, dap_an: got.dap_an, loi_co: got.loi_co, giai: got.giai, expected_evidence: got.expected_evidence });
        if (firstDraft) setDraft(firstDraft);
      }
      setLanLam(r.lan_lam);
    } catch (e) {
      setErr((e as Error).message);
    } finally {
      setBusy(false);
    }
  };

  const askHint = async (level: 1 | 2 | 3) => {
    if (!lanLam) return;
    if (hint.byLevel[level]) return setHint({ ...hint, now: level });
    setBusy(true);
    setErr(null);
    try {
      const h = await api.hint(q.id, level === 2 ? { lan_lam: lanLam, level, draft: draft.text ?? "" } : { lan_lam: lanLam, level });
      setHint((old) => withHint(old, level, h));
    } catch (e) {
      setErr((e as Error).message);
    } finally {
      setBusy(false);
    }
  };

  const editable = !result || pending;

  const isPoem = p.genre === "tho";
  const card = (
    <>
      <QuestionCard
        index={0}
        question={q}
        sentences={p.sentences}
        draft={draft}
        active={editable}
        result={result ?? undefined}
        onActivate={() => {}}
        onChange={setDraft}
        footer={<ReviseFooter
          r={result ?? undefined}
          first={first}
          canRevise={!!lanLam}
          explain={result ? told(result).explain : undefined}
          isPoem={isPoem}
          sentences={p.sentences}
          prompt={q.prompt}
          hint={hint}
          busy={busy}
          anyBusy={busy}
          error={null}
          changed={answered}
          onRevise={revise}
          onSkip={skip}
          onHint={askHint}
        />}
      />
      {err && <ErrorBox message={err} />}
    </>
  );
  const foot = (
    <div className="sticky-submit">
      {!result ? (
        <button type="button" className="btn primary" disabled={busy} onClick={submit}>{busy ? "Đang chấm…" : "Kiểm tra"}</button>
      ) : (
        <>
          <p className="review-next" role="status">{(first ?? result.score) >= 0.6 ? "Tốt! Câu này sẽ quay lại muộn hơn." : "Chưa sao, ngày mai mình ôn lại câu này."}</p>
          <button type="button" className={`btn${pending ? "" : " primary"}`} onClick={onDone}>{backLabel}</button>
        </>
      )}
    </div>
  );

  // Cùng khung với màn luyện: hai cột cuộn riêng, điện thoại thì câu hỏi nằm trong ngăn kéo, để cô chữa ngay trong bài.
  return (
    <div className="practice-page" style={splitStyle(left)}>
      <div className="practice-tools">
        <button type="button" className="btn sm ghost" onClick={onDone}><Icon as={ArrowLeft} size={16} /> {from}</button>
      </div>
      <div ref={splitBox} className={`practice${narrow ? " narrow" : ""}`}>
        <article className="card reader" aria-label="Văn bản" tabIndex={editable ? undefined : 0}>
          <h1>{p.title}</h1>
          {!isPoem && p.author && <p className="muted small">{p.author}</p>}
          <PassageView
            luot="on-tap"
            sentences={p.sentences}
            isPoem={isPoem}
            byline={p.author}
            picked={draft.evidence}
            expected={result?.expected_evidence ?? []}
            {...hintMarks(pending ? hint : null)}
            lesson={result?.trang_thai ? lessonOf({ ...told(result), hint, sentences: p.sentences, isPoem, prompt: q.prompt }) : null}
            onBack={narrow ? undefined : () => document.querySelector(".qpanel")?.scrollIntoView?.({ block: "start" })}
            onToggle={!editable ? undefined : (i) => setDraft({ ...draft, evidence: draft.evidence.includes(i) ? draft.evidence.filter((x) => x !== i) : [...draft.evidence, i] })}
          />
        </article>
        {narrow ? <BottomSheet title="Câu hỏi" footer={foot}><div className="stack">{card}</div></BottomSheet> : (
          <>
            <SplitHandle container={splitBox} left={left} onChange={setLeft} />
            <section className="stack qpanel" aria-label="Câu hỏi">{card}{foot}</section>
          </>
        )}
      </div>
    </div>
  );
}
