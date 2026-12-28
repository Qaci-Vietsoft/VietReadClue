import { useEffect, useState } from "react";
import { Link, useNavigate, useParams } from "react-router-dom";
import { api, ApiError, type PilotExam, type StudentAssignment } from "../api";
import { useFieldErrors } from "../components/forms";
import { ErrorBox, Loading, useAsync } from "../components/common";
import { memberCard, type MemberCard } from "../store";
import { formatPoints } from "../exam";
import { day, dayTime, genreName, pct } from "../labels";
import { useServerStatus } from "../serverStatus";
import { Icon, LogOut } from "../components/icons";

const LEFT = "Em không còn trong lớp này. Tiến độ tự luyện trên máy vẫn còn. Muốn vào lại, em xin thầy cô mã lớp.";

/** Trang lớp của học sinh. `/vao-lop/:code` mở thẳng ô vào lớp với mã đã điền. */
export function ClassPage() {
  const { code } = useParams();
  const navigate = useNavigate();
  const [card, setCard] = useState<MemberCard | null>(memberCard.get());
  const [note, setNote] = useState<string | null>(null);
  const { demo } = useServerStatus();
  const leave = (why: string | null) => { memberCard.set(null); setCard(null); setNote(why); };
  if (demo && !card) return <DemoNotice />;
  if (card && code) {
    return (
      <div className="stack">
        <h1 style={{ margin: 0 }}>Em đang ở lớp {card.className}</h1>
        <p>Mỗi máy ở một lớp. Muốn vào lớp mới bằng liên kết này, em rời lớp cũ trên máy trước.</p>
        <div className="row">
          <Link className="btn primary" to="/lop">Ở lại lớp cũ</Link>
          <button className="btn" onClick={() => leave(null)}>Rời lớp cũ, vào lớp mới</button>
        </div>
      </div>
    );
  }
  if (card) return <MyClass card={card} onLeave={leave} />;
  return <Join code={code} note={note} onJoined={(c) => { memberCard.set(c); setCard(c); if (code) navigate("/lop", { replace: true }); }} />;
}

/// Bản trình diễn (dữ liệu giả lập): không vào lớp được, máy chủ cũng từ chối (T28).
function DemoNotice() {
  return (
    <div className="card stack" style={{ maxWidth: 520 }}>
      <h1>Vào lớp</h1>
      <p role="note">
        <b>Đây là bản trình diễn với dữ liệu giả lập</b>, nên không vào lớp được bằng mã hay liên kết. Em vẫn tự luyện đọc bình
        thường ở mục <Link to="/thu-vien">Luyện đọc</Link>.
      </p>
    </div>
  );
}

