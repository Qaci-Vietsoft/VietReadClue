// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { CompanionPanel, SideCompanion } from "./components/Companion";
import { CompanionProvider, momentOf, useCompanion, useCompanionPlace } from "./companion";
import { lookAt } from "./gaze";
import { COMPANION_APPROVED } from "./giang";
import { beatOf, toPcm16 } from "./record";
import { ServerStatusProvider } from "./serverStatus";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const script = JSON.parse(readFileSync("public/giang/dong-hanh/bai.json", "utf8"));
const PASSAGE = { id: "p1", title: "Thu điếu", sentences: [{ text: "Ao thu lạnh lẽo nước trong veo," }, { text: "Một chiếc thuyền câu bé tẻo teo." }] };

function Page() {
  useCompanionPlace({ o: "sua", passage: PASSAGE, questionId: "q1", lanLam: "l1" });
  const { react } = useCompanion();
  return <button type="button" onClick={() => react("kq-tot")}>nộp</button>;
}

let host: HTMLDivElement;
let root: Root;
let players: { src: string }[];
let calls: { url: string; body: unknown }[];
let reply: unknown;
const btn = (name: string) => [...host.querySelectorAll("button")].find((b) => b.textContent?.includes(name) || b.getAttribute("aria-label")?.includes(name))!;
const click = (el: Element) => act(async () => { el.dispatchEvent(new MouseEvent("click", { bubbles: true })); });

async function open(health: object, path = "/luyen/p1", page = <Page />) {
  vi.stubGlobal("fetch", vi.fn(async (u: string, init?: RequestInit) => {
    calls.push({ url: u, body: init?.body ? JSON.parse(String(init.body)) : null });
    const body = u.endsWith("bai.json") ? script : u.endsWith("nhip.json") ? Object.fromEntries(script.loi.map((l: { id: string }) => [l.id, { dai: 2, mieng: "05" }])) : u.endsWith("/api/health") ? { status: "ok", ...health } : u.endsWith("/api/hoi-co") ? reply : u.includes("/tieng?") ? { ok: true } : { ok: true };
    return new Response(JSON.stringify(body), { headers: { "content-type": "application/json" } });
  }));
  await act(async () => root.render(<MemoryRouter initialEntries={[path]}><ServerStatusProvider><CompanionProvider><SideCompanion />{page}<CompanionPanel /></CompanionProvider></ServerStatusProvider></MemoryRouter>));
  await act(async () => { await new Promise((r) => setTimeout(r, 20)); });
}
async function type(text: string) {
  const el = host.querySelector<HTMLInputElement>("#cau-hoi-co")!;
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(el, text);
    el.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await click(btn("Gửi"));
}

beforeEach(() => {
  localStorage.clear();
  players = [];
  calls = [];
  vi.stubGlobal("Audio", class {
    src = ""; currentTime = 0;
    constructor() { players.push(this); }
    play() { return Promise.resolve(); }
    pause() {}
  });
  host = document.body.appendChild(document.createElement("div"));
  root = createRoot(host);
});
afterEach(() => { act(() => root.unmount()); host.remove(); vi.unstubAllGlobals(); });

