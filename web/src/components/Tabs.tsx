import type { ReactNode } from "react";
import { moveFocus } from "./keys";

/** Hàng thẻ có bàn phím: Tab vào thẻ đang mở, mũi tên trái/phải đổi thẻ. Nội dung nằm trong `children`. */
export function Tabs<T extends string>({ id, label, tabs, value, onChange, children }: {
  id: string;
  label: string;
  tabs: readonly (readonly [T, string])[];
  value: T;
  onChange: (t: T) => void;
  children: ReactNode;
}) {
  return (
    <>
      <div className="tabs" role="tablist" aria-label={label} onKeyDown={(e) => moveFocus(e, '[role="tab"]')?.click()}>
        {tabs.map(([t, name]) => (
          <button key={t} type="button" role="tab" id={`${id}-${t}`} aria-controls={`${id}-panel`} aria-selected={value === t} tabIndex={value === t ? 0 : -1} onClick={() => onChange(t)}>
            {name}
          </button>
        ))}
      </div>
      <div className="stack" role="tabpanel" id={`${id}-panel`} aria-labelledby={`${id}-${value}`}>{children}</div>
    </>
  );
}
