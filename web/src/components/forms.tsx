import { useState } from "react";
import { Link } from "react-router-dom";
import { ArrowLeft, Icon } from "./icons";

/**
 * Báo lỗi theo từng ô: nút gửi luôn bấm được, bấm khi còn thiếu thì ghi lỗi ngay dưới ô và đưa con
 * trỏ tới ô đầu tiên cần sửa. `errors` xếp theo thứ tự trên màn hình, khoá là `id` của ô.
 */
export function useFieldErrors(errors: Record<string, string | null | undefined | false>) {
  const [tried, setTried] = useState(false);
  const bad = Object.entries(errors).filter(([, e]) => e);
  return {
    /** Đủ thì `true`. Thiếu thì hiện lỗi, chuyển tới ô đầu tiên và trả `false`. */
    check: () => {
      if (bad.length === 0) return true;
      setTried(true);
      document.getElementById(bad[0][0])?.focus();
      return false;
    },
    /** Thuộc tính gắn vào ô nhập. */
    aria: (id: string, describedBy?: string) => {
      const on = tried && !!errors[id];
      return { "aria-invalid": on || undefined, "aria-describedby": [describedBy, on && `loi-${id}`].filter(Boolean).join(" ") || undefined };
    },
    message: (id: string) => (tried && errors[id] ? <span id={`loi-${id}`} className="small bad-text field-error">{errors[id]}</span> : null),
  };
}

/** Lối quay lại đầu trang. */
export function BackLink({ to, children, className = "" }: { to: string; children: string; className?: string }) {
  return <Link to={to} className={`back-link small ${className}`}><Icon as={ArrowLeft} />{children}</Link>;
}
