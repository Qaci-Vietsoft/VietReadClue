import { useState } from "react";
import { Link } from "react-router-dom";
import { api } from "../api";
import { ErrorBox, useAsync } from "../components/common";
import { POLICY } from "../policyText";

/** Trang chính sách quyền riêng tư (T14): nội dung, phiên bản đang có hiệu lực, mẫu phiếu và yêu cầu xoá. */
export function Policy() {
  const { data, error } = useAsync(() => api.policy(), []);
  return (
    <div className="stack policy">
      <div>
        <h1>Chính sách quyền riêng tư</h1>
        {data?.version && <p className="muted">Phiên bản {data.version}{data.approved_on && `, có hiệu lực từ ${new Date(data.approved_on).toLocaleDateString("vi-VN")}`}</p>}
        {data && !data.version && <p className="notice warn">Bản nháp, chưa có hiệu lực. Trong lúc chờ duyệt, ReadClue không lưu bài làm của học sinh trong lớp.</p>}
        {error && <p className="muted">Chưa hỏi được máy chủ phiên bản đang có hiệu lực.</p>}
      </div>
      {POLICY.map((s) => (
        <section key={s.id} aria-labelledby={s.id}>
          <h2 id={s.id}>{s.title}</h2>
          {s.paras.map((p) => <p key={p}>{p}</p>)}
          {s.items && <ul>{s.items.map((x) => <li key={x}>{x}</li>)}</ul>}
        </section>
      ))}
      <p><a className="btn" href="/phieu-dong-y.html" target="_blank" rel="noopener">Mẫu phiếu đồng ý để in<span className="sr-only"> (mở tab mới)</span></a></p>
      <DeletionForm />
    </div>
  );
}

function DeletionForm() {
  const [code, setCode] = useState("");
  const [nickname, setNickname] = useState("");
  const [busy, setBusy] = useState(false);
  const [sent, setSent] = useState(false);
  const [err, setErr] = useState<string | null>(null);
  return (
    <form
      className="card stack"
      aria-labelledby="xoa-du-lieu"
      onSubmit={async (e) => {
        e.preventDefault();
        setBusy(true);
        setErr(null);
        try {
          await api.requestDeletion(code.trim(), nickname.trim());
          setSent(true);
        } catch (x) {
          setErr((x as Error).message);
        } finally {
          setBusy(false);
        }
      }}
    >
      <div>
        <h2 id="xoa-du-lieu">Yêu cầu xoá dữ liệu của con</h2>
        <p className="muted">Mã lớp gồm 6 ký tự, biệt danh là tên con dùng khi vào lớp. Hỏi con hoặc thầy cô nếu không nhớ.</p>
      </div>
      {sent ? (
        <div className="notice" role="status">Đã gửi. Nếu biệt danh này có trong lớp, thầy cô sẽ liên hệ gia đình để xác nhận trước khi xoá.</div>
      ) : (
        <>
          <div className="consent-form">
            <div className="field"><label htmlFor="xoa-ma">Mã lớp</label><input id="xoa-ma" type="text" value={code} onChange={(e) => setCode(e.target.value.toUpperCase())} maxLength={6} autoComplete="off" spellCheck={false} required /></div>
            <div className="field"><label htmlFor="xoa-ten">Biệt danh của con</label><input id="xoa-ten" type="text" value={nickname} onChange={(e) => setNickname(e.target.value)} maxLength={30} autoComplete="off" required /></div>
          </div>
          {err && <ErrorBox message={err} />}
          <div><button className="btn" disabled={busy || code.trim().length < 6 || !nickname.trim()}>{busy ? "Đang gửi…" : "Gửi yêu cầu"}</button></div>
        </>
      )}
      <p className="small muted">Con không vào lớp nào? Dữ liệu chỉ nằm trên máy của con: vào <Link to="/tien-do">Tiến độ</Link>, mở phần Cài đặt rồi bấm Xoá tiến độ.</p>
    </form>
  );
}
