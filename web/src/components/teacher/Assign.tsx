import { Tip } from "../Tip";
import { useState } from "react";
import { Link } from "react-router-dom";
import { api, type ClassAssignment, type TeacherClass } from "../../api";
import { fold } from "../../examBank";
import { dayTime, genreName } from "../../labels";
import { ErrorBox, Loading, useAsync } from "../common";

const SOURCES = { kho: "Bài đọc trong kho", de: "Đề thi thử", toi: "Văn bản của tôi" } as const;
type Source = keyof typeof SOURCES;

interface Item {
  id: string;
  title: string;
  grade: number | null;
  note: string;
}

/** Thẻ "Giao bài": bài đã giao (kèm "Duyệt xong") và ba nguồn để giao tiếp: kho bài đọc, đề thi thử, văn bản riêng. */
export function Assign({ token, cls, onAssigned }: { token: string; cls: TeacherClass; onAssigned: () => void }) {
  const [source, setSource] = useState<Source>("kho");
  const [due, setDue] = useState("");
  const [msg, setMsg] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const items = useAsync<Item[]>(async () => {
    if (source === "de") return (await api.exams()).map((e) => ({ id: e.id, title: e.ten, grade: e.khoi ?? null, note: `${e.khoi ? `Lớp ${e.khoi} · ` : ""}${e.mau.thoi_gian_phut} phút · ${e.mau.so_cau} câu` }));
    if (source === "toi") return (await api.myPassages(token)).filter((p) => p.approved > 0).map((p) => ({ id: p.id, title: p.title, grade: p.grade, note: `${genreName[p.genre]} · Lớp ${p.grade} · ${p.approved} câu đã duyệt` }));
    return (await api.passages()).map((p) => ({ id: p.id, title: p.title, grade: p.grade, note: [genreName[p.genre], `Lớp ${p.grade}`, `mức ${p.level}`, p.author].filter(Boolean).join(" · ") }));
  }, [source, token]);
  const [find, setFind] = useState("");
  const [grade, setGrade] = useState("");
  const all = items.data ?? [];
  const words = fold(find).split(" ").filter(Boolean);
  const list = all.filter((it) => (!grade || it.grade === Number(grade)) && words.every((w) => fold(`${it.title} ${it.note}`).includes(w)));
  const assigned = new Set(cls.assignments.map((a) => a.exam_id ?? a.passage_id));

  const assign = async (it: Item) => {
    setErr(null);
    setMsg(null);
    setBusy(it.id);
    try {
      const dueAt = due ? new Date(due).toISOString() : null;
      await (source === "de" ? api.assignExam(token, cls.id, it.id, dueAt) : api.assign(token, cls.id, it.id, dueAt));
      setMsg(`${assigned.has(it.id) ? "Đã đổi hạn" : "Đã giao"} “${it.title}”.`);
      onAssigned();
    } catch (e) {
      setErr((e as Error).message);
    } finally {
      setBusy(null);
    }
  };

  return (
    <div className="stack">
      {cls.assignments.length > 0 && (
        <section className="card" aria-labelledby="da-giao">
          <h2 id="da-giao">Đã giao</h2>
          <ul className="assign-list">
            {cls.assignments.map((a) => <Assigned key={a.id} token={token} cls={cls} a={a} onChanged={onAssigned} />)}
          </ul>
        </section>
      )}
      <section className="card stack" aria-labelledby="giao-bai-moi">
        <h2 id="giao-bai-moi">Giao bài mới</h2>
        <div className="filters" role="group" aria-label="Chọn nguồn bài">
          {(Object.keys(SOURCES) as Source[]).map((k) => (
            <button key={k} type="button" aria-pressed={source === k} onClick={() => { setSource(k); setMsg(null); setErr(null); }}>{SOURCES[k]}</button>
          ))}
        </div>
        <div className="field due-field">
          <label htmlFor="due">Hạn nộp (không bắt buộc)</label>
          <input id="due" type="datetime-local" value={due} onChange={(e) => setDue(e.target.value)} />
        </div>
        {source === "de" && <p className="small muted tip-line">Chỉ lần nộp đầu được ghi vào bảng điểm.<Tip about="giao đề thi thử">Đề có đồng hồ. Trong lúc làm, học sinh không xem được gợi ý.</Tip></p>}
        {msg && <div className="notice small" role="status">{msg}</div>}
        {err && <ErrorBox message={err} />}
        {items.error && <ErrorBox message={items.error} onRetry={items.reload} />}
        {items.loading ? <Loading /> : (items.data ?? []).length === 0 && !items.error ? (
          source === "toi" ? <p className="muted">Chưa có văn bản riêng nào đã duyệt câu hỏi. <Link to="/giao-vien/nhap">Nhập văn bản</Link></p> : <p className="muted">Chưa có bài nào để giao.</p>
        ) : (
          <>
          {all.length > 6 && (
            <div className="list-tools">
              <div className="field">
                <label htmlFor="tim-bai">Tìm bài</label>
                <input id="tim-bai" type="search" value={find} onChange={(e) => setFind(e.target.value)} placeholder="Tên bài, tác giả, thể loại…" autoComplete="off" />
              </div>
              <div className="field">
                <label htmlFor="loc-lop">Lớp</label>
                <select id="loc-lop" value={grade} onChange={(e) => setGrade(e.target.value)}>
                  <option value="">Mọi lớp</option>
                  {[6, 7, 8, 9].map((g) => <option key={g} value={g}>Lớp {g}</option>)}
                </select>
              </div>
            </div>
          )}
          <p className="sr-only" role="status">{find || grade ? `${list.length} bài phù hợp` : ""}</p>
          {list.length === 0 && <p className="muted">Không có bài nào phù hợp. <button type="button" className="btn sm ghost" onClick={() => { setFind(""); setGrade(""); }}>Bỏ lọc</button></p>}
          <ul className="assign-list">
            {list.map((it) => (
              <li key={it.id}>
                <span className="assign-main"><b>{it.title}</b><span className="small muted">{it.note}</span></span>
                <button className="btn sm" disabled={busy !== null} onClick={() => assign(it)} aria-label={`${assigned.has(it.id) ? "Đổi hạn" : "Giao"} bài ${it.title}`}>
                  {busy === it.id ? "Đang lưu…" : assigned.has(it.id) ? "Đổi hạn" : "Giao"}
                </button>
              </li>
            ))}
          </ul>
          </>
        )}
      </section>
    </div>
  );
}

