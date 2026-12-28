import { useState } from "react";
import { useLocation, useParams } from "react-router-dom";
import { api, type DraftError, type ReviewQuestion, type Sentence, type Skill } from "../api";
import { BackLink } from "../components/forms";
import { ErrorBox, Loading, useAsync } from "../components/common";
import { Icon, Plus, Sparkles } from "../components/icons";
import { QuestionEditor, type EditableQuestion } from "../components/QuestionEditor";
import { TeacherOnly } from "../components/teacher/TeacherOnly";
import { genreName, SKILLS, skillName } from "../labels";
import { usePageTitle } from "../pageTitle";

const DRAFT_ERROR: Record<DraftError, string> = {
  no_model: "Máy chủ chưa bật AI soạn câu hỏi. Văn bản đã lưu, thầy cô tự thêm câu hỏi ở dưới.",
  cap_reached: "Hôm nay AI đã hết lượt. Văn bản đã lưu, mai thầy cô bấm “Nhờ AI soạn thêm” hoặc tự thêm câu hỏi.",
  model_failed: "AI soạn không được lần này. Văn bản đã lưu, thầy cô bấm “Nhờ AI soạn thêm” để thử lại.",
};
const STATE_NAME = { draft: "Chờ duyệt", approved: "Đã duyệt", rejected: "Đã loại" } as const;

/** Một văn bản riêng: sửa, duyệt câu hỏi rồi giao cho lớp. */
export function TeacherPassage() {
  return <TeacherOnly>{(token) => <Workspace token={token} />}</TeacherOnly>;
}

function Workspace({ token }: { token: string }) {
  const { id = "" } = useParams();
  const first = useLocation().state as { drafted?: number; draftError?: DraftError | null } | null;
  const { data, error, loading, reload } = useAsync(() => api.myQuestions(token, id), [token, id]);
  const [open, setOpen] = useState<string | null>(null);
  const [drafting, setDrafting] = useState(false);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(
    first?.draftError ? { ok: false, text: DRAFT_ERROR[first.draftError] } : first?.drafted ? { ok: true, text: `AI đã soạn ${first.drafted} câu nháp. Thầy cô đọc, sửa rồi duyệt từng câu.` } : null,
  );
  usePageTitle(data?.passage.title);

  if (loading && !data) return <Loading />;
  if (error || !data) return <ErrorBox message={error ?? "Không mở được văn bản."} onRetry={reload} />;
  const { passage: p, questions } = data;
  const approved = questions.filter((q) => q.status === "approved").length;

  const draft = async () => {
    setDrafting(true);
    setNote(null);
    try {
      const out = await api.draftMine(token, id);
      setNote(out.draft_error ? { ok: false, text: DRAFT_ERROR[out.draft_error] } : { ok: true, text: `AI đã soạn thêm ${out.drafted} câu nháp.` });
      reload();
    } catch (e) {
      setNote({ ok: false, text: (e as Error).message });
    } finally {
      setDrafting(false);
    }
  };
  const close = () => setOpen(null);

  return (
    <div className="stack">
      <BackLink to="/giao-vien">Lớp của tôi</BackLink>
      <div>
        <h1>{p.title}</h1>
        <p className="muted" style={{ margin: 0 }}>{[genreName[p.genre], `Lớp ${p.grade}`, p.author].filter(Boolean).join(" · ")}</p>
      </div>
      {note && <div className={`notice${note.ok ? "" : " warn"}`} role="status">{note.text}</div>}
      <AssignBar token={token} passageId={id} approved={approved} />
      <div className="row">
        <h2 style={{ margin: 0 }}>Câu hỏi ({approved}/{questions.length} đã duyệt)</h2>
        <span className="spacer" />
        <button type="button" className="btn sm" onClick={draft} disabled={drafting}><Icon as={Sparkles} />{drafting ? "AI đang soạn…" : "Nhờ AI soạn thêm"}</button>
        <button type="button" className="btn sm" onClick={() => setOpen("new")}><Icon as={Plus} />Thêm câu</button>
      </div>
      {open === "new" && <NewQuestion token={token} passage={p} onClose={close} onSaved={() => { close(); reload(); }} />}
      {questions.length === 0 && open !== "new" && <p className="muted">Chưa có câu hỏi nào. Bấm “Thêm câu” để tự viết, hoặc nhờ AI soạn nháp rồi sửa.</p>}
      <ul className="question-rows">
        {questions.map((q) => (
          <li key={q.id}>
            {open === q.id ? (
              <QuestionEditor q={q} isPoem={p.genre === "tho"} onClose={close} onSave={async (patch) => { await api.updateMyQuestion(token, q.id, patch); close(); reload(); }} />
            ) : (
              <QuestionRow q={q} onOpen={() => setOpen(q.id)} />
            )}
          </li>
        ))}
      </ul>
    </div>
  );
}