/// Vào lớp: chỉ cần mã lớp và biệt danh. Phụ huynh phải xác nhận đồng ý vì bài làm sẽ lưu trên máy chủ.
function Join({ code: linkCode, note, onJoined }: { code?: string; note: string | null; onJoined: (c: MemberCard) => void }) {
  const [code, setCode] = useState((linkCode ?? "").toUpperCase());
  // Mở bằng liên kết: hỏi tên lớp để em biết mình vào đúng chỗ.
  const [className, setClassName] = useState<string | null>(null);
  const [nickname, setNickname] = useState("");
  const [consent, setConsent] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!linkCode) return;
    let alive = true;
    api.lookupClass(linkCode).then((c) => alive && setClassName(c.name)).catch((e: Error) => alive && setError(e.message));
    return () => { alive = false; };
  }, [linkCode]);

  const fields = useFieldErrors({
    code: code.trim().length < 6 && "Mã lớp gồm 6 ký tự, em hỏi thầy cô nhé.",
    nick: !nickname.trim() && "Em ghi biệt danh để thầy cô nhận ra.",
    consent: !consent && "Cần bố mẹ đồng ý và đánh dấu ô này.",
  });
  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!fields.check()) return;
    setBusy(true);
    setError(null);
    try {
      const r = await api.join(code, nickname, consent);
      onJoined({ token: r.member_token, className: r.class_name, nickname: r.nickname });
    } catch (err) {
      setError((err as Error).message);
    } finally {
      setBusy(false);
    }
  };

  return (
    <form className="card stack" style={{ maxWidth: 520 }} onSubmit={submit} noValidate>
      <h1>{className ? `Vào lớp ${className}` : "Vào lớp"}</h1>
      {note && <p className="notice" role="status">{note}</p>}
      <p className="muted">Giáo viên sẽ cho em mã lớp gồm 6 ký tự. Không cần email hay số điện thoại.</p>
      <div className="field">
        <label htmlFor="code">Mã lớp</label>
        <input id="code" type="text" value={code} onChange={(e) => setCode(e.target.value.toUpperCase())} maxLength={6} autoComplete="off" placeholder="VD: K7M2QP…" spellCheck={false} {...fields.aria("code")} />
        {fields.message("code")}
      </div>
      <div className="field">
        <label htmlFor="nick">Biệt danh trong lớp</label>
        <input id="nick" type="text" value={nickname} onChange={(e) => setNickname(e.target.value)} maxLength={30} placeholder="VD: Minh Anh 9A…" autoComplete="off" spellCheck={false} {...fields.aria("nick", "nick-note")} />
        {fields.message("nick")}
        <span id="nick-note" className="small muted">Dùng tên gọi để thầy cô nhận ra em. Không ghi số điện thoại, ngày sinh hay địa chỉ.</span>
      </div>
      <label className="row small" style={{ alignItems: "flex-start", gap: "0.5rem", flexWrap: "nowrap" }}>
        <input id="consent" type="checkbox" checked={consent} {...fields.aria("consent")} onChange={(e) => setConsent(e.target.checked)} style={{ marginTop: "0.3rem" }} />
        <span>
          <b>Phụ huynh xác nhận:</b> tôi đồng ý để con tôi dùng ReadClue trong lớp này. Bài làm và biệt danh của con được lưu trên máy
          chủ để giáo viên chấm và theo dõi, không dùng cho mục đích khác. <Link to="/chinh-sach">Đọc chính sách quyền riêng tư</Link>
        </span>
      </label>
      {fields.message("consent")}
      {error && <ErrorBox message={error} />}
      <button className="btn primary" disabled={busy}>{busy ? "Đang vào lớp…" : "Vào lớp"}</button>
      <p className="small muted" style={{ margin: 0 }}>Thầy cô muốn tạo lớp? <Link to="/giao-vien">Vào trang giáo viên</Link></p>
    </form>
  );
}

