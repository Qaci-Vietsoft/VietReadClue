import { useState } from "react";
import { Link } from "react-router-dom";
import { api } from "../api";
import { ErrorBox, GenreChip, LevelChip, Loading, ScoreChip, useAsync } from "../components/common";
import { memberCard, type MemberCard } from "../store";
import { useServerStatus } from "../serverStatus";
import { Icon, LogOut } from "../components/icons";

export function ClassPage() {
  const [card, setCard] = useState<MemberCard | null>(memberCard.get());
  const { demo } = useServerStatus();
  if (demo && !card) return <DemoNotice />;
  return card ? <MyClass card={card} onLeave={() => { memberCard.set(null); setCard(null); }} /> : <Join onJoined={(c) => { memberCard.set(c); setCard(c); }} />;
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
function Join({ onJoined }: { onJoined: (c: MemberCard) => void }) {
  const [code, setCode] = useState("");
  const [nickname, setNickname] = useState("");
  const [consent, setConsent] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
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
    <form className="card stack" style={{ maxWidth: 520 }} onSubmit={submit}>
      <h1>Vào lớp</h1>
      <p className="muted">Giáo viên sẽ cho em mã lớp gồm 6 ký tự. Không cần email hay số điện thoại.</p>
      <div className="field">
        <label htmlFor="code">Mã lớp</label>
        <input id="code" type="text" value={code} onChange={(e) => setCode(e.target.value.toUpperCase())} maxLength={6} autoComplete="off" placeholder="VD: K7M2QP" required />
      </div>
      <div className="field">
        <label htmlFor="nick">Biệt danh trong lớp</label>
        <input id="nick" type="text" value={nickname} onChange={(e) => setNickname(e.target.value)} maxLength={30} placeholder="VD: Minh Anh 9A" required />
        <span className="small muted">Dùng tên gọi để thầy cô nhận ra em. Không ghi số điện thoại, ngày sinh hay địa chỉ.</span>
      </div>
      <label className="row small" style={{ alignItems: "flex-start", gap: "0.5rem", flexWrap: "nowrap" }}>
        <input type="checkbox" checked={consent} onChange={(e) => setConsent(e.target.checked)} style={{ marginTop: "0.3rem" }} />
        <span>
          <b>Phụ huynh xác nhận:</b> tôi đồng ý để con tôi dùng ReadClue trong lớp này. Bài làm và biệt danh của con được lưu trên máy
          chủ để giáo viên chấm và theo dõi, không dùng cho mục đích khác.
        </span>
      </label>
      {error && <ErrorBox message={error} />}
      <button className="btn primary" disabled={busy || !consent || code.length < 6 || !nickname.trim()}>{busy ? "Đang vào lớp…" : "Vào lớp"}</button>
      <p className="small muted" style={{ margin: 0 }}>Thầy cô muốn tạo lớp? <Link to="/giao-vien">Vào trang giáo viên</Link></p>
    </form>
  );
}

function MyClass({ card, onLeave }: { card: MemberCard; onLeave: () => void }) {
  const { data, error, loading, reload } = useAsync(() => api.me(card.token), [card.token]);
  if (loading) return <Loading />;
  if (error) {
    return (
      <div className="stack">
        <ErrorBox message={error} onRetry={reload} />
        <button className="btn" onClick={onLeave}>Rời lớp trên máy này</button>
      </div>
    );
  }
  if (!data) return null;
  return (
    <div className="stack">
      <div className="row">
        <div>
          <h1 style={{ margin: 0 }}>{data.class_name}</h1>
          <span className="muted">Em là <b>{data.nickname}</b></span>
        </div>
        <span className="spacer" />
        <button className="btn sm ghost" onClick={() => confirm("Rời lớp trên máy này? Em cần mã lớp và biệt danh khác để vào lại.") && onLeave()}><Icon as={LogOut} />Rời lớp trên máy này</button>
      </div>
      <h2>Bài được giao</h2>
      {data.assignments.length === 0 && <p className="muted">Thầy cô chưa giao bài nào.</p>}
      <div className="grid">
        {data.assignments.map((a) => (
          <div key={a.id} className="card stack" style={{ gap: "0.5rem" }}>
            <div className="row" style={{ gap: "0.4rem" }}>
              <GenreChip genre={a.genre} />
              <LevelChip level={a.level} />
              {a.best_score !== null ? <ScoreChip score={a.best_score} /> : <span className="chip warn">Chưa làm</span>}
            </div>
            <h3 style={{ margin: 0 }}>{a.title}</h3>
            {a.due_at && <span className="small muted">Hạn: {new Date(a.due_at).toLocaleString("vi-VN")}</span>}
            <Link className="btn sm primary" to={`/luyen/${a.passage_id}?bai-giao=${a.id}`}>{a.best_score !== null ? "Làm lại" : "Làm bài"}</Link>
          </div>
        ))}
      </div>
    </div>
  );
}
