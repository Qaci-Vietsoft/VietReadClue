// @vitest-environment jsdom
import { createHash } from "node:crypto";
import { readFileSync, statSync } from "node:fs";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { shuffled } from "../components/MatchGame";
import { captionAt, clipOf, lessonFor, lineAt, loadTrack, LESSONS, mouthAt, takeMark, type Beats, type Lesson, type Speech } from "../giang";
import { CompanionProvider } from "../companion";
import { ServerStatusProvider } from "../serverStatus";
import { ProgressProvider } from "../store";
import { CHOOSE_VOICE, fill, VOICES } from "../voices";
import { LiveLesson } from "./LiveLesson";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const read = (f: string) => JSON.parse(readFileSync(`public/giang/banh-troi-nuoc/${f}`, "utf8"));
const lesson: Lesson = read("bai.json");
const beats: Beats = read("bac-nu/nhip.json");
const POEM = ["Thân em vừa trắng lại vừa tròn,", "Bảy nổi ba chìm với nước non.", "Rắn nát mặc dầu tay kẻ nặn,", "Mà em vẫn giữ tấm lòng son."];
const said = (l: Lesson) => l.buoc.flatMap((b) => [b, b.thu, ...(b.ro_hon ?? []), b.xong, b.hoi?.khen, ...(b.hoi?.goi_y ?? [])]).filter((s): s is Speech => !!s);
/** Dấu của lời đã đọc, tính như `stamp` trong `scripts/dung-giong.py`. */
const stamp = (loi: string) => createHash("sha1").update(loi.replace(/[“”"]/g, "")).digest("hex").slice(0, 8);
const json = (path: string) => JSON.parse(readFileSync(`public/giang/${path}`, "utf8"));

describe("kịch bản và tiếng nói", () => {
  it.each([...LESSONS.map((l) => l.slug), "dong-hanh"])("%s: câu nào cũng có tiếng cô Mây miền Bắc, đọc đúng chữ đang hiện", (slug) => {
    const script = json(`${slug}/bai.json`);
    const lines: Speech[] = script.loi?.flatMap((l: Speech & { khac?: Speech[] }) => [l, ...(l.khac ?? [])]) ?? said(script);
    expect(lines.length).toBeGreaterThan(5);
    expect(new Set(lines.map((s) => s.loi)).size, "không có hai câu trùng lời").toBe(lines.length);
    const beat: Beats = json(`${slug}/bac-nu/nhip.json`);
    for (const s of lines) {
      expect(beat[s.id]?.dai, s.id).toBeGreaterThan(0.8);
      expect(beat[s.id].chu, `${s.id}: sửa chữ thì phải dựng lại tiếng`).toBe(stamp(s.loi));
      expect(statSync(`public/giang/${slug}/bac-nu/${s.id}.m4a`).size).toBeGreaterThan(1000);
    }
  });
  it("chỗ giảng nào cũng có ít nhất ba cách nói, chỗ hỏi có hai gợi ý", () => {
    for (const { slug } of LESSONS) for (const b of (json(`${slug}/bai.json`) as Lesson).buoc) {
      if (b.dang === "giang") expect(b.thu?.loi, `${slug} ${b.id}: có câu để em nói thử`).toMatch(/\?|nhé\.$|xem\.$/);
      if (b.dang === "giang") expect(b.ro_hon!.length, `${slug} ${b.id}`).toBeGreaterThanOrEqual(3);
      if (b.hoi) expect(b.hoi.goi_y.length, `${slug} ${b.id}`).toBeGreaterThanOrEqual(2);
    }
  });
  it("cả web chỉ dùng giọng cô Mây miền Bắc", () => {
    expect(CHOOSE_VOICE).toBe(false);
    expect(VOICES[0].id).toBe("bac-nu");
  });
  it.each(LESSONS)("$slug: trạng thái duyệt khớp kịch bản, xưng hô theo giọng, chỗ hỏi trỏ đúng câu trong bài", ({ slug, duyet }) => {
    const l: Lesson = json(`${slug}/bai.json`);
    expect(duyet).toBe(l.duyet !== null);
    const n = l.buoc.find((b) => b.dang === "doc")!.loi.split("\n").length;
    for (const b of l.buoc) for (const i of [...(b.dong ?? []), ...(b.hoi?.dung ?? [])]) expect(i, b.id).toBeLessThan(n);
    for (const s of said(l)) for (const g of ["nu", "nam"] as const) expect(fill(s.loi, g)).not.toMatch(/[{}]/);
    expect(l.buoc.filter((b) => b.cap).every((b) => b.cot?.length === 2)).toBe(true);
  });
  it("giọng chưa dựng thì lùi về giọng Bắc của cùng người dạy", async () => {
    vi.stubGlobal("fetch", vi.fn(async (u: string) => (u.includes("/bac-nam/") ? new Response(JSON.stringify({ chao: { dai: 2, mieng: "1" } }), { headers: { "content-type": "application/json" } }) : new Response("", { status: 404 }))));
    const t = await loadTrack("thu-dieu", { id: "nam-nam", gioi: "nam" });
    expect(clipOf("thu-dieu", t, "chao").url).toBe(`/giang/thu-dieu/bac-nam/chao.m4a?v=${takeMark({ dai: 2, mieng: "1" })}`);
    expect(takeMark({ dai: 2, mieng: "2" })).not.toBe(takeMark({ dai: 2, mieng: "1" })); // thu lại thì link đổi
    expect(clipOf("thu-dieu", t, "chua-co")).toEqual({});
    vi.unstubAllGlobals();
  });
  it("chưa ai duyệt thì chỉ bản trình diễn mới mở", () => {
    expect(LESSONS[0].duyet).toBe(lesson.duyet !== null);
    if (!LESSONS[0].duyet) expect(lessonFor("banh-troi-nuoc", false)).toBeNull();
    expect(lessonFor("banh-troi-nuoc", true)?.ten).toBe("Bánh trôi nước");
  });
  it("dòng thơ, phụ đề và miệng theo đúng giây", () => {
    const b = beats.doc;
    expect(b.dong).toHaveLength(4);
    expect(b.dong!.map((t) => lineAt(b.dong, t + 0.1))).toEqual([0, 1, 2, 3]);
    expect(captionAt("Một. Hai ba bốn năm.", 10, 0)).toBe("Một.");
    expect(captionAt("Một. Hai ba bốn năm.", 10, 9)).toBe("Hai ba bốn năm.");
    expect(mouthAt({ dai: 1, mieng: "05" }, 0.06)).toBe(5);
    expect(mouthAt(undefined, 3)).toBe(0);
  });
  it("trò nối: không cặp nào nằm sẵn ngang nhau", () => {
    for (const n of [3, 4, 5]) {
      expect([...shuffled(n)].sort()).toEqual(Array.from({ length: n }, (_, i) => i));
      expect(shuffled(n).some((k, i) => k === i)).toBe(false);
    }
  });
});

describe("buổi học", () => {
  let host: HTMLDivElement;
  let root: Root;
  let players: HTMLAudioElement[];
  const btn = (name: string) => [...host.querySelectorAll("button")].find((b) => b.textContent?.includes(name))!;
  const click = (el: Element) => act(async () => el.dispatchEvent(new MouseEvent("click", { bubbles: true })));
  const endClip = () => act(async () => players[0].onended?.(new Event("ended")));
  const playing = () => players[0].src.split("/").pop()?.split("?")[0];

  let sent: { hoi: string; truoc: unknown; thu?: { cau_hoi: string; y: string } }[];
  let replies: object[];

  const start = async (tutor: boolean) => {
    players = [];
    sent = [];
    replies = [];
    vi.stubGlobal("Audio", class {
      src = ""; currentTime = 0; onended = null; onerror = null;
      constructor() { players.push(this as unknown as HTMLAudioElement); }
      play() { return Promise.resolve(); }
      pause() {}
    });
    vi.stubGlobal("fetch", vi.fn(async (u: string, init?: RequestInit) => {
      if (u.endsWith("/api/hoi-co")) sent.push(JSON.parse(String(init!.body)));
      const body = u.endsWith("/api/hoi-co") ? replies.shift() : u.endsWith("dong-hanh/bai.json") ? { loi: [] } : u.endsWith("bai.json") ? lesson : u.endsWith("nhip.json") ? beats
        : u.endsWith("/api/health") ? { status: "ok", demo: true, tutor }
        : u.endsWith("/api/passages") ? [{ id: "p1", slug: "banh-troi-nuoc", title: "Bánh trôi nước", genre: "tho" }]
        : { id: "p1", slug: "banh-troi-nuoc", title: "Bánh trôi nước", genre: "tho", sentences: POEM.map((text) => ({ text, para: 0 })), questions: [] };
      return new Response(JSON.stringify(body), { headers: { "content-type": "application/json" } });
    }));
    host = document.body.appendChild(document.createElement("div"));
    root = createRoot(host);
    await act(async () => root.render(
      <MemoryRouter initialEntries={["/hoc-voi-co/banh-troi-nuoc"]}><ServerStatusProvider><ProgressProvider><CompanionProvider><Routes>
        <Route path="/hoc-voi-co/:slug" element={<LiveLesson />} />
      </Routes></CompanionProvider></ProgressProvider></ServerStatusProvider></MemoryRouter>,
    ));
    await vi.waitFor(async () => { await act(async () => {}); expect(btn("Vào học")).toBeTruthy(); });
  };
  beforeEach(() => start(false));
  const restart = async () => { act(() => root.unmount()); host.remove(); await start(true); };
  afterEach(() => { act(() => root.unmount()); host.remove(); vi.unstubAllGlobals(); });

  it("chào xong tự đọc thơ, rồi hỏi và chờ em bấm câu thơ", async () => {
    expect(players).toHaveLength(0); // chưa bấm thì chưa có tiếng
    await click(btn("Vào học"));
    expect(playing()).toBe("chao.m4a");
    await endClip();
    expect(playing()).toBe("doc.m4a");
    await endClip();
    expect(playing()).toBe("hoi-banh.m4a");
    await click(btn("Bảy nổi ba chìm"));
    expect(playing()).toBe("hoi-banh-sai.m4a");
    await click(btn("Rắn nát"));
    expect(playing()).toBe("hoi-banh-sai-2.m4a"); // sai lần nữa thì gợi ý rõ hơn, không nhắc lại lời cũ
    await click(btn("Thân em vừa trắng"));
    expect(playing()).toBe("hoi-banh-dung.m4a");
    expect(host.querySelector(".right")?.textContent).toBe(POEM[0]);
    expect(players).toHaveLength(1); // một thẻ audio cho cả buổi
  });

  it("em chưa hiểu thì giảng cách khác, nối đủ cặp thì cô khen, cuối buổi sang phần viết", async () => {
    await click(btn("Vào học"));
    await click(btn("Đi tiếp"));
    await click(btn("Đi tiếp"));
    await click(btn("Bỏ qua"));
    expect(playing()).toBe("than-em.m4a");
    await click(btn("Em chưa hiểu"));
    const heard = [playing()];
    for (let i = 0; i < 3; i++) { await click(btn("Vẫn chưa hiểu")); heard.push(playing()); }
    expect(heard).toEqual(["than-em-ro.m4a", "than-em-ro-2.m4a", "than-em-ro-3.m4a", "than-em.m4a"]); // hết cách, không có AI: nghe lại từ đầu
    for (let i = 0; i < 3; i++) await click(btn("Đi tiếp"));
    expect(playing()).toBe("tro-choi.m4a");
    const pairs = lesson.buoc.find((b) => b.cap)!.cap!;
    await click(host.querySelector('[data-a="0"]')!);
    await click(host.querySelector('[data-b="1"]')!);
    expect(host.querySelector(".match-say")?.textContent).toContain("chưa hợp");
    for (let k = 0; k < pairs.length; k++) {
      await click(host.querySelector(`[data-a="${k}"]`)!);
      await click(host.querySelector(`[data-b="${k}"]`)!);
    }
    expect(playing()).toBe("tro-choi-xong.m4a");
    await click(btn("Đi tiếp"));
    expect([...host.querySelectorAll("a")].find((a) => a.textContent?.includes("Sang phần viết"))?.getAttribute("href")).toBe("/luyen/p1");
    // Cuối buổi mời nghe lại đúng chỗ em đã bấm "chưa hiểu", nghe xong thì quay về phần kết.
    const again = [...host.querySelectorAll(".live-again button")];
    expect(again.map((b) => b.textContent)).toEqual([lesson.buoc.find((b) => b.id === "than-em")!.bang]);
    await click(again[0]);
    expect(playing()).toBe("than-em.m4a");
    await click(btn("Quay lại chỗ đang học"));
    expect(host.querySelector(".live-again")).toBeTruthy();
  });

  it("em chỉ vướng một câu: bấm câu đó là được giảng, rồi chọn câu khác hoặc học cả bài", async () => {
    await click(btn("Em vướng một câu"));
    await click(btn("Bảy nổi ba chìm"));
    expect(playing()).toBe("noi-chim.m4a");
    expect([...host.querySelectorAll(".live-notes li")].length).toBeLessThanOrEqual(1);
    await click(btn("Chọn câu khác"));
    expect(btn("Học cả bài")).toBeTruthy();
    await click(btn("Mà em vẫn giữ"));
    expect(playing()).toBe("chu-ma.m4a");
  });

  it("em đọc bài rồi thì vào thẳng câu hỏi, không nghe đọc lại", async () => {
    await click(btn("Em đọc bài rồi"));
    expect(playing()).toBe("hoi-banh.m4a");
  });

  const caption = () => host.querySelector(".live-caption")!.textContent;
  const tell = async (text: string) => {
    const el = host.querySelector<HTMLTextAreaElement>("#em-noi-thu")!;
    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value")!.set!.call(el, text);
      el.dispatchEvent(new Event("input", { bubbles: true }));
    });
    await click(host.querySelector(".say-send")!);
    await act(async () => { await new Promise((r) => setTimeout(r, 10)); });
  };
  const heard = (muc: string, loi: string) => ({ id: "h", loai: "nghe_em", muc, loi, cau: 0, so_doan: 1 });

  it("cô hỏi trước khi giảng: em hiểu rồi thì khỏi nghe giảng, gần đúng thì cô hỏi lại, vẫn chưa ra thì cô giảng", async () => {
    await restart();
    await click(btn("Em đọc bài rồi"));
    await click(btn("Bỏ qua"));
    const step = lesson.buoc.find((b) => b.id === "than-em")!;
    expect(caption()).toBe(step.thu!.loi);
    expect(host.querySelector(".live-notes")).toBeNull(); // chưa trả lời thì bảng chưa lộ ý
    replies = [heard("dung", "Ừ, người phụ nữ đang kể về mình.")];
    await tell("người phụ nữ ạ");
    expect(sent[0]).toMatchObject({ hoi: "người phụ nữ ạ", truoc: null });
    expect(sent[0].thu!.y).toContain(step.bang);
    expect(caption()).toBe("Ừ, người phụ nữ đang kể về mình.");
    expect(host.querySelector(".live-notes")!.textContent).toContain(step.bang);

    await click(btn("Đi tiếp"));
    replies = [heard("gan", "Đúng là chìm rồi nổi. Còn đời người?"), heard("gan", "Gần tới rồi.")];
    await tell("bánh chìm rồi nổi");
    expect(host.querySelector("#em-noi-thu")).toBeTruthy();
    await tell("là lên xuống");
    expect(sent[2].truoc).toEqual(["bánh chìm rồi nổi", "Đúng là chìm rồi nổi. Còn đời người?"]);
    expect(host.querySelector("#em-noi-thu")).toBeNull();
    await click(btn("Nghe cô giảng"));
    expect(playing()).toBe("noi-chim.m4a");
  });

  it("em bảo giảng luôn hai lần liền thì cô thôi hỏi; lời AI không có chỗ dựa thì cô giảng theo kịch bản", async () => {
    await restart();
    await click(btn("Em đọc bài rồi"));
    await click(btn("Bỏ qua"));
    replies = [heard("chua", "")];
    await tell("em không biết");
    expect(playing()).toBe("than-em.m4a");
    await click(btn("Đi tiếp"));
    await click(btn("Cô giảng luôn"));
    expect(playing()).toBe("noi-chim.m4a");
    await click(btn("Đi tiếp"));
    await click(btn("Cô giảng luôn"));
    await click(btn("Thân em vừa trắng")); // quay lại một câu đã học: giảng thẳng
    expect(playing()).toBe("than-em.m4a");
    await click(btn("Quay lại chỗ đang học"));
    expect(btn("Em chưa hiểu")).toBeTruthy();
    expect(host.querySelector("#em-noi-thu")).toBeNull();
  });
});
