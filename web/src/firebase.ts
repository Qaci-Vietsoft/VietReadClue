import type { Auth, User } from "firebase/auth";

/**
 * Đăng nhập Google cho giáo viên qua Firebase Auth (chép từ VietNotion, chỉ giữ Google).
 * Cấu hình web của Firebase (không phải bí mật) đọc từ biến `VITE_FIREBASE_*` lúc dựng; thiếu
 * thì không bật đăng nhập Google trên trang.
 *
 * Firebase chỉ chứng minh danh tính: trình duyệt lấy ID token rồi đổi lấy phiên của chính máy
 * chủ ReadClue (`POST /api/auth/login`), mọi lời gọi sau dùng phiên đó. SDK được nạp động để
 * học sinh và bản dựng không cấu hình Firebase không phải tải nó.
 */
const config = {
  apiKey: import.meta.env.VITE_FIREBASE_API_KEY as string | undefined,
  authDomain: import.meta.env.VITE_FIREBASE_AUTH_DOMAIN as string | undefined,
  projectId: import.meta.env.VITE_FIREBASE_PROJECT_ID as string | undefined,
  appId: import.meta.env.VITE_FIREBASE_APP_ID as string | undefined,
};

export const firebaseEnabled = Boolean(config.apiKey && config.authDomain && config.projectId);

type AuthModule = typeof import("firebase/auth");

let authPromise: Promise<{ auth: Auth; mod: AuthModule }> | null = null;
/** Có giá trị khi SDK đã nạp xong: nút Google cần gọi được Firebase ngay trong cú bấm. */
let ready: { auth: Auth; mod: AuthModule } | null = null;

/**
 * Nạp SDK Firebase. Màn đăng nhập gọi hàm này ngay khi hiện, vì trình duyệt chỉ cho mở cửa sổ
 * đăng nhập Google khi lệnh mở chạy trong chính cú bấm — nạp SDK sau cú bấm là bị chặn.
 */
export function prepareFirebase(): Promise<{ auth: Auth; mod: AuthModule }> {
  if (!firebaseEnabled) return Promise.reject(new Error("Trang web chưa cấu hình đăng nhập Google."));
  authPromise ??= (async () => {
    const [{ initializeApp }, mod] = await Promise.all([import("firebase/app"), import("firebase/auth")]);
    const auth = mod.getAuth(initializeApp(config));
    auth.languageCode = "vi";
    ready = { auth, mod };
    return ready;
  })();
  return authPromise;
}

/** Kết quả một lần đăng nhập: có ID token dùng được, hoặc email còn chờ xác minh. */
export type FirebaseOutcome = { kind: "token"; idToken: string } | { kind: "unverified"; email: string };

async function outcome(user: User): Promise<FirebaseOutcome> {
  if (!user.emailVerified) return { kind: "unverified", email: user.email ?? "" };
  return { kind: "token", idToken: await user.getIdToken(true) };
}

function googleProvider(mod: AuthModule) {
  const provider = new mod.GoogleAuthProvider();
  provider.setCustomParameters({ prompt: "select_account" });
  return provider;
}

const REDIRECT_FLAG = "readclue-google-redirect";

/**
 * Mở cửa sổ đăng nhập Google. Không có `await` nào trước `signInWithPopup`, để lệnh mở cửa sổ
 * vẫn nằm trong cú bấm của người dùng. Trình duyệt vẫn chặn thì chuyển cả trang sang Google
 * (kết quả nhận lại ở `finishRedirectSignIn` khi trang tải lại).
 */
export function signInWithGoogle(): Promise<FirebaseOutcome | null> {
  if (!ready) {
    return prepareFirebase().then(() => {
      throw new Error("Đang tải trình đăng nhập Google, bấm lại một lần nữa.");
    });
  }
  const { auth, mod } = ready;
  return mod.signInWithPopup(auth, googleProvider(mod)).then(
    (result) => outcome(result.user),
    async (reason: unknown) => {
      if ((reason as { code?: string } | null)?.code !== "auth/popup-blocked") throw reason;
      try {
        window.sessionStorage.setItem(REDIRECT_FLAG, "1");
      } catch {
        // Không ghi được sessionStorage thì sau khi quay về không nhận kết quả tự động;
        // bấm Google lần nữa là xong vì Firebase đã nhớ phiên.
      }
      await mod.signInWithRedirect(auth, googleProvider(mod));
      return null;
    },
  );
}

/**
 * Trang vừa quay về từ Google sau khi đăng nhập kiểu chuyển trang: lấy kết quả. Chỉ hỏi Firebase
 * khi chính trang này đã chuyển đi, vì `getRedirectResult` chậm.
 */
export async function finishRedirectSignIn(): Promise<FirebaseOutcome | null> {
  let pending = false;
  try {
    pending = window.sessionStorage.getItem(REDIRECT_FLAG) === "1";
    window.sessionStorage.removeItem(REDIRECT_FLAG);
  } catch {
    pending = false;
  }
  if (!pending) return null;
  const { auth, mod } = await prepareFirebase();
  const result = await mod.getRedirectResult(auth);
  return result ? outcome(result.user) : null;
}

/** Đăng xuất khỏi Firebase trên trình duyệt (phiên ReadClue xoá riêng qua `/api/auth/logout`). */
export async function firebaseSignOut(): Promise<void> {
  if (!firebaseEnabled || authPromise === null) return;
  const { auth, mod } = await authPromise;
  await mod.signOut(auth);
}

/** Mã lỗi Firebase thành câu tiếng Việt người dùng hiểu được. */
export function firebaseMessage(reason: unknown): string {
  const code = (reason as { code?: string } | null)?.code ?? "";
  const messages: Record<string, string> = {
    "auth/popup-closed-by-user": "Cửa sổ đăng nhập Google đã bị đóng.",
    "auth/cancelled-popup-request": "Cửa sổ đăng nhập Google đã bị đóng.",
    "auth/popup-blocked": "Trình duyệt chặn cửa sổ đăng nhập. Hãy cho phép cửa sổ bật lên rồi thử lại.",
    "auth/unauthorized-domain": "Tên miền này chưa được phép đăng nhập trong cấu hình Firebase.",
    "auth/network-request-failed": "Không kết nối được tới máy chủ đăng nhập. Kiểm tra mạng rồi thử lại.",
    "auth/operation-not-allowed": "Đăng nhập Google chưa được bật trong Firebase.",
    "auth/too-many-requests": "Thử quá nhiều lần. Đợi một lát rồi thử lại.",
  };
  if (messages[code]) return messages[code];
  return reason instanceof Error ? reason.message : "Không đăng nhập được.";
}
