import { useEffect, useRef } from "react";
import { useCompanion, type Turn } from "../companion";
import { CHOOSE_VOICE, useVoice } from "../voices";
import { Icon, Volume2, VolumeX, X } from "./icons";
import { SayBox } from "./SayBox";
import { Teacher } from "./Teacher";
import { VoicePicker } from "./VoicePicker";

const PANEL = "khung-hoi";

/** Thầy cô đứng cuối thanh bên (máy tính). Bấm vào để hỏi. */
export function SideCompanion() {
  const { on, open, setOpen, pose, speaking } = useCompanion();
  const { voice, who } = useVoice();
  if (!on) return null;
  return (
    <button type="button" className={`side-pal${speaking ? " talking" : ""}`} aria-expanded={open} aria-controls={PANEL} onClick={() => setOpen(!open)} title={`Hỏi ${who.ten}`}>
      <Teacher gender={voice.gioi} pose={pose} />
      <span className="side-pal-label">Hỏi {who.ten}</span>
    </button>
  );
}

/** Nút tròn trên thanh trên cùng (điện thoại). */
export function TopCompanion() {
  const { on, open, setOpen, pose, speaking } = useCompanion();
  const { voice, who } = useVoice();
  if (!on) return null;
  return (
    <button type="button" className={`top-pal${speaking ? " talking" : ""}`} aria-expanded={open} aria-controls={PANEL} onClick={() => setOpen(!open)}>
      <span className="top-pal-face"><Teacher gender={voice.gioi} pose={pose} /></span>
      Hỏi {who["cô"]}
    </button>
  );
}

/** Dưới mỗi lời của cô: nghe lại, và báo sai nếu là lời AI. */
function Acts({ turn }: { turn: Turn }) {
  const { replay, report } = useCompanion();
  const { who } = useVoice();
  const again = replay(turn);
  const mayBeWrong = !!turn.id && !turn.baoSai && turn.loai !== "khong_chac";
  if (!again && !mayBeWrong) return null;
  return (
    <p className="pal-acts">
      {again && <button type="button" onClick={again}><Icon as={Volume2} size={16} />Nghe lại</button>}
      {mayBeWrong && <button type="button" onClick={() => report(turn)}>{who["Cô"]} nói chưa đúng?</button>}
    </p>
  );
}

/**
 * Khung hỏi đáp: câu hỏi nhanh theo màn và ô hỏi tự do về bài đang đọc. Máy tính: khung thay chỗ thanh bên, bài và ô
 * trả lời dồn sang phải chứ không bị che. Điện thoại: nằm nửa trên, em chạm vào ô trả lời thì tự đóng.
 */
