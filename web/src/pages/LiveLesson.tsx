import { useEffect, useRef, useState } from "react";
import { Link, useParams } from "react-router-dom";
import { api, type Sentence } from "../api";
import { ErrorBox, Loading, useAsync } from "../components/common";
import { ArrowLeft, ArrowRight, Icon, Lightbulb, Pause, Play, RotateCcw, VolumeX } from "../components/icons";
import { LessonLinks } from "../components/LiveInvite";
import { MatchGame } from "../components/MatchGame";
import { Teacher, type Pose } from "../components/Teacher";
import { Tip } from "../components/Tip";
import { VoicePicker } from "../components/VoicePicker";
import { useCompanion, useCompanionPlace } from "../companion";
import { captionAt, clipOf, lessonFor, loadLesson, loadTrack, markLearned, questionOf, type Speech, type Step } from "../giang";
import { useServerStatus } from "../serverStatus";
import { useSpeech } from "../useSpeech";
import { fill, useVoice, type Voice } from "../voices";

/** Điều em làm được ở một bước: câu đã bấm, lời đã viết, đã xem cách cô nghĩ chưa. Chỉ nằm trên màn hình này. */
interface Work { cau?: number; chu?: string; viet?: string; xem?: boolean }

/**
 * Buổi học với cô ảo: cô dẫn em tự nghĩ, không giảng sẵn.
 * - Bấm câu trong bài: cô đáp theo đúng câu em bấm. Chưa ra thì thu lại còn hai câu, rồi mới chỉ.
 * - Viết ý của mình: có gợi ý từng nấc, sau cùng là cách cô nghĩ để em so. Cô không đọc và không chấm câu em viết.
 * - Bảng ghi lại đường suy nghĩ của em qua từng bước; cuối buổi còn cách nghĩ để mang sang bài khác.
 * - Em chỉ vướng một câu thì bấm câu đó: cô hỏi trước, rồi mới nói.
 */
export function LiveLesson() {
  const { slug = "" } = useParams();
  const { demo, phase } = useServerStatus();
  const known = lessonFor(slug, demo);
  if (!known) {
    if (phase === "checking" || phase === "waking") return <Loading />;
    return (
      <div className="page">
        <h1>Bài này chưa có buổi học cùng thầy cô</h1>
        <p>Lời của cô phải được duyệt trước khi mở cho học sinh. <Link to="/thu-vien">Về Thư viện</Link></p>
      </div>
    );
  }
  return <Room key={slug} slug={slug} approved={known.duyet} />;
}

