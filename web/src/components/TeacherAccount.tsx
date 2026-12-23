import { useEffect, useState } from "react";
import { api, ApiError, type TeacherAccount as Account } from "../api";
import { finishRedirectSignIn, firebaseEnabled, firebaseMessage, firebaseSignOut, prepareFirebase, signInWithGoogle, type FirebaseOutcome } from "../firebase";
import { teacherSession } from "../store";
import { ErrorBox } from "./common";

/**
 * Khối đăng nhập giáo viên bằng Google (T27-1): nút “Đăng nhập bằng Google”, hoặc tên giáo viên
 * khi đã đăng nhập. Mã phiên lưu trên máy nên tải lại trang vẫn còn đăng nhập. Máy chủ chưa bật
 * đăng nhập thì không hiện gì, trang Giáo viên vẫn dùng khoá lớp như cũ.
 */
export function TeacherAccount() {
  const [mode, setMode] = useState<"google" | "dev" | null>(null);
  const [account, setAccount] = useState<Account | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [devName, setDevName] = useState("");

  useEffect(() => {
    let alive = true;
    api.health().then((h) => {
      if (!alive) return;
      setMode(h.auth ?? null);
      // Nạp SDK sẵn để cú bấm mở được cửa sổ Google ngay.
      if (h.auth === "google" && firebaseEnabled) {
        prepareFirebase().catch(() => undefined);
        finishRedirectSignIn().then((o) => o && finish(o)).catch((e) => alive && setError(firebaseMessage(e)));
      }
    }).catch(() => undefined);
    const token = teacherSession.get();
    if (token) {
      api.authMe(token).then((a) => alive && setAccount(a)).catch((e) => {
        if (e instanceof ApiError && e.status === 401) teacherSession.set(null);
      });
    }
    return () => { alive = false; };
  }, []);

  async function exchange(cred: { id_token: string } | { subject: string }) {
    const out = await api.login(cred);
    teacherSession.set(out.token);
    setAccount(out.teacher);
  }

  async function finish(o: FirebaseOutcome) {
    if (o.kind === "unverified") {
      setError(`Email ${o.email} chưa được xác minh với Google.`);
      return;
    }
    try {
      setBusy(true);
      await exchange({ id_token: o.idToken });
    } catch (e) {
      setError((e as Error).message);
    } finally {
      setBusy(false);
    }
  }

  function google() {
    setError(null);
    // Không `await` trước khi gọi Firebase: trình duyệt chỉ mở cửa sổ khi còn trong cú bấm.
    signInWithGoogle().then((o) => o && finish(o)).catch((e) => setError(firebaseMessage(e)));
  }

  async function logout() {
    const token = teacherSession.get();
    teacherSession.set(null);
    setAccount(null);
    if (token) await api.logout(token).catch(() => undefined);
    await firebaseSignOut().catch(() => undefined);
  }

  if (account) {
    return (
      <div className="card row">
        <span>Đã đăng nhập: <b>{account.display_name ?? account.email}</b>{account.email.includes("@") && <span className="muted small"> {account.email}</span>}</span>
        <span className="spacer" />
        <button className="btn sm ghost" onClick={logout}>Đăng xuất</button>
      </div>
    );
  }
  if (mode === null) return null;

  return (
    <div className="card stack">
      <div className="row">
        <span className="muted">Giáo viên có tài khoản Google: đăng nhập để quản lý lớp.</span>
        <span className="spacer" />
        {mode === "google" && (
          <button className="btn primary" onClick={google} disabled={busy || !firebaseEnabled}>Đăng nhập bằng Google</button>
        )}
      </div>
      {mode === "google" && !firebaseEnabled && <p className="small muted" style={{ margin: 0 }}>Trang web chưa có cấu hình Firebase (VITE_FIREBASE_*).</p>}
      {mode === "dev" && (
        <form
          className="row"
          onSubmit={async (e) => {
            e.preventDefault();
            setError(null);
            try {
              await exchange({ subject: devName });
            } catch (err) {
              setError((err as Error).message);
            }
          }}
        >
          <input type="text" aria-label="Tên giáo viên (đăng nhập thử)" value={devName} onChange={(e) => setDevName(e.target.value)} placeholder="Tên giáo viên" maxLength={100} required />
          <button className="btn" disabled={!devName.trim()}>Đăng nhập thử (máy phát triển)</button>
        </form>
      )}
      {error && <ErrorBox message={error} />}
    </div>
  );
}
