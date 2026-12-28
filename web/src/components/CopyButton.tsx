import { useEffect, useState } from "react";
import { Check, Copy, Icon } from "./icons";

/** Chép chữ vào bộ nhớ tạm và báo đã chép. Trình duyệt chặn thì báo để người dùng tự chọn chữ mà chép. */
export function CopyButton({ text, label, primary = false, disabled = false }: { text: string; label: string; primary?: boolean; disabled?: boolean }) {
  const [state, setState] = useState<"idle" | "done" | "failed">("idle");
  useEffect(() => {
    if (state === "idle") return;
    const t = window.setTimeout(() => setState("idle"), 2500);
    return () => window.clearTimeout(t);
  }, [state]);
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setState("done");
    } catch {
      setState("failed");
    }
  };
  return (
    <>
      <button type="button" className={`btn${primary ? " primary" : ""}`} onClick={copy} disabled={disabled}>
        <Icon as={state === "done" ? Check : Copy} />{state === "done" ? "Đã chép" : label}
      </button>
      <span className={state === "failed" ? "small" : "sr-only"} role="status">
        {state === "done" ? "Đã chép" : state === "failed" ? "Trình duyệt chặn chép. Hãy bôi đen chữ rồi chép." : ""}
      </span>
    </>
  );
}