function Room({ slug, approved }: { slug: string; approved: boolean }) {
  const { data, error, loading, reload } = useAsync(async () => {
    const list = await api.passages();
    const p = list.find((x) => x.slug === slug);
    if (!p) throw new Error("Không tìm thấy bài đọc của buổi học này.");
    const [passage, lesson] = await Promise.all([api.passage(p.id), loadLesson(slug)]);
    return { passage, lesson };
  }, [slug]);
  const { voice, who } = useVoice();
  // Giọng nào chưa dựng xong thì vẫn học được bằng chữ.
  const { data: track } = useAsync(() => loadTrack(slug, voice), [slug, voice.id]);
  const { say, stop, toggle, now, time, line, paused, silent } = useSpeech();
  const pal = useCompanion();
  useCompanionPlace(data ? { o: "hoc", passage: data.passage } : null);
  const [at, setAt] = useState(-1); // -1: chưa vào học
  const [work, setWork] = useState<Record<string, Work>>({});
  const [hints, setHints] = useState(0); // số gợi ý đã xem ở bước này
  const [left, setLeft] = useState<number[] | null>(null); // các câu còn lại sau khi cô thu hẹp
  const [game, setGame] = useState(false);
  const [check, setCheck] = useState<{ k: number; sua: boolean }>({ k: -1, sua: false });
  const [picking, setPicking] = useState(false); // em chọn câu mình vướng
  const [help, setHelp] = useState<{ k: number; noi: boolean; lan: number } | null>(null);
  const [missed, setMissed] = useState<number | null>(null);
  const [last, setLast] = useState<Speech | null>(null);
  const [mood, setMood] = useState<Pose>("nghi");
  const room = useRef<HTMLDivElement>(null);
  const board = useRef<HTMLElement>(null);
  const talk = useRef<HTMLDivElement>(null);

  const step: Step | null = data && at >= 0 ? data.lesson.buoc[at] : null;
  const mine: Work = (step && work[step.id]) ?? {};

  // Đổi bước: câu hỏi của cô và chỗ em làm phải cùng ở trong tầm mắt.
  useEffect(() => {
    if (at >= 0) room.current?.scrollIntoView?.({ block: "start", behavior: "smooth" });
  }, [at]);
  // Màn rộng cô đứng yên nên cuộn được tới chỗ bảng vừa ghi; điện thoại thì để yên cho em đọc lời cô.
  useEffect(() => {
    const el = game ? ".match" : typeof matchMedia !== "undefined" && matchMedia("(min-width: 961px)").matches && (mine.xem || step?.dang === "viet") ? ".trail li:last-child" : null;
    if (el) board.current?.querySelector(el)?.scrollIntoView?.({ block: "nearest", behavior: "smooth" });
  }, [game, mine.xem, step?.id, step?.dang]);
  useEffect(() => {
    if (left) board.current?.querySelector(".live-poem :is(button, [role=button])")?.scrollIntoView?.({ block: "center", behavior: "smooth" });
  }, [left]);
  // Cô vừa nói câu mới thì lời cô phải thấy được; riêng lúc mở trò nối và lúc đọc bài thì em nhìn bảng.
  useEffect(() => {
    if (last && last.id !== "doc" && last.id !== step?.viet?.tro?.id) talk.current?.scrollIntoView?.({ block: "nearest", behavior: "smooth" });
  }, [last, step]);
  // Đọc tới dòng nào thì cuộn tới dòng đó.
  useEffect(() => {
    if (line >= 0) board.current?.querySelector(".live-poem .on")?.scrollIntoView?.({ block: "nearest", behavior: "smooth" });
  }, [line]);

  // Em mở khung hỏi giữa chừng thì cô ở đây tạm ngừng nói.
  const pauseNow = useRef(() => {});
  pauseNow.current = () => { if (now && !paused) toggle(); };
  useEffect(() => { if (pal.open) pauseNow.current(); }, [pal.open]);

  if (loading) return <Loading label={`${who.Ten} đang chuẩn bị bài…`} />;
  if (error || !data) return <ErrorBox message={error ?? "Chưa tải được buổi học."} onRetry={reload} />;
  const { lesson, passage } = data;
  const t = (s: string) => fill(s, voice.gioi);
  const steps = lesson.buoc;
  const moves = steps.filter((s) => s.viec);
  const poem = passage.genre === "tho";
  const { tim, viet, soat } = step ?? {};

  const speak = (s: Speech, pose: Pose, then: () => void = () => {}) => {
    if (pal.open) pal.setOpen(false);
    setLast(s);
    setMood(pose);
    say({ ...s, loi: t(s.loi), ...clipOf(slug, track, s.id) }, then);
  };
  // Đổi giọng lúc chưa vào học: nghe thử lời chào bằng giọng mới.
  const sample = async (v: Voice) => {
    const s = steps[0];
    say({ ...s, loi: fill(s.loi, v.gioi), ...clipOf(slug, await loadTrack(slug, v), s.id) }, () => {});
  };
  const note = (w: Work) => step && setWork((all) => ({ ...all, [step.id]: { ...all[step.id], ...w } }));

  const go = (i: number) => {
    const s = steps[i];
    if (!s) return;
    setAt(i);
    setPicking(false);
    setHelp(null);
    setHints(0);
    setLeft(null);
    setGame(false);
    setMissed(null);
    setCheck({ k: -1, sua: false });
    if (s.dang === "ket") markLearned(slug);
    // Lời chào và bài đọc nối liền nhau; soát lại thì nói xong hỏi luôn câu đầu; các bước khác chờ em.
    speak(s, ({ chao: "nghi", doc: "doc", tim: "hoi", viet: "hoi", soat: "hoi", ket: "nghi" } as const)[s.dang],
      s.dang === "chao" || s.dang === "doc" ? () => go(i + 1) : s.soat ? () => ask(s, 0) : undefined);
  };
  /** Chưa viết câu nào thì không có gì để soát. */
  const draft = steps.filter((s) => s.viet).at(-1)!;
  const mySentence = work[draft.id]?.viet?.trim() ?? "";
  const onward = () => go(steps[at + 1]?.soat && !mySentence ? at + 2 : at + 1);

  const choose = (i: number) => {
    if (!tim) return;
    const d = tim.dap.find((x) => x.cau.includes(i));
    if (d?.duoc) {
      setMissed(null);
      setLeft(null);
      note({ cau: i, chu: d.chu });
      return speak(d, "khen");
    }
    setMissed(i);
    speak(d ?? tim.khac!, "y");
  };
  const hintFind = () => {
    if (!tim) return;
    if (!left) {
      setMissed(null);
      setLeft(tim.hep.cau);
      return speak(tim.hep, "y");
    }
    choose(tim.hep.cau.find((i) => tim.dap.some((d) => d.duoc && d.cau.includes(i)))!);
  };
  const reveal = () => {
    if (!viet) return;
    setGame(false);
    note({ xem: true });
    speak(viet.co, "chi");
  };
  const hintWrite = () => {
    if (!viet) return;
    setHints(hints + 1);
    if (hints < viet.goi_y.length) return speak(viet.goi_y[hints], "y");
    if (viet.tro && hints === viet.goi_y.length) {
      setGame(true);
      return speak(viet.tro, "chi");
    }
    reveal();
  };
  const hintName = !viet ? "" : hints === 0 ? "Gợi ý cho em" : hints < viet.goi_y.length ? "Gợi ý nữa" : viet.tro && hints === viet.goi_y.length ? "Chơi nối cho dễ nghĩ" : `Xem cách ${who["cô"]} nghĩ`;

  const ask = (s: Step, k: number) => {
    setCheck({ k, sua: false });
    const q = s.soat!.hoi[k];
    speak(q ?? s.soat!.xong, q ? "hoi" : "khen");
  };
  const checking = !!soat && check.k < soat.hoi.length;
  const fix = () => {
    if (!soat) return;
    setCheck({ ...check, sua: true });
    speak(soat.hoi[check.k].chua, "y");
    document.getElementById("em-viet")?.focus({ preventScroll: true });
  };

  // Em vướng một câu: cô hỏi trước, em nghĩ xong mới nghe cô nói.
  const helpOf = (i: number) => lesson.cau.findIndex((c) => c.dong.includes(i));
  const openHelp = (i: number) => {
    const k = helpOf(i);
    setHelp({ k, noi: false, lan: 0 });
    speak(lesson.cau[k].thu, "hoi");
  };
  const tellHelp = () => {
    if (!help) return;
    const c = lesson.cau[help.k];
    setHelp({ ...help, noi: true, lan: help.noi ? help.lan + 1 : 0 });
    speak(help.noi ? [...c.ro_hon, c][help.lan % (c.ro_hon.length + 1)] : c, help.noi ? "y" : "chi");
  };
  const pickLine = () => {
    stop();
    setLast(null);
    setHelp(null);
    if (step?.dang !== "ket") setPicking(true);
  };

  const speaking = !!now;
  const done = tim ? mine.cau !== undefined : viet ? !!mine.xem : soat ? !checking : true;
  const helping = help ? lesson.cau[help.k] : null;
  const caption = now?.id === "doc" ? captionAt(now.loi, now.beat?.dai ?? 2 + now.loi.length / 14, time)
    : last ? t(last.loi)
    : t(picking ? "Em bấm vào câu em chưa hiểu nhé." : step ? "Em còn vướng câu nào thì bấm vào câu đó nhé." : "Chào em! Em bấm “Vào học” để {cô} bắt đầu nhé.");
  const lit = helping?.dong ?? (step?.dang === "doc" && line >= 0 ? [line] : []);
  const found = steps.filter((s) => s.tim && work[s.id]?.cau !== undefined).map((s) => work[s.id]);
  // Ở bước tìm chỉ tô câu vừa bấm; các bước sau tô hết những câu em đã tìm ra.
  const marked = tim ? (mine.cau !== undefined ? [mine] : []) : step && step.dang !== "doc" && !helping ? found : [];
  const trail = moves.filter((s) => work[s.id]?.cau !== undefined || work[s.id]?.xem);
  const lineCls = (i: number) => `${lit.includes(i) ? "on" : ""}${missed === i ? " no" : ""}${left && !left.includes(i) ? " off" : ""}`.trim() || undefined;
  /** Một dòng thơ hoặc một câu văn. Câu văn nằm liền trong đoạn nên phải là chữ thường: nút thật không xuống dòng giữa câu được. */
  const sentence = (s: Sentence, i: number) => {
    const text = <Marked text={s.text} hit={marked.find((w) => w.cau === i)} />;
    const can = tim && !done ? !left || left.includes(i) : (picking || step?.dang === "ket") && helpOf(i) >= 0;
    if (!can) return <span>{text}</span>;
    const cls = tim || picking ? undefined : "quiet";
    const press = () => (tim ? choose(i) : openHelp(i));
    if (poem) return <button type="button" className={cls} onClick={press}>{text}</button>;
    return <span role="button" tabIndex={0} className={cls} onClick={press} onKeyDown={(e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); press(); } }}>{text}</span>;
  };
  const writing = (viet && !mine.xem) || (checking && check.sua);

  return (
    <div className="live">
      <div className="live-top">
        <Link className="btn sm ghost" to="/thu-vien" onClick={stop}><Icon as={ArrowLeft} /> Rời buổi học</Link>
        <div className="live-progress" role="progressbar" aria-label="Các bước suy nghĩ" aria-valuemin={0} aria-valuemax={moves.length} aria-valuenow={step?.dang === "ket" ? moves.length : moves.indexOf(step!) + 1} aria-valuetext={step?.viec}>
          {moves.map((s, i) => <span key={s.id} className={step?.dang === "ket" || i < moves.indexOf(step!) ? "past" : s === step ? "now" : ""} />)}
        </div>
      </div>
      <div className="live-room" ref={room}>
        <section className={`live-stage${step?.viec ? " work" : ""}${tim || helping ? " pin" : ""}`} aria-label={who.Ten}>
          <div className={`live-figure${speaking && !paused ? " talking" : ""}`}><Teacher gender={voice.gioi} pose={mood} /></div>
          <div className="live-talk">
            <div className={`live-caption${step?.viec || helping || caption.length > 90 ? " long" : ""}`} ref={talk}>
              {step?.viec && !helping && <b className="live-move">{step.viec}</b>}
              <p>{caption}</p>
            </div>
            {writing && (
              <div className="live-write">
                <label htmlFor="em-viet">{viet && last?.id === step!.id ? "Ý của em" : t(questionOf((viet ? step! : draft).loi))}</label>
                <Draft value={(viet ? mine.viet : work[draft.id]?.viet) ?? ""} hint={(viet ?? draft.viet!).mo}
                  onChange={(v) => { const id = viet ? step!.id : draft.id; setWork((all) => ({ ...all, [id]: { ...all[id], viet: v } })); }} />
              </div>
            )}
          </div>
          <div className="live-controls">
            {(step || helping) && (speaking
              ? <button type="button" className="btn icon" onClick={toggle} aria-label={paused ? "Nói tiếp" : "Tạm dừng"} title={paused ? "Nói tiếp" : "Tạm dừng"}><Icon as={paused ? Play : Pause} size={20} /></button>
              : last && <button type="button" className="btn icon" onClick={() => speak(last, mood)} aria-label="Nghe lại" title="Nghe lại"><Icon as={RotateCcw} size={20} /></button>)}
            {helping ? (
              <>
                <button type="button" className={`btn${help!.noi ? "" : " next"}`} onClick={tellHelp}>{!help!.noi ? `Em nghĩ rồi, nghe ${who["cô"]} nói` : help!.lan ? "Vẫn chưa hiểu" : "Em chưa hiểu"}</button>
                <button type="button" className={`btn${help!.noi ? " next" : ""}`} onClick={pickLine}>Chọn câu khác</button>
              </>
            ) : !step ? (
              <>
                <button type="button" className="btn big" onClick={() => go(0)}><Icon as={Play} size={20} />{picking ? "Học cả bài" : "Vào học"}</button>
                {!picking && <button type="button" className="btn" onClick={() => go(steps.findIndex((s) => s.viec))}>Em đọc bài rồi</button>}
                {!picking && <button type="button" className="btn" onClick={pickLine}>Em vướng một câu</button>}
                <VoicePicker onPick={(v) => void sample(v)} />
              </>
            ) : step.dang === "ket" ? (
              <Link className="btn next" to={`/luyen/${passage.id}`} onClick={stop}>Sang phần viết<Icon as={ArrowRight} /></Link>
            ) : checking ? (
              check.k < 0 ? <button type="button" className="btn next" onClick={() => ask(step, 0)}>Bắt đầu soát<Icon as={ArrowRight} /></button>
                : check.sua ? <button type="button" className="btn next" onClick={() => ask(step, check.k + 1)}>Em sửa rồi<Icon as={ArrowRight} /></button>
                : <><button type="button" className="btn" onClick={fix}>Chưa có</button><button type="button" className="btn next" onClick={() => ask(step, check.k + 1)}>Có rồi</button></>
            ) : (
              <>
                {tim && !done && <button type="button" className="btn" onClick={hintFind}><Icon as={Lightbulb} size={18} />{left ? "Chỉ cho em" : "Em chưa tìm ra"}</button>}
                {viet && !done && <button type="button" className="btn" onClick={hintWrite}><Icon as={Lightbulb} size={18} />{hintName}</button>}
                {viet && !done && (mine.viet ?? "").trim().length > 1
                  ? <button type="button" className="btn next" onClick={reveal}>Viết xong<Icon as={ArrowRight} /></button>
                  : <button type="button" className={`btn${done ? " next" : ""}`} onClick={onward}>{done ? "Đi tiếp" : "Bỏ qua"}<Icon as={ArrowRight} /></button>}
              </>
            )}
          </div>
        </section>
        <section className="live-board" ref={board} aria-label="Bảng">
          <h1>{lesson.ten}</h1>
          {!poem && <p className="muted">{lesson.tac_gia}</p>}
          {poem ? <ol className="live-poem">{passage.sentences.map((s, i) => <li key={i} className={lineCls(i)}>{sentence(s, i)}</li>)}</ol> : (
            <div className="live-poem prose">
              {[...new Set(passage.sentences.map((s) => s.para))].map((para) => (
                <p key={para}>{passage.sentences.map((s, i) => (s.para === para ? <span key={i} className={lineCls(i)}>{sentence(s, i)} </span> : null))}</p>
              ))}
            </div>
          )}
          {poem && <p className="muted poem-by">{lesson.tac_gia}</p>}
          {helping && help!.noi && <p className="live-bang">{helping.bang}</p>}
          {game && viet?.tro && <MatchGame pairs={viet.tro.cap} heads={viet.tro.cot} onDone={() => speak(viet.tro!.xong, "khen")} />}
          {trail.length > 0 && !helping && (
            <section className="trail" aria-labelledby="duong-nghi">
              <h2 id="duong-nghi">Đường suy nghĩ của em</h2>
              <ol>
                {trail.map((s) => {
                  const w = work[s.id];
                  return (
                    <li key={s.id}>
                      <b>{s.viec}</b>
                      {s.tim ? <p className="trail-quote">“{w.chu || passage.sentences[w.cau!].text.replace(/[,.]$/, "")}”</p> : (
                        <>
                          {w.viet?.trim() && <p><span>Em</span>{w.viet.trim()}</p>}
                          <p className="trail-co"><span>{who["Cô"]}</span>{t(s.viet!.mau)}</p>
                        </>
                      )}
                    </li>
                  );
                })}
              </ol>
            </section>
          )}
          {step?.nho && !helping && (
            <section className="carry" aria-labelledby="mang-sang">
              <h2 id="mang-sang">Cách nghĩ này dùng được cho bài khác</h2>
              <ol>{step.nho.map((x) => <li key={x}>{x}</li>)}</ol>
            </section>
          )}
          {step?.dang === "ket" && !speaking && !helping && <LessonLinks except={[slug]} title="Hoặc học tiếp bài khác" />}
        </section>
      </div>
      {silent && <p className="notice row" role="status"><Icon as={VolumeX} size={18} /><span>Máy em chưa phát được tiếng. Em đọc lời {who["cô"]} ở khung chữ, buổi học vẫn chạy bình thường.</span></p>}
      <p className="small muted live-note tip-line">
        {who.Ten} là {who["cô"]} giáo ảo, lời do AI soạn trước{approved ? "." : ", chưa được duyệt."}
        <Tip about="buổi học này">Buổi học không chấm điểm. {who["Cô"]} không đọc câu em viết: em tự so với cách {who["cô"]} nghĩ. Câu em viết chỉ nằm trên màn hình này, không gửi đi và mất khi em rời buổi học.</Tip>
      </p>
    </div>
  );
}

/** Ô viết tự cao thêm khi em viết dài. */
function Draft({ value, hint, onChange }: { value: string; hint: string; onChange: (v: string) => void }) {
  const area = useRef<HTMLTextAreaElement>(null);
  useEffect(() => {
    const el = area.current;
    if (!el) return;
    el.style.height = "auto";
    el.style.height = `${el.scrollHeight + 3}px`;
  }, [value]);
  return <textarea id="em-viet" ref={area} rows={2} maxLength={400} autoComplete="off" placeholder={hint} value={value} onChange={(e) => onChange(e.target.value)} />;
}

/** Câu em đã chọn làm căn cứ: tô đúng chữ đáng chú ý, không có thì tô cả câu. */
function Marked({ text, hit }: { text: string; hit?: Work }) {
  if (!hit) return <>{text}</>;
  const chu = hit.chu || text;
  const i = text.indexOf(chu);
  return <>{text.slice(0, i)}<mark>{chu}</mark>{text.slice(i + chu.length)}</>;
}
