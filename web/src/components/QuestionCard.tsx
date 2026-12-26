import type { ReactNode } from "react";
import type { ChamY, GradedAnswer, Question } from "../api";
import type { Span } from "../highlight";
import { scoreTone } from "../labels";
import { SkillChip } from "./common";
import { choiceKeys, choiceTab } from "./keys";
import { CircleCheck, CircleDashed, Highlighter, Icon } from "./icons";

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
  /** Phần dưới thẻ (vòng sửa: gợi ý, nút nộp lại, so điểm). */
  footer?: ReactNode;
}

const KEYS = ["A", "B", "C", "D", "E", "F"];

/** Thông báo khi AI chấm đang bật mà câu này phải chấm theo từ khoá (`cham_y.du_phong`). */
export const FALLBACK_NOTICE = "AI chấm đang tạm nghỉ, câu này được chấm theo từ khoá.";

export function QuestionCard({ index, question: q, draft, active, result, onActivate, onChange, footer }: Props) {
  // Câu chờ sửa (design D3) vẫn mở để em làm lại một lần; câu đã chốt thì khoá và hiện đáp án.
  const pending = result?.trang_thai === "cho_sua";
  const done = !!result && !pending;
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
        {pending && <span className="chip">Được sửa 1 lần</span>}
        {result?.trang_thai === "da_sua" && <span className="chip">Đã sửa</span>}
        {result?.trang_thai === "bo_sua" && <span className="chip">Đã xem đáp án</span>}
        {result?.cham_y?.du_phong && <span className="chip warn">Chấm theo từ khoá</span>}
      </div>
      <div className="prompt">{q.prompt}</div>

      {q.kind === "mcq" && q.choices ? (
        <div className="choices" role="radiogroup" aria-label={`Lựa chọn câu ${index + 1}`} onKeyDown={choiceKeys}>
          {q.choices.map((c, i) => {
            const mark = done ? (i === result.correct_index ? "right" : i === draft.choice ? "wrong" : "") : "";
            const why = mark === "wrong" ? result?.choice_explanation : null;
            const whyId = `why-${q.id}`;
            return (
              <div key={i} className="choice-wrap">
                <button
                  type="button"
                  className={`choice ${mark}`}
                  role="radio"
                  aria-checked={draft.choice === i}
                  tabIndex={choiceTab(draft.choice, i)}
                  aria-describedby={why ? whyId : undefined}
                  disabled={done}
                  onClick={() => onChange({ ...draft, choice: i })}
                >
                  <span className="key">{KEYS[i]}</span>
                  <span>{c}</span>
                </button>
                {why && (
                  <p className="choice-why" id={whyId}>
                    <b>Vì sao chưa đúng:</b> {why}
                  </p>
                )}
              </div>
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
            // Cách tô đã ghi ngay trên văn bản: ở đây chỉ báo em đã tô hay chưa.
            <><Icon as={Highlighter} /><span>{draft.evidence.length ? `Căn cứ em đã tô: câu ${draft.evidence.map((i) => i + 1).join(", ")}` : "Em chưa tô căn cứ cho câu này."}</span></>
          ) : (
            <span>Bấm vào câu trong văn bản để tô <b>câu căn cứ</b> cho câu trả lời này.</span>
          )
        ) : (
          <span>Câu căn cứ đã tô: {draft.evidence.length ? draft.evidence.map((i) => i + 1).join(", ") : "chưa có"}</span>
        )}
        {done && result.expected_evidence.length > 0 && <span className="muted">· Căn cứ đúng được tô vàng khi chọn câu này.</span>}
      </div>

      {result && (
        <div className={`feedback ${feedbackTone(result, pending)}`} aria-live="polite">
          {result.cham_y?.du_phong && <p className="notice warn small fallback" role="status">{FALLBACK_NOTICE}</p>}
          {result.cham_y ? (
            <ItemsResult cy={result.cham_y} feedback={result.feedback} />
          ) : (
            <ul>
              {result.feedback.map((f, i) => <li key={i}>{f}</li>)}
            </ul>
          )}
          {pending && result.choice_explanation && (
            <p className="small" style={{ margin: "0 0 0.4rem" }}><b>Vì sao lựa chọn vừa rồi chưa đúng:</b> {result.choice_explanation}</p>
          )}
          {result.explanation && (result.kind === "mcq" || result.score >= 0.6) && (
            <p className="small" style={{ marginTop: "0.5rem", marginBottom: 0 }}><b>Giải thích:</b> {result.explanation}</p>
          )}
          {result.graded_by === "model" && <p className="small muted" style={{ margin: "0.4rem 0 0" }}>Nhận xét do AI gợi ý theo rubric của giáo viên.</p>}
        </div>
      )}
      {footer}
    </section>
  );
}

/** Nền phần nhận xét: câu còn được sửa màu vàng; trắc nghiệm theo đúng/sai; câu viết theo thang điểm chung. */
function feedbackTone(r: GradedAnswer, pending: boolean): string {
  if (pending) return "low";
  if (r.kind === "mcq") return r.correct ? "good" : "bad";
  return scoreTone(r.score);
}

function ResultChip({ r }: { r: GradedAnswer }) {
  // Câu còn được sửa: màu vàng "chưa xong", không phải đỏ "sai hẳn".
  const low = r.trang_thai === "cho_sua" ? "warn" : "bad";
  if (r.kind === "mcq") return <span className={`chip ${r.correct ? "good" : low}`}>{r.correct ? "Đúng" : "Chưa đúng"}</span>;
  const tone = scoreTone(r.score);
  return <span className={`chip ${tone}`}>{{ good: "Đạt", mid: "Đạt một phần", low: "Cần sửa" }[tone]}</span>;
}

/**
 * Kết quả câu trả lời ngắn theo từng ý (FR-015): ý "đã nêu" kèm cụm từ em viết, ý "còn thiếu"
 * chỉ có câu gợi ý. Không bao giờ hiện nội dung ý hay từ khoá (máy chủ cũng không gửi).
 */
function ItemsResult({ cy, feedback }: { cy: ChamY; feedback: string[] }) {
  const got = cy.y.filter((it) => it.dat);
  const missing = cy.y.filter((it) => !it.dat);
  const hints = new Set(cy.y.map((it) => it.goi_y));
  // Gợi ý chung của mô hình (đường từ khoá đã ghép từ gợi ý từng ý nên không nhắc lại).
  const overall = cy.cach_cham === "model" && cy.goi_y && !hints.has(cy.goi_y) ? cy.goi_y : null;
  // Các dòng góp ý còn lại (căn cứ, …): bỏ dòng đã hiện ở trên.
  const rest = feedback.filter((f) => f !== cy.nhan_xet && f !== cy.goi_y && !hints.has(f));
  return (
    <div className="items-result">
      {cy.nhan_xet && <p className="items-note">{cy.nhan_xet}</p>}
      {got.length > 0 && (
        <div>
          <h4 className="items-head">Đã nêu · {got.length}/{cy.y.length} ý</h4>
          <ul className="items">
            {got.map((it) => (
              <li key={it.i} className="item got">
                <Icon as={CircleCheck} size={18} className="item-icon" />
                <span>
                  {it.goi_y}
                  {it.trich && <span className="item-quote">Em viết: «{it.trich}»</span>}
                </span>
              </li>
            ))}
          </ul>
        </div>
      )}
      {missing.length > 0 && (
        <div>
          <h4 className="items-head">Còn thiếu · {missing.length} ý</h4>
          <ul className="items">
            {missing.map((it) => (
              <li key={it.i} className="item missing">
                <Icon as={CircleDashed} size={18} className="item-icon" />
                <span>{it.goi_y}</span>
              </li>
            ))}
          </ul>
        </div>
      )}
      {(overall || rest.length > 0) && (
        <ul>
          {overall && <li>{overall}</li>}
          {rest.map((f, i) => <li key={i}>{f}</li>)}
        </ul>
      )}
    </div>
  );
}
