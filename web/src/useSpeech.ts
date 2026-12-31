import { useCallback, useEffect, useRef, useState } from "react";
import { calm } from "./gaze";
import { lineAt, mouthAt, type Beat, type Speech } from "./giang";
import { loadVoice } from "./record";

/** Độ mở miệng ghi thẳng vào hình, khỏi vẽ lại cả trang. */
const mouth = (v: number) => document.querySelectorAll<SVGSVGElement>("svg.teacher").forEach((el) => el.style.setProperty("--mo", String(v)));

/** Câu sắp nói kèm tiếng và nhịp; không có `url` thì chỉ hiện chữ. */
export interface Clip extends Speech { url?: string; beat?: Beat }

/**
 * Đọc lời của AI theo từng đoạn: đoạn đầu xong là phát ngay, đoạn sau dựng trong lúc em đang nghe. Trả `true` khi đã
 * đọc trọn lời; `alive` thành `false` (em chuyển sang việc khác) thì bỏ dở.
 */
export async function sayReply(say: (s: Clip, onEnd: () => void) => void, r: { id: string; loi: string; so_doan: number }, giong: string, alive: () => boolean): Promise<boolean> {
  const get = (i: number) => (i < r.so_doan ? loadVoice(`/api/hoi-co/${r.id}/tieng?giong=${giong}&doan=${i}`) : Promise.resolve(null));
  let next = get(0);
  for (let i = 0; i < r.so_doan; i++) {
    const v = await next;
    if (!alive() || !v) {
      if (v) URL.revokeObjectURL(v.url);
      return false;
    }
    next = get(i + 1);
    await new Promise<void>((done) => say({ id: r.id, loi: r.loi, url: v.url, beat: v.beat }, done));
    URL.revokeObjectURL(v.url);
  }
  return r.so_doan > 0 && alive();
}

/**
 * Phát từng câu nói của thầy cô ảo. Một thẻ audio dùng chung, vì điện thoại chỉ cho tự phát trên thẻ em đã bấm.
 * Máy không phát được tiếng thì chạy bằng đồng hồ: phụ đề và dòng sáng vẫn đi đúng nhịp.
 */
export function useSpeech() {
  const audio = useRef<HTMLAudioElement | null>(null);
  const run = useRef({ id: 0, silentFrom: null as number | null, silentAt: 0, onEnd: () => {} });
  const [now, setNow] = useState<Clip | null>(null);
  const [time, setTime] = useState(0);
  const [line, setLine] = useState(-1);
  const [paused, setPaused] = useState(false);
  const [silent, setSilent] = useState(false);
  /** Trình duyệt chặn tiếng vì em chưa bấm gì từ lúc mở trang: câu này đứng chờ, em bấm hay gõ phím là nói. */
  const [waiting, setWaiting] = useState(false);
  const unwait = useRef(() => {});

  const stop = useCallback(() => {
    run.current.id++;
    run.current.silentFrom = null;
    unwait.current();
    audio.current?.pause();
    mouth(0);
    setNow(null);
    setLine(-1);
    setPaused(false);
  }, []);

  const say = useCallback((s: Clip, onEnd: () => void) => {
    unwait.current();
    const r = run.current;
    const id = ++r.id;
    const el = (audio.current ??= new Audio());
    r.silentFrom = null;
    r.silentAt = 0;
    r.onEnd = () => {
      if (run.current.id !== id) return;
      stop();
      onEnd();
    };
    setNow(s);
    setTime(0);
    setLine(-1);
    setPaused(false);
    const quiet = () => {
      if (run.current.id !== id || r.silentFrom !== null) return;
      setSilent(true);
      r.silentFrom = performance.now();
    };
    el.onended = () => r.onEnd();
    el.onerror = quiet;
    if (!s.url) {
      el.pause();
      return quiet();
    }
    el.src = s.url;
    const play = () => {
      // Tạm dừng hoặc chuyển câu giữa chừng cũng làm play() bị huỷ (AbortError): không phải máy hỏng tiếng.
      el.play()?.then(() => run.current.id === id && setSilent(false)).catch((e: Error) => {
        if (e?.name === "NotAllowedError" && run.current.id === id) hold();
        else if (e?.name !== "AbortError") quiet();
      });
    };
    const hold = () => {
      const go = () => { unwait.current(); if (run.current.id === id) play(); };
      unwait.current = () => {
        document.removeEventListener("click", go, true);
        document.removeEventListener("keydown", go, true);
        unwait.current = () => {};
        setWaiting(false);
      };
      document.addEventListener("click", go, true);
      document.addEventListener("keydown", go, true);
      setWaiting(true);
    };
    play();
  }, [stop]);

  const toggle = () => {
    const r = run.current;
    if (paused) {
      if (r.silentAt > 0) r.silentFrom = performance.now() - r.silentAt * 1000;
      else void audio.current?.play()?.catch(() => undefined);
    } else if (r.silentFrom !== null) {
      r.silentAt = (performance.now() - r.silentFrom) / 1000;
    } else audio.current?.pause();
    setPaused(!paused);
  };

  // Nhịp chung: miệng cập nhật thẳng vào hình, chữ và dòng sáng chỉ vẽ lại khi đổi.
  useEffect(() => {
    if (!now || paused) return;
    const beat = now.beat;
    const still = calm();
    let was = -1;
    let raf = 0;
    const tick = () => {
      const r = run.current;
      const t = r.silentFrom !== null ? (performance.now() - r.silentFrom) / 1000 : audio.current?.currentTime ?? 0;
      const open = mouthAt(beat, t) / 9;
      if (!still && open !== was) mouth((was = open));
      setTime(Math.floor(t * 4) / 4);
      setLine(lineAt(beat?.dong, t));
      if (r.silentFrom !== null && t >= (beat?.dai ?? 2 + now.loi.length / 14)) return r.onEnd();
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => {
      cancelAnimationFrame(raf);
      mouth(0);
    };
  }, [now, paused]);

  useEffect(() => () => {
    run.current.id++;
    unwait.current();
    audio.current?.pause();
  }, []);

  return { say, stop, toggle, now, time, line, paused, silent, waiting };
}
