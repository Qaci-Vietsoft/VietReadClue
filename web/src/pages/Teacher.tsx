import { Tip } from "../components/Tip";
import { useCallback, useEffect, useState } from "react";
import { Link, useSearchParams } from "react-router-dom";
import { api, onTeacherSessionExpired, type Gradebook } from "../api";
import { ErrorBox, Loading, ScoreChip, useAsync } from "../components/common";
import { AssignmentFilter, AttentionCards } from "../components/AttentionCards";
import { AgreementCard } from "../components/teacher/Agreement";
import { Assign } from "../components/teacher/Assign";
import { DeleteAccount } from "../components/teacher/DeleteAccount";
import { Members } from "../components/teacher/Members";
import { MyPassages } from "../components/teacher/MyPassages";
import { PilotBaseline } from "../components/teacher/PilotBaseline";
import { SubmissionView } from "../components/teacher/SubmissionView";
import { TeacherAccount } from "../components/TeacherAccount";
import { Tabs } from "../components/Tabs";
import { HeatCell } from "../components/HeatCell";
import { ArrowLeft, CircleCheck, Download, Icon, RefreshCw } from "../components/icons";
import { GENRES, SKILLS, dayTime, genreName, skillName } from "../labels";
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
      {token ? <Classes token={token} onSignedOut={() => setSession(null)} /> : (
        <p className="small muted" style={{ margin: 0 }}>Người duyệt kho câu hỏi: <Link to="/duyet">vào trang duyệt</Link>.</p>
      )}
    </div>
  );
}

function Classes({ token, onSignedOut }: { token: string; onSignedOut: () => void }) {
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
        <ul className="class-rows">
          {list.data.map((c) => (
            <li key={c.id}>
              <span className="class-name"><h2>{c.name}</h2>{c.mine === false && <span className="small muted">Lớp của giáo viên khác</span>}</span>
              <span className="class-code"><span className="small muted">Mã lớp</span> <b>{c.code}</b></span>
              <span className="muted">{c.member_count} học sinh, {c.assignment_count} bài giao</span>
              <button className="btn primary" aria-label={`Mở lớp ${c.name}`} onClick={() => openClass(c.id)}>Mở lớp</button>
            </li>
          ))}
        </ul>
      )}
      <MyPassages token={token} />
      <div className="two-forms">
        <CreateClass token={token} onCreated={(id) => openClass(id)} />
        <ClaimClass token={token} onClaimed={(id) => openClass(id)} />
      </div>
      <p className="small muted" style={{ margin: 0 }}>Người duyệt kho câu hỏi: <Link to="/duyet">vào trang duyệt</Link>.</p>
      <DeleteAccount token={token} onDeleted={onSignedOut} />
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
      <div className="tip-line"><h2>Tạo lớp mới</h2><Tip about="tạo lớp">Lớp gắn với tài khoản của thầy cô. Học sinh vào lớp bằng mã lớp, không cần tài khoản.</Tip></div>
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
      <div className="tip-line"><h2>Nhận lớp bằng khoá cũ</h2><Tip about="khoá cũ">Dành cho lớp tạo trước đây bằng khoá giáo viên. Nhập khoá thì lớp, học sinh và bài làm chuyển về tài khoản này.</Tip></div>
      <p className="muted small" style={{ margin: 0 }}>Khoá chỉ dùng được một lần.</p>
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
  // Thẻ đang mở nằm trên URL: tải lại, gửi liên kết hay bấm Quay lại đều về đúng chỗ.
  const [params, setParams] = useSearchParams();
  const tab: Tab = TABS.find(([t]) => t === params.get("phan"))?.[0] ?? "bang-diem";
  const setTab = (t: Tab) => setParams((p) => { p.set("phan", t); return p; }, { replace: true });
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
  // Bài chưa kiểm của danh sách đang lọc, theo đúng thứ tự trên màn hình.
  const waiting = (book.data?.submissions ?? []).filter((s) => !s.reviewed && s.id !== openSubmission);
  const next = () => {
    const list = book.data?.submissions ?? [];
    const here = list.findIndex((s) => s.id === openSubmission);
    const after = waiting.find((s) => list.indexOf(s) > here) ?? waiting[0];
    setOpenSubmission(after?.id ?? null);
    book.reload();
  };

  return (
    <div className="stack">
      <div className="row">
        {back}
        <div>
          <h1 style={{ margin: 0 }}>{c.name}</h1>
          <span className="muted">Mã lớp <b className="code-inline">{c.code}</b>, {c.members.length} học sinh</span>
        </div>
        <span className="spacer" />
        <button className="btn sm" onClick={refresh}><Icon as={RefreshCw} />Làm mới</button>
      </div>
      {c.pilot && <PilotBaseline token={token} pilot={c.pilot} onSaved={cls.reload} />}
      <Tabs id="lop" label="Phần của lớp" tabs={TABS} value={tab} onChange={(t) => { setTab(t); setOpenSubmission(null); }}>
      {(tab === "bang-diem" || (tab === "bai-lam" && !openSubmission)) && (
        <div className="grade-tools">
          <AssignmentFilter assignments={c.assignments} value={assignment} onChange={setAssignment} />
          <CsvButton token={token} classId={c.id} assignment={assignment} disabled={!book.data?.submissions.length} />
        </div>
      )}
      {tab === "bang-diem" && book.data && (
        <AttentionCards attention={book.data.attention} filtered={assignment !== null} onFilter={setAssignment} />
      )}
      {tab === "bang-diem" && <GradebookView book={book.data} loading={book.loading && !book.data} error={book.error} />}
      {tab === "bang-diem" && <AgreementCard token={token} classId={c.id} refresh={book.data} />}
      {tab === "giao-bai" && <Assign token={token} cls={c} onAssigned={refresh} />}
      {tab === "bai-lam" && (openSubmission
        ? <SubmissionView token={token} classId={c.id} id={openSubmission} left={waiting.length} onNext={next} onBack={() => { setOpenSubmission(null); book.reload(); }} />
        : <Submissions book={book.data} onOpen={setOpenSubmission} />)}
      {tab === "hoc-sinh" && <Members token={token} cls={c} onChanged={refresh} />}
      </Tabs>
    </div>
  );
}