describe("người đi cùng", () => {
  it("bản thật chỉ hiện khi lời đã duyệt, và cờ duyệt khớp với tệp lời", async () => {
    expect(COMPANION_APPROVED).toBe(script.duyet !== null);
    await open({ demo: false, tutor: false });
    expect(!!host.querySelector(".side-pal")).toBe(COMPANION_APPROVED);
    expect(calls.some((c) => c.url.includes("dong-hanh"))).toBe(COMPANION_APPROVED);
  });

  it("đang làm đề thì vắng mặt", async () => {
    await open({ demo: true, tutor: true }, "/de-thi/d1", <p>đề</p>);
    expect(host.querySelector(".side-pal")).toBeNull();
  });

  it("hỏi về bài: gửi đúng bài và câu đang sửa, hiện câu làm chỗ dựa, báo sai thì gỡ lời đó", async () => {
    reply = { id: "h1", loai: "tra_loi", loi: "Tẻo teo là rất nhỏ.", cau: 1, so_doan: 1 };
    await open({ demo: true, tutor: true });
    await click(btn("Hỏi cô Mây"));
    await type("tẻo teo là gì ạ");
    expect(calls.find((c) => c.url.endsWith("/api/hoi-co"))?.body).toMatchObject({ passage_id: "p1", question_id: "q1", lan_lam: "l1", hoi: "tẻo teo là gì ạ", thay: false });
    expect(host.querySelector(".pal-turn")?.textContent).toContain("Tẻo teo là rất nhỏ.");
    expect(host.querySelector(".pal-from q")?.textContent).toBe(PASSAGE.sentences[1].text);
    await click(btn("nói chưa đúng"));
    expect(calls.some((c) => c.url.endsWith("/api/hoi-co/h1/bao-sai"))).toBe(true);
    expect(host.querySelector(".pal-turn")?.textContent).not.toContain("Tẻo teo là rất nhỏ.");
  });

  it("máy chủ chưa bật hỏi đáp thì chỉ còn câu soạn sẵn", async () => {
    await open({ demo: true, tutor: false });
    await click(btn("Hỏi cô Mây"));
    expect(host.querySelector("#cau-hoi-co")).toBeNull();
    const q = script.loi.find((l: { o?: string }) => l.o === "sua");
    await click(btn(q.hoi));
    await act(async () => { await new Promise((r) => setTimeout(r, 10)); });
    expect(players[0].src).toContain(`/giang/dong-hanh/bac-nu/${q.id}.m4a?v=`);
  });

  it("bấm lại câu hỏi nhanh thì nghe lời khác; hết lời soạn sẵn thì AI trả lời, kèm những lời đã nghe", async () => {
    const q = script.loi.find((l: { o?: string }) => l.o === "sua");
    reply = { id: "h2", loai: "tra_loi", loi: "Em xem lại câu thứ hai nhé.", cau: 1, so_doan: 1 };
    await open({ demo: true, tutor: true });
    await click(btn("Hỏi cô Mây"));
    for (let i = 0; i < 1 + q.khac.length; i++) await click(btn(q.hoi));
    const said = () => [...host.querySelectorAll(".pal-turn .pal-say > p:first-child")].map((p) => p.textContent);
    expect(said()).toEqual([q.loi, ...q.khac.map((k: { loi: string }) => k.loi)]);
    await click(btn(q.hoi));
    const sent = calls.find((c) => c.url.endsWith("/api/hoi-co"))?.body as { hoi: string; da_noi: string[] };
    expect(sent.hoi).toBe(q.hoi);
    expect(sent.da_noi).toEqual([q.loi, ...q.khac.map((k: { loi: string }) => k.loi)]);
    expect(new Set(said()).size).toBe(said().length);
  });

  it("không hỏi được AI thì câu hỏi nhanh nói hết các cách rồi rút đi, không nhắc lại lời cũ", async () => {
    const q = script.loi.find((l: { o?: string }) => l.o === "sua");
    await open({ demo: true, tutor: false });
    await click(btn("Hỏi cô Mây"));
    const chip = () => [...host.querySelectorAll(".pal-quick button")].find((b) => b.textContent === q.hoi);
    for (let i = 0; i < 1 + q.khac.length; i++) await click(chip()!);
    expect(chip()).toBeUndefined();
    expect(host.querySelectorAll(".pal-turn")).toHaveLength(1 + q.khac.length);
  });

  it("AI trả lời xong là cô đọc luôn, từng đoạn một; tắt tiếng thì chỉ hiện chữ", async () => {
    reply = { id: "h3", loai: "tra_loi", loi: "Tẻo teo là rất nhỏ. Em nhìn chữ thuyền nhé.", cau: 1, so_doan: 2 };
    vi.stubGlobal("OfflineAudioContext", class { decodeAudioData = async () => ({ getChannelData: () => new Float32Array(2400).fill(0.2), sampleRate: 24_000 }); });
    URL.createObjectURL = () => "blob:x";
    URL.revokeObjectURL = () => undefined;
    await open({ demo: true, tutor: true, voice: true });
    await click(btn("Hỏi cô Mây"));
    await type("tẻo teo là gì ạ");
    await act(async () => { await new Promise((r) => setTimeout(r, 20)); });
    expect(players[0].src).toBe("blob:x");
    expect(calls.filter((c) => c.url.includes("/tieng?")).map((c) => c.url)).toEqual([0, 1].map((n) => `/api/hoi-co/h3/tieng?giong=bac-nu&doan=${n}`));
    await click(btn("Tắt tiếng cô"));
    calls = [];
    await type("vì sao thế ạ");
    await act(async () => { await new Promise((r) => setTimeout(r, 20)); });
    expect(calls.some((c) => c.url.includes("/tieng?"))).toBe(false);
    expect(host.querySelectorAll(".pal-turn")).toHaveLength(2);
  });

  it("có kết quả thì đổi cử chỉ, nhưng chỉ nói khi em đã mở khung lần đầu", async () => {
    await open({ demo: true, tutor: false });
    await click(btn("nộp"));
    expect(host.querySelector(".side-pal .teacher")?.classList.contains("khen")).toBe(true);
    expect(players).toHaveLength(0);
    await click(btn("Hỏi cô Mây"));
    await click(btn("Đóng khung hỏi"));
    await click(btn("nộp"));
    await act(async () => { await new Promise((r) => setTimeout(r, 10)); });
    expect(players[0].src).toContain("kq-tot.m4a");
  });
});

describe("mắt, miệng, điểm", () => {
  it("mắt nhìn về phía con trỏ, xa mấy cũng không lệch khỏi khung mắt", () => {
    expect(lookAt({ x: 100, y: 100 }, { x: 100, y: 100 })).toEqual({ x: 0, y: 0 });
    expect(lookAt({ x: 100, y: 100 }, { x: 5000, y: -5000 })).toEqual({ x: 1, y: -1 });
  });
  it("miệng mở theo độ to của tiếng", () => {
    const rate = 1000;
    const s = Float32Array.from({ length: 1000 }, (_, i) => (i < 500 ? 0 : Math.sin(i)));
    const b = beatOf(s, rate);
    expect(b.dai).toBe(1);
    expect(b.mieng).toHaveLength(20);
    expect(b.mieng.slice(0, 10)).toBe("0000000000");
    expect(Number(b.mieng[15])).toBeGreaterThan(6);
    expect([...toPcm16(Float32Array.from([0, 1, -2]))]).toEqual([0, 32767, -32767]);
  });
  it("lời khi có điểm theo cùng thang với màu điểm", () => {
    expect([momentOf(1), momentOf(0.1)]).toEqual(["kq-tot", "kq-thap"]);
  });
});
