import { useEffect, useRef, useState } from "react";
import { calm } from "../gaze";

/** Con số chạy từ giá trị trước tới giá trị mới trong khoảng một giây. Trình đọc màn hình chỉ nghe số cuối. */
export function CountUp({ value, format }: { value: number; format: (v: number) => string }) {
  const [shown, setShown] = useState(() => (calm() ? value : 0));
  const from = useRef(shown);
  useEffect(() => {
    if (calm()) return setShown(value);
    const start = performance.now();
    const a = from.current;
    let raf = requestAnimationFrame(function step(t) {
      const k = Math.min(1, Math.max(0, (t - start) / 900));
      from.current = a + (value - a) * (1 - (1 - k) ** 3);
      setShown(k === 1 ? value : from.current);
      if (k < 1) raf = requestAnimationFrame(step);
    });
    return () => cancelAnimationFrame(raf);
  }, [value]);
  if (shown === value) return <>{format(value)}</>;
  return <><span aria-hidden="true">{format(shown)}</span><span className="sr-only">{format(value)}</span></>;
}
