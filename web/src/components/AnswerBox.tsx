import { useLayoutEffect, useRef } from "react";

/**
 * Ô viết tự luận: lúc đầu cao đúng một dòng, em gõ đến đâu giãn đến đó nên không phải cuộn trong ô.
 */
export function AnswerBox({ label, value, onChange, disabled, id, placeholder = "Viết câu trả lời của em…", describedBy }: {
  label: string;
  value: string;
  onChange: (text: string) => void;
  disabled?: boolean;
  id?: string;
  placeholder?: string;
  describedBy?: string;
}) {
  const ref = useRef<HTMLTextAreaElement>(null);
  const fit = () => {
    const el = ref.current;
    if (!el) return;
    el.style.height = "auto";
    const border = el.offsetHeight - el.clientHeight;
    if (el.scrollHeight) el.style.height = `${el.scrollHeight + border}px`;
  };
  useLayoutEffect(fit, [value]);
  // Đổi bề ngang (kéo hai cột, xoay máy, đổi cỡ chữ) thì chữ xuống dòng khác đi.
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el || typeof ResizeObserver === "undefined") return;
    let width = 0;
    const ro = new ResizeObserver(([e]) => {
      if (Math.abs(e.contentRect.width - width) < 1) return;
      width = e.contentRect.width;
      fit();
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);
  return (
    <textarea
      ref={ref}
      id={id}
      className="lines"
      rows={1}
      aria-label={label}
      aria-describedby={describedBy}
      placeholder={placeholder}
      value={value}
      disabled={disabled}
      maxLength={2000}
      onChange={(e) => onChange(e.target.value)}
    />
  );
}
