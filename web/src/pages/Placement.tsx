import { useState } from "react";
import { Link, useSearchParams } from "react-router-dom";
import { api } from "../api";
import { ErrorBox, GenreChip, Loading, useAsync } from "../components/common";
import { PassageView } from "../components/PassageView";
import { choiceKeys, choiceTab } from "../components/keys";
import { nextPlacementIndex, placementLevel } from "../progress";
import { useProgress } from "../store";

const KEYS = ["A", "B", "C", "D", "E", "F"];

/// Bài xếp mức: tối đa 8 câu, mỗi câu kèm một văn bản ngắn. Đúng thì lên bài khó hơn, sai thì
/// xuống bài dễ hơn. Không hiện đúng/sai từng câu để không gây áp lực.
export function Placement() {
  const { progress, update } = useProgress();
  const { data: items, error, loading, reload } = useAsync(() => api.placementItems(), []);
  const [answered, setAnswered] = useState<{ index: number; correct: boolean }[]>([]);
  const [choice, setChoice] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [checkError, setCheckError] = useState<string | null>(null);
  const [done, setDone] = useState<number | null>(null);
  const [previous] = useState<number | null>(progress.level);
  // Đi từ bước 3 của làm quen (`?tu=lam-quen`) thì xong về trang chủ thay cho thư viện.
  const fromOnboarding = useSearchParams()[0].get("tu") === "lam-quen";

  if (loading) return <Loading />;
  if (error || !items) return <ErrorBox message={error ?? "Không tải được bài xếp mức."} onRetry={reload} />;
  if (items.length === 0) return <p>Kho chưa có câu hỏi nào để xếp mức.</p>;

  const levels = items.map((i) => i.level);
  const total = Math.min(8, items.length);

  if (done !== null) {
    return (
      <div className="card stack" style={{ maxWidth: 560, margin: "2rem auto" }}>
        <h1>Mức đọc của em: {done}</h1>
        <p>
          Em đúng {answered.filter((a) => a.correct).length}/{answered.length} câu. ReadClue sẽ gợi ý bài quanh mức {done} và tự điều chỉnh: làm tốt
          liên tiếp thì lên mức, gặp khó thì củng cố lại.
        </p>
        <div className="row">
          {fromOnboarding ? (
            <Link className="btn primary" to="/">Về trang chủ</Link>
          ) : (
            <Link className="btn primary" to="/thu-vien">Bắt đầu luyện</Link>
          )}
          {previous !== null && previous !== done && <span className="muted small">Mức trước đây: {previous}</span>}
        </div>
      </div>
    );
  }

  const index = nextPlacementIndex(levels, answered);
  if (index === null) return null;
  const item = items[index];

  const next = async () => {
    if (choice === null) return;
    setBusy(true);
    setCheckError(null);
    try {
      const { correct } = await api.check(item.question.id, choice);
      const all = [...answered, { index, correct }];
      setAnswered(all);
      setChoice(null);
      if (nextPlacementIndex(levels, all) === null) {
        const level = placementLevel(all.map((a) => ({ level: levels[a.index], correct: a.correct })));
        update((p) => ({ ...p, level }));
        setDone(level);
      }
    } catch (e) {
      setCheckError((e as Error).message);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="stack" style={{ maxWidth: 760, margin: "0 auto" }}>
      <div className="row">
        <h1 style={{ margin: 0 }}>Bài xếp mức</h1>
        <span className="spacer" />
        <span className="muted">Câu {answered.length + 1}/{total}</span>
      </div>
      <div className="scorebar" aria-hidden><span style={{ width: `${(answered.length / total) * 100}%` }} /></div>
      <p className="muted small">Không có điểm, không có đúng sai ở đây: chỉ để tìm bài vừa sức em. Cứ làm theo hiểu biết của mình.</p>
      <article className="card paper">
        <div className="row" style={{ gap: "0.4rem", marginBottom: "0.5rem" }}><GenreChip genre={item.genre} /></div>
        <h2>{item.title}</h2>
        <PassageView sentences={item.sentences} isPoem={item.genre === "tho"} />
      </article>
      <section className="question active">
        <div className="prompt">{item.question.prompt}</div>
        <div className="choices" role="radiogroup" aria-label="Lựa chọn" onKeyDown={choiceKeys}>
          {(item.question.choices ?? []).map((c, i) => (
            <button key={i} type="button" className="choice" role="radio" aria-checked={choice === i} tabIndex={choiceTab(choice, i)} onClick={() => setChoice(i)}>
              <span className="key">{KEYS[i]}</span><span>{c}</span>
            </button>
          ))}
        </div>
      </section>
      {checkError && <ErrorBox message={checkError} />}
      <div className="row" style={{ justifyContent: "flex-end" }}>
        <button className="btn primary" disabled={choice === null || busy} onClick={next}>
          {answered.length + 1 === total ? "Xem mức của em" : "Câu tiếp theo"}
        </button>
      </div>
    </div>
  );
}