export function CompanionPanel() {
  const c = useCompanion();
  const { voice, who } = useVoice();
  const box = useRef<HTMLElement>(null);
  const log = useRef<HTMLDivElement>(null);
  const back = useRef<HTMLElement | null>(null);

  useEffect(() => {
    if (!c.open) return;
    back.current = document.activeElement as HTMLElement | null;
    box.current?.focus({ preventScroll: true });
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && c.setOpen(false);
    const onFocus = (e: FocusEvent) => {
      const el = e.target as HTMLElement;
      if (/^(TEXTAREA|INPUT)$/.test(el.tagName) && !box.current?.contains(el) && window.matchMedia?.("(max-width: 760px)").matches) c.setOpen(false);
    };
    document.addEventListener("keydown", onKey);
    document.addEventListener("focusin", onFocus);
    return () => {
      document.removeEventListener("keydown", onKey);
      document.removeEventListener("focusin", onFocus);
      // Nút mở nằm ở thanh bên vừa hiện lại; trả con trỏ về đó, trừ khi em đã chuyển sang ô khác.
      if (box.current === null && document.activeElement !== document.body) return;
      const to = back.current && back.current !== document.body ? back.current : document.querySelector<HTMLElement>(".side-pal, .top-pal");
      to?.focus({ preventScroll: true });
    };
    // `setOpen` ổn định.
  }, [c.open, c.setOpen]);
  // Lời dài thì cuộn tới đầu lượt hỏi mới nhất, để em đọc từ câu hỏi xuống.
  useEffect(() => {
    const el = log.current;
    const last = el?.querySelector<HTMLElement>(".pal-wait") ?? el?.querySelector<HTMLElement>(".pal-turn:last-of-type");
    if (el && last) el.scrollTo?.({ top: last.offsetTop - el.offsetTop, behavior: "smooth" });
  }, [c.turns, c.busy]);

  // Câu hỏi nhanh đã nói hết cách thì rút đi (vẫn nghe lại được ở trên): giữ con trỏ trong khung.
  useEffect(() => {
    if (c.open && document.activeElement === document.body) box.current?.focus({ preventScroll: true });
  }, [c.open, c.quick.length]);

  if (!c.open) return null;
  return (
    <section id={PANEL} className={`pal${c.speaking ? " talking" : ""}`} role="region" aria-label={`Hỏi ${who.ten}`} tabIndex={-1} ref={box}>
      <header className="pal-head">
        <div className="pal-figure"><Teacher gender={voice.gioi} pose={c.pose} /></div>
        <h2>{who.Ten}</h2>
        <button type="button" className="icon-button theme-button" onClick={() => c.setAloud(!c.aloud)} aria-label={c.aloud ? `Tắt tiếng ${who["cô"]}` : `Bật tiếng ${who["cô"]}`} title={c.aloud ? `Tắt tiếng ${who["cô"]}` : `Bật tiếng ${who["cô"]}`}><Icon as={c.aloud ? Volume2 : VolumeX} size={20} /></button>
        <button type="button" className="icon-button theme-button" onClick={() => c.setOpen(false)} aria-label="Đóng khung hỏi"><Icon as={X} size={20} /></button>
      </header>
      <div className="pal-log" ref={log} role="log" aria-live="polite" tabIndex={0} aria-label="Hỏi đáp">
        <p className="pal-say">{c.canAsk ? <>Em hỏi gì về bài “{c.place!.passage!.title}” cũng được. {who["Cô"]} giảng, còn bài thì em tự làm nhé. {who["Cô"]} là AI nên có lúc nói sai, thấy lạ thì em báo {who["cô"]}.</> : <>Em bí chỗ nào? Em chọn một câu ở dưới, {who["cô"]} nói cho em nghe.</>}</p>
        {c.turns.map((t) => (
          <div key={t.key} className="pal-turn">
            {t.hoi && <p className="pal-ask">{t.hoi}</p>}
            <div className={`pal-say${t.loai === "loi" ? " bad" : ""}`}>
              <p>{t.loi}</p>
              {t.cau && <p className="pal-from">{who["Cô"]} dựa vào câu: <q>{t.cau}</q></p>}
              <Acts turn={t} />
            </div>
          </div>
        ))}
        {c.busy && <p className="pal-say pal-wait" role="status">{who["Cô"]} đang xem lại bài<i /><i /><i /></p>}
      </div>
      {c.quick.length > 0 && <div className={`pal-quick${c.turns.length > 0 ? " row-only" : ""}`}>{c.quick.map((l) => <button key={l.id} type="button" onClick={() => c.askLine(l)}>{l.hoi}</button>)}</div>}
      {c.canAsk && (
        <SayBox id="cau-hoi-co" label="Câu hỏi của em" placeholder={`Hỏi ${who["cô"]} về bài này`} passageId={c.place?.passage?.id ?? ""} memberToken={c.place?.memberToken} busy={c.busy} before={c.hush} onSend={(q) => c.ask(q)} />
      )}
      {CHOOSE_VOICE && <details className="pal-voice"><summary>Đổi giọng</summary><VoicePicker onPick={c.sample} /></details>}
    </section>
  );
}
