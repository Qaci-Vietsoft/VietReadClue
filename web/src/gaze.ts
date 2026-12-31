/** Người dùng xin giảm chuyển động (hoặc môi trường không cho biết) thì hình đứng yên. */
export const calm = () => typeof matchMedia === "undefined" || matchMedia("(prefers-reduced-motion: reduce)").matches;

const clamp = (v: number) => Math.max(-1, Math.min(1, v));

/** Hướng nhìn từ mắt tới một điểm: -1 đến 1 theo mỗi chiều, gần thì liếc nhẹ, xa thì liếc hết. */
export const lookAt = (eye: { x: number; y: number }, at: { x: number; y: number }) => ({ x: clamp((at.x - eye.x) / 260), y: clamp((at.y - eye.y) / 220) });

/**
 * Mắt thầy cô ảo nhìn theo con trỏ, theo chỗ em chạm, và theo ô em đang viết. Không động gì 5 giây thì nhìn thẳng lại.
 * Một bộ nghe cho mọi hình `.teacher` trên trang; ghi thẳng `--ex`, `--ey` nên React không phải vẽ lại.
 */
export function followGaze(): () => void {
  if (calm()) return () => {};
  let target: { x: number; y: number } | null = null;
  let raf = 0;
  let idle: ReturnType<typeof setTimeout> | undefined;
  const paint = () => {
    raf = 0;
    document.querySelectorAll<SVGSVGElement>("svg.teacher").forEach((el) => {
      const r = el.getBoundingClientRect();
      if (!r.width) return;
      // Mắt ở khoảng 28% chiều cao hình.
      const g = target ? lookAt({ x: r.left + r.width / 2, y: r.top + r.height * 0.28 }, target) : { x: 0, y: 0 };
      // Cô quay mặt sang trái là hình lật gương: hướng ngang phải đổi dấu.
      el.style.setProperty("--ex", (el.closest(".flip") ? -g.x : g.x).toFixed(2));
      el.style.setProperty("--ey", g.y.toFixed(2));
    });
  };
  const aim = (t: typeof target) => {
    target = t;
    raf ||= requestAnimationFrame(paint);
    clearTimeout(idle);
    if (t) idle = setTimeout(() => aim(null), 5000);
  };
  const onPointer = (e: PointerEvent) => aim({ x: e.clientX, y: e.clientY });
  const onField = (e: Event) => {
    if (!(e.target instanceof HTMLElement) || !e.target.matches("textarea, input")) return;
    const r = e.target.getBoundingClientRect();
    aim({ x: r.left + r.width / 2, y: r.top + r.height / 2 });
  };
  const onLeave = () => aim(null);
  const on = { passive: true } as const;
  window.addEventListener("pointermove", onPointer, on);
  window.addEventListener("pointerdown", onPointer, on);
  document.addEventListener("focusin", onField);
  document.addEventListener("input", onField);
  document.documentElement.addEventListener("pointerleave", onLeave);
  return () => {
    cancelAnimationFrame(raf);
    clearTimeout(idle);
    window.removeEventListener("pointermove", onPointer);
    window.removeEventListener("pointerdown", onPointer);
    document.removeEventListener("focusin", onField);
    document.removeEventListener("input", onField);
    document.documentElement.removeEventListener("pointerleave", onLeave);
  };
}
