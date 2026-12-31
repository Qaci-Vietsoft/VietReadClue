import { Tip } from "./Tip";
import { useState } from "react";
import type { ReviewPatch, ReviewQuestion, RubricPoint } from "../api";
import { skillName } from "../labels";
import { ErrorBox } from "./common";
import { Highlighter, Icon } from "./icons";
import { PassageView } from "./PassageView";

export type Status = "draft" | "approved" | "rejected";
export const ORIGIN_NAME = { seed: "Mẫu", ai: "AI soạn", teacher: "Giáo viên", exam: "Đề thi" };

export type EditableQuestion = Omit<ReviewQuestion, "passage_id" | "position" | "status">;
export type ReviewPatchIn = Partial<ReviewPatch>;

/**
 * Sửa một câu hỏi: bấm câu trong văn bản để đặt căn cứ, sửa lựa chọn hoặc các ý cần có. Dùng cho trang
 * duyệt kho chung và cho văn bản riêng của thầy cô.
 */
export function QuestionEditor({ q, isPoem = false, onSave, onClose }: { q: EditableQuestion; isPoem?: boolean; onSave: (patch: ReviewPatchIn) => Promise<void>; onClose: () => void }) {
  const [prompt, setPrompt] = useState(q.prompt);
  const [choices, setChoices] = useState<string[]>(q.choices ?? []);
  const [answer, setAnswer] = useState(q.answer_index ?? 0);
  const [whys, setWhys] = useState<string[]>((q.choices ?? []).map((_, i) => q.choice_explanations?.[i] ?? ""));
  const [rubric, setRubric] = useState<RubricPoint[]>(q.rubric ?? []);
  const [evidence, setEvidence] = useState<number[]>(q.evidence);
  const [explanation, setExplanation] = useState(q.explanation ?? "");
  const [err, setErr] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const save = async (status: Status) => {
    setErr(null);
    setBusy(true);
    try {
      await onSave({
        prompt, evidence, explanation, status,
        ...(q.kind === "mcq" ? { choices, answer_index: answer, choice_explanations: choiceExplanations(choices, answer, whys) } : { rubric }),
      });
    } catch (e) {
      setErr((e as Error).message);
      setBusy(false);
    }
  };
  const setPoint = (i: number, p: Partial<RubricPoint>) => setRubric(rubric.map((x, j) => (j === i ? { ...x, ...p } : x)));

  return (
    <div className="practice">
      <article className="card reader">
        <div className="hint-bar"><Icon as={Highlighter} /><span>Bấm vào câu để đặt hoặc bỏ <b>căn cứ</b> cho câu hỏi này.</span></div>
        <PassageView
          sentences={q.sentences}
          isPoem={isPoem}
          expected={evidence}
          onToggle={(i) => setEvidence(evidence.includes(i) ? evidence.filter((x) => x !== i) : [...evidence, i].sort((a, b) => a - b))}
        />
      </article>
      <div className="stack qpanel">
        <p className="editor-head"><b>{q.passage_title}</b><span className="muted small">{skillName[q.skill]}{q.origin !== "teacher" && `, ${ORIGIN_NAME[q.origin]}`}</span></p>
        <div className="field"><label htmlFor="qp">Câu hỏi</label><textarea id="qp" value={prompt} onChange={(e) => setPrompt(e.target.value)} style={{ minHeight: 70 }} /></div>
        {q.kind === "mcq" ? (
          <fieldset className="field" style={{ border: 0, padding: 0, margin: 0 }}>
            <legend style={{ fontWeight: 600, fontSize: "0.9rem", marginBottom: "0.3rem" }}>Lựa chọn (chấm tròn là đáp án đúng)</legend>
            {choices.map((c, i) => (
              <div key={i} className="stack" style={{ gap: "0.3rem" }}>
                <div className="row" style={{ flexWrap: "nowrap" }}>
                  <input type="radio" name={`ans-${q.id}`} checked={answer === i} onChange={() => setAnswer(i)} aria-label={`Đáp án ${"ABCDEF"[i]}`} />
                  <input type="text" value={c} onChange={(e) => setChoices(choices.map((x, j) => (j === i ? e.target.value : x)))} aria-label={`Phương án ${"ABCDEF"[i]}`} />
                </div>
                {answer !== i && (
                  <input
                    type="text"
                    className="small"
                    style={{ marginLeft: "1.6rem", width: "calc(100% - 1.6rem)" }}
                    value={whys[i] ?? ""}
                    onChange={(e) => setWhys(choices.map((_, j) => (j === i ? e.target.value : whys[j] ?? "")))}
                    aria-label={`Vì sao phương án ${"ABCDEF"[i]} sai`}
                    placeholder={`Vì sao ${"ABCDEF"[i]} sai (không chép lại đáp án đúng)`}
                  />
                )}
              </div>
            ))}
            <p className="small muted tip-line" style={{ margin: 0 }}>Giải thích đủ mọi phương án sai, hoặc để trống hết.<Tip about="giải thích phương án sai">Lời giải thích hiện cho học sinh đã chọn đúng phương án sai đó, sau khi nộp bài.</Tip></p>
          </fieldset>
        ) : (
          <div className="stack" style={{ gap: "0.6rem" }}>
            <b className="small">Các ý cần có trong câu trả lời</b>
            {rubric.map((p, i) => (
              <div key={i} className="rubric-point">
                <input type="text" value={p.y} onChange={(e) => setPoint(i, { y: e.target.value })} aria-label="Ý cần có" placeholder="Ý cần có" />
                <input type="text" value={p.tu_khoa.join(", ")} onChange={(e) => setPoint(i, { tu_khoa: e.target.value.split(",").map((x) => x.trim()).filter(Boolean) })} aria-label="Từ khoá" placeholder="Từ khoá, cách nhau bằng dấu phẩy" />
                <input type="text" value={p.goi_y} onChange={(e) => setPoint(i, { goi_y: e.target.value })} aria-label="Gợi ý khi thiếu ý" placeholder="Gợi ý cho học sinh khi thiếu ý (không ghi đáp án)" />
                <button type="button" className="btn sm ghost" onClick={() => setRubric(rubric.filter((_, j) => j !== i))}>Bỏ ý này</button>
              </div>
            ))}
            <button className="btn sm" onClick={() => setRubric([...rubric, { y: "", tu_khoa: [], goi_y: "" }])}>Thêm ý</button>
          </div>
        )}
        <div className="field"><label htmlFor="qe">Giải thích (hiện sau khi nộp)</label><textarea id="qe" value={explanation} onChange={(e) => setExplanation(e.target.value)} style={{ minHeight: 60 }} /></div>
        <p className="small muted" style={{ margin: 0 }}>Căn cứ: {evidence.length ? evidence.map((i) => `câu ${i + 1}`).join(", ") : "chưa đặt"}</p>
        {err && <ErrorBox message={err} />}
        <div className="row">
          <button className="btn primary" disabled={busy} onClick={() => save("approved")}>Duyệt</button>
          <button className="btn" disabled={busy} onClick={() => save("draft")}>Lưu nháp</button>
          <button className="btn" disabled={busy} onClick={() => save("rejected")}>Loại</button>
          <span className="spacer" />
          <button className="btn ghost" onClick={onClose}>Đóng</button>
        </div>
      </div>
    </div>
  );
}

/** Giải thích từng phương án để gửi lên: vị trí đáp án là `null`; trống hết thì `null` (xoá). */
export function choiceExplanations(choices: string[], answer: number, whys: string[]): (string | null)[] | null {
  const out = choices.map((_, i) => (i === answer ? null : whys[i]?.trim() || null));
  return out.some((x) => x !== null) ? out : null;
}
