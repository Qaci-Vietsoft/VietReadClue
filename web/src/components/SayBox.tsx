import { useEffect, useRef, useState } from "react";
import { api } from "../api";
import { canRecord, startRecording } from "../record";
import { useServerStatus } from "../serverStatus";
import { Icon, Mic, SendHorizontal, Square } from "./icons";

/**
 * Ô nói với cô: gõ hoặc bấm micro, nói xong thì chữ hiện ra cho em xem lại rồi mới gửi. `long`: ô tự cao thêm khi em
 * viết dài. Gửi không được thì chữ quay lại ô, em khỏi gõ lại.
 */
export function SayBox({ id, label, placeholder, passageId, memberToken, busy, long = false, before, onSend }: {
  id: string; label: string; placeholder: string; passageId: string; memberToken?: string | null; busy: boolean; long?: boolean;
  /** Chạy trước khi thu tiếng, để cô ngừng nói. */
  before: () => void;
  onSend: (text: string) => Promise<boolean>;
}) {
  const { voice: hasVoice } = useServerStatus();
  const [text, setText] = useState("");
  const [mic, setMic] = useState<"off" | "on" | "doi">("off");
  const [error, setError] = useState<string | null>(null);
  const rec = useRef<{ stop: () => void } | null>(null);
  const area = useRef<HTMLTextAreaElement>(null);
  useEffect(() => () => rec.current?.stop(), []);
  useEffect(() => {
    const el = area.current;
    if (!el) return;
    el.style.height = "auto";
    el.style.height = `${el.scrollHeight + 3}px`;
  }, [text]);

  const send = async () => {
    const q = text.trim();
    if (q.length < 2 || busy) return;
    setText("");
    if (!(await onSend(q))) setText(q);
  };
  const talk = async () => {
    if (mic === "on") return rec.current?.stop();
    setError(null);
    before();
    try {
      const r = await startRecording();
      rec.current = r;
      setMic("on");
      const pcm = await r.pcm;
      setMic("doi");
      const { chu } = await api.hearQuestion(pcm, passageId, memberToken);
      if (chu) setText(chu);
      else setError("Chưa nghe rõ. Em nói lại hoặc gõ nhé.");
    } catch (e) {
      setError((e as Error).name === "NotAllowedError" ? "Trình duyệt chưa cho dùng micro. Em gõ nhé." : (e as Error).message || "Chưa thu được tiếng. Em gõ nhé.");
    } finally {
      rec.current = null;
      setMic("off");
    }
  };

  const field = { id, autoComplete: "off", maxLength: 300, value: text, placeholder: mic === "on" ? "Đang nghe em nói…" : mic === "doi" ? "Đang chép lại…" : placeholder };
  const micName = mic === "on" ? "Nói xong" : "Nói bằng micro";
  return (
    <form className="say-box" onSubmit={(e) => { e.preventDefault(); void send(); }}>
      <label className="sr-only" htmlFor={id}>{label}</label>
      {long ? (
        <textarea {...field} ref={area} rows={1} onChange={(e) => setText(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter" && !e.shiftKey && !e.nativeEvent.isComposing) { e.preventDefault(); void send(); } }} />
      ) : <input type="text" {...field} onChange={(e) => setText(e.target.value)} />}
      {hasVoice && canRecord() && (
        <button type="button" className={`say-mic${mic === "on" ? " on" : ""}`} onClick={() => void talk()} disabled={mic === "doi" || busy} aria-pressed={mic === "on"} aria-label={micName} title={micName}><Icon as={mic === "on" ? Square : Mic} size={20} /></button>
      )}
      <button type="submit" className="say-send" disabled={busy || text.trim().length < 2} aria-label="Gửi" title="Gửi"><Icon as={SendHorizontal} size={20} /></button>
      {error && <p className="say-error" role="alert">{error}</p>}
    </form>
  );
}
