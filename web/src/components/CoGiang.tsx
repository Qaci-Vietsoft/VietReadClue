import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type CSSProperties, type RefObject } from "react";
import type { Lesson } from "../chuaBai";
import { useCompanion, wantsVoice } from "../companion";
import { calm } from "../gaze";
import type { Beat } from "../giang";
import { loadVoice } from "../record";
import { useServerStatus } from "../serverStatus";
import { useSpeech } from "../useSpeech";
import { fill, useVoice } from "../voices";
import { ArrowLeft, ArrowRight, Icon, RefreshCw } from "./icons";
import { sentenceLines } from "./PenRing";
import { SoundButton } from "./SoundButton";
import { Teacher } from "./Teacher";

/** Khổ hình cô đứng cả người, và tỉ lệ so với bản vẽ rộng 480. */
const W = 150;
const H = 200;
const S = W / 480;
/** Thẻ bài đọc hẹp hơn mức này, hoặc màn điện thoại (không có thanh bên), thì cô đứng ngay trên dòng đang chỉ. */
const WIDE_MIN = 380;
const PHONE = "(max-width: 760px)";
/** Cột hình cô ở dải trên đầu bài, khớp `.co-giang.on-top` trong styles.css. */
const TOP_COL = 70;
/** Đuôi bong bóng chỉ vào miệng cô, ở độ cao này của hình. */
const BUBBLE_MID = 47;
/** Nói xong thì đứng lại chừng này rồi mới về, để em kịp đọc câu cuối. */
const LINGER = 2500;

/** Chỗ đứng trong bài. `flip`: cô quay mặt sang trái; `door`: mép trái thẻ bài, nơi cô từ thanh bên đi vào. */
interface Spot { for: string; x: number; y: number; flip: boolean; door: number; tail: number; room: number; look: { top: number; height: number }; aim: { ra: number; rf: number } }

const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));
const deg = (x: number, y: number) => (Math.atan2(x, y) * 180) / Math.PI;

/** Góc vai và khuỷu để đầu que hướng tới điểm (x, y) trên bản vẽ. Vai phải ở (314, 254), bắp tay dài 84. */
export function aimAt(x: number, y: number): { ra: number; rf: number } {
  const ra = clamp(deg(x - 314, y - 254) * 0.5, 15, 80);
  const rad = (ra * Math.PI) / 180;
  return { ra: Math.round(ra), rf: Math.round(deg(x - 314 - 84 * Math.sin(rad), y - 254 - 84 * Math.cos(rad)) - ra) };
}

/** Lời không có tiếng: miệng vẫn mấp máy theo chữ, đủ lâu để em đọc kịp. */
export function quietBeat(loi: string): Beat {
  const dai = 1.4 + loi.length / 13;
  return { dai, mieng: Array.from({ length: Math.round(dai * 20) }, (_, i) => (i > (dai - 0.8) * 20 ? 0 : Math.round(3 + 3 * Math.sin(i * 1.3) * Math.sin(i * 0.31)))).join("") };
}

/**
 * Cho bong bóng ôm sát chữ, rộng tối đa `max`. Nút vừa một dòng với chữ, hoặc chỉ có nút loa, thì đứng cùng hàng; còn lại
 * nằm dưới, và bong bóng nới ra cho đủ hàng nút. Trả về bề rộng tối đa thật. Trình duyệt không tự co khung theo chữ đã
 * xuống dòng nên phải đo.
 */
function fitBubble(talk: HTMLElement, max: number): number {
  const [p, acts] = talk.children as unknown as HTMLElement[];
  if (!p || !acts || max < 100) return max;
  const css = getComputedStyle(talk);
  const pad = parseFloat(css.paddingLeft) + parseFloat(css.paddingRight);
  let inner = max - pad;
  p.style.width = acts.style.width = "max-content";
  // Nút "Câu hỏi" có mặt nhưng ẩn ở màn hai cột.
  const seen = [...acts.children].filter((b) => (b as HTMLElement).offsetWidth > 0);
  const buttons = seen.length ? acts.offsetWidth + 6 : 0;
  const only = seen.every((b) => b.matches(".co-loud:not(.named)"));
  const row = only || p.offsetWidth + buttons <= inner;
  acts.style.width = "";
  if (!row) inner = Math.max(inner, buttons);
  talk.dataset.row = String(row);
  const most = Math.min(p.offsetWidth, row ? inner - buttons : inner);
  p.style.width = `${most}px`;
  const range = document.createRange();
  range.selectNodeContents(p);
  const lines = [...(range.getClientRects?.() ?? [])];
  if (lines.length) p.style.width = `${Math.min(most, Math.ceil(Math.max(...lines.map((l) => l.right)) - Math.min(...lines.map((l) => l.left))) + 1)}px`;
  return Math.ceil(inner + pad);
}

