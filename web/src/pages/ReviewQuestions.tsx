import { Tip } from "../components/Tip";
import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { api, type ReviewerCred } from "../api";
import { ErrorBox, Loading, useAsync } from "../components/common";
import { skillName } from "../labels";
import { ExplainQueue } from "../components/ExplainQueue";
import { ORIGIN_NAME, QuestionEditor, type Status } from "../components/QuestionEditor";
import { Tabs } from "../components/Tabs";
import { Icon, LogOut } from "../components/icons";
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
  if (admin) return <Desk reviewer={{ session: admin }} />;
  if (!key) {
    return (
      <form className="stack form-page" onSubmit={(e) => { e.preventDefault(); reviewerKey.set(input.trim()); setKey(input.trim()); }}>
        <h1>Duyệt câu hỏi</h1>
        <p className="muted">Câu hỏi do AI soạn chỉ đến tay học sinh sau khi giáo viên duyệt. Nhập khoá duyệt do quản trị cấp.</p>
        <div className="field"><label htmlFor="rk">Khoá duyệt</label><input id="rk" type="password" value={input} onChange={(e) => setInput(e.target.value)} required /></div>
        <button className="btn primary" disabled={!input.trim()}>Vào</button>
        <p className="small muted" style={{ margin: 0 }}>Tài khoản quản trị: <Link to="/giao-vien">đăng nhập ở trang Giáo viên</Link> rồi quay lại đây, không cần khoá.</p>
      </form>
    );
  }
  return <Desk reviewer={{ key }} onLogout={() => { reviewerKey.set(null); setKey(null); }} />;
}

const DESK = [["cau", "Câu hỏi"], ["giai", "Lời giải của cô"]] as const;

/** Bàn duyệt: câu hỏi, và lời giải cô nói khi học sinh bấm "Chưa hiểu". */
function Desk({ reviewer: given, onLogout }: { reviewer: ReviewerCred; onLogout?: () => void }) {
  // Giữ một đối tượng để danh sách không tải lại mỗi lần vẽ.
  const [reviewer] = useState(given);
  const [part, setPart] = useState<"cau" | "giai">("cau");
  return (
    <div className="stack">
      <div className="row">
        <h1 style={{ margin: 0 }}>Duyệt nội dung</h1>
        <span className="spacer" />
        {onLogout ? <button className="btn sm ghost" onClick={onLogout}><Icon as={LogOut} />Thoát</button> : <span className="muted">Quản trị</span>}
      </div>
      <Tabs id="ban-duyet" label="Phần cần duyệt" tabs={DESK} value={part} onChange={setPart}>
        {part === "cau" ? <Queue reviewer={reviewer} onLogout={onLogout} /> : <ExplainQueue reviewer={reviewer} />}
      </Tabs>
    </div>
  );
}

function Queue({ reviewer, onLogout }: { reviewer: ReviewerCred; onLogout?: () => void }) {
  const [status, setStatus] = useState<Status>("draft");
  const { data, error, loading, reload } = useAsync(() => api.reviewQuestions(reviewer, status), [reviewer, status]);
  const [open, setOpen] = useState<string | null>(null);

  return (
    <div className="stack">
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
          <div key={q.id} className="question-row">
            <span className="assign-main">
              <span className="muted small">{q.passage_title}, câu {q.position + 1}, {skillName[q.skill].toLowerCase()}, {ORIGIN_NAME[q.origin]}</span>
              <b>{q.prompt}</b>
            </span>
            <button className="btn sm" aria-label={`Xem và sửa câu ${q.position + 1}, ${q.passage_title}`} onClick={() => setOpen(q.id)}>Xem và sửa</button>
          </div>
        ),
      )}
      </Tabs>
      <TutorReports reviewer={reviewer} />
      <DraftWithAi reviewer={reviewer} onDone={() => { setStatus("draft"); reload(); }} />
    </div>
  );
}

/** Lời thầy cô ảo mà học sinh bấm "nói chưa đúng". Không kèm tên em nào; xem xong thì cất đi. */
function TutorReports({ reviewer }: { reviewer: ReviewerCred }) {
  const { data, reload } = useAsync(() => api.tutorReports(reviewer).catch(() => []), [reviewer]);
  if (!data?.length) return null;
  return (
    <section className="stack" aria-labelledby="bao-sai">
      <h2 id="bao-sai" style={{ margin: 0 }}>Học sinh báo cô ảo nói chưa đúng</h2>
      {data.map((r) => (
        <div key={r.id} className="question-row">
          <span className="assign-main">
            <span className="muted small">{r.bai}. Em hỏi: {r.hoi}</span>
            <b>{r.loi}</b>
          </span>
          <button className="btn sm" onClick={() => void api.tutorReportDone(reviewer, r.id).then(reload)}>Đã xem</button>
        </div>
      ))}
    </section>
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
      <div className="tip-line"><h2 style={{ margin: 0 }}>Nhờ AI soạn nháp câu hỏi</h2><Tip about="câu AI soạn">Câu AI soạn vào mục “Chờ duyệt”, học sinh không thấy cho tới khi được duyệt.</Tip></div>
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
