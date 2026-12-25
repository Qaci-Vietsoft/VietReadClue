import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { api, type ReviewerCred, type ReviewQuestion, type RubricPoint } from "../api";
import { ErrorBox, Loading, SkillChip, useAsync } from "../components/common";
import { PassageView } from "../components/PassageView";
import { Highlighter, Icon, LogOut, Sparkles } from "../components/icons";
import { reviewerKey, teacherSession } from "../store";

type Status = "draft" | "approved" | "rejected";
const STATUS_NAME: Record<Status, string> = { draft: "Chờ duyệt", approved: "Đã duyệt", rejected: "Đã loại" };
const ORIGIN_NAME = { seed: "Mẫu", ai: "AI soạn", teacher: "Giáo viên" };

/// Duyệt kho câu hỏi dùng chung. Vào bằng khoá duyệt (READCLUE_REVIEWER_KEY), hoặc tài khoản
/// quản trị đã đăng nhập ở trang Giáo viên thì vào thẳng.
export function ReviewQuestions() {
  const [key, setKey] = useState<string | null>(reviewerKey.get());
  const [input, setInput] = useState("");
  const [admin, setAdmin] = useState<string | null | undefined>(teacherSession.get() ? undefined : null);
  useEffect(() => {
    const token = teacherSession.get();
    if (!token) return;
    let alive = true;
    api.authMe(token).then((a) => alive && setAdmin(a.is_admin ? token : null)).catch(() => alive && setAdmin(null));
    return () => { alive = false; };
  }, []);
  if (admin === undefined) return <Loading />;
  if (admin) return <Queue reviewer={{ session: admin }} />;
  if (!key) {
    return (
      <form className="card stack" style={{ maxWidth: 480 }} onSubmit={(e) => { e.preventDefault(); reviewerKey.set(input.trim()); setKey(input.trim()); }}>
        <h1>Duyệt câu hỏi</h1>
        <p className="muted">Câu hỏi do AI soạn chỉ đến tay học sinh sau khi giáo viên duyệt. Nhập khoá duyệt do quản trị cấp.</p>
        <div className="field"><label htmlFor="rk">Khoá duyệt</label><input id="rk" type="password" value={input} onChange={(e) => setInput(e.target.value)} required /></div>
        <button className="btn primary" disabled={!input.trim()}>Vào</button>
        <p className="small muted" style={{ margin: 0 }}>Tài khoản quản trị: <Link to="/giao-vien">đăng nhập ở trang Giáo viên</Link> rồi quay lại đây, không cần khoá.</p>
      </form>
    );
  }
  return <Queue reviewer={{ key }} onLogout={() => { reviewerKey.set(null); setKey(null); }} />;
}

function Queue({ reviewer, onLogout }: { reviewer: ReviewerCred; onLogout?: () => void }) {
  const [status, setStatus] = useState<Status>("draft");
  const { data, error, loading, reload } = useAsync(() => api.reviewQuestions(reviewer, status), [reviewer, status]);
  const [open, setOpen] = useState<string | null>(null);

  return (
    <div className="stack">
      <div className="row">
        <h1 style={{ margin: 0 }}>Duyệt câu hỏi</h1>
        <span className="spacer" />
        {onLogout ? <button className="btn sm ghost" onClick={onLogout}><Icon as={LogOut} />Thoát</button> : <span className="chip level">Quản trị</span>}
      </div>
      <div className="tabs" role="tablist">
        {(Object.keys(STATUS_NAME) as Status[]).map((s) => (
          <button key={s} role="tab" aria-selected={status === s} onClick={() => { setStatus(s); setOpen(null); }}>{STATUS_NAME[s]}</button>
        ))}
      </div>
      {loading && <Loading />}
      {error && (
        <div className="stack">
          <ErrorBox message={error} onRetry={reload} />
          <button className="btn sm" onClick={onLogout}>Nhập khoá khác</button>
        </div>
      )}
      {data && data.length === 0 && <p className="muted">Không có câu hỏi nào ở mục này.</p>}
      {data?.map((q) =>
        open === q.id ? (
          <Editor key={q.id} q={q} reviewer={reviewer} onClose={() => setOpen(null)} onSaved={() => { setOpen(null); reload(); }} />
        ) : (
          <div key={q.id} className="card row" style={{ gap: "0.5rem" }}>
            <div style={{ flex: 1, minWidth: 220 }}>
              <div className="row" style={{ gap: "0.4rem" }}>
                <span className="muted small">{q.passage_title} · câu {q.position + 1}</span>
                <SkillChip skill={q.skill} />
                <span className="chip">{ORIGIN_NAME[q.origin]}</span>
              </div>
              <div style={{ fontWeight: 600, marginTop: "0.3rem" }}>{q.prompt}</div>
            </div>
            <button className="btn sm" onClick={() => setOpen(q.id)}>Xem và sửa</button>
          </div>
        ),
      )}
      <DraftWithAi reviewer={reviewer} onDone={() => { setStatus("draft"); reload(); }} />
    </div>
  );
}

