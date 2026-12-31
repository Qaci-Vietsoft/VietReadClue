import { Tip } from "../components/Tip";
import { useEffect, useRef, useState } from "react";
import { Link, useSearchParams } from "react-router-dom";
import { api } from "../api";
import { AnswerBox } from "../components/AnswerBox";
import { ErrorBox, Loading, useAsync } from "../components/common";
import { PassageView } from "../components/PassageView";
import { genreName } from "../labels";
import { nextPlacementIndex, placementLevel } from "../progress";
import { useProgress } from "../store";

/// Bài xếp mức: tối đa 8 câu tự luận ngắn, mỗi câu kèm một văn bản ngắn. Đạt thì lên bài khó hơn,
/// chưa đạt hoặc bỏ qua thì xuống bài dễ hơn. Không hiện đạt hay chưa ở từng câu để không gây áp lực.
export function Placement() {
  const { progress, update } = useProgress();
  const { data: items, error, loading, reload } = useAsync(() => api.placementItems(), []);
  const [answered, setAnswered] = useState<{ index: number; correct: boolean }[]>([]);
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  const [checkError, setCheckError] = useState<string | null>(null);
  const [done, setDone] = useState<number | null>(null);
  const [previous] = useState<number | null>(progress.level);
  // Đi từ bước 3 của làm quen (`?tu=lam-quen`) thì xong về trang chủ thay cho thư viện.
  const fromOnboarding = useSearchParams()[0].get("tu") === "lam-quen";
  const title = useRef<HTMLHeadingElement>(null);

  // Sang câu mới (hoặc tới kết quả): về đầu trang, đưa tiêu điểm tới tên bài đọc để đọc từ đầu.
  const step = answered.length;
  useEffect(() => {
    if (step === 0) return;
    window.scrollTo?.({ top: 0 });
    title.current?.focus({ preventScroll: true });
  }, [step]);

  if (loading) return <Loading />;
  if (error || !items) return <ErrorBox message={error ?? "Không tải được bài xếp mức."} onRetry={reload} />;
  if (items.length === 0) return <p>Kho chưa có câu hỏi nào để xếp mức.</p>;

  const levels = items.map((i) => i.level);
  const total = Math.min(8, items.length);

  if (done !== null) {
    return (
      <div className="stack form-page">
        <h1 ref={title} tabIndex={-1}>Xong bài xếp mức</h1>
        <div className="mark-box">
          <div className="mark-score"><span className="mark-cap">Mức đọc</span><span className="mark-num">{done}<small>/10</small></span></div>
          <div className="mark-note">
            <p>Em trả lời đạt <b>{answered.filter((a) => a.correct).length}/{answered.length} câu</b>. ReadClue sẽ gợi ý bài quanh mức {done}.</p>
            <p className="small muted tip-line">Mức này chỉ là ước lượng.<Tip about="mức đọc">Máy so câu trả lời của em với các ý cần có theo từ khoá. Em làm tốt liên tiếp thì lên mức, gặp khó thì củng cố lại.</Tip></p>
            {previous !== null && previous !== done && <p className="small muted">Mức trước đây: {previous}</p>}
          </div>
        </div>
        <div>
          {fromOnboarding ? (
            <Link className="btn primary" to="/">Về trang chủ</Link>
          ) : (
            <Link className="btn primary" to="/thu-vien">Bắt đầu luyện</Link>
          )}
        </div>
      </div>
    );
  }

  const index = nextPlacementIndex(levels, answered);
  if (index === null) return null;
  const item = items[index];

  /** Ghi kết quả một câu. Bỏ qua thì tính là chưa đạt, không cần hỏi máy chủ. */
  const next = async (skipped: boolean) => {
    setBusy(true);
    setCheckError(null);
    try {
      const correct = skipped ? false : (await api.check(item.question.id, text.trim())).correct;
      const all = [...answered, { index, correct }];
      setAnswered(all);
      setText("");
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
  const last = answered.length + 1 === total;

  return (
    <div className="stack placement">
      <div>
        <div className="row">
          <h1 style={{ margin: 0 }}>Bài xếp mức</h1>
          <span className="spacer" />
          <span aria-live="polite">Câu <b>{answered.length + 1}/{total}</b></span>
        </div>
        <p className="muted" style={{ margin: "0.25rem 0 0.75rem" }}>Không tính điểm. Em viết theo cách hiểu của mình.</p>
        <div className="scorebar" aria-hidden><span style={{ width: `${(answered.length / total) * 100}%` }} /></div>
      </div>
      <div className="practice">
        <article className="card reader" aria-label="Văn bản">
          <p className="reader-kind" data-genre={item.genre}><span className="genre-word">{genreName[item.genre]}</span></p>
          <h2 ref={title} tabIndex={-1}>{item.title}</h2>
          <PassageView key={item.question.id} sentences={item.sentences} isPoem={item.genre === "tho"} />
        </article>
        <section className="stack qpanel" aria-label="Câu hỏi">
          <div className="question">
            <div className="prompt">{item.question.prompt}</div>
            <AnswerBox key={item.question.id} label="Câu trả lời của em" value={text} disabled={busy} describedBy="xep-muc-cach-viet" onChange={setText} />
            <p className="small muted" id="xep-muc-cach-viet" style={{ margin: "0.6rem 0 0" }}>Viết một, hai câu là đủ.</p>
          </div>
          {checkError && <ErrorBox message={checkError} />}
          <div className="row" style={{ justifyContent: "flex-end" }}>
            <button type="button" className="btn ghost" disabled={busy} onClick={() => void next(true)}>Em chưa biết, bỏ qua</button>
            <button type="button" className="btn primary" disabled={!text.trim() || busy} onClick={() => void next(false)}>
              {busy ? "Đang xem…" : last ? "Xem mức của em" : "Câu tiếp theo"}
            </button>
          </div>
        </section>
      </div>
    </div>
  );
}
