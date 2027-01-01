// @vitest-environment jsdom
import { createHash } from "node:crypto";
import { existsSync, readFileSync, statSync } from "node:fs";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { shuffled } from "../components/MatchGame";
import { captionAt, clipOf, lessonFor, lineAt, loadTrack, LESSONS, mouthAt, questionOf, takeMark, type Beats, type Lesson, type Speech } from "../giang";
import { CompanionProvider } from "../companion";
import { ServerStatusProvider } from "../serverStatus";
import { ProgressProvider } from "../store";
import { CHOOSE_VOICE, fill, VOICES } from "../voices";
import { LiveLesson } from "./LiveLesson";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

/** Kịch bản không nằm trong repo công khai (`.gitignore`): máy có kịch bản thì kiểm đủ, CI thì bỏ qua các bài kiểm cần tới nó. */
const HAVE = existsSync("public/giang/banh-troi-nuoc/bai.json");
/** Tiếng chỉ tải về lúc dựng web (`scripts/kho-giang.py tai`); `deploy/build-pages.sh` kiểm đủ tệp. */
const CLIPS = existsSync("public/giang/banh-troi-nuoc/bac-nu/chao.m4a");
const read = (f: string) => JSON.parse(readFileSync(`public/giang/banh-troi-nuoc/${f}`, "utf8"));
const lesson: Lesson = HAVE ? read("bai.json") : { buoc: [], cau: [] };
const beats: Beats = read("bac-nu/nhip.json");
const POEM = ["Thân em vừa trắng lại vừa tròn,", "Bảy nổi ba chìm với nước non.", "Rắn nát mặc dầu tay kẻ nặn,", "Mà em vẫn giữ tấm lòng son."];
/** Mọi câu nói trong kịch bản: chỗ nào có cả `id` và `loi`, như `clips` trong `scripts/dung-giong.py`. */
const said = (x: unknown): Speech[] => {
  if (Array.isArray(x)) return x.flatMap(said);
  if (!x || typeof x !== "object") return [];
  const self = "id" in x && "loi" in x && typeof x.loi === "string" ? [x as Speech] : [];
  return [...self, ...Object.values(x).flatMap(said)];
};
/** Dấu của lời đã đọc, tính như `stamp` trong `scripts/dung-giong.py`. */
const stamp = (loi: string) => createHash("sha1").update(loi.replace(/[“”"]/g, "")).digest("hex").slice(0, 8);
const json = (path: string) => JSON.parse(readFileSync(`public/giang/${path}`, "utf8"));

describe.skipIf(!HAVE)("kịch bản và tiếng nói", () => {
  it.each([...LESSONS.map((l) => l.slug), "dong-hanh"])("%s: câu nào cũng có tiếng cô Mây miền Bắc, đọc đúng chữ đang hiện", (slug) => {
    const script = json(`${slug}/bai.json`);
    const lines = said(script);
    expect(lines.length).toBeGreaterThan(5);
    expect(new Set(lines.map((s) => s.loi)).size, "không có hai câu trùng lời").toBe(lines.length);
    expect(new Set(lines.map((s) => s.id)).size, "mỗi câu một tệp tiếng").toBe(lines.length);
    const beat: Beats = json(`${slug}/bac-nu/nhip.json`);
    for (const s of lines) {
      expect(beat[s.id]?.dai, s.id).toBeGreaterThan(0.8);
      expect(beat[s.id].chu, `${s.id}: sửa chữ thì phải dựng lại tiếng`).toBe(stamp(s.loi));
      if (CLIPS) expect(statSync(`public/giang/${slug}/bac-nu/${s.id}.m4a`).size).toBeGreaterThan(1000);
    }
  });
  it.each(LESSONS.map((l) => l.slug))("%s: bấm câu nào cô cũng có lời đáp, thu hẹp còn đúng một câu dùng được, có câu hỏi và gợi ý", (slug) => {
    const l: Lesson = json(`${slug}/bai.json`);
    const text = l.buoc.find((b) => b.dang === "doc")!.loi.split("\n");
    expect(l.buoc.filter((b) => b.viec).map((b) => b.dang)).toEqual(["tim", "viet", "tim", "viet", "soat"]);
    for (const { tim, viet, id, loi } of l.buoc) {
      if (tim) {
        const by = (i: number) => tim.dap.filter((d) => d.cau.includes(i));
        text.forEach((_, i) => expect(by(i).length || (tim.khac ? 1 : 0), `${id} câu ${i}`).toBe(1));
        expect(tim.hep.cau.filter((i) => by(i)[0]?.duoc), id).toHaveLength(1);
        for (const d of tim.dap) if (d.chu) expect(text[d.cau[0]], id).toContain(d.chu);
      }
      if (viet) {
        expect(questionOf(loi), id).toMatch(/\?$/);
        expect(viet.goi_y.length, id).toBeGreaterThanOrEqual(2);
        if (viet.tro) expect(viet.tro.cot).toHaveLength(2);
      }
    }
    expect(l.buoc.at(-1)!.nho).toHaveLength(4);
    for (const c of l.cau) {
      expect(c.ro_hon.length, c.id).toBeGreaterThanOrEqual(3);
      for (const i of c.dong) expect(i, c.id).toBeLessThan(text.length);
    }
  });
  it("cả web chỉ dùng giọng cô Mây miền Bắc", () => {
    expect(CHOOSE_VOICE).toBe(false);
    expect(VOICES[0].id).toBe("bac-nu");
  });
  it.each(LESSONS)("$slug: trạng thái duyệt khớp kịch bản, xưng hô theo giọng", ({ slug, duyet }) => {
    const l: Lesson = json(`${slug}/bai.json`);
    expect(duyet).toBe(l.duyet !== null);
    for (const s of said(l)) for (const g of ["nu", "nam"] as const) expect(fill(s.loi, g)).not.toMatch(/[{}]/);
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

describe.skipIf(!HAVE)("buổi học", () => {
  let host: HTMLDivElement;
  let root: Root;
  let players: HTMLAudioElement[];
  const btn = (name: string) => [...host.querySelectorAll("button")].find((b) => b.textContent?.includes(name))!;
  const click = (el: Element) => act(async () => el.dispatchEvent(new MouseEvent("click", { bubbles: true })));
  const endClip = () => act(async () => players[0].onended?.(new Event("ended")));
  const playing = () => players[0].src.split("/").pop()?.split("?")[0];

  let asked: string[];

  const start = async () => {
    players = [];
    asked = [];
    vi.stubGlobal("Audio", class {
      src = ""; currentTime = 0; onended = null; onerror = null;
      constructor() { players.push(this as unknown as HTMLAudioElement); }
      play() { return Promise.resolve(); }
      pause() {}
    });
    vi.stubGlobal("fetch", vi.fn(async (u: string) => {
      if (u.includes("/api/")) asked.push(u);
      const body = u.endsWith("dong-hanh/bai.json") ? { loi: [] } : u.endsWith("bai.json") ? lesson : u.endsWith("nhip.json") ? beats
        : u.endsWith("/api/health") ? { status: "ok", demo: true, tutor: true }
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
  beforeEach(start);
  afterEach(() => { act(() => root.unmount()); host.remove(); vi.unstubAllGlobals(); });

  const caption = () => host.querySelector(".live-caption p")!.textContent;
  const line = (i: number) => host.querySelectorAll(".live-poem li")[i];
  const write = (text: string) => act(async () => {
    const el = host.querySelector<HTMLTextAreaElement>("#em-viet")!;
    Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value")!.set!.call(el, text);
    el.dispatchEvent(new Event("input", { bubbles: true }));
  });
  const trail = () => [...host.querySelectorAll(".trail li")].map((l) => l.textContent);

  it("chào, đọc thơ rồi hỏi; bấm câu nào cô đáp theo câu đó, câu nào hợp lí cũng được nhận", async () => {
    expect(players).toHaveLength(0); // chưa bấm thì chưa có tiếng
    await click(btn("Vào học"));
    expect(playing()).toBe("chao.m4a");
    await endClip();
    expect(playing()).toBe("doc.m4a");
    await endClip();
    expect(playing()).toBe("la.m4a");
    await click(btn("Bảy nổi ba chìm"));
    expect(playing()).toBe("la-3.m4a");
    await click(btn("Rắn nát"));
    expect(playing()).toBe("la-4.m4a");
    expect(trail()).toEqual([]);
    await click(btn("Mà em vẫn giữ")); // không phải câu mở đầu, nhưng cũng là một chỗ lạ
    expect(playing()).toBe("la-2.m4a");
    expect(line(3).querySelector("mark")?.textContent).toBe("em vẫn giữ tấm lòng son");
    expect(trail()).toEqual(["Nhận ra điều lạ“em vẫn giữ tấm lòng son”"]);
    expect(players).toHaveLength(1); // một thẻ audio cho cả buổi
  });

  it("chưa tìm ra thì thu còn hai câu, vẫn chưa ra thì cô chỉ", async () => {
    await click(btn("Em đọc bài rồi"));
    expect(playing()).toBe("la.m4a");
    await click(btn("Em chưa tìm ra"));
    expect(playing()).toBe("la-hep.m4a");
    expect(host.querySelectorAll(".live-poem button")).toHaveLength(2);
    await click(btn("Chỉ cho em"));
    expect(playing()).toBe("la-1.m4a");
    expect(line(0).querySelector("mark")?.textContent).toBe("Thân em");
  });

  it("viết: gợi ý từng nấc rồi mới tới cách cô nghĩ; câu em viết nằm cạnh câu của cô, không gửi đi đâu", async () => {
    const before = asked.length;
    await click(btn("Em đọc bài rồi"));
    await click(btn("Thân em vừa trắng"));
    await click(btn("Đi tiếp"));
    expect(playing()).toBe("hoi.m4a");
    expect(btn("Viết xong")).toBeUndefined(); // chưa viết thì chỉ có gợi ý và bỏ qua
    await click(btn("Gợi ý cho em"));
    expect(playing()).toBe("hoi-goi-1.m4a");
    expect(host.querySelector(".live-write label")!.textContent).toBe("Vì sao nhà thơ lại để chiếc bánh xưng là em?"); // gợi ý rồi vẫn thấy câu hỏi
    await click(btn("Gợi ý nữa"));
    expect(trail()).toHaveLength(1); // chưa lộ cách cô nghĩ
    await write("có người nói thay");
    await click(btn("Viết xong"));
    expect(playing()).toBe("hoi-co.m4a");
    expect(trail()[1]).toContain("Emcó người nói thay");
    expect(trail()[1]).toContain(lesson.buoc.find((b) => b.id === "hoi")!.viet!.mau);
    await click(btn("Đi tiếp"));
    await click(btn("Rắn nát"));
    await click(btn("Đi tiếp"));
    // Gợi ý cuối của bước nối ý là trò nối.
    await click(btn("Gợi ý cho em"));
    await click(btn("Gợi ý nữa"));
    await click(btn("Chơi nối"));
    expect(playing()).toBe("noi-tro.m4a");
    for (let k = 0; k < 4; k++) {
      await click(host.querySelector(`[data-a="${k}"]`)!);
      await click(host.querySelector(`[data-b="${k}"]`)!);
    }
    expect(playing()).toBe("noi-tro-xong.m4a");
    await write("Bài thơ nói về bánh");
    await click(btn("Viết xong"));
    await click(btn("Đi tiếp"));
    // Tự soát: nói "chưa" thì cô chỉ cách sửa, sửa ngay câu vừa viết.
    expect(playing()).toBe("soat.m4a");
    await endClip();
    expect(playing()).toBe("soat-1.m4a");
    await click(btn("Có rồi"));
    expect(playing()).toBe("soat-2.m4a");
    await click(btn("Chưa có"));
    expect(playing()).toBe("soat-2-chua.m4a");
    expect(host.querySelector<HTMLTextAreaElement>("#em-viet")!.value).toBe("Bài thơ nói về bánh");
    await write("Bài thơ mượn bánh để nói về người phụ nữ");
    await click(btn("Em sửa rồi"));
    expect(playing()).toBe("soat-xong.m4a");
    await click(btn("Đi tiếp"));
    expect(trail()).toHaveLength(4);
    expect(trail()[3]).toContain("Bài thơ mượn bánh để nói về người phụ nữ");
    expect(host.querySelectorAll(".carry li")).toHaveLength(4);
    expect([...host.querySelectorAll("a")].find((a) => a.textContent?.includes("Sang phần viết"))?.getAttribute("href")).toBe("/luyen/p1");
    expect(asked.length).toBe(before); // cả buổi không gọi máy chủ, kể cả khi có AI
  });

  it("không viết gì thì bỏ qua được, và không bị hỏi soát một câu chưa có", async () => {
    await click(btn("Em đọc bài rồi"));
    for (let i = 0; i < 4; i++) await click(btn("Bỏ qua"));
    expect(playing()).toBe("ket.m4a");
    expect(host.querySelector(".trail")).toBeNull();
  });

  it("em chỉ vướng một câu: cô hỏi trước, em nghĩ xong mới nói, chưa hiểu thì có cách nói khác", async () => {
    await click(btn("Em vướng một câu"));
    await click(btn("Bảy nổi ba chìm"));
    expect(playing()).toBe("noi-chim-thu.m4a");
    expect(host.querySelector(".live-bang")).toBeNull();
    await click(btn("Em nghĩ rồi"));
    const heard = [playing()];
    expect(host.querySelector(".live-bang")!.textContent).toBe(lesson.cau[1].bang);
    await click(btn("Em chưa hiểu"));
    heard.push(playing());
    for (let i = 0; i < 3; i++) { await click(btn("Vẫn chưa hiểu")); heard.push(playing()); }
    expect(heard).toEqual(["noi-chim.m4a", "noi-chim-ro.m4a", "noi-chim-ro-2.m4a", "noi-chim-ro-3.m4a", "noi-chim.m4a"]);
    await click(btn("Chọn câu khác"));
    expect(btn("Học cả bài")).toBeTruthy();
    expect(caption()).toContain("bấm vào câu em chưa hiểu");
  });
});