function GradebookView({ book, loading, error }: { book: Gradebook | null; loading: boolean; error: string | null }) {
  if (loading) return <Loading />;
  if (error) return <ErrorBox message={error} />;
  if (!book || book.members.length === 0) return <p className="muted">Chưa có bài làm nào.</p>;
  const cols = GENRES.flatMap((g) => SKILLS.map((s) => ({ g, s })));
  return (
    <section className="card" aria-labelledby="so-diem">
      <h2 id="so-diem">Sổ điểm</h2>
      <p className="small muted">Điểm trung bình theo mức câu hỏi trong từng thể loại: <span className="chip good">từ 80%</span> <span className="chip mid">60–79%</span> <span className="chip low">dưới 60%</span></p>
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
      <p className="small muted" style={{ marginBottom: 0 }}>NB: nhận biết, TH: thông hiểu, VD: vận dụng</p>
    </section>
  );
}

/** Tải bảng điểm. Tệp có biệt danh và điểm của học sinh nên nhắc giữ riêng. */
function CsvButton({ token, classId, assignment, disabled }: { token: string; classId: string; assignment: string | null; disabled: boolean }) {
  const [note, setNote] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const download = async () => {
    setBusy(true);
    setNote(null);
    try {
      const { blob, name } = await api.exportCsv(token, classId, assignment);
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = name;
      a.click();
      window.setTimeout(() => URL.revokeObjectURL(url), 10_000);
      setNote("Đã tải. Tệp có tên và điểm học sinh, thầy cô giữ riêng giúp.");
    } catch (e) {
      setNote((e as Error).message);
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="csv">
      <button type="button" className="btn" onClick={download} disabled={disabled || busy}><Icon as={Download} />{busy ? "Đang tạo tệp…" : "Tải bảng điểm (CSV)"}</button>
      {note && <span className="small" role="status">{note}</span>}
    </div>
  );
}

/** Số bài hiện mỗi lần, để lớp nộp vài trăm bài vẫn mở nhanh. */
const PAGE = 30;

function Submissions({ book, onOpen }: { book: Gradebook | null; onOpen: (id: string) => void }) {
  const [only, setOnly] = useState(true);
  const [shown, setShown] = useState(PAGE);
  if (!book || book.submissions.length === 0) return <p className="muted">Chưa có bài làm nào.</p>;
  const waiting = book.submissions.filter((s) => !s.reviewed);
  const list = only && waiting.length > 0 ? waiting : book.submissions;
  return (
    <section className="card" aria-label="Danh sách bài làm">
      {waiting.length === 0 ? <p className="small muted">Thầy cô đã kiểm hết các bài.</p> : (
        <div className="filters" role="group" aria-label="Lọc bài làm">
          <button type="button" aria-pressed={only} onClick={() => { setOnly(true); setShown(PAGE); }}>Chưa kiểm ({waiting.length})</button>
          <button type="button" aria-pressed={!only} onClick={() => { setOnly(false); setShown(PAGE); }}>Tất cả ({book.submissions.length})</button>
        </div>
      )}
      <ul className="assign-list">
        {list.slice(0, shown).map((s) => (
          <li key={s.id} className="submission-row">
            <span className="assign-main"><b>{s.nickname}</b><span className="small muted">{s.title} · nộp {dayTime(s.created_at)}</span></span>
            {s.reviewed && <span className="small reviewed"><Icon as={CircleCheck} />Đã kiểm</span>}
            <ScoreChip score={s.score} />
            <button className="btn sm" onClick={() => onOpen(s.id)} aria-label={`${s.reviewed ? "Xem lại" : "Kiểm"} bài ${s.title} của ${s.nickname}`}>{s.reviewed ? "Xem lại" : "Kiểm bài"}</button>
          </li>
        ))}
      </ul>
      {list.length > shown && <div><button type="button" className="btn" onClick={() => setShown(shown + PAGE)}>Xem thêm {Math.min(PAGE, list.length - shown)} bài</button></div>}
    </section>
  );
}
