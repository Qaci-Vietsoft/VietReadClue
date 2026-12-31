import { useLayoutEffect, useState, type RefObject } from "react";

export interface Box { l: number; t: number; r: number; b: number }

/** Gộp các mảnh chữ thành từng dòng (một câu có thể xuống dòng, một dòng có thể gồm nhiều mảnh). */
export function linesOf(rects: Box[]): Box[] {
  const out: Box[] = [];
  for (const x of rects) {
    if (x.r - x.l < 1) continue;
    const last = out[out.length - 1];
    if (last && x.t < (last.t + last.b) / 2 + (last.b - last.t) * 0.2) {
      last.l = Math.min(last.l, x.l);
      last.r = Math.max(last.r, x.r);
      last.t = Math.min(last.t, x.t);
      last.b = Math.max(last.b, x.b);
    } else out.push({ ...x });
  }
  return out;
}

type Point = [number, number];

/**
 * Đường bao quanh các dòng, theo chiều kim đồng hồ. Thơ hoặc cả đoạn thì là một khung; câu văn xuôi bắt đầu và kết
 * thúc giữa dòng thì đường bao gấp khúc đúng chỗ đó, để không khoanh nhầm câu bên cạnh.
 */
export function outline(lines: Box[], whole: boolean, pad = 6): Point[][] {
  if (lines.length === 0) return [];
  const box = (b: Box): Point[] => [[b.l - pad, b.t - 2], [b.r + pad, b.t - 2], [b.r + pad, b.b + 2], [b.l - pad, b.b + 2]];
  const all = { l: Math.min(...lines.map((x) => x.l)), r: Math.max(...lines.map((x) => x.r)), t: lines[0].t, b: lines[lines.length - 1].b };
  if (whole) return [box(all)];
  if (lines.length === 1) return [box({ ...all, l: all.l + pad - 3, r: all.r - pad + 3 })];
  const first = lines[0];
  const last = lines[lines.length - 1];
  // Hai dòng không chạm nhau (nửa cuối dòng trên, nửa đầu dòng dưới): khoanh riêng từng dòng.
  if (lines.length === 2 && last.r < first.l) return [box(first), box(last)];
  const near = 14;
  const x0 = first.l - all.l < near ? all.l : first.l + pad - 3;
  const x1 = all.r - last.r < near ? all.r : last.r - pad + 3;
  const pts: Point[] = [[x0 - pad, first.t - 2], [all.r + pad, first.t - 2]];
  if (x1 === all.r) pts.push([all.r + pad, all.b + 2]);
  else pts.push([all.r + pad, last.t], [x1 + pad, last.t], [x1 + pad, all.b + 2]);
  pts.push([all.l - pad, all.b + 2]);
  if (x0 !== all.l) pts.push([all.l - pad, first.b], [x0 - pad, first.b]);
  return [pts];
}

/** Nét bút: bo góc, cạnh dài hơi cong, cuối nét chờm qua đầu nét như khoanh tay. */
export function stroke(pts: Point[]): string {
  const n = pts.length;
  const f = (v: number) => Math.round(v * 10) / 10;
  const toward = (a: Point, b: Point, d: number): Point => {
    const len = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
    const k = Math.min(d, len / 2) / len;
    return [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k];
  };
  const R = 12;
  const start = toward(pts[0], pts[1], R);
  let d = `M${f(start[0])} ${f(start[1])}`;
  for (let i = 1; i <= n; i++) {
    const p = pts[i % n];
    const prev = pts[i - 1];
    const next = pts[(i + 1) % n];
    const a = toward(p, prev, R);
    const b = toward(p, next, R);
    // Cong nhẹ ra ngoài (bên trái hướng đi, vì đi theo chiều kim đồng hồ).
    const len = Math.hypot(a[0] - prev[0], a[1] - prev[1]) || 1;
    const bow = Math.min(3, len * 0.012);
    d += ` Q${f((prev[0] + a[0]) / 2 + ((a[1] - prev[1]) / len) * bow)} ${f((prev[1] + a[1]) / 2 - ((a[0] - prev[0]) / len) * bow)} ${f(a[0])} ${f(a[1])}`;
    d += ` Q${f(p[0])} ${f(p[1])} ${f(b[0])} ${f(b[1])}`;
  }
  const tail = toward(pts[0], pts[1], 46);
  return `${d} L${f(tail[0])} ${f(tail[1] - 4)}`;
}

/** Các câu liền nhau trong cùng một đoạn đi chung một vòng. */
export function groupsOf(at: number[], paraOf: (i: number) => number | undefined): number[][] {
  const out: number[][] = [];
  for (const i of [...new Set(at)].sort((a, b) => a - b)) {
    const last = out[out.length - 1];
    if (last && last[last.length - 1] === i - 1 && paraOf(i) === paraOf(i - 1)) last.push(i);
    else out.push([i]);
  }
  return out;
}

/** Các dòng chữ của câu `i`, tính từ góc trên trái của `host`. */
export function sentenceLines(host: HTMLElement, i: number): Box[] {
  const o = host.getBoundingClientRect();
  const rects = Array.from(host.querySelector(`[data-sentence="${i}"]`)?.getClientRects?.() ?? []);
  return linesOf(rects.map((r) => ({ l: r.left - o.left, r: r.right - o.left, t: r.top - o.top, b: r.bottom - o.top })));
}

/**
 * Cô khoanh bút trong văn bản `box`, mỗi nhóm câu một vòng; nhóm mới thêm thì chỉ vòng đó chạy nét. Nét chỉ để nhìn:
 * lời cô đã nói khoanh chỗ nào.
 */
export function PenRing({ box, groups, whole }: { box: RefObject<HTMLElement>; groups: number[][]; whole: boolean }) {
  const [rings, setRings] = useState<{ key: string; paths: string[] }[]>([]);
  const key = groups.map((g) => g.join(",")).join(";");
  useLayoutEffect(() => {
    const host = box.current;
    if (!host || !key) return setRings([]);
    const draw = () => setRings(key.split(";").map((g) => ({
      key: g,
      paths: outline(linesOf(g.split(",").flatMap((i) => sentenceLines(host, Number(i)))), whole).map(stroke),
    })));
    draw();
    // Đổi cỡ chữ, kéo thanh giữa, xoay máy: chữ chạy lại dòng thì vòng khoanh vẽ lại theo.
    if (typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(draw);
    ro.observe(host);
    return () => ro.disconnect();
  }, [box, key, whole]);
  if (rings.length === 0) return null;
  return (
    <svg className="pen-ring" aria-hidden="true" focusable="false">
      {rings.flatMap((g) => g.paths.map((d, i) => <path key={`${g.key}-${i}`} d={d} pathLength={1} style={{ animationDelay: `${i * 0.35}s` }} />))}
    </svg>
  );
}
