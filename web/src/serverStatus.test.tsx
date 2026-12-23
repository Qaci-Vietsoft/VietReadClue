// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { ClassPage } from "./pages/ClassPage";
import { GIVE_UP_MS, ServerBanner, ServerStatusProvider, SLOW_MS } from "./serverStatus";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

type Reply = { status: number; body: unknown } | "pending" | "offline";

let root: Root;
let host: HTMLDivElement;
let replies: Reply[] = [];
let resolvePending: ((r: { ok: boolean; status: number; json: () => Promise<unknown> }) => void) | null = null;

const healthy = (demo: boolean) => ({ status: 200, body: { ok: true, db: true, model: true, auth: null, demo, version: "abc1234" } });

beforeEach(() => {
  vi.useFakeTimers();
  replies = [];
  resolvePending = null;
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => {
      const r = replies.shift() ?? "pending";
      if (r === "offline") throw new TypeError("Failed to fetch");
      if (r === "pending") return new Promise((resolve) => { resolvePending = resolve; });
      return { ok: r.status < 400, status: r.status, json: async () => r.body };
    }),
  );
  localStorage.clear();
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

async function open(path = "/lop") {
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
  await act(async () => {
    root.render(
      <MemoryRouter initialEntries={[path]} future={{ v7_startTransition: true, v7_relativeSplatPath: true }}>
        <ServerStatusProvider>
          <ServerBanner />
          <ClassPage />
        </ServerStatusProvider>
      </MemoryRouter>,
    );
  });
}

const text = () => host.textContent ?? "";
const wait = (ms: number) => act(async () => { await vi.advanceTimersByTimeAsync(ms); });

describe("dải trạng thái máy chủ", () => {
  it("bản demo: hiện biểu ngữ dữ liệu giả lập, trang vào lớp hiện lời báo thay biểu mẫu", async () => {
    replies = [healthy(true)];
    await open();
    expect(text()).toContain("Dữ liệu giả lập · bản trình diễn");
    expect(text()).toContain("Đây là bản trình diễn");
    expect(host.querySelector("form")).toBeNull();
    expect(host.querySelector("#code")).toBeNull();
  });

  it("bản thường: không có biểu ngữ, vẫn có biểu mẫu vào lớp", async () => {
    replies = [healthy(false)];
    await open();
    await wait(SLOW_MS + 500);
    expect(text()).not.toContain("Dữ liệu giả lập");
    expect(text()).not.toContain("khởi động máy chủ");
    expect(host.querySelector("#code")).not.toBeNull();
  });

  it("máy chủ chưa trả lời sau 2 giây: hiện đang khởi động, trả lời rồi thì tắt", async () => {
    replies = ["pending"];
    await open();
    await wait(SLOW_MS - 200);
    expect(text()).not.toContain("khởi động máy chủ");
    await wait(400);
    expect(text()).toContain("Đang khởi động máy chủ");
    expect(host.querySelector('[role="status"]')?.textContent).toContain("10–20 giây");
    await act(async () => resolvePending?.({ ok: true, status: 200, json: async () => healthy(false).body }));
    expect(text()).not.toContain("khởi động máy chủ");
  });

  it("máy chủ lỗi thì hỏi lại, quá 60 giây thì báo chưa trả lời và cho thử lại", async () => {
    replies = Array.from({ length: 40 }, () => "offline" as const);
    await open();
    expect(text()).toContain("Đang khởi động máy chủ");
    await wait(GIVE_UP_MS + 5_000);
    expect(text()).toContain("Máy chủ chưa trả lời");
    replies = [healthy(true)];
    const retry = [...host.querySelectorAll("button")].find((b) => b.textContent?.includes("Thử lại"))!;
    await act(async () => retry.click());
    expect(text()).not.toContain("Máy chủ chưa trả lời");
    expect(text()).toContain("Dữ liệu giả lập");
  });
});
