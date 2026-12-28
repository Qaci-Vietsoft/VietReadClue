import { act, type ReactNode } from "react";
import { createRoot } from "react-dom/client";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { ProgressProvider } from "./store";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

/** Dựng một trang ở đường dẫn cho trước (dùng trong test). Nhớ gọi `unmount`. */
export async function mountAt(path: string, route: string, page: ReactNode) {
  const el = document.createElement("div");
  document.body.appendChild(el);
  const root = createRoot(el);
  await act(async () => {
    root.render(
      <ProgressProvider>
        <MemoryRouter initialEntries={[path]}>
          <Routes>
            <Route path={route} element={page} />
            <Route path="*" element={<p>trang khác</p>} />
          </Routes>
        </MemoryRouter>
      </ProgressProvider>,
    );
  });
  await act(async () => {});
  return { el, text: () => el.textContent ?? "", unmount: () => act(() => { root.unmount(); el.remove(); }) };
}

export function button(el: HTMLElement, text: string): HTMLButtonElement {
  const b = [...el.querySelectorAll("button")].find((x) => x.textContent?.includes(text) || x.getAttribute("aria-label")?.includes(text));
  if (!b) throw new Error(`không thấy nút "${text}"`);
  return b;
}

export const click = (b: HTMLElement) => act(async () => b.click());

export async function type(el: HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement, value: string) {
  const proto = el instanceof HTMLTextAreaElement ? HTMLTextAreaElement : el instanceof HTMLSelectElement ? HTMLSelectElement : HTMLInputElement;
  const set = Object.getOwnPropertyDescriptor(proto.prototype, "value")!.set!;
  await act(async () => {
    set.call(el, value);
    el.dispatchEvent(new Event(el instanceof HTMLSelectElement ? "change" : "input", { bubbles: true }));
  });
}
