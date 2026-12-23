import type { GradedAnswer, Question } from "../api";
import type { Span } from "../highlight";
import { SkillChip } from "./common";

export interface Draft {
  choice?: number;
  text?: string;
  /// Số câu căn cứ đã tô (với tô theo cụm: các câu có cụm tô).
  evidence: number[];
  /// Cụm đã tô (màn luyện tập). Không có thì tô cả câu như cũ.
  highlights?: Span[];
}

interface Props {
  index: number;
  question: Question;
  draft: Draft;
  active: boolean;
  result?: GradedAnswer;
  onActivate: () => void;
  onChange: (d: Draft) => void;
}

const KEYS = ["A", "B", "C", "D", "E", "F"];

export function QuestionCard({ index, question: q, draft, active, result, onActivate, onChange }: Props) {
  const done = !!result;
  return (
    <section
      className={`question ${active ? "active" : ""}`}
      onClick={onActivate}
      onFocus={onActivate}
      aria-label={`Câu ${index + 1}`}
    >
      <div className="qhead">
        <strong>Câu {index + 1}</strong>
        <SkillChip skill={q.skill} />
        <span className="chip">{q.kind === "mcq" ? "Trắc nghiệm" : "Trả lời ngắn"}</span>
        {result && <ResultChip r={result} />}
      </div>
      <div className="prompt">{q.prompt}</div>

      {q.kind === "mcq" && q.choices ? (
        <div className="choices" role="radiogroup" aria-label={`Lựa chọn câu ${index + 1}`}>
          {q.choices.map((c, i) => {
            const mark = done ? (i === result.correct_index ? "right" : i === draft.choice ? "wrong" : "") : "";
            return (
              <button
                type="button"
                key={i}
                className={`choice ${mark}`}
                role="radio"
                aria-checked={draft.choice === i}
                disabled={done}
                onClick={() => onChange({ ...draft, choice: i })}
              >
                <span className="key">{KEYS[i]}</span>
                <span>{c}</span>
              </button>
            );
          })}
        </div>
      ) : (
        <textarea
          aria-label={`Câu trả lời câu ${index + 1}`}
          placeholder="Viết câu trả lời của em…"
          value={draft.text ?? ""}
          disabled={done}
          maxLength={2000}
          onChange={(e) => onChange({ ...draft, text: e.target.value })}
        />
      )}

      <div className="evidence-line">
        {active && !done ? (
          draft.highlights ? (
            <span>Chọn cụm từ trong văn bản rồi bấm <b>Tô căn cứ</b>, hoặc bấm vào câu để tô cả câu.</span>
          ) : (
            <span>Bấm vào câu trong văn bản để tô <b>câu căn cứ</b> cho câu trả lời này.</span>
          )
        ) : (
          <span>Câu căn cứ đã tô: {draft.evidence.length ? draft.evidence.map((i) => i + 1).join(", ") : "chưa có"}</span>
        )}
        {done && result.expected_evidence.length > 0 && <span className="muted">· Căn cứ đúng được tô vàng khi chọn câu này.</span>}
      </div>

      {result && (
        <div className={`feedback ${result.score >= 0.9 ? "good" : result.score >= 0.6 ? "part" : "bad"}`} aria-live="polite">
          <ul>
            {result.feedback.map((f, i) => <li key={i}>{f}</li>)}
          </ul>
          {result.explanation && (result.kind === "mcq" || result.score >= 0.6) && (
            <p className="small" style={{ marginTop: "0.5rem", marginBottom: 0 }}><b>Giải thích:</b> {result.explanation}</p>
          )}
          {result.graded_by === "model" && <p className="small muted" style={{ margin: "0.4rem 0 0" }}>Nhận xét do AI gợi ý theo rubric của giáo viên.</p>}
        </div>
      )}
    </section>
  );
}

function ResultChip({ r }: { r: GradedAnswer }) {
  if (r.kind === "mcq") return <span className={`chip ${r.correct ? "good" : "bad"}`}>{r.correct ? "Đúng" : "Chưa đúng"}</span>;
  if (r.score >= 0.9) return <span className="chip good">Đạt</span>;
  if (r.score >= 0.6) return <span className="chip warn">Đạt một phần</span>;
  return <span className="chip bad">Cần sửa</span>;
}
