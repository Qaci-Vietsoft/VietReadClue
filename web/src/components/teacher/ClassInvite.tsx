import { useEffect, useState } from "react";
import { api } from "../../api";
import { ErrorBox } from "../common";
import { CopyButton } from "../CopyButton";
import { useServerStatus } from "../../serverStatus";

export const joinLink = (code: string, origin = window.location.origin) => `${origin}/vao-lop/${encodeURIComponent(code)}`;

/** Mời học sinh vào lớp: mã, liên kết để dán vào nhóm lớp và mã QR để chiếu. QR vẽ ngay trên trình duyệt. */
export function ClassInvite({ token, classId, code, onChanged }: { token: string; classId: string; code: string; onChanged: () => void }) {
  const [qr, setQr] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const { demo } = useServerStatus();
  const link = joinLink(code);

  useEffect(() => {
    let alive = true;
    // Nền trắng, chữ đen cả ở giao diện tối để máy ảnh đọc được.
    import("qrcode")
      .then((m) => m.toString(link, { type: "svg", margin: 2, errorCorrectionLevel: "M" }))
      .then((svg) => alive && setQr(`data:image/svg+xml;utf8,${encodeURIComponent(svg)}`))
      .catch(() => alive && setQr(null));
    return () => { alive = false; };
  }, [link]);

  const rotate = async () => {
    if (!window.confirm("Đổi mã lớp? Mã, liên kết và QR cũ hết hiệu lực ngay. Học sinh đã vào lớp không bị ảnh hưởng.")) return;
    setBusy(true);
    setError(null);
    try {
      await api.rotateCode(token, classId);
      onChanged();
    } catch (e) {
      setError((e as Error).message);
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="card invite-class" aria-labelledby="moi-hoc-sinh">
      {qr && <img className="invite-qr" src={qr} alt={`Mã QR vào lớp, mã ${code}`} width={148} height={148} />}
      <div className="stack">
        <h2 id="moi-hoc-sinh">Mời học sinh vào lớp</h2>
        <p>Học sinh quét QR, mở liên kết, hoặc gõ mã <b className="code-inline">{code}</b> ở mục Lớp của em. Không cần tài khoản.</p>
        <p className="keybox">{link}</p>
        {demo && <p className="small muted">Bản trình diễn không nhận học sinh mới.</p>}
        {error && <ErrorBox message={error} />}
        <div className="row">
          <CopyButton text={link} label="Chép liên kết" />
          <button type="button" className="btn ghost" onClick={rotate} disabled={busy}>{busy ? "Đang đổi…" : "Đổi mã lớp"}</button>
        </div>
      </div>
    </section>
  );
}
