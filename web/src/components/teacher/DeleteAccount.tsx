import { useState } from "react";
import { api, type Footprint } from "../../api";
import { ErrorBox } from "../common";

/** Xoá tài khoản giáo viên: xem trước số lớp và học sinh sẽ mất, gõ lại chữ XOÁ rồi mới xoá. */
export function DeleteAccount({ token, onDeleted }: { token: string; onDeleted: () => void }) {
  const [seen, setSeen] = useState<Footprint | null>(null);
  const [typed, setTyped] = useState("");
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  const run = async (work: () => Promise<void>) => {
    setBusy(true);
    setErr(null);
    try {
      await work();
    } catch (e) {
      setErr((e as Error).message);
      setSeen(null);
      setTyped("");
    } finally {
      setBusy(false);
    }
  };

  return (
    <details className="card settings">
      <summary>Xoá tài khoản giáo viên</summary>
      <div className="stack pilot-form">
        {!seen ? (
          <>
            <p>Xoá tài khoản thì mọi lớp, học sinh, bài làm và văn bản riêng của thầy cô cũng bị xoá vĩnh viễn.</p>
            <div><button type="button" className="btn danger" disabled={busy} onClick={() => run(async () => setSeen(await api.accountFootprint(token)))}>Xem sẽ xoá những gì</button></div>
          </>
        ) : (
          <form className="stack" onSubmit={(e) => { e.preventDefault(); void run(async () => { await api.deleteAccount(token, seen); onDeleted(); }); }}>
            <p>Sẽ xoá <b>{seen.so_lop} lớp</b> và <b>{seen.so_hoc_sinh} học sinh</b> cùng mọi bài làm. Không khôi phục được. Thầy cô nên tải CSV bảng điểm trước.</p>
            <div className="field due-field">
              <label htmlFor="xac-nhan-xoa">Gõ XOÁ để xác nhận</label>
              <input id="xac-nhan-xoa" type="text" value={typed} onChange={(e) => setTyped(e.target.value)} autoComplete="off" />
            </div>
            <div className="row">
              <button className="btn danger" disabled={busy || !["XOÁ", "XÓA", "XOA"].includes(typed.trim().normalize("NFC").toUpperCase())}>{busy ? "Đang xoá…" : "Xoá tài khoản và mọi dữ liệu"}</button>
              <button type="button" className="btn ghost" onClick={() => { setSeen(null); setTyped(""); }}>Thôi</button>
            </div>
          </form>
        )}
        {err && <ErrorBox message={err} />}
      </div>
    </details>
  );
}