function MyClass({ card, onLeave }: { card: MemberCard; onLeave: (why: string | null) => void }) {
  const { data, error, loading, reload } = useAsync(
    () => api.me(card.token).catch((e) => {
      if (e instanceof ApiError && e.status === 401) onLeave(LEFT);
      throw e;
    }),
    [card.token],
  );
  // Nhớ em có ở lớp thử nghiệm không, để màn luyện biết có cần báo một lần tự luyện.
  useEffect(() => {
    if (data) memberCard.set({ ...card, pilot: !!data.pilot });
  }, [data, card]);
  if (loading) return <Loading />;
  if (error) {
    return (
      <div className="stack">
        <ErrorBox message={error} onRetry={reload} />
        <button className="btn" onClick={() => onLeave(null)}>Rời lớp trên máy này</button>
      </div>
    );
  }
  if (!data) return null;
  const p = data.pilot;
  return (
    <div className="stack">
      <div className="row">
        <div>
          <h1 style={{ margin: 0 }}>{data.class_name}</h1>
          <span className="muted">Em là <b>{data.nickname}</b></span>
        </div>
        <span className="spacer" />
        <button className="btn sm ghost" onClick={() => confirm("Rời lớp trên máy này? Em cần mã lớp và biệt danh khác để vào lại.") && onLeave(null)}><Icon as={LogOut} />Rời lớp trên máy này</button>
      </div>
      {data.cho_xac_nhan && (
        <p className="notice warn" role="note">
          Đang chờ thầy cô xác nhận phiếu của bố mẹ. Em vẫn làm bài và xem điểm được, nhưng bài chưa được lưu vào lớp.
          {data.han_xac_nhan && ` Em nhắc bố mẹ gửi phiếu trước ngày ${day(data.han_xac_nhan)} nhé.`}
        </p>
      )}
      {(p?.de_truoc || p?.de_sau) && (
        <section className="card" aria-labelledby="de-cua-lop">
          <h2 id="de-cua-lop">Hai đề của lớp</h2>
          <ul className="assign-list">
            {[p.de_truoc, p.de_sau].map((e, i) => e && <PilotRow key={e.assignment.id} exam={e} name={i === 0 ? "Đề đầu" : "Đề cuối"} />)}
          </ul>
        </section>
      )}
      {p?.nhom === "tu_chon" ? (
        <section className="card stack" aria-labelledby="tu-chon">
          <h2 id="tu-chon">Em tự chọn bài để luyện</h2>
          <p>Mỗi ngày ReadClue gợi ý một bài vừa sức và vài câu cần ôn. Em làm lúc nào cũng được.</p>
          <div><Link className="btn primary" to="/">Xem việc hôm nay</Link></div>
        </section>
      ) : (
        <section className="card" aria-labelledby="bai-duoc-giao">
          <h2 id="bai-duoc-giao">Bài được giao</h2>
          {data.assignments.length === 0 ? <p className="muted">Thầy cô chưa giao bài nào.</p> : (
            <ul className="assign-list">
              {data.assignments.map((a) => (
                <li key={a.id}>
                  <AssignmentText a={a} />
                  <AssignmentLink a={a} primary={a.id === firstOpen(data.assignments)?.id} />
                </li>
              ))}
            </ul>
          )}
        </section>
      )}
    </div>
  );
}

/** Bài nên làm trước: chưa làm và hạn gần nhất. Chỉ bài này có nút chính. */
export function firstOpen(list: StudentAssignment[]): StudentAssignment | undefined {
  return list.filter((a) => a.best_score === null).sort((a, b) => (a.due_at ?? "9").localeCompare(b.due_at ?? "9"))[0];
}

function AssignmentText({ a }: { a: StudentAssignment }) {
  const done = a.best_score !== null;
  const late = !done && !!a.due_at && new Date(a.due_at) < new Date();
  return (
    <span className="assign-main">
      <b>{a.title}</b>
      <span className="small muted">
        {a.exam_id ? "Đề thi thử, có đồng hồ" : genreName[a.genre]}
        {a.due_at && !done && <> · {late ? "quá hạn từ" : "hạn"} {dayTime(a.due_at)}</>}
      </span>
      {done && <span className="small"><b>{a.exam_id && a.thang ? `${formatPoints(a.best_score! * a.thang)}/${formatPoints(a.thang)} điểm` : `Đạt ${pct(a.best_score!)}`}</b></span>}
    </span>
  );
}

function AssignmentLink({ a, primary }: { a: StudentAssignment; primary: boolean }) {
  const to = a.exam_id ? `/de-thi/${a.exam_id}?bai-giao=${a.id}` : `/luyen/${a.passage_id}?bai-giao=${a.id}`;
  return <Link className={`btn sm${primary ? " primary" : ""}`} to={to} aria-label={`${a.best_score !== null ? "Làm lại" : "Làm"} bài ${a.title}`}>{a.best_score !== null ? "Làm lại" : "Làm bài"}</Link>;
}

function PilotRow({ exam: e, name }: { exam: PilotExam; name: string }) {
  const done = e.assignment.best_score !== null;
  return (
    <li>
      <span className="assign-main"><b>{name}</b><span className="small muted">{done ? "Em đã nộp" : e.dang_mo ? "Làm một lần, có đồng hồ" : `Mở từ ngày ${day(`${e.mo_ngay}T00:00:00`)}`}</span></span>
      {!done && e.dang_mo && <AssignmentLink a={e.assignment} primary />}
    </li>
  );
}
