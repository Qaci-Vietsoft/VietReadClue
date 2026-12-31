import { createContext, useCallback, useContext, useEffect, useState, type ReactNode } from "react";
import { api } from "./api";
import { Icon, RefreshCw } from "./components/icons";

/**
 * Trạng thái máy chủ đọc từ `/api/health` một lần khi tải trang (T28, design mục 7):
 * - `checking`: đang hỏi, chưa quá 2 giây (không hiện gì để khỏi nháy).
 * - `waking`: quá 2 giây chưa trả, hoặc trả lỗi: máy chủ trên Azure ngủ khi không ai dùng, lần mở
 *   đầu mất khoảng 10–20 giây. Hỏi lại mỗi 3 giây.
 * - `ready`: máy chủ đã trả lời; `demo` cho biết bản trình diễn dùng dữ liệu giả lập.
 * - `down`: quá 60 giây vẫn chưa trả lời; có nút thử lại.
 */
export type ServerPhase = "checking" | "waking" | "ready" | "down";

export interface ServerStatus {
  phase: ServerPhase;
  demo: boolean;
  /** Hỏi cô ảo được không, và có máy đọc, máy nghe không. */
  tutor: boolean;
  voice: boolean;
  /** Cô đọc được lời chữa bài thành tiếng: có máy đọc, hoặc lời đã thu sẵn trong kho. */
  readsAloud: boolean;
  retry: () => void;
}

export const SLOW_MS = 2_000;
export const RETRY_MS = 3_000;
export const GIVE_UP_MS = 60_000;

const Ctx = createContext<ServerStatus>({ phase: "ready", demo: false, tutor: false, voice: false, readsAloud: false, retry: () => undefined });

export const useServerStatus = () => useContext(Ctx);

export function ServerStatusProvider({ children }: { children: ReactNode }) {
  const [phase, setPhase] = useState<ServerPhase>("checking");
  const [demo, setDemo] = useState(false);
  const [extra, setExtra] = useState({ tutor: false, voice: false, readsAloud: false });
  const [round, setRound] = useState(0);

  useEffect(() => {
    let alive = true;
    const started = Date.now();
    let retryTimer: ReturnType<typeof setTimeout> | undefined;
    const slowTimer = setTimeout(() => alive && setPhase((p) => (p === "checking" ? "waking" : p)), SLOW_MS);
    const ask = () => {
      api
        .health()
        .then((h) => {
          if (!alive) return;
          setDemo(h.demo === true);
          setExtra({ tutor: h.tutor === true, voice: h.voice === true, readsAloud: h.doc_loi_chua ?? h.voice === true });
          setPhase("ready");
        })
        .catch(() => {
          if (!alive) return;
          if (Date.now() - started < GIVE_UP_MS) {
            setPhase("waking");
            retryTimer = setTimeout(ask, RETRY_MS);
          } else {
            setPhase("down");
          }
        });
    };
    ask();
    return () => {
      alive = false;
      clearTimeout(slowTimer);
      clearTimeout(retryTimer);
    };
  }, [round]);

  const retry = useCallback(() => {
    setPhase("checking");
    setRound((r) => r + 1);
  }, []);

  return <Ctx.Provider value={{ phase, demo, ...extra, retry }}>{children}</Ctx.Provider>;
}

/** Dải đầu mọi trang: "Dữ liệu giả lập" trên bản demo, "đang khởi động máy chủ" khi máy còn ngủ. */
export function ServerBanner() {
  const { phase, demo, retry } = useServerStatus();
  return (
    <>
      {demo && (
        <div className="server-banner demo" role="region" aria-label="Bản trình diễn">
          <b>Dữ liệu giả lập · bản trình diễn</b>
          <span>Lớp, học sinh và điểm trên trang đều là dữ liệu bịa để trình diễn.</span>
        </div>
      )}
      <div role="status" aria-live="polite">
        {phase === "waking" && (
          <div className="server-banner wait">
            <span className="spinner" aria-hidden="true" />
            <b>Đang khởi động máy chủ…</b>
            <span>Lần mở đầu sau một lúc không ai dùng mất khoảng 10–20 giây. Các phần đang tải sẽ tự hiện khi máy chủ sẵn sàng.</span>
          </div>
        )}
      </div>
      {phase === "down" && (
        <div className="server-banner bad" role="alert">
          <b>Máy chủ chưa trả lời.</b>
          <span>Kiểm tra mạng rồi thử lại sau ít phút.</span>
          <button type="button" className="btn sm" onClick={retry}>
            <Icon as={RefreshCw} /> Thử lại
          </button>
        </div>
      )}
    </>
  );
}