function QuestionRow({ q, onOpen }: { q: ReviewQuestion; onOpen: () => void }) {
  return (
    <div className="card question-row">
      <span className="assign-main">
        <span className="small muted">
          Câu {q.position + 1} · {skillName[q.skill]} · {q.kind === "mcq" ? "trắc nghiệm" : "tự luận"}{q.origin === "ai" && " · AI soạn"}
        </span>
        <b>{q.prompt}</b>
      </span>
      <span className={`chip ${q.status === "approved" ? "good" : q.status === "draft" ? "warn" : ""}`}>{STATE_NAME[q.status]}</span>
      <button type="button" className="btn sm" onClick={onOpen} aria-label={`${q.status === "draft" ? "Xem và duyệt" : "Sửa"} câu ${q.position + 1}`}>{q.status === "draft" ? "Xem và duyệt" : "Sửa"}</button>
    </div>
  );
}

/** Câu thầy cô tự soạn: chọn loại câu và mức trước, rồi mở khung sửa. */
function NewQuestion({ token, passage, onClose, onSaved }: { token: string; passage: { id: string; title: string; genre: string; sentences: Sentence[] }; onClose: () => void; onSaved: () => void }) {
  const [kind, setKind] = useState<"mcq" | "short">("short");
  const [skill, setSkill] = useState<Skill>("thong_hieu");
  const blank: EditableQuestion = {
    id: `moi-${kind}`,
    passage_title: `Câu mới, ${passage.title}`,
    kind,
    skill,
    prompt: "",
    choices: kind === "mcq" ? ["", "", "", ""] : null,
    answer_index: kind === "mcq" ? 0 : null,
    choice_explanations: null,
    rubric: kind === "short" ? [{ y: "", tu_khoa: [], goi_y: "" }] : null,
    evidence: [],
    explanation: null,
    origin: "teacher",
    sentences: passage.sentences,
  };
  return (
    <div className="stack">
      <div className="card grid grid-4">
        <div className="field">
          <label htmlFor="nk">Loại câu</label>
          <select id="nk" value={kind} onChange={(e) => setKind(e.target.value as "mcq" | "short")}><option value="short">Tự luận</option><option value="mcq">Trắc nghiệm</option></select>
        </div>
        <div className="field">
          <label htmlFor="ns">Mức</label>
          <select id="ns" value={skill} onChange={(e) => setSkill(e.target.value as Skill)}>{SKILLS.map((s) => <option key={s} value={s}>{skillName[s]}</option>)}</select>
        </div>
      </div>
      <QuestionEditor key={kind} q={blank} isPoem={passage.genre === "tho"} onClose={onClose} onSave={async (patch) => { await api.addMyQuestion(token, passage.id, { ...patch, kind, skill }); onSaved(); }} />
    </div>
  );
}

function AssignBar({ token, passageId, approved }: { token: string; passageId: string; approved: number }) {
  const classes = useAsync(() => api.teacherClasses(token), [token]);
  const mine = (classes.data ?? []).filter((c) => c.mine !== false);
  const [cls, setCls] = useState("");
  const [due, setDue] = useState("");
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const chosen = cls || mine[0]?.id || "";
  if (approved === 0) return <p className="muted" style={{ margin: 0 }}>Duyệt ít nhất một câu thì giao được cho lớp.</p>;
  return (
    <form
      className="card stack"
      onSubmit={async (e) => {
        e.preventDefault();
        setBusy(true);
        setErr(null);
        setMsg(null);
        try {
          await api.assign(token, chosen, passageId, due ? new Date(due).toISOString() : null);
          setMsg(`Đã giao cho ${mine.find((c) => c.id === chosen)?.name}. Học sinh thấy bài ở mục Lớp của em.`);
        } catch (x) {
          setErr((x as Error).message);
        } finally {
          setBusy(false);
        }
      }}
    >
      <div className="consent-form">
        <div className="field">
          <label htmlFor="giao-lop">Giao cho lớp</label>
          <select id="giao-lop" value={chosen} onChange={(e) => setCls(e.target.value)} disabled={mine.length === 0}>
            {mine.length === 0 && <option value="">Chưa có lớp</option>}
            {mine.map((c) => <option key={c.id} value={c.id}>{c.name}</option>)}
          </select>
        </div>
        <div className="field"><label htmlFor="giao-han">Hạn nộp (không bắt buộc)</label><input id="giao-han" type="datetime-local" value={due} onChange={(e) => setDue(e.target.value)} /></div>
        <button className="btn primary" disabled={busy || !chosen}>{busy ? "Đang giao…" : `Giao bài (${approved} câu)`}</button>
      </div>
      {msg && <span className="small" role="status">{msg}</span>}
      {err && <ErrorBox message={err} />}
    </form>
  );
}
