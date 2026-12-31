import { useEffect, useState } from "react";
import { api, ApiError, type TeacherAccount as Account } from "../api";
import { finishRedirectSignIn, firebaseEnabled, firebaseMessage, firebaseSignOut, prepareFirebase, signInWithGoogle, type FirebaseOutcome } from "../firebase";
import { inAppName, realBrowser } from "../inApp";
import { ErrorBox } from "./common";
import { CopyButton } from "./CopyButton";

/**
 * Khối đăng nhập giáo viên bằng Google: nút “Đăng nhập bằng Google”, hoặc tên giáo viên khi đã
 * đăng nhập. Mã phiên do trang cha giữ (`token`, lưu trên máy nên tải lại trang vẫn còn đăng
 * nhập); khối này báo lên bằng `onToken` khi đăng nhập, đăng xuất hay phiên hết hạn. Máy chủ
 * chưa bật đăng nhập thì báo chức năng giáo viên chưa dùng được.
 */
export function TeacherAccount({ token, onToken }: { token: string | null; onToken: (token: string | null) => void }) {
  // `undefined`: đang hỏi máy chủ; `null`: máy chủ chưa bật đăng nhập giáo viên.
  const [mode, setMode] = useState<"google" | "dev" | null | undefined>(undefined);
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
    }).catch(() => alive && setMode(null));
    return () => { alive = false; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    let alive = true;
    if (!token) {
      setAccount(null);
      return;
    }
    api.authMe(token).then((a) => alive && setAccount(a)).catch((e) => {
      if (alive && e instanceof ApiError && e.status === 401) onToken(null);
    });
    return () => { alive = false; };
  }, [token, onToken]);

  async function exchange(cred: { id_token: string } | { subject: string }) {
    const out = await api.login(cred);
    setAccount(out.teacher);
    onToken(out.token);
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
    const old = token;
    onToken(null);
    if (old) await api.logout(old).catch(() => undefined);
    await firebaseSignOut().catch(() => undefined);
  }

  if (token && account) {
    return (
      <div className="account-row">
        <span>Đã đăng nhập: <b>{account.display_name ?? account.email}</b>{account.display_name && account.display_name !== account.email && account.email.includes("@") && <span className="muted small"> {account.email}</span>}</span>
        {account.is_admin && <span>Quản trị</span>}
        <span className="spacer" />
        <button className="btn sm ghost" onClick={logout}>Đăng xuất</button>
      </div>
    );
  }
  if (token || mode === undefined) return null;
  if (mode === null) {
    return <div className="notice warn">Máy chủ chưa bật đăng nhập giáo viên nên chưa tạo hay mở lớp được. Học sinh vẫn tự luyện bình thường.</div>;
  }

  const app = mode === "google" ? inAppName() : null;
  if (app) {
    return (
      <div className="card stack">
        <p style={{ margin: 0 }}><b>Mở trang này bằng {realBrowser()} để đăng nhập.</b> Google không cho đăng nhập ngay trong {app}. Chép liên kết rồi dán vào {realBrowser()}, hoặc bấm nút ⋯ ở góc màn hình và chọn mở bằng trình duyệt.</p>
        <div className="row"><CopyButton text={window.location.href} label="Chép liên kết trang này" /></div>
      </div>
    );
  }

  return (
    <div className="stack form-page">
      <p className="login-lead">Đăng nhập bằng tài khoản Google để tạo lớp, giao bài và xem học sinh đang vướng ở đâu.</p>
      <div className="row">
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