function Editor({ q, reviewer, onClose, onSaved }: { q: ReviewQuestion; reviewer: ReviewerCred; onClose: () => void; onSaved: () => void }) {
  const [prompt, setPrompt] = useState(q.prompt);
  const [choices, setChoices] = useState<string[]>(q.choices ?? []);
  const [answer, setAnswer] = useState(q.answer_index ?? 0);
  const [whys, setWhys] = useState<string[]>((q.choices ?? []).map((_, i) => q.choice_explanations?.[i] ?? ""));
  const [rubric, setRubric] = useState<RubricPoint[]>(q.rubric ?? []);
  const [evidence, setEvidence] = useState<number[]>(q.evidence);
  const [explanation, setExplanation] = useState(q.explanation ?? "");
  const [err, setErr] = useState<string | null>(null);

  const save = async (status: Status) => {
    setErr(null);
    try {
      await api.updateQuestion(reviewer, q.id, {
        prompt, evidence, explanation, status,
        ...(q.kind === "mcq" ? { choices, answer_index: answer, choice_explanations: choiceExplanations(choices, answer, whys) } : { rubric }),
      });
      onSaved();
    } catch (e) {
      setErr((e as Error).message);
    }
  };
  const setPoint = (i: number, p: Partial<RubricPoint>) => setRubric(rubric.map((x, j) => (j === i ? { ...x, ...p } : x)));

  return (
    <div className="practice">
      <article className="card reader">
        <div className="hint-bar"><Icon as={Highlighter} /><span>Bấm vào câu để đặt hoặc bỏ <b>căn cứ</b> cho câu hỏi này.</span></div>
        <PassageView
          sentences={q.sentences}
          isPoem={false}
          expected={evidence}
          onToggle={(i) => setEvidence(evidence.includes(i) ? evidence.filter((x) => x !== i) : [...evidence, i].sort((a, b) => a - b))}
        />
      </article>
      <div className="card stack">
        <div className="row" style={{ gap: "0.4rem" }}><b>{q.passage_title}</b><SkillChip skill={q.skill} /><span className="chip">{ORIGIN_NAME[q.origin]}</span></div>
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
            <p className="small muted" style={{ margin: 0 }}>Giải thích phương án sai hiện cho học sinh chọn đúng phương án đó, sau khi nộp. Có thì cần đủ mọi phương án sai; để trống hết nếu chưa soạn.</p>
          </fieldset>
        ) : (
          <div className="stack" style={{ gap: "0.6rem" }}>
            <b className="small">Rubric: mỗi ý cần có</b>
            {rubric.map((p, i) => (
              <div key={i} className="card stack" style={{ padding: "0.7rem", gap: "0.4rem" }}>
                <input type="text" value={p.y} onChange={(e) => setPoint(i, { y: e.target.value })} aria-label="Ý cần có" placeholder="Ý cần có" />
                <input type="text" value={p.tu_khoa.join(", ")} onChange={(e) => setPoint(i, { tu_khoa: e.target.value.split(",").map((x) => x.trim()).filter(Boolean) })} aria-label="Từ khoá" placeholder="Từ khoá, cách nhau bằng dấu phẩy" />
                <input type="text" value={p.goi_y} onChange={(e) => setPoint(i, { goi_y: e.target.value })} aria-label="Gợi ý khi thiếu ý" placeholder="Gợi ý cho học sinh khi thiếu ý (không ghi đáp án)" />
                <button className="btn sm ghost" onClick={() => setRubric(rubric.filter((_, j) => j !== i))}>Bỏ ý này</button>
              </div>
            ))}
            <button className="btn sm" onClick={() => setRubric([...rubric, { y: "", tu_khoa: [], goi_y: "" }])}>Thêm ý</button>
          </div>
        )}
        <div className="field"><label htmlFor="qe">Giải thích (hiện sau khi nộp)</label><textarea id="qe" value={explanation} onChange={(e) => setExplanation(e.target.value)} style={{ minHeight: 60 }} /></div>
        <p className="small muted" style={{ margin: 0 }}>Căn cứ: {evidence.length ? evidence.map((i) => `câu ${i + 1}`).join(", ") : "chưa đặt"}</p>
        {err && <ErrorBox message={err} />}
        <div className="row">
          <button className="btn primary" onClick={() => save("approved")}>Duyệt</button>
          <button className="btn" onClick={() => save("draft")}>Lưu nháp</button>
          <button className="btn" onClick={() => save("rejected")}>Loại</button>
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

function DraftWithAi({ reviewer, onDone }: { reviewer: ReviewerCred; onDone: () => void }) {
  const passages = useAsync(() => api.passages(), []);
  const [pid, setPid] = useState("");
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);
  return (
    <div className="card stack">
      <h3 className="title-icon"><Icon as={Sparkles} size={18} />Nhờ AI soạn nháp câu hỏi</h3>
      <p className="small muted" style={{ margin: 0 }}>Câu AI soạn vào mục “Chờ duyệt”, học sinh không thấy cho tới khi được duyệt.</p>
      <div className="row">
        <select value={pid} onChange={(e) => setPid(e.target.value)} aria-label="Chọn văn bản" style={{ maxWidth: 360 }}>
          <option value="">Chọn văn bản…</option>
          {(passages.data ?? []).map((p) => <option key={p.id} value={p.id}>{p.title}</option>)}
        </select>
        <button
          className="btn"
          disabled={!pid || busy}
          onClick={async () => {
            setBusy(true); setErr(null); setMsg(null);
            try {
              const r = await api.draftQuestions(reviewer, pid);
              setMsg(`AI đã soạn ${r.drafted} câu nháp.`);
              onDone();
            } catch (e) {
              setErr((e as Error).message);
            } finally {
              setBusy(false);
            }
          }}
        >
          {busy ? "Đang soạn…" : "Soạn nháp"}
        </button>
      </div>
      {msg && <div className="notice small">{msg}</div>}
      {err && <ErrorBox message={err} />}
    </div>
  );
}
