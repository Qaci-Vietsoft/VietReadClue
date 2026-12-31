import type { CSSProperties, ReactNode } from "react";

/** Vòng tròn tiến độ (0–1), con số nằm giữa. Vòng chỉ để trang trí: chữ bên trong đã nói đủ kết quả. */
export function Ring({ value, size = 104, color, children }: { value: number; size?: number; color?: string; children: ReactNode }) {
  const v = Math.min(1, Math.max(0, value));
  const style = { "--ring": `${size}px`, ...(color && { "--ring-color": color }) } as CSSProperties;
  return (
    <div className="ring" style={style}>
      <svg viewBox="0 0 100 100" aria-hidden="true" focusable="false">
        <circle className="ring-track" cx="50" cy="50" r="44" fill="none" strokeWidth="10" />
        {v > 0 && <circle className="ring-value" cx="50" cy="50" r="44" fill="none" strokeWidth="10" pathLength={100} strokeDasharray={`${v * 100} 100`} />}
      </svg>
      <div className="ring-text">{children}</div>
    </div>
  );
}
