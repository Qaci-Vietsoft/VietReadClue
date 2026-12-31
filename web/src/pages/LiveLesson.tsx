import { Tip } from "../components/Tip";
import { useEffect, useRef, useState } from "react";
import { Link, useParams } from "react-router-dom";
import { api, type Sentence, type TeacherReply } from "../api";
import { ErrorBox, Loading, useAsync } from "../components/common";
import { ArrowLeft, ArrowRight, Icon, MessagesSquare, Pause, Play, RotateCcw, VolumeX } from "../components/icons";
import { LessonLinks } from "../components/LiveInvite";
import { MatchGame } from "../components/MatchGame";
import { SayBox } from "../components/SayBox";
import { Teacher, type Pose } from "../components/Teacher";
import { VoicePicker } from "../components/VoicePicker";
import { useCompanion, useCompanionPlace } from "../companion";
import { captionAt, clipOf, lessonFor, loadLesson, loadTrack, markLearned, type Speech } from "../giang";
import { useServerStatus } from "../serverStatus";
import { sayReply, useSpeech } from "../useSpeech";
import { fill, useVoice, type Voice } from "../voices";

const POSE: Record<string, Pose> = { chao: "nghi", doc: "doc", hoi: "hoi", giang: "chi", choi: "hoi", ket: "nghi" };

