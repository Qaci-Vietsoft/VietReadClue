import { useCallback, useState, type CSSProperties } from "react";

/**
 * Cỡ chữ của văn bản và câu hỏi trên màn luyện và màn làm đề. Lưu trên máy (không cần tài khoản),
 * áp bằng biến CSS `--rc-scale` nên vị trí nút "Tô căn cứ" (tính theo toạ độ thật) không lệch.
 */
const KEY = "readclue.textScale";
export const TEXT_SCALES = [0.85, 0.92, 1, 1.1, 1.2, 1.35, 1.5] as const;

function load(): number {
  try {
    const v = Number(localStorage.getItem(KEY));
    return (TEXT_SCALES as readonly number[]).includes(v) ? v : 1;
  } catch {
    return 1;
  }
}

export function useTextScale() {
  const [scale, setScale] = useState(load);
  const set = useCallback((v: number) => {
    setScale(v);
    try {
      localStorage.setItem(KEY, String(v));
    } catch {
      /* chế độ riêng tư: vẫn đổi cỡ chữ trong phiên này */
    }
  }, []);
  return [scale, set] as const;
}

/** Đặt lên phần tử gốc của trang để mọi văn bản và câu hỏi bên trong theo cỡ chữ đã chọn. */
export function scaleStyle(scale: number): CSSProperties {
  return { "--rc-scale": scale } as CSSProperties;
}

export function TextSizeControl({ scale, onChange }: { scale: number; onChange: (v: number) => void }) {
  const steps = TEXT_SCALES as readonly number[];
  const i = steps.indexOf(scale);
  return (
    <div className="text-size" role="group" aria-label="Cỡ chữ">
      <span className="muted small text-size-label">Cỡ chữ</span>
      <button type="button" className="btn sm" onClick={() => onChange(steps[i - 1])} disabled={i <= 0} aria-label="A−, chữ nhỏ hơn">
        <span aria-hidden="true" style={{ fontSize: "0.85em" }}>A−</span>
      </button>
      <button type="button" className="btn sm ghost text-size-value" onClick={() => onChange(1)} aria-label={`Cỡ chữ ${Math.round(scale * 100)}%, bấm để về mặc định`}>
        {Math.round(scale * 100)}%
      </button>
      <button type="button" className="btn sm" onClick={() => onChange(steps[i + 1])} disabled={i >= steps.length - 1} aria-label="A+, chữ to hơn">
        <span aria-hidden="true" style={{ fontSize: "1.15em" }}>A+</span>
      </button>
    </div>
  );
}
