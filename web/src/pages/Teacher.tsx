import { useCallback, useEffect, useState } from "react";
import { Link, useSearchParams } from "react-router-dom";
import { api, onTeacherSessionExpired, type Gradebook, type TeacherClass } from "../api";
import { ErrorBox, GenreChip, Loading, ScoreChip, SkillChip, useAsync } from "../components/common";
import { AssignmentFilter, AttentionCards } from "../components/AttentionCards";
import { PassageView } from "../components/PassageView";
import { TeacherAccount } from "../components/TeacherAccount";
import { Tabs } from "../components/Tabs";
import { HeatCell } from "../components/HeatCell";
import { ArrowLeft, Highlighter, Icon, RefreshCw } from "../components/icons";
import { GENRES, SKILLS, genreName, skillName } from "../labels";
import { legacyTeacherKey, teacherSession } from "../store";

/**
 * Trang giáo viên (T27-2): đăng nhập Google → danh sách lớp của mình → mở một lớp. Lớp đang mở
 * nằm trên đường dẫn (`?lop=<id>`) để tải lại trang vẫn ở đúng lớp. Phiên hết hạn (máy chủ trả
 * 401) thì về màn đăng nhập.
 */
export function Teacher() {
  const [token, setToken] = useState<string | null>(teacherSession.get());
  const setSession = useCallback((t: string | null) => {
    teacherSession.set(t);
    setToken(t);
  }, []);
  useEffect(() => onTeacherSessionExpired(() => setSession(null)), [setSession]);
  return (
    <div className="stack">
      {!token && <h1 style={{ margin: 0 }}>Dành cho giáo viên</h1>}
      <TeacherAccount token={token} onToken={setSession} />
      {token ? <Classes token={token} /> : (
        <p className="small muted" style={{ margin: 0 }}>Người duyệt kho câu hỏi: <Link to="/duyet">vào trang duyệt</Link>.</p>
      )}
    </div>
  );
}

function Classes({ token }: { token: string }) {
  const [params, setParams] = useSearchParams();
  const open = params.get("lop");
  const list = useAsync(() => api.teacherClasses(token), [token]);
  const openClass = (id: string | null) => setParams(id ? { lop: id } : {});

  if (open) return <Dashboard token={token} classId={open} onBack={() => { openClass(null); list.reload(); }} />;

  return (
    <div className="stack">
      <h1 style={{ margin: 0 }}>Lớp của tôi</h1>
      {list.loading && <Loading />}
      {list.error && <ErrorBox message={list.error} onRetry={list.reload} />}
      {list.data && list.data.length === 0 && (
        <p className="muted" style={{ margin: 0 }}>Chưa có lớp nào. Tạo lớp mới, hoặc nhận lớp đã tạo trước đây bằng khoá giáo viên.</p>
      )}
      {list.data && list.data.length > 0 && (
        <div className="grid">
          {list.data.map((c) => (
            <div key={c.id} className="card stack">
              <div className="row">
                <h2 style={{ margin: 0 }}>{c.name}</h2>
                {c.mine === false && <span className="chip">Lớp của giáo viên khác</span>}
              </div>
              <span className="muted small">Mã lớp <b style={{ letterSpacing: "0.15em" }}>{c.code}</b> · {c.member_count} học sinh · {c.assignment_count} bài giao</span>
              <button className="btn primary" onClick={() => openClass(c.id)}>Mở lớp</button>
            </div>
          ))}
        </div>
      )}
      <div className="grid" style={{ gridTemplateColumns: "repeat(auto-fit, minmax(300px, 1fr))" }}>
        <CreateClass token={token} onCreated={(id) => openClass(id)} />
        <ClaimClass token={token} onClaimed={(id) => openClass(id)} />
      </div>
      <p className="small muted" style={{ margin: 0 }}>Người duyệt kho câu hỏi: <Link to="/duyet">vào trang duyệt</Link>.</p>
    </div>
  );
}

