import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { api, type ReviewerCred } from "../api";
import { ErrorBox, Loading, SkillChip, useAsync } from "../components/common";
import { ORIGIN_NAME, QuestionEditor, type Status } from "../components/QuestionEditor";
import { Tabs } from "../components/Tabs";
import { Icon, LogOut, Sparkles } from "../components/icons";
import { reviewerKey, teacherSession } from "../store";

const STATUS_NAME: Record<Status, string> = { draft: "Chờ duyệt", approved: "Đã duyệt", rejected: "Đã loại" };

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
      <Tabs id="duyet" label="Trạng thái câu hỏi" tabs={Object.entries(STATUS_NAME) as [Status, string][]} value={status} onChange={(s) => { setStatus(s); setOpen(null); }}>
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
          <QuestionEditor
            key={q.id}
            q={q}
            onClose={() => setOpen(null)}
            onSave={async (patch) => { await api.updateQuestion(reviewer, q.id, patch); setOpen(null); reload(); }}
          />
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
      </Tabs>
      <DraftWithAi reviewer={reviewer} onDone={() => { setStatus("draft"); reload(); }} />
    </div>
  );
}

function DraftWithAi({ reviewer, onDone }: { reviewer: ReviewerCred; onDone: () => void }) {
  const passages = useAsync(() => api.passages(), []);
  const [pid, setPid] = useState("");
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);
  return (
    <div className="card stack">
      <h2 className="title-icon"><Icon as={Sparkles} size={18} />Nhờ AI soạn nháp câu hỏi</h2>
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
