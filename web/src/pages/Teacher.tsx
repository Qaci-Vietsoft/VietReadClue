import { useState } from "react";
import { Link } from "react-router-dom";
import { api, type Gradebook, type TeacherClass } from "../api";
import { ErrorBox, GenreChip, LevelChip, Loading, ScoreChip, SkillChip, useAsync } from "../components/common";
import { AssignmentFilter, AttentionCards } from "../components/AttentionCards";
import { PassageView } from "../components/PassageView";
import { TeacherAccount } from "../components/TeacherAccount";
import { HeatCell } from "../components/SkillGenreTable";
import { ArrowLeft, Highlighter, Icon, LogOut, RefreshCw } from "../components/icons";
import { GENRES, SKILLS, genreName, skillName } from "../labels";
import { teacherKey } from "../store";

export function Teacher() {
  const [key, setKey] = useState<string | null>(teacherKey.get());
  return (
    <div className="stack">
      <TeacherAccount />
      {key
        ? <Dashboard teacherKey={key} onLogout={() => { teacherKey.set(null); setKey(null); }} />
        : <Start onKey={(k) => { teacherKey.set(k); setKey(k); }} />}
    </div>
  );
}

function Start({ onKey }: { onKey: (k: string) => void }) {
  const [name, setName] = useState("");
  const [existing, setExisting] = useState("");
  const [created, setCreated] = useState<{ code: string; teacher_key: string } | null>(null);
  const [error, setError] = useState<string | null>(null);

  if (created) {
    return (
      <div className="card stack" style={{ maxWidth: 600 }}>
        <h1>Đã tạo lớp</h1>
        <p>Mã lớp để học sinh vào:</p>
        <div className="code-big">{created.code}</div>
        <p><b>Khoá giáo viên</b> (giữ riêng, dùng để mở lại bảng điều khiển trên máy khác):</p>
        <div className="keybox">{created.teacher_key}</div>
        <p className="small muted">ReadClue không lưu khoá này ở dạng đọc được. Mất khoá thì không mở lại được lớp, hãy chép lại ngay.</p>
        <button className="btn primary" onClick={() => onKey(created.teacher_key)}>Tôi đã lưu khoá, vào lớp</button>
      </div>
    );
  }

  return (
    <div className="grid" style={{ gridTemplateColumns: "repeat(auto-fit, minmax(300px, 1fr))" }}>
      <form
        className="card stack"
        onSubmit={async (e) => {
          e.preventDefault();
          setError(null);
          try {
            setCreated(await api.createClass(name));
          } catch (err) {
            setError((err as Error).message);
          }
        }}
      >
        <h2>Tạo lớp mới</h2>
        <p className="muted small">Không cần tài khoản. Bạn nhận một mã lớp cho học sinh và một khoá riêng cho giáo viên.</p>
        <div className="field">
          <label htmlFor="cname">Tên lớp</label>
          <input id="cname" type="text" value={name} onChange={(e) => setName(e.target.value)} placeholder="VD: 9A – Ôn thi vào 10" required maxLength={80} />
        </div>
        {error && <ErrorBox message={error} />}
        <button className="btn primary" disabled={!name.trim()}>Tạo lớp</button>
      </form>
      <form className="card stack" onSubmit={(e) => { e.preventDefault(); onKey(existing.trim()); }}>
        <h2>Mở lớp đã có</h2>
        <div className="field">
          <label htmlFor="tkey">Khoá giáo viên</label>
          <input id="tkey" type="password" value={existing} onChange={(e) => setExisting(e.target.value)} autoComplete="off" required />
        </div>
        <button className="btn" disabled={!existing.trim()}>Mở lớp</button>
        <p className="small muted" style={{ margin: 0 }}>Người duyệt kho câu hỏi: <Link to="/duyet">vào trang duyệt</Link>.</p>
      </form>
    </div>
  );
}

const SHORT = { nhan_biet: "NB", thong_hieu: "TH", van_dung: "VD" } as const;

type Tab = "bang-diem" | "giao-bai" | "bai-lam" | "hoc-sinh";

