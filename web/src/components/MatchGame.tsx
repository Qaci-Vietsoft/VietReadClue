import { useLayoutEffect, useRef, useState } from "react";
import { Check, Icon } from "./icons";

/** Đảo cột phải theo cách cố định: không có cặp nào nằm sẵn ngang nhau. */
export const shuffled = (n: number) => Array.from({ length: n }, (_, i) => (i + Math.floor(n / 2)) % n);

/** Trò nối: bấm một ô bên trái rồi một ô bên phải. Đúng thì có đường nối, sai thì ô rung nhẹ, không trừ điểm. */
export function MatchGame({ pairs, heads, onDone, onWrong }: { pairs: [string, string][]; heads: [string, string]; onDone: () => void; onWrong?: () => void }) {
  const [left, setLeft] = useState<number | null>(null);
  const [done, setDone] = useState<number[]>([]);
  const [wrong, setWrong] = useState<number | null>(null);
  const [say, setSay] = useState("Em bấm một ô bên trái, rồi bấm ô hợp với nó bên phải.");
  const box = useRef<HTMLDivElement>(null);
  const [wires, setWires] = useState<{ k: number; d: string }[]>([]);
  const order = shuffled(pairs.length);

  useLayoutEffect(() => {
    const el = box.current;
    if (!el) return;
    const draw = () => {
      const b = el.getBoundingClientRect();
      setWires(done.map((k) => {
        const a = el.querySelector(`[data-a="${k}"]`)!.getBoundingClientRect();
        const c = el.querySelector(`[data-b="${k}"]`)!.getBoundingClientRect();
        const [x1, y1, x2, y2] = [a.right - b.left, a.top + a.height / 2 - b.top, c.left - b.left, c.top + c.height / 2 - b.top];
        const m = (x1 + x2) / 2;
        return { k, d: `M${x1} ${y1}C${m} ${y1} ${m} ${y2} ${x2} ${y2}` };
      }));
    };
    draw();
    if (typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(draw);
    ro.observe(el);
    return () => ro.disconnect();
  }, [done]);

  const pick = (k: number) => {
    if (left === null) return setSay("Em bấm một ô bên trái trước nhé.");
    if (k !== left) {
      setWrong(k);
      onWrong?.();
      setSay(`“${pairs[left][0]}” chưa hợp với “${pairs[k][1]}”. Em thử ô khác nhé.`);
      return;
    }
    const next = [...done, k];
    setDone(next);
    setLeft(null);
    setWrong(null);
    setSay(next.length === pairs.length ? `Em đã nối đủ cả ${pairs.length} cặp.` : `Đúng rồi: “${pairs[k][0]}” đi với “${pairs[k][1]}”.`);
    if (next.length === pairs.length) onDone();
  };

  return (
    <div className="match">
      <div className="match-board" ref={box}>
        <svg className="match-wires" aria-hidden="true">{wires.map((w) => <path key={w.k} d={w.d} pathLength={1} />)}</svg>
        <div role="group" aria-label={heads[0]}>
          <b>{heads[0]}</b>
          {pairs.map(([a], k) => (
            <button key={k} type="button" data-a={k} disabled={done.includes(k)} aria-pressed={left === k} className={done.includes(k) ? "ok" : ""} onClick={() => { setLeft(k); setWrong(null); }}>
              {a}{done.includes(k) && <Icon as={Check} />}
            </button>
          ))}
        </div>
        <div role="group" aria-label={heads[1]}>
          <b>{heads[1]}</b>
          {order.map((k) => (
            <button key={k} type="button" data-b={k} disabled={done.includes(k)} className={done.includes(k) ? "ok" : wrong === k ? "no" : ""} onAnimationEnd={() => setWrong(null)} onClick={() => pick(k)}>
              {pairs[k][1]}{done.includes(k) && <Icon as={Check} />}
            </button>
          ))}
        </div>
      </div>
      <p role="status" className="match-say">{say}</p>
    </div>
  );
}