/** Câu cô đứng cạnh ở bước `k`: câu đang chỉ, không thì câu sắp chỉ, rồi câu vừa chỉ. `null`: bài chưa có chỗ nào để chỉ. */
export function standAt({ steps, ring }: Pick<Lesson, "steps" | "ring">, k: number): number | null {
  const near = [...steps.slice(k), ...steps.slice(0, k).reverse()].find((s) => s.at !== null);
  return near?.at ?? ring[0] ?? null;
}

/**
 * Cô chữa bài ngay trong văn bản. Nhà của cô là thanh bên: có câu cần chỉ thì cô đi ra, đứng cạnh câu đó, chỉ que và
 * nói bằng bong bóng ở miệng; nói xong thì cô về thanh bên, bài trống lại cho em đọc. Cô có thể đứng lên dòng không liên
 * quan, không che chỗ đang khoanh. Chưa có gì để chỉ thì cô nói luôn từ thanh bên. Điện thoại không có thanh bên: cô
 * đứng trên đầu dòng đang chỉ, bài cuộn bên dưới.
 */
export function CoGiang({ box, lesson, onReach, onBack }: { box: RefObject<HTMLElement>; lesson: Lesson; onReach: (id: string, k: number) => void; onBack?: () => void }) {
  const { setAloud, hush, setGuide } = useCompanion();
  const { voice } = useVoice();
  const { readsAloud: canSpeak } = useServerStatus();
  const { say, stop, now, waiting } = useSpeech();
  const [at, setAt] = useState({ id: lesson.id, k: 0, run: 0 });
  const { k, run } = at.id === lesson.id ? at : { k: 0, run: 0 };
  const last = lesson.steps.length - 1;
  const step = lesson.steps[k];
  const words = fill(step.say, voice.gioi);
  const [wide, setWide] = useState<boolean | null>(null);
  const [spot, setSpot] = useState<Spot | null>(null);
  const [arrived, setArrived] = useState("");
  const [walking, setWalking] = useState(false);
  const [loud, setLoud] = useState(wantsVoice);
  const [done, setDone] = useState("");
  /** Lời vừa nói xong mà cô đang đợi em bấm "Tiếp". */
  const [rest, setRest] = useState("");
  /** Lượt chữa mà cô đã nói xong và về thanh bên. */
  const [home, setHome] = useState("");
  const body = useRef<HTMLDivElement>(null);
  const bubble = useRef<HTMLDivElement>(null);
  const mark = useRef<HTMLElement>(null);
  const was = useRef<{ x: number; y: number } | null>(null);
  const move = useRef<Animation>();
  const latest = useRef(lesson);
  latest.current = lesson;
  const tour = `${lesson.id}|${run}`;
  const here = `${tour}|${k}`;
  const goal = standAt(lesson, k);
  const out = wide === false || (wide === true && goal !== null && home !== tour);

  // Hiện cùng lúc với bài đọc (chữa đề) thì lượt đầu `box` chưa có phần tử: chạy lại một lần nữa.
  const [mounted, setMounted] = useState(false);
  useLayoutEffect(() => setMounted(true), []);

  // Tìm chỗ đứng cho bước này; chữ chạy lại dòng thì tìm lại.
  useLayoutEffect(() => {
    const host = box.current;
    if (!host) return;
    const place = () => {
      const art = host.closest<HTMLElement>(".reader") ?? host;
      const side = art.clientWidth >= WIDE_MIN && !window.matchMedia?.(PHONE).matches;
      host.dataset.co = side ? "side" : "top";
      setWide(side);
      const talk = bubble.current;
      if (!talk) return;
      if (side) {
        if (goal === null) return;
        const next = standIn(host, art, talk, goal, latest.current, here);
        setSpot((old) => (JSON.stringify(old) === JSON.stringify(next) ? old : next));
      } else {
        fitBubble(talk, host.clientWidth - TOP_COL);
        host.style.setProperty("--co-h", `${body.current?.offsetHeight ?? 0}px`);
      }
    };
    place();
    if (typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(place);
    ro.observe(host);
    return () => ro.disconnect();
  }, [box, mounted, here, goal, out, wide, words, done, rest, loud, waiting, lesson.chuaHieu?.busy]);
  useEffect(() => {
    const host = box.current;
    return () => { delete host?.dataset.co; };
  }, [box]);

  /** Đi bộ từ chỗ đang đứng tới `to`; trả thời gian đi. */
  const walk = useRef((from: { x: number; y: number }, to: { x: number; y: number }) => {
    const el = body.current;
    const css = ({ x, y }: { x: number; y: number }) => `translate(${x}px, ${y}px)`;
    // Đang đi dở mà đổi hướng thì đi tiếp từ chỗ đang tới.
    if (el && move.current?.playState === "running") {
      const m = new DOMMatrix(getComputedStyle(el).transform);
      from = { x: m.m41, y: m.m42 };
    }
    move.current?.cancel();
    const far = Math.hypot(to.x - from.x, to.y - from.y);
    if (calm() || far < 2 || !el?.animate) return 0;
    const time = clamp(far * 3, 350, 1300);
    move.current = el.animate([{ transform: css(from) }, { transform: css(to) }], { duration: time, easing: "cubic-bezier(0.45, 0.05, 0.4, 1)", fill: "forwards" });
    return time;
  }).current;

  // Tới nơi rồi mới chỉ, khoanh và nói.
  useEffect(() => {
    if (wide === null || home === tour) return;
    let time = 0;
    if (wide && goal !== null) {
      if (spot?.for !== here) return;
      time = walk(was.current ?? { x: spot.door, y: spot.y }, spot);
      was.current = spot;
    } else was.current = null;
    setWalking(time > 0);
    const t = setTimeout(() => { move.current?.cancel(); setWalking(false); setArrived(here); onReach(latest.current.id, k); }, time);
    return () => clearTimeout(t);
    // `onReach` chỉ ghi lại bước đã tới.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [here, spot, wide, goal, home, walk]);

  // Nói xong thì về thanh bên. Em đang trỏ vào bong bóng thì cô chờ.
  useEffect(() => {
    if (done !== here || !wide || goal === null || home === tour) return;
    let t: ReturnType<typeof setTimeout>;
    const leave = () => {
      if (bubble.current?.matches(":hover, :focus-within")) return void (t = setTimeout(leave, 800));
      const from = was.current;
      const time = from && spot ? walk(from, { x: spot.door, y: from.y }) : 0;
      setWalking(time > 0);
      t = setTimeout(() => { was.current = null; setWalking(false); setHome(tour); }, time);
    };
    t = setTimeout(leave, LINGER);
    return () => clearTimeout(t);
    // `spot` đổi do bài chạy lại dòng: hiệu ứng trên lo.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [done, here, wide, goal, home, tour, walk]);

  // Cuộn cho thấy cô và dòng đang chỉ. Em đã tự cuộn đi chỗ khác thì những bước sau không kéo em lại.
  useEffect(() => {
    const el = mark.current;
    const host = box.current;
    if (!el || !host || goal === null || (wide && spot?.for !== here)) return;
    const r = el.getBoundingClientRect();
    if (k > 0 && (r.bottom < 0 || r.top > window.innerHeight)) return;
    const behavior = calm() ? "auto" : "smooth";
    if (wide) el.scrollIntoView?.({ behavior, block: "nearest" });
    else host.querySelector(`[data-sentence="${goal}"]`)?.scrollIntoView?.({ behavior, block: "start" });
  }, [box, here, wide, spot, goal, k]);

  const speaks = canSpeak && loud && !!lesson.read;
  const clips = useRef<Record<string, { k: number; tieng: ReturnType<typeof loadVoice>; huy: AbortController }>>({});
  /** Bỏ những tiếng không còn cần. Đang tải dở mà không huỷ thì chúng giữ đường mạng, gợi ý em vừa bấm phải xếp hàng sau. */
  const drop = useRef((need: (k: number) => boolean) => {
    for (const [key, c] of Object.entries(clips.current)) {
      if (need(c.k)) continue;
      delete clips.current[key];
      c.huy.abort();
      void c.tieng.then((v) => v && URL.revokeObjectURL(v.url));
    }
  }).current;
  useEffect(() => {
    if (arrived !== here) return;
    let alive = true;
    let pause: ReturnType<typeof setTimeout>;
    const { id, read, steps } = latest.current;
    drop((i) => i === k || i === k + 1);
    const clip = (i: number) => {
      if (!speaks || i > last) return Promise.resolve(null);
      const huy = new AbortController();
      return (clips.current[`${id}|${voice.id}|${i}`] ??= { k: i, huy, tieng: loadVoice(() => read!(i, fill(steps[i].say, voice.gioi), voice.id, huy.signal)) }).tieng;
    };
    hush();
    void clip(k).then((c) => {
      if (!alive) return;
      void clip(k + 1);
      say({ id: here, loi: words, beat: c?.beat ?? quietBeat(words), url: c?.url }, () => {
        if (k >= last) setDone(here);
        else if (latest.current.steps[k]?.cho) setRest(here);
        else pause = setTimeout(() => alive && setAt({ id, k: k + 1, run }), 250);
      });
    });
    return () => { alive = false; clearTimeout(pause); stop(); };
  }, [arrived, here, speaks, k, run, last, words, voice.id, voice.gioi, say, stop, hush, drop]);
  // Rời câu này thì bỏ tiếng đã tải.
  useEffect(() => () => drop(() => false), [lesson.id, drop]);

  // Báo cho thanh bên: cô đang ở nhà hay đã ra ngoài, và đang nói gì.
  const again = useCallback(() => setAt((a) => ({ id: latest.current.id, k: 0, run: a.id === latest.current.id ? a.run + 1 : 1 })), []);
  const talking = !!now && !waiting;
  const hasVoice = canSpeak && !!lesson.read;
  const mute = useCallback(() => setLoud((v) => !v), []);
  const sound = useMemo(() => (hasVoice ? { on: loud, waiting, toggle: mute } : null), [hasVoice, loud, waiting, mute]);
  useEffect(() => {
    if (wide === null) return;
    setGuide({ out, pose: goal === null && talking ? step.pose : null, say: !out && goal === null ? words : null, talking: talking && !out, again: !out && goal !== null ? again : null, sound });
  }, [setGuide, wide, out, goal, words, talking, step.pose, again, sound]);
  // Nhớ lựa chọn tắt/bật tiếng cho cả trang.
  const first = useRef(true);
  useEffect(() => { if (first.current) first.current = false; else setAloud(loud); }, [loud, setAloud]);
  useEffect(() => () => setGuide(null), [setGuide]);

  const inside = !!wide;
  return (
    <>
      <p className="sr-only" role="status">{lesson.steps.map((s) => fill(s.say, voice.gioi)).join(" ")}</p>
      {out && inside && <i className="co-mark" ref={mark} aria-hidden="true" style={spot?.look} />}
      {out && (
        <div className={`co-giang ${inside ? "in-text" : "on-top"}${inside && spot?.flip ? " flip" : ""}${walking ? " walking" : ""}${talking ? " talking" : ""}`} ref={body} style={inside ? { transform: `translate(${spot?.x ?? -999}px, ${spot?.y ?? 0}px)` } : undefined}>
          {!inside && <i className="co-mark" ref={mark} aria-hidden="true" />}
          <span className="co-figure"><Teacher gender={voice.gioi} legs={inside} pose={walking ? "nghi" : step.pose} aim={walking || step.pose !== "chi" || step.at === null ? null : inside ? spot?.aim : { ra: 34, rf: -14 }} /></span>
          <div className="co-bubble" ref={bubble} style={inside && spot ? ({ maxWidth: spot.room, top: BUBBLE_MID - 8 - spot.tail, "--tail": `${spot.tail}px`, [spot.flip ? "left" : "right"]: W - 34 } as CSSProperties) : undefined}>
            <p aria-hidden="true">{words}</p>
            <div className="co-acts">
              {done === here
                ? <>
                  <button type="button" onClick={again}><Icon as={RefreshCw} />Nói lại</button>
                  {lesson.chuaHieu && <button type="button" disabled={lesson.chuaHieu.busy} onClick={lesson.chuaHieu.again}>{lesson.chuaHieu.busy ? "Đợi chút…" : lesson.chuaHieu.het ? "Cách khác" : "Chưa hiểu"}</button>}
                </>
                : k < last && <button type="button" className={rest === here ? "co-next" : undefined} onClick={() => setAt({ id: lesson.id, k: k + 1, run })}>Tiếp<Icon as={ArrowRight} /></button>}
              {onBack && <button type="button" className="co-back" onClick={onBack}><Icon as={ArrowLeft} />Câu hỏi</button>}
              {sound && <SoundButton sound={sound} />}
            </div>
          </div>
        </div>
      )}
    </>
  );
}

/**
 * Chỗ đứng cạnh câu `i`: thử ngay dưới, ngay trên câu đó và dưới các câu đang khoanh khác, mỗi chỗ thử quay mặt sang phải
 * rồi sang trái. Trước hết không che chỗ khoanh, rồi đứng sát câu, que với tới, không đứng lên tên bài, rồi che ít chữ nhất.
 */
function standIn(host: HTMLElement, art: HTMLElement, talk: HTMLElement, i: number, lesson: Lesson, id: string): Spot {
  const o = host.getBoundingClientRect();
  const a = art.getBoundingClientRect();
  const min = a.left - o.left + 6;
  const max = a.right - o.left - 12;
  const room = o.top - a.top + art.scrollTop;
  const width = fitBubble(talk, Math.round(clamp(o.width * 0.42, 150, 230)));
  talk.style.maxWidth = `${width}px`;
  const tall = talk.offsetHeight;
  const wide = talk.offsetWidth;
  // Bong bóng một dòng thì hạ xuống ngang miệng, cao hơn thì mép trên gần đỉnh đầu.
  const high = Math.max(4, Math.round(BUBBLE_MID - tall / 2));
  const lines = Array.from({ length: host.querySelectorAll("[data-sentence]").length }, (_, n) => sentenceLines(host, n));
  const keep = [...new Set([...lesson.ring, i])].flatMap((n) => lines[n] ?? []);
  const own = lesson.one ? keep : lines[i] ?? [];
  const door = min - W - 20;
  const first = own[0] ?? { l: 0, r: o.width, t: 0, b: 0 };
  const end = own[own.length - 1] ?? first;
  const rows = [{ y: end.b + 4, line: end, ty: end.b }, { y: first.t - H - 4, line: first, ty: first.t }, ...keep.filter((q) => q.b > end.b).map((q) => ({ y: q.b + 4, line: end, ty: end.b }))];
  let best: Spot | null = null;
  let least = Infinity;
  rows.forEach(({ y, line, ty }, n) => {
    if (n === 1 && y + room < 8) return;
    for (const flip of [false, true]) {
      const hand = flip ? 18 : 132;
      const left = flip ? W - 34 : 34 - wide;
      const lo = min - Math.min(left, 20);
      const hi = Math.max(lo, max - Math.max(left + wide, W - 20));
      const x = clamp((line.l + line.r) / 2 - hand, lo, hi);
      const tx = clamp(x + hand, line.l + 10, Math.max(line.l + 10, line.r - 10));
      const parts = [{ l: x + 24, r: x + W - 24, t: y, b: y + H }, { l: x + left, r: x + left + wide, t: y + high, b: y + high + tall }];
      const over = (all: typeof keep) => all.reduce((sum, q) => sum + parts.reduce((s, p) => s + Math.max(0, Math.min(q.r, p.r) - Math.max(q.l, p.l)) * Math.max(0, Math.min(q.b, p.b - 4) - Math.max(q.t, p.t + 4)), 0), 0);
      const cost = over(keep) * 1000 + Math.abs(x + hand - tx) * 60 + over(lines.flat()) / 10 + n * 200 + (y < 0 ? 4000 : 0) + Math.min(Math.abs(ty - y), Math.abs(ty - y - H)) * 30;
      if (cost >= least) continue;
      least = cost;
      const reach = (tx - x) / S;
      const top = Math.min(y, first.t) - 12;
      best = {
        for: id, x: Math.round(x), y: Math.round(y), flip, door: Math.round(door), tail: BUBBLE_MID - 8 - high, room: width,
        look: { top, height: Math.max(y + H, end.b) + 12 - top }, aim: aimAt(flip ? W / S - reach : reach, (ty - y) / S),
      };
    }
  });
  return best!;
}