function CreateClass({ token, onCreated }: { token: string; onCreated: (id: string) => void }) {
  const [name, setName] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="card stack"
      onSubmit={async (e) => {
        e.preventDefault();
        setError(null);
        setBusy(true);
        try {
          onCreated((await api.createClass(token, name)).id);
        } catch (err) {
          setError((err as Error).message);
        } finally {
          setBusy(false);
        }
      }}
    >
      <h2>Tạo lớp mới</h2>
      <p className="muted small" style={{ margin: 0 }}>Lớp gắn với tài khoản của bạn. Học sinh vào lớp bằng mã lớp, không cần tài khoản.</p>
      <div className="field">
        <label htmlFor="cname">Tên lớp</label>
        <input id="cname" type="text" value={name} onChange={(e) => setName(e.target.value)} placeholder="VD: 9A – Ôn thi vào 10" required maxLength={80} />
      </div>
      {error && <ErrorBox message={error} />}
      <button className="btn primary" disabled={busy || !name.trim()}>Tạo lớp</button>
    </form>
  );
}

/** Nhận lớp tạo trước đây bằng khoá giáo viên về tài khoản. Máy này còn khoá cũ thì điền sẵn. */
function ClaimClass({ token, onClaimed }: { token: string; onClaimed: (id: string) => void }) {
  const [key, setKey] = useState(legacyTeacherKey.get() ?? "");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="card stack"
      onSubmit={async (e) => {
        e.preventDefault();
        setError(null);
        setBusy(true);
        try {
          const c = await api.claimClass(token, key.trim());
          if (legacyTeacherKey.get()?.trim() === key.trim()) legacyTeacherKey.set(null);
          onClaimed(c.id);
        } catch (err) {
          setError((err as Error).message);
        } finally {
          setBusy(false);
        }
      }}
    >
      <h2>Nhận lớp bằng khoá cũ</h2>
      <p className="muted small" style={{ margin: 0 }}>Lớp tạo trước đây bằng khoá giáo viên: nhập khoá để chuyển lớp, học sinh và bài làm về tài khoản này. Khoá chỉ dùng được một lần.</p>
      <div className="field">
        <label htmlFor="tkey">Khoá giáo viên</label>
        <input id="tkey" type="password" value={key} onChange={(e) => setKey(e.target.value)} autoComplete="off" required />
      </div>
      {error && <ErrorBox message={error} />}
      <button className="btn" disabled={busy || !key.trim()}>Nhận lớp</button>
    </form>
  );
}

const SHORT = { nhan_biet: "NB", thong_hieu: "TH", van_dung: "VD" } as const;

type Tab = "bang-diem" | "giao-bai" | "bai-lam" | "hoc-sinh";
const TABS: [Tab, string][] = [["bang-diem", "Bảng điểm"], ["giao-bai", "Giao bài"], ["bai-lam", "Bài làm"], ["hoc-sinh", "Học sinh"]];