function Dashboard({ teacherKey: key, onLogout }: { teacherKey: string; onLogout: () => void }) {
  const cls = useAsync(() => api.teacherClass(key), [key]);
  // Bài giao đang lọc: áp cho bảng điểm, ba thẻ "ai cần chú ý" và danh sách bài làm.
  const [assignment, setAssignment] = useState<string | null>(null);
  const book = useAsync(() => api.gradebook(key, assignment), [key, assignment]);
  const [tab, setTab] = useState<Tab>("bang-diem");
  const [openSubmission, setOpenSubmission] = useState<string | null>(null);

  if (cls.loading) return <Loading />;
  if (cls.error || !cls.data) {
    return (
      <div className="stack">
        <ErrorBox message={cls.error ?? "Không mở được lớp."} onRetry={cls.reload} />
        <button className="btn" onClick={onLogout}>Dùng khoá khác</button>
      </div>
    );
  }
  const c = cls.data;
  const refresh = () => { cls.reload(); book.reload(); };

  return (
    <div className="stack">
      <div className="row">
        <div>
          <h1 style={{ margin: 0 }}>{c.name}</h1>
          <span className="muted">Mã lớp: <b style={{ letterSpacing: "0.15em" }}>{c.code}</b> · {c.members.length} học sinh</span>
        </div>
        <span className="spacer" />
        <button className="btn sm" onClick={refresh}><Icon as={RefreshCw} />Làm mới</button>
        <button className="btn sm ghost" onClick={onLogout}><Icon as={LogOut} />Đóng lớp trên máy này</button>
      </div>
      <div className="tabs" role="tablist">
        {([["bang-diem", "Bảng điểm"], ["giao-bai", "Giao bài"], ["bai-lam", "Bài làm"], ["hoc-sinh", "Học sinh"]] as [Tab, string][]).map(([t, label]) => (
          <button key={t} role="tab" aria-selected={tab === t} onClick={() => { setTab(t); setOpenSubmission(null); }}>{label}</button>
        ))}
      </div>
      {(tab === "bang-diem" || (tab === "bai-lam" && !openSubmission)) && (
        <AssignmentFilter assignments={c.assignments} value={assignment} onChange={setAssignment} />
      )}
      {tab === "bang-diem" && book.data && !book.loading && (
        <AttentionCards attention={book.data.attention} filtered={assignment !== null} onFilter={setAssignment} />
      )}
      {tab === "bang-diem" && <GradebookView book={book.data} loading={book.loading} error={book.error} />}
      {tab === "giao-bai" && <Assign teacherKey={key} cls={c} onAssigned={refresh} />}
      {tab === "bai-lam" && (openSubmission
        ? <SubmissionView teacherKey={key} id={openSubmission} onBack={() => setOpenSubmission(null)} />
        : <Submissions book={book.data} onOpen={setOpenSubmission} />)}
      {tab === "hoc-sinh" && (
        <div className="card">
          {c.members.length === 0 ? <p className="muted" style={{ margin: 0 }}>Chưa có học sinh. Đưa mã lớp <b>{c.code}</b> cho học sinh vào mục “Lớp của em”.</p> : (
            <table>
              <thead><tr><th>Biệt danh</th><th>Vào lớp</th></tr></thead>
              <tbody>{c.members.map((m) => <tr key={m.id}><td>{m.nickname}</td><td>{new Date(m.joined_at).toLocaleDateString("vi-VN")}</td></tr>)}</tbody>
            </table>
          )}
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
      <p className="small muted">Điểm trung bình theo kỹ năng trong từng thể loại. Đỏ dưới 60%, vàng 60–79%, xanh từ 80%.</p>
      <div className="table-wrap">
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

function Assign({ teacherKey: key, cls, onAssigned }: { teacherKey: string; cls: TeacherClass; onAssigned: () => void }) {
  const passages = useAsync(() => api.passages(), []);
  const [due, setDue] = useState("");
  const [msg, setMsg] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const assigned = new Set(cls.assignments.map((a) => a.passage_id));

  const assign = async (id: string) => {
    setErr(null);
    try {
      await api.assign(key, id, due ? new Date(due).toISOString() : null);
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
          <h3>Đã giao</h3>
          <table>
            <thead><tr><th>Bài</th><th>Thể loại</th><th>Hạn</th><th>Đã nộp</th></tr></thead>
            <tbody>
              {cls.assignments.map((a) => (
                <tr key={a.id}>
                  <td>{a.title}</td><td><GenreChip genre={a.genre} /></td>
                  <td>{a.due_at ? new Date(a.due_at).toLocaleString("vi-VN") : "–"}</td>
                  <td>{a.submitted}/{cls.members.length}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      <div className="card stack">
        <h3>Giao bài từ kho</h3>
        <div className="field" style={{ maxWidth: 320 }}>
          <label htmlFor="due">Hạn nộp (không bắt buộc)</label>
          <input id="due" type="datetime-local" value={due} onChange={(e) => setDue(e.target.value)} />
        </div>
        {msg && <div className="notice small">{msg}</div>}
        {err && <ErrorBox message={err} />}
        {passages.loading && <Loading />}
        <div className="table-wrap">
          <table>
            <tbody>
              {(passages.data ?? []).map((p) => (
                <tr key={p.id}>
                  <td><b>{p.title}</b><div className="small muted">{p.author}</div></td>
                  <td><GenreChip genre={p.genre} /></td>
                  <td><LevelChip level={p.level} /></td>
                  <td>Lớp {p.grade}</td>
                  <td><button className="btn sm" onClick={() => assign(p.id)}>{assigned.has(p.id) ? "Cập nhật hạn" : "Giao"}</button></td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}

function Submissions({ book, onOpen }: { book: Gradebook | null; onOpen: (id: string) => void }) {
  if (!book || book.submissions.length === 0) return <p className="muted">Chưa có bài làm nào.</p>;
  return (
    <div className="card table-wrap">
      <table>
        <thead><tr><th>Thời gian</th><th>Học sinh</th><th>Bài</th><th>Điểm</th><th /></tr></thead>
        <tbody>
          {book.submissions.map((s) => (
            <tr key={s.id}>
              <td>{new Date(s.created_at).toLocaleString("vi-VN")}</td>
              <td>{s.nickname}</td><td>{s.title}</td><td><ScoreChip score={s.score} /></td>
              <td><button className="btn sm" onClick={() => onOpen(s.id)}>Xem</button></td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function SubmissionView({ teacherKey: key, id, onBack }: { teacherKey: string; id: string; onBack: () => void }) {
  const { data: s, error, loading } = useAsync(() => api.submission(key, id), [id]);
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
        <article className="card reader">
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