/**
 * Buổi học với thầy cô ảo. Kịch bản là các chỗ dừng, còn đi thế nào thì theo em:
 * - Vào từ đầu, bỏ phần đọc, hoặc chỉ hỏi đúng câu em vướng.
 * - Trước mỗi chỗ giảng cô hỏi "em hiểu thế nào". Em nói được rồi thì cô thêm một ý và đi tiếp; gần đúng thì cô hỏi hẹp
 *   lại; chưa thì cô giảng. Em bỏ qua hai lần liền thì cô thôi hỏi, giảng luôn.
 * - Bấm vào câu nào trong bài thì cô giảng câu đó rồi quay lại chỗ đang học. Cuối buổi mời nghe lại những chỗ em vướng.
 * Không có AI (`canAsk`) thì cô giảng theo kịch bản như thường. Không chấm điểm, không lưu lời em nói.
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
        <p>Lời giảng phải được thầy cô duyệt trước khi mở cho học sinh. <Link to="/thu-vien">Về Thư viện</Link></p>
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
  const { voice: hasVoice } = useServerStatus();
  // Giọng nào chưa dựng xong thì vẫn học được bằng chữ.
  const { data: track } = useAsync(() => loadTrack(slug, voice), [slug, voice.id]);
  const { say, stop, toggle, now, time, line, paused, silent } = useSpeech();
  const pal = useCompanion();
  useCompanionPlace(data ? { o: "hoc", passage: data.passage } : null);
  const [at, setAt] = useState(-1); // -1: chưa vào học
  const [answered, setAnswered] = useState(false);
  const [praise, setPraise] = useState(false);
  const [slip, setSlip] = useState(false);
  const [wrongLine, setWrongLine] = useState<number | null>(null);
  const [last, setLast] = useState<Speech | null>(null);
  const [lost, setLost] = useState(0); // số lần em bấm "chưa hiểu" ở bước này
  const [misses, setMisses] = useState(0);
  const [asking, setAsking] = useState(false); // cô đang chờ em nói thử, chưa giảng
  const [heard, setHeard] = useState<(TeacherReply & { em: string }) | null>(null); // cô đáp lại điều em vừa nói
  const [near, setNear] = useState(0); // số lần em nói gần đúng ở bước này
  const [busy, setBusy] = useState(false);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [skips, setSkips] = useState(0); // số lần liền nhau em bảo cô giảng luôn
  const [picking, setPicking] = useState(false); // em chọn câu mình vướng
  const [back, setBack] = useState<number | null>(null); // giảng xong thì quay về đâu; -1 là về chỗ chọn câu
  const [taught, setTaught] = useState<string[]>([]);
  const [stuck, setStuck] = useState<string[]>([]);
  const turn = useRef(0); // tăng lên là lời AI đang chờ hoặc đang đọc bị bỏ
  const board = useRef<HTMLDivElement>(null);
  const talk = useRef<HTMLDivElement>(null);

  // Điện thoại: bảng nằm dưới cô, đổi bước thì cuộn dòng đang giảng vào tầm mắt.
  useEffect(() => {
    if (at < 0) return;
    // Cô đang hỏi thì câu hỏi và ô viết phải cùng ở trong tầm mắt, không cuộn xuống bài.
    const el = asking ? talk.current : board.current?.querySelector(".on, .match, .live-notes li:last-child");
    el?.scrollIntoView?.({ block: "nearest", behavior: "smooth" });
  }, [at, answered, asking]);

  // Đọc tới dòng nào thì cuộn tới dòng đó.
  useEffect(() => {
    if (line >= 0) board.current?.querySelector(".live-poem .on")?.scrollIntoView?.({ block: "nearest", behavior: "smooth" });
  }, [line]);

  // Em mở khung hỏi giữa chừng thì lời giảng tạm dừng, chờ em hỏi xong.
  const pauseNow = useRef(() => {});
  pauseNow.current = () => { if (now && !paused) toggle(); };
  useEffect(() => { if (pal.open) pauseNow.current(); }, [pal.open]);

  if (loading) return <Loading label={`${who.Ten} đang chuẩn bị bài…`} />;
  if (error || !data) return <ErrorBox message={error ?? "Chưa tải được bài giảng."} onRetry={reload} />;
  const { lesson, passage } = data;
  const t = (s: string) => fill(s, voice.gioi);
  const steps = lesson.buoc;
  const poem = passage.genre === "tho";
  const step = at >= 0 ? steps[at] : null;

  const canTry = pal.on && pal.canAsk;
  const add = (list: string[], id: string) => (list.includes(id) ? list : [...list, id]);
  const speak = (s: Speech, then: () => void = () => {}) => {
    turn.current++;
    if (pal.open) pal.setOpen(false);
    setLast(s);
    say({ ...s, loi: t(s.loi), ...clipOf(slug, track, s.id) }, then);
  };
  // Đổi giọng lúc chưa vào học: nghe thử lời chào bằng giọng mới.
  const sample = async (v: Voice) => {
    const s = steps[0];
    const mine = await loadTrack(slug, v);
    say({ ...s, loi: fill(s.loi, v.gioi), ...clipOf(slug, mine, s.id) }, () => {});
  };
  /** `thang`: giảng luôn, không hỏi trước. `im`: quay lại chỗ đã học, không nói lại từ đầu. */
  const go = (i: number, how: { thang?: boolean; im?: boolean } = {}) => {
    const s = steps[i];
    if (!s) return;
    const first = !!s.thu && canTry && skips < 2 && !how.thang && !how.im;
    setAt(i);
    setPicking(false);
    setAnswered(false);
    setPraise(false);
    setSlip(false);
    setWrongLine(null);
    setLost(0);
    setMisses(0);
    setNear(0);
    setHeard(null);
    setTrouble(null);
    setAsking(first);
    if (s.dang === "giang" && !first) setTaught((l) => add(l, s.id));
    if (s.dang === "ket") markLearned(slug);
    if (how.im) {
      turn.current++;
      stop();
      return setLast(s);
    }
    // Lời chào và bài đọc nối liền nhau; các bước khác dừng lại chờ em.
    speak(first ? s.thu! : s, s.dang === "chao" || s.dang === "doc" ? () => go(i + 1) : undefined);
  };
  /** Cô giảng chỗ đang hỏi theo kịch bản. */
  const teach = () => {
    if (!step) return;
    setAsking(false);
    setHeard(null);
    setTrouble(null);
    setTaught((l) => add(l, step.id));
    speak(step);
  };
  const skipTry = () => {
    setSkips(heard ? 0 : skips + 1);
    teach();
  };
  /** Em nói thử cách em hiểu: cô nghe rồi chọn đi tiếp, hỏi hẹp lại hay giảng. */
  const tryIt = async (em: string): Promise<boolean> => {
    if (!step?.thu || busy) return false;
    const mine = ++turn.current;
    const alive = () => mine === turn.current;
    stop();
    setBusy(true);
    setTrouble(null);
    try {
      const r = await api.askTeacher({ passage_id: passage.id, hoi: em, truoc: heard ? [heard.em, heard.loi] : null, da_noi: [], thay: voice.gioi === "nam", thu: { cau_hoi: t(step.thu.loi), y: t(`${step.bang ?? ""}. ${step.loi}`) } });
      if (!alive()) return true;
      setSkips(0);
      // Lời không có chỗ dựa trong bài đã bị máy chủ bỏ: giảng theo kịch bản.
      if (!r.loi) { teach(); return true; }
      const enough = r.muc === "chua" || (r.muc === "gan" && near >= 1);
      setHeard({ ...r, muc: enough ? "chua" : r.muc, em });
      if (r.muc === "gan") setNear(near + 1);
      if (r.muc === "dung") {
        setAsking(false);
        setTaught((l) => add(l, step.id));
      }
      if (enough) setStuck((l) => add(l, step.id));
      if (hasVoice) void sayReply(say, r, voice.id, alive).then((done) => { if (done && enough) teach(); });
      return true;
    } catch (e) {
      if (alive()) setTrouble((e as Error).message);
      return false;
    } finally {
      setBusy(false);
    }
  };
  /** Em bấm vào một câu trong bài: cô giảng câu đó, xong thì về chỗ cũ. */
  const covers = (i: number) => steps.findIndex((s) => s.dang === "giang" && s.dong?.includes(i));
  const explainLine = (i: number) => {
    const k = covers(i);
    if (k >= 0) {
      if (k !== at) setBack(back ?? (picking ? -1 : at));
      return go(k, { thang: true });
    }
    turn.current++;
    stop();
    pal.setOpen(true);
    void pal.ask(`Em chưa hiểu câu này: “${passage.sentences[i].text.slice(0, 180)}”. Giảng cho em câu này nói gì.`, { hien: `Em chưa hiểu câu “${passage.sentences[i].text}”` });
  };
  const pickLine = () => {
    turn.current++;
    stop();
    setAt(-1);
    setBack(null);
    setHeard(null);
    setPicking(true);
  };
  const onward = () => {
    if (back === null) return go(at + 1);
    setBack(null);
    if (back < 0) return pickLine();
    go(back, { im: true });
  };
  const cheer = (s: Speech) => {
    setAnswered(true);
    setSlip(false);
    setPraise(true);
    speak(s, () => setPraise(false));
  };
  const choose = (i: number) => {
    const h = step?.hoi;
    if (!h || answered) return;
    if (h.dung.includes(i)) {
      setWrongLine(null);
      cheer(h.khen);
    } else {
      setWrongLine(i);
      setSlip(true);
      // Lần sau gợi ý rõ hơn lần trước.
      setMisses(misses + 1);
      speak(h.goi_y[Math.min(misses, h.goi_y.length - 1)], () => setSlip(false));
    }
  };

  // Mỗi lần "chưa hiểu" là một cách giảng khác. Hết các cách soạn sẵn thì mở khung hỏi để AI giảng tiếp, kèm những lời em
  // đã nghe để nó không nhắc lại; không có AI thì quay về lời giảng đầu.
  const explain = () => {
    const ways = step?.ro_hon;
    if (!step || !ways) return;
    setLost(lost + 1);
    setStuck((l) => add(l, step.id));
    setHeard(null);
    if (lost < ways.length) return speak(ways[lost]);
    if (!pal.on || !pal.canAsk) return speak([step, ...ways][(lost - ways.length) % (ways.length + 1)]);
    const line = passage.sentences[step.dong?.[0] ?? 0]?.text ?? "";
    turn.current++;
    stop();
    pal.setOpen(true);
    void pal.ask(`Em vẫn chưa hiểu chỗ này: “${line.slice(0, 110)}”. Ý cần hiểu: ${(step.bang ?? "").slice(0, 80)}. Giảng lại cho em bằng một ví dụ khác, dễ hơn.`, { hien: `Em vẫn chưa hiểu chỗ “${line}”`, daNoi: [step, ...ways].map((s) => t(s.loi)) });
  };

  const speaking = !!now;
  const waits = !!step && (step.dang === "hoi" || step.dang === "choi") && !answered;
  const pose: Pose = !step ? (picking ? "hoi" : "nghi") : busy ? "hoi" : heard ? ({ dung: "khen", gan: "hoi", chua: "y", khac: "hoi" } as const)[heard.muc ?? "chua"] : asking ? "hoi" : praise ? "khen" : slip ? "tiec" : last && step.ro_hon?.some((r) => r.id === last.id) && speaking ? "y" : POSE[step.dang];
  // Lời AI hiện trọn vì tiếng của nó tới sau chữ; lời soạn sẵn thì chạy phụ đề từng câu.
  const caption = heard && (!now || now.id === heard.id) ? heard.loi
    : asking && step?.thu ? t(step.thu.loi) // câu hỏi đứng yên cả lúc em viết
    : now ? captionAt(now.loi, now.beat?.dai ?? 2 + now.loi.length / 14, time)
    : t(picking ? "Em bấm vào câu em chưa hiểu, {cô} giảng đúng câu đó." : !step ? "Chào em! Em bấm “Vào học” để {cô} bắt đầu nhé." : resting(step.dang, answered));
  const lit = step?.dang === "doc" ? (line >= 0 ? [line] : []) : step?.dang === "giang" ? step.dong ?? [] : [];
  // Bấm câu để nghe giảng: lúc chọn câu, lúc cô đang giảng và lúc kết. Câu kịch bản không giảng thì nhờ AI.
  const tappable = picking || (step?.dang === "giang" && !asking) || step?.dang === "ket";
  const notes = steps.filter((s) => s.bang && taught.includes(s.id) && (s !== step || !speaking || time > 2 || !!heard));
  const again = step?.dang === "ket" ? steps.filter((s) => s.bang && stuck.includes(s.id)) : [];

  return (
    <div className="live">
      <div className="live-top">
        <Link className="btn sm ghost" to="/thu-vien" onClick={stop}><Icon as={ArrowLeft} /> Rời buổi học</Link>
        <div className="live-progress" role="progressbar" aria-label="Tiến trình buổi học" aria-valuemin={0} aria-valuemax={steps.length} aria-valuenow={at + 1}>
          {steps.map((s, i) => <span key={s.id} className={i < at ? "past" : i === at ? "now" : ""} />)}
        </div>
      </div>
      <div className="live-room">
        <section className="live-stage" aria-label={who.Ten}>
          <div className={`live-figure${speaking && !paused ? " talking" : ""}`}><Teacher gender={voice.gioi} pose={pose} /></div>
          <div className="live-talk" ref={talk}>
          <p className="live-caption" aria-live={heard ? "polite" : undefined}>{busy ? <span className="live-wait">{who["Cô"]} đang nghe em<i /><i /><i /></span> : caption}</p>
          {asking && heard?.muc !== "chua" && <SayBox key={step!.id} id="em-noi-thu" long label="Em nói thử cách em hiểu" placeholder="Em nghĩ là…" passageId={passage.id} busy={busy} before={() => { turn.current++; stop(); }} onSend={tryIt} />}
          {trouble && <p className="say-error" role="alert">{trouble}</p>}
          </div>
          <div className="live-controls">
            {!step ? (
              <>
                <button type="button" className="btn big" onClick={() => go(0)}><Icon as={Play} size={20} />{picking ? "Học cả bài" : "Vào học"}</button>
                {!picking && <button type="button" className="btn" onClick={() => go(steps.findIndex((s) => s.dang !== "chao" && s.dang !== "doc"))}>Em đọc bài rồi</button>}
                {!picking && <button type="button" className="btn" onClick={pickLine}>Em vướng một câu</button>}
                <VoicePicker onPick={(v) => void sample(v)} />
              </>
            ) : (
              <>
                {speaking
                  ? <button type="button" className="btn icon" onClick={toggle} aria-label={paused ? "Nói tiếp" : "Tạm dừng"} title={paused ? "Nói tiếp" : "Tạm dừng"}><Icon as={paused ? Play : Pause} size={20} /></button>
                  : last && <button type="button" className="btn icon" onClick={() => speak(last)} aria-label="Nghe lại" title="Nghe lại"><Icon as={RotateCcw} size={20} /></button>}
                {asking && <button type="button" className={`btn${heard?.muc === "chua" ? " next" : ""}`} onClick={skipTry} disabled={busy}>{heard ? `Nghe ${who["cô"]} giảng` : `${who["Cô"]} giảng luôn`}</button>}
                {!asking && heard && <button type="button" className="btn" onClick={teach}>Nghe {who["cô"]} giảng thêm</button>}
                {step.ro_hon && !asking && !heard && <button type="button" className="btn" onClick={explain} disabled={pal.busy}>{lost ? "Vẫn chưa hiểu" : "Em chưa hiểu"}</button>}
                {canTry && !asking && !heard && <button type="button" className="btn" aria-expanded={pal.open} onClick={() => pal.setOpen(!pal.open)}><Icon as={MessagesSquare} size={18} />Hỏi {who["cô"]}</button>}
                {step.dang === "ket"
                  ? <Link className="btn next" to={`/luyen/${passage.id}`} onClick={stop}>Sang phần viết<Icon as={ArrowRight} /></Link>
                  : !asking && <button type="button" className={`btn${waits ? "" : " next"}`} onClick={onward}>{back !== null ? (back < 0 ? "Chọn câu khác" : "Quay lại chỗ đang học") : waits ? "Bỏ qua" : speaking || heard ? "Đi tiếp" : "Em hiểu rồi"}<Icon as={ArrowRight} /></button>}
              </>
            )}
          </div>
        </section>
        <section className="live-board" ref={board} aria-label="Bảng">
          <h1>{lesson.ten}</h1>
          {!poem && <p className="muted">{lesson.tac_gia}</p>}
          <ol className={`live-poem${poem ? "" : " prose"}`}>
            {passage.sentences.map((s: Sentence, i: number) => {
              const right = step?.dang === "hoi" && answered && step.hoi!.dung.includes(i);
              const cls = `${lit.includes(i) ? "on" : ""}${right ? " right" : ""}${wrongLine === i ? " no" : ""}`.trim();
              return (
                <li key={i} className={cls || undefined}>
                  {step?.dang === "hoi" && !answered ? <button type="button" onClick={() => choose(i)}>{s.text}</button>
                    : tappable && (covers(i) >= 0 || canTry) ? <button type="button" className={picking ? undefined : "quiet"} title={`Nghe ${who["cô"]} giảng câu này`} onClick={() => explainLine(i)}>{s.text}</button>
                    : <span>{s.text}</span>}
                </li>
              );
            })}
          </ol>
          {poem && <p className="muted poem-by">{lesson.tac_gia}</p>}
          {notes.length > 0 && step?.dang !== "choi" && <ul className="live-notes">{notes.map((s) => <li key={s.id}>{s.bang}</li>)}</ul>}
          {step?.cap && <MatchGame pairs={step.cap} heads={step.cot ?? ["Trong bài", "Ý nghĩa"]} onDone={() => step.xong && cheer(step.xong)} onWrong={() => setSlip(true)} />}
          {again.length > 0 && (
            <section className="live-again" aria-labelledby="nghe-lai">
              <h2 id="nghe-lai">Chỗ em còn vướng, bấm để nghe lại</h2>
              <ul>{again.map((s) => <li key={s.id}><button type="button" className="btn sm" onClick={() => { setBack(at); go(steps.indexOf(s), { thang: true }); }}><Icon as={RotateCcw} />{s.bang}</button></li>)}</ul>
            </section>
          )}
          {step?.dang === "ket" && !speaking && <LessonLinks except={[slug]} title="Hoặc học tiếp bài khác" />}
        </section>
      </div>
      {silent && <p className="notice row" role="status"><Icon as={VolumeX} size={18} /><span>Máy em chưa phát được tiếng. Em đọc lời {who["cô"]} ở khung chữ, bài học vẫn chạy bình thường.</span></p>}
      <p className="small muted live-note tip-line">
        {who.Ten} là {who["cô"]} giáo ảo, lời do AI tạo{approved ? "." : ", chưa được giáo viên duyệt."}
        <Tip about="buổi học này">Buổi học không chấm điểm. Lời em nói thử chỉ để {who["cô"]} biết nên giảng tiếp thế nào, không lưu lại. Micro chỉ bật khi em bấm, chép thành chữ xong là bỏ tiếng.</Tip>
      </p>
    </div>
  );
}

/** Lời ở khung chữ khi cô đã nói xong và chờ em. */
function resting(dang: string, answered: boolean): string {
  if (dang === "hoi") return answered ? "Em làm đúng rồi. Mình đi tiếp nhé." : "{Cô} chờ em. Em bấm vào một câu trong bài.";
  if (dang === "choi") return answered ? "Em ghép xong hết rồi!" : "Em nối đủ các cặp nhé.";
  if (dang === "ket") return "Em sang phần viết nhé.";
  return "Em thấy rõ chưa? Còn vướng thì bấm “Em chưa hiểu”, hoặc bấm vào câu đó trong bài.";
}