function Dashboard({ token, classId, onBack }: { token: string; classId: string; onBack: () => void }) {
  const cls = useAsync(() => api.teacherClass(token, classId), [token, classId]);
  // Bài giao đang lọc: áp cho bảng điểm, ba thẻ "ai cần chú ý" và danh sách bài làm.
  const [assignment, setAssignment] = useState<string | null>(null);
  const book = useAsync(() => api.gradebook(token, classId, assignment), [token, classId, assignment]);
  const [tab, setTab] = useState<Tab>("bang-diem");
  const [openSubmission, setOpenSubmission] = useState<string | null>(null);

  const back = <button className="btn sm" onClick={onBack}><Icon as={ArrowLeft} />Danh sách lớp</button>;
  if (cls.loading && !cls.data) return <Loading />;
  if (cls.error || !cls.data) {
    return (
      <div className="stack">
        <ErrorBox message={cls.error ?? "Không mở được lớp."} onRetry={cls.reload} />
        <div>{back}</div>
      </div>
    );
  }
  const c = cls.data;
  const refresh = () => { cls.reload(); book.reload(); };

  return (
    <div className="stack">
      <div className="row">
        {back}
        <div>
          <h1 style={{ margin: 0 }}>{c.name}</h1>
          <span className="muted">Mã lớp: <b style={{ letterSpacing: "0.15em" }}>{c.code}</b> · {c.members.length} học sinh</span>
        </div>
        <span className="spacer" />
        <button className="btn sm" onClick={refresh}><Icon as={RefreshCw} />Làm mới</button>
      </div>
      <Tabs id="lop" label="Phần của lớp" tabs={TABS} value={tab} onChange={(t) => { setTab(t); setOpenSubmission(null); }}>
      {(tab === "bang-diem" || (tab === "bai-lam" && !openSubmission)) && (
        <AssignmentFilter assignments={c.assignments} value={assignment} onChange={setAssignment} />
      )}
      {tab === "bang-diem" && book.data && !book.loading && (
        <AttentionCards attention={book.data.attention} filtered={assignment !== null} onFilter={setAssignment} />
      )}
      {tab === "bang-diem" && <GradebookView book={book.data} loading={book.loading} error={book.error} />}
      {tab === "giao-bai" && <Assign token={token} cls={c} onAssigned={refresh} />}
      {tab === "bai-lam" && (openSubmission
        ? <SubmissionView token={token} classId={c.id} id={openSubmission} onBack={() => setOpenSubmission(null)} />
        : <Submissions book={book.data} onOpen={setOpenSubmission} />)}
      {tab === "hoc-sinh" && <Members token={token} cls={c} onChanged={refresh} />}
      </Tabs>
    </div>
  );
}