/** Một bài đã giao. "Duyệt xong" chốt mốc để tính phút chấm (từ bài nộp đầu tiên). */
function Assigned({ token, cls, a, onChanged }: { token: string; cls: TeacherClass; a: ClassAssignment; onChanged: () => void }) {
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);
  const done = async () => {
    setBusy(true);
    setErr(null);
    try {
      await api.assignmentDone(token, cls.id, a.id);
      onChanged();
    } catch (e) {
      setErr((e as Error).message);
    } finally {
      setBusy(false);
    }
  };
  return (
    <li>
      <span className="assign-main">
        <b>{a.title}</b>
        <span className="small muted">
          {a.exam_id ? "Đề thi thử" : genreName[a.genre]} · {a.due_at ? `hạn ${dayTime(a.due_at)}` : "không đặt hạn"}
          {a.reviewed_at && <> · duyệt xong sau {minutesText(a.review_minutes ?? 0)}</>}
        </span>
        {cls.pilot && a.reviewed_at && <TimeAdjust token={token} classId={cls.id} id={a.id} />}
        {err && <span className="small bad-text" role="alert">{err}</span>}
      </span>
      <span className="assign-count">Đã nộp <b>{a.submitted}/{cls.members.length}</b></span>
      {a.submitted > 0 && !a.reviewed_at && <button className="btn sm" onClick={done} disabled={busy} aria-label={`Duyệt xong bài ${a.title}`}>{busy ? "Đang lưu…" : "Duyệt xong"}</button>}
    </li>
  );
}

/** "45 phút", "3 giờ 20 phút", "2 ngày". */
export function minutesText(m: number): string {
  if (m < 60) return `${m} phút`;
  if (m < 48 * 60) return `${Math.floor(m / 60)} giờ${m % 60 ? ` ${m % 60} phút` : ""}`;
  return `${Math.round(m / (24 * 60))} ngày`;
}

/** Lớp thử nghiệm: trừ thời gian chờ và cộng phần chấm ngoài ứng dụng để số phút chấm đúng thực tế. */
function TimeAdjust({ token, classId, id }: { token: string; classId: string; id: string }) {
  const [wait, setWait] = useState("0");
  const [outside, setOutside] = useState("0");
  const [msg, setMsg] = useState<string | null>(null);
  return (
    <details className="time-adjust">
      <summary>Chỉnh số phút chấm</summary>
      <form
        className="consent-form"
        onSubmit={async (e) => {
          e.preventDefault();
          try {
            await api.timeAdjust(token, classId, id, { wait_min: Number(wait), outside_min: Number(outside) });
            setMsg("Đã lưu.");
          } catch (err) {
            setMsg((err as Error).message);
          }
        }}
      >
        <div className="field"><label htmlFor={`w-${id}`}>Phút nghỉ, làm việc khác</label><input id={`w-${id}`} type="number" inputMode="numeric" min={0} value={wait} onChange={(e) => setWait(e.target.value)} required /></div>
        <div className="field"><label htmlFor={`o-${id}`}>Phút chấm trên giấy</label><input id={`o-${id}`} type="number" inputMode="numeric" min={0} value={outside} onChange={(e) => setOutside(e.target.value)} required /></div>
        <button className="btn">Lưu</button>
        {msg && <span className="small" role="status">{msg}</span>}
      </form>
    </details>
  );
}
