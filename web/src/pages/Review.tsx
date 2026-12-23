import { useState } from "react";
import { Link, useNavigate, useSearchParams } from "react-router-dom";
import { api, type GradedAnswer } from "../api";
import { ErrorBox, Loading, useAsync } from "../components/common";
import { PassageView } from "../components/PassageView";
import { QuestionCard, type Draft } from "../components/QuestionCard";
import { skillName } from "../labels";
import { dueReviews, recordReview, type ReviewItem } from "../progress";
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
      ? <ReviewOne item={current} backLabel="Về nhiệm vụ hôm nay" onDone={() => navigate("/")} />
      : <ReviewOne item={current} onDone={() => setCurrent(null)} />;
  }

  return (
    <div className="stack" style={{ maxWidth: 760 }}>
      <h1>Ôn tập</h1>
      <p className="muted">Câu làm chưa đạt sẽ quay lại sau 1 ngày, làm đúng thì giãn ra 3 ngày, rồi 7 ngày. Đúng đủ ba lần là thuộc.</p>
      {due.length === 0 ? (
        <div className="card">
          <p style={{ margin: 0 }}>Hôm nay chưa có câu nào đến hạn ôn. <Link to="/thu-vien">Luyện bài mới</Link></p>
        </div>
      ) : (
        <div className="stack">
          {due.map((r) => (
            <div key={r.questionId} className="card row">
              <div>
                <b>{r.title}</b>
                <div className="muted small">{skillName[r.skill]} · lần ôn thứ {r.step + 1}/3</div>
              </div>
              <span className="spacer" />
              <button className="btn primary sm" onClick={() => setCurrent(r)}>Ôn câu này</button>
            </div>
          ))}
        </div>
      )}
      {upcoming.length > 0 && (
        <div className="card">
          <h3>Sắp đến hạn</h3>
          <ul className="small" style={{ margin: 0, paddingLeft: "1.1rem" }}>
            {upcoming.slice(0, 10).map((r) => (
              <li key={r.questionId}>{r.title} · {skillName[r.skill]} · {new Date(r.due).toLocaleDateString("vi-VN")}</li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}

function ReviewOne({ item, onDone, backLabel = "Về danh sách ôn" }: { item: ReviewItem; onDone: () => void; backLabel?: string }) {
  const { update } = useProgress();
  const { data: p, error, loading, reload } = useAsync(() => api.passage(item.passageId), [item.passageId]);
  const [draft, setDraft] = useState<Draft>({ evidence: [] });
  const [result, setResult] = useState<GradedAnswer | null>(null);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  if (loading) return <Loading />;
  if (error || !p) return <ErrorBox message={error ?? "Không tải được bài."} onRetry={reload} />;
  const q = p.questions.find((x) => x.id === item.questionId);
  if (!q) {
    return (
      <div className="card stack">
        <p>Câu hỏi này đã được giáo viên thay đổi hoặc gỡ khỏi kho.</p>
        <button className="btn" onClick={() => { update((pr) => ({ ...pr, review: pr.review.filter((r) => r.questionId !== item.questionId) })); onDone(); }}>Bỏ khỏi hàng ôn</button>
      </div>
    );
  }

  const submit = async () => {
    setBusy(true);
    setErr(null);
    try {
      const r = await api.grade(p.id, [{ question_id: q.id, choice: draft.choice, text: draft.text, evidence: draft.evidence }]);
      const res = r.results[0];
      setResult(res);
      update((pr) => recordReview(pr, q.id, res.score >= 0.6));
    } catch (e) {
      setErr((e as Error).message);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="practice">
      <article className="card reader">
        <h2>{p.title}</h2>
        <PassageView
          sentences={p.sentences}
          isPoem={p.genre === "tho"}
          picked={draft.evidence}
          expected={result?.expected_evidence ?? []}
          onToggle={result ? undefined : (i) => setDraft({ ...draft, evidence: draft.evidence.includes(i) ? draft.evidence.filter((x) => x !== i) : [...draft.evidence, i] })}
        />
      </article>
      <div className="stack">
        <QuestionCard index={0} question={q} draft={draft} active={!result} result={result ?? undefined} onActivate={() => {}} onChange={setDraft} />
        {err && <ErrorBox message={err} />}
        <div className="row">
          {!result ? (
            <button className="btn primary" disabled={busy} onClick={submit}>{busy ? "Đang chấm…" : "Kiểm tra"}</button>
          ) : (
            <>
              <span className={`chip ${result.score >= 0.6 ? "good" : "warn"}`}>
                {result.score >= 0.6 ? "Tốt! Câu này sẽ quay lại muộn hơn." : "Chưa sao, ngày mai mình ôn lại câu này."}
              </span>
              <button className="btn" onClick={onDone}>{backLabel}</button>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