/** Tab "Học sinh": danh sách và nút xoá học sinh (xoá luôn mọi bài làm, có hộp xác nhận). */
function Members({ token, cls: c, onChanged }: { token: string; cls: TeacherClass; onChanged: () => void }) {
  const [msg, setMsg] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);

  const remove = async (m: TeacherClass["members"][number]) => {
    const lost = m.submission_count > 0 ? `${m.submission_count} bài làm của em sẽ bị xoá vĩnh viễn khỏi máy chủ và bảng điểm.` : "Em chưa nộp bài nào.";
    if (!window.confirm(`Xoá “${m.nickname}” khỏi lớp ${c.name}?\n\n${lost} Không hoàn tác được.`)) return;
    setErr(null);
    setMsg(null);
    setBusy(m.id);
    try {
      const out = await api.deleteMember(token, c.id, m.id);
      setMsg(`Đã xoá “${out.nickname}” cùng ${out.deleted_submissions} bài làm.`);
      onChanged();
    } catch (e) {
      setErr((e as Error).message);
    } finally {
      setBusy(null);
    }
  };

  return (
    <div className="card stack">
      {msg && <div className="notice small" role="status">{msg}</div>}
      {err && <ErrorBox message={err} />}
      {c.members.length === 0 ? <p className="muted" style={{ margin: 0 }}>Chưa có học sinh. Đưa mã lớp <b>{c.code}</b> cho học sinh vào mục “Lớp của em”.</p> : (
        <div className="table-wrap">
          <table>
            <thead><tr><th>Biệt danh</th><th>Bài đã nộp</th><th><span className="sr-only">Thao tác</span></th></tr></thead>
            <tbody>
              {c.members.map((m) => (
                <tr key={m.id}>
                  <td>{m.nickname}<div className="small muted">Vào lớp {new Date(m.joined_at).toLocaleDateString("vi-VN")}</div></td>
                  <td>{m.submission_count}</td>
                  <td style={{ textAlign: "right" }}>
                    <button className="btn sm ghost danger" onClick={() => remove(m)} disabled={busy !== null} aria-label={`Xoá ${m.nickname} khỏi lớp`}>
                      {busy === m.id ? "Đang xoá…" : "Xoá"}
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}

function GradebookView({ book, loading, error }: { book: Gradebook | null; loading: boolean; error: string | null }) {
  if (loading) return <Loading />;
  if (error) return <ErrorBox message={error} />;
  if (!book || book.members.length === 0) return <p className="muted">Chưa có bài làm nào.</p>;
  const cols = GENRES.flatMap((g) => SKILLS.map((s) => ({ g, s })));
  return (
    <div className="card">
      <p className="small muted">Điểm trung bình theo kỹ năng trong từng thể loại: <span className="chip good">từ 80%</span> <span className="chip mid">60–79%</span> <span className="chip low">dưới 60%</span></p>
      <div className="table-wrap" role="region" aria-label="Bảng điểm" tabIndex={0}>
        <table>
          <thead>
            <tr>
              <th rowSpan={2}>Học sinh</th>
              {GENRES.map((g) => <th key={g} colSpan={3} style={{ textAlign: "center" }}>{genreName[g]}</th>)}
            </tr>
            <tr>{cols.map(({ g, s }) => <th key={`${g}${s}`} style={{ textAlign: "center" }} title={skillName[s]}>{SHORT[s]}</th>)}</tr>
          </thead>
          <tbody>
            {book.members.map((m) => (
              <tr key={m.id}>
                <th scope="row">{m.nickname}</th>
                {cols.map(({ g, s }) => <HeatCell key={`${g}${s}`} cell={m.cells[`${s}|${g}`]} />)}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <p className="small muted" style={{ marginBottom: 0 }}>NB: nhận biết · TH: thông hiểu · VD: vận dụng</p>
    </div>
  );
}

function Assign({ token, cls, onAssigned }: { token: string; cls: TeacherClass; onAssigned: () => void }) {
  const passages = useAsync(() => api.passages(), []);
  const [due, setDue] = useState("");
  const [msg, setMsg] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const assigned = new Set(cls.assignments.map((a) => a.passage_id));

  const assign = async (id: string) => {
    setErr(null);
    try {
      await api.assign(token, cls.id, id, due ? new Date(due).toISOString() : null);
      setMsg("Đã giao bài.");
      onAssigned();
    } catch (e) {
      setErr((e as Error).message);
    }
  };

  return (
    <div className="stack">
      {cls.assignments.length > 0 && (
        <div className="card">
          <h2>Đã giao</h2>
          <ul className="assign-list">
            {cls.assignments.map((a) => (
              <li key={a.id}>
                <span className="assign-main"><b>{a.title}</b><span className="small muted">{a.due_at ? `Hạn ${new Date(a.due_at).toLocaleString("vi-VN", { dateStyle: "short", timeStyle: "short" })}` : "Không đặt hạn"}</span></span>
                <GenreChip genre={a.genre} />
                <span className="assign-count">Đã nộp <b>{a.submitted}/{cls.members.length}</b></span>
              </li>
            ))}
          </ul>
        </div>
      )}
      <div className="card stack">
        <h2>Giao bài từ kho</h2>
        <div className="field" style={{ maxWidth: 320 }}>
          <label htmlFor="due">Hạn nộp (không bắt buộc)</label>
          <input id="due" type="datetime-local" value={due} onChange={(e) => setDue(e.target.value)} />
        </div>
        {msg && <div className="notice small" role="status">{msg}</div>}
        {err && <ErrorBox message={err} />}
        {passages.loading && <Loading />}
        <ul className="assign-list">
          {(passages.data ?? []).map((p) => (
            <li key={p.id}>
              <span className="assign-main"><b>{p.title}</b><span className="small muted">Lớp {p.grade} · mức {p.level}{p.author ? ` · ${p.author}` : ""}</span></span>
              <GenreChip genre={p.genre} />
              <button className="btn sm" onClick={() => assign(p.id)} aria-label={`${assigned.has(p.id) ? "Cập nhật hạn" : "Giao"} bài ${p.title}`}>{assigned.has(p.id) ? "Cập nhật hạn" : "Giao"}</button>
            </li>
          ))}
        </ul>
      </div>
    </div>
  );
}

function Submissions({ book, onOpen }: { book: Gradebook | null; onOpen: (id: string) => void }) {
  if (!book || book.submissions.length === 0) return <p className="muted">Chưa có bài làm nào.</p>;
  return (
    <div className="card table-wrap">
      <table>
        <thead><tr><th>Học sinh</th><th>Bài</th><th>Điểm</th><th><span className="sr-only">Thao tác</span></th></tr></thead>
        <tbody>
          {book.submissions.map((s) => (
            <tr key={s.id}>
              <td>{s.nickname}<div className="small muted">{new Date(s.created_at).toLocaleString("vi-VN", { dateStyle: "short", timeStyle: "short" })}</div></td>
              <td className="wrap">{s.title}</td><td><ScoreChip score={s.score} /></td>
              <td><button className="btn sm" onClick={() => onOpen(s.id)} aria-label={`Xem bài ${s.title} của ${s.nickname}`}>Xem</button></td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function SubmissionView({ token, classId, id, onBack }: { token: string; classId: string; id: string; onBack: () => void }) {
  const { data: s, error, loading } = useAsync(() => api.submission(token, classId, id), [token, classId, id]);
  const [active, setActive] = useState(0);
  if (loading) return <Loading />;
  if (error || !s) return <ErrorBox message={error ?? "Không tải được bài làm."} />;
  const a = s.answers[active];
  return (
    <div className="stack">
      <div className="row">
        <button className="btn sm" onClick={onBack}><Icon as={ArrowLeft} />Danh sách</button>
        <h2 style={{ margin: 0 }}>{s.nickname} · {s.title}</h2>
        <ScoreChip score={s.score} />
      </div>
      <div className="practice">
        <article className="card reader" tabIndex={0} aria-label="Văn bản">
          <div className="hint-bar"><Icon as={Highlighter} /><span>Câu {active + 1}: <span className="mark-evidence">vàng</span> là căn cứ đáp án, <span className="mark-pick">gạch xanh</span> là câu học sinh tô.</span></div>
          <PassageView sentences={s.sentences} isPoem={s.genre === "tho"} picked={a?.evidence ?? []} expected={a?.expected_evidence ?? []} />
        </article>
        <div className="stack">
          {s.answers.map((x, i) => (
            <section key={x.question_id} className={`question ${i === active ? "active" : ""}`} onClick={() => setActive(i)}>
              <div className="qhead"><strong>Câu {i + 1}</strong><SkillChip skill={x.skill} /><ScoreChip score={x.score} />
                {x.evidence_ok === true && <span className="chip good">Căn cứ đúng</span>}
                {x.evidence_ok === false && <span className="chip bad">Căn cứ sai</span>}
                {x.graded_by === "model" && <span className="chip">AI chấm</span>}
                <button type="button" className="btn sm see-evidence" aria-pressed={i === active} aria-label={`Xem căn cứ câu ${i + 1}`} onClick={() => setActive(i)}>Xem căn cứ</button>
              </div>
              <div className="prompt">{x.prompt}</div>
              {x.kind === "mcq" ? <p>Chọn: <b>{x.choice !== null ? "ABCDEF"[x.choice] : "bỏ trống"}</b></p> : <p style={{ whiteSpace: "pre-wrap" }}>{x.text || <i className="muted">bỏ trống</i>}</p>}
              {x.feedback && <p className="small muted" style={{ whiteSpace: "pre-wrap", margin: 0 }}>{x.feedback}</p>}
            </section>
          ))}
        </div>
      </div>
    </div>
  );
}
