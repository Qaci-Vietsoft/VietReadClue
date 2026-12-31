import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { useLocation } from "react-router-dom";
import { api, type Skill } from "./api";
import type { Pose } from "./components/Teacher";
import { followGaze } from "./gaze";
import { clipOf, COMPANION_APPROVED, loadTrack, type Speech, type Track } from "./giang";
import { scoreTone } from "./labels";
import { useServerStatus } from "./serverStatus";
import { sayReply, useSpeech } from "./useSpeech";
import { fill, useVoice, type Voice } from "./voices";

/** Em đang ở đâu, để gợi đúng câu nên hỏi và để hỏi đáp đúng bài. */
export interface Place {
  o: "nha" | "thu-vien" | "doc" | "lam" | "sua" | "on-tap" | "de" | "tien-do" | "lop" | "hoc";
  muc?: Skill;
  passage?: { id: string; title: string; sentences: { text: string }[] };
  questionId?: string;
  lanLam?: string | null;
  /** Em làm bài của lớp: cần mã thành viên để hỏi về văn bản riêng của giáo viên. */
  memberToken?: string | null;
}

/** Câu soạn sẵn trong `public/giang/dong-hanh/bai.json`: hỏi nhanh theo từng màn, và lời khi có kết quả. `khac`: các cách nói khác. */
interface Line extends Speech { o?: Place["o"]; muc?: Skill; hoi?: string; khac?: Speech[] }
const waysOf = (l: Line): Speech[] => [l, ...(l.khac ?? [])];

/** Một lượt hỏi đáp trong khung. */
export interface Turn {
  key: string;
  hoi?: string;
  loi: string;
  cau?: string;
  /** Lời của AI: mã để đọc thành tiếng và để báo sai, cùng số đoạn tiếng. */
  id?: string;
  so_doan?: number;
  /** Lời soạn sẵn: câu hỏi nhanh nào, nói theo cách nào. */
  tu?: string;
  noi?: Speech;
  loai?: string;
  baoSai?: boolean;
}

export type Moment = "kq-tot" | "kq-vua" | "kq-thap" | "sua-dung" | "sua-chua";
export const momentOf = (score: number): Moment => ({ good: "kq-tot", mid: "kq-vua", low: "kq-thap" } as const)[scoreTone(score)];
const POSE_AT: Record<Moment, Pose> = { "kq-tot": "khen", "kq-vua": "khen", "kq-thap": "hoi", "sua-dung": "khen", "sua-chua": "tiec" };

/** Cô đang chữa bài (`CoGiang`): đã ra khỏi thanh bên chưa; chưa thì nói gì từ đó, và nút để cô ra chỉ lại. */
export interface Guide { out: boolean; pose: Pose | null; say: string | null; talking: boolean; again: (() => void) | null; /** Có tiếng thì có nút tắt, bật. */ sound: Sound | null }
/** `waiting`: trình duyệt chặn tiếng tới khi em bấm vào trang. */
export interface Sound { on: boolean; waiting: boolean; toggle: () => void }

interface Companion {
  guide: Guide | null;
  setGuide: (g: Guide | null) => void;
  /** Có người đi cùng ở màn này không (chưa duyệt thì chỉ bản trình diễn). */
  on: boolean;
  open: boolean;
  setOpen: (v: boolean) => void;
  pose: Pose;
  speaking: boolean;
  busy: boolean;
  place: Place | null;
  setPlace: (p: Place | null) => void;
  quick: Line[];
  turns: Turn[];
  askLine: (l: Line) => void;
  /** `hien`: chữ hiện trong khung thay cho câu gửi đi. `daNoi`: những lời em đã nghe ở chỗ khác về đúng chỗ này. */
  ask: (text: string, more?: { hien?: string; daNoi?: string[] }) => Promise<boolean>;
  /** Nghe lại một lời trong khung; `null` khi lời đó không có tiếng. */
  replay: (t: Turn) => (() => void) | null;
  report: (t: Turn) => void;
  sample: (v: Voice) => void;
  react: (m: Moment) => void;
  hush: () => void;
  /** Cô tự nói: trả lời xong là đọc, có kết quả là khen. Tắt cho tới khi em mở khung lần đầu. */
  aloud: boolean;
  setAloud: (v: boolean) => void;
  canAsk: boolean;
}

const none = () => undefined;
const Ctx = createContext<Companion>({
  guide: null, setGuide: none,
  on: false, open: false, setOpen: none, pose: "nghi", speaking: false, busy: false, place: null, setPlace: none, quick: [], turns: [], askLine: none,
  ask: async () => false, replay: () => null, report: none, sample: none, react: none, hush: none, aloud: false, setAloud: none, canAsk: false,
});
export const useCompanion = () => useContext(Ctx);

/** Màn đang mở báo cho người đi cùng biết em đang làm gì; rời màn thì thôi. */
export function useCompanionPlace(place: Place | null) {
  const { setPlace } = useCompanion();
  const key = place && [place.o, place.muc, place.passage?.id, place.questionId, place.lanLam].join("|");
  const latest = useRef(place);
  latest.current = place;
  useEffect(() => {
    setPlace(latest.current);
    return () => setPlace(null);
  }, [key, setPlace]);
}

const ROUTES: [RegExp, Place["o"]][] = [[/^\/$/, "nha"], [/^\/thu-vien/, "thu-vien"], [/^\/on-tap/, "on-tap"], [/^\/de-thi\/?$/, "de"], [/^\/luyen-dang/, "de"], [/^\/tien-do/, "tien-do"], [/^\/(lop|vao-lop)/, "lop"]];
const ALOUD = "readclue.aloud";
/** Em chưa tắt tiếng cô (chưa chọn gì thì coi là muốn nghe, vì cô chỉ nói sau khi em bấm). */
export const wantsVoice = () => readAloud() !== "0";
const readAloud = () => {
  try {
    return localStorage.getItem(ALOUD);
  } catch {
    return null;
  }
};

/**
 * Thầy cô ảo đi cùng em qua các màn: gợi câu nên hỏi, trả lời thành tiếng, phản ứng khi có kết quả. Lúc đang làm đề
 * thì không có mặt, như phòng thi. Câu soạn sẵn không tốn tiền; hỏi tự do đi qua máy chủ (`/api/hoi-co`).
 */
export function CompanionProvider({ children }: { children: ReactNode }) {
  const { pathname } = useLocation();
  const { demo, tutor, voice: hasVoice } = useServerStatus();
  const { voice, who } = useVoice();
  const { say, stop, now } = useSpeech();
  const [lines, setLines] = useState<{ duyet: string | null; loi: Line[] } | null>(null);
  const beats = useRef<Record<string, Promise<Track | null>>>({});
  const [own, setPlace] = useState<Place | null>(null);
  const [open, setOpenRaw] = useState(false);
  const [turns, setTurns] = useState<Turn[]>([]);
  const [busy, setBusy] = useState(false);
  const [guide, setGuide] = useState<Guide | null>(null);
  const [pose, setPose] = useState<Pose>("nghi");
  const [aloud, setAloudRaw] = useState(() => readAloud() === "1");
  const rest = useRef<ReturnType<typeof setTimeout>>();

  const place = useMemo<Place | null>(() => own ?? (() => { const o = ROUTES.find(([re]) => re.test(pathname))?.[1]; return o ? { o } : null; })(), [own, pathname]);
  // Lời chưa duyệt thì bản thật không tải tệp này về.
  const allowed = demo || COMPANION_APPROVED;
  const on = allowed && !!lines && !!place;

  useEffect(() => {
    if (!allowed) return;
    let alive = true;
    fetch("/giang/dong-hanh/bai.json").then((r) => (r.ok ? r.json() : null)).then((d) => alive && d && Array.isArray(d.loi) && setLines(d)).catch(none);
    return () => { alive = false; };
  }, [allowed]);
  useEffect(() => (on ? followGaze() : undefined), [on]);

  // Sang màn khác: im lặng, đóng khung. Sang bài khác thì bỏ cuộc hỏi đáp cũ.
  const talk = useRef(0); // tăng lên là lời đang đọc dở bị bỏ
  const hush = useCallback(() => { talk.current++; stop(); }, [stop]);
  useEffect(() => { hush(); setOpenRaw(false); }, [pathname, hush]);
  const about = place?.passage?.id ?? pathname;
  useEffect(() => setTurns([]), [about]);

  const setAloud = useCallback((v: boolean) => {
    setAloudRaw(v);
    if (!v) hush();
    try {
      localStorage.setItem(ALOUD, v ? "1" : "0");
    } catch {
      /* chỉ nhớ trong phiên này */
    }
  }, [hush]);

  const strike = useCallback((p: Pose, ms: number) => {
    setPose(p);
    clearTimeout(rest.current);
    rest.current = setTimeout(() => setPose("nghi"), ms);
  }, []);
  useEffect(() => () => clearTimeout(rest.current), []);

  const speakLine = useCallback(async (l: Speech, v: Voice) => {
    const mine = ++talk.current;
    const clip = clipOf("dong-hanh", await (beats.current[v.id] ??= loadTrack("dong-hanh", v)), l.id);
    if (mine === talk.current) say({ id: l.id, loi: fill(l.loi, v.gioi), ...clip }, none);
    return clip.beat?.dai ?? 4;
  }, [say]);

  const speakReply = useCallback((id: string, loi: string, so_doan: number, giong: string) => {
    const mine = ++talk.current;
    return sayReply(say, { id, loi, so_doan }, giong, () => mine === talk.current);
  }, [say]);

  // Mỗi lần nói một câu soạn sẵn thì chuyển sang cách nói kế tiếp, kể cả khi em sang bài khác.
  const turnOf = useRef<Record<string, number>>({});
  const nextWay = (l: Line) => {
    const ways = waysOf(l);
    const k = turnOf.current[l.id] ?? 0;
    turnOf.current[l.id] = k + 1;
    return ways[k % ways.length];
  };

  const setOpen = useCallback((v: boolean) => {
    setOpenRaw(v);
    if (!v) hush();
    else if (readAloud() !== "0") setAloud(true);
  }, [setAloud, hush]);

  const canAsk = tutor && !!place?.passage;
  /** Câu hỏi nhanh này đã nói hết các cách trong cuộc hỏi đáp đang mở chưa. */
  const spent = (l: Line) => turns.filter((t) => t.tu === l.id).length >= waysOf(l).length;
  const ask: Companion["ask"] = async (text, more) => {
    if (!place?.passage || busy) return false;
    const { passage, questionId, lanLam } = place;
    const last = [...turns].reverse().find((t) => t.id && t.hoi && !t.baoSai);
    const heard = turns.filter((t) => t.loai !== "loi" && !t.baoSai).map((t) => t.loi);
    setBusy(true);
    hush();
    setPose("hoi");
    try {
      const r = await api.askTeacher({ passage_id: passage.id, question_id: questionId, lan_lam: lanLam, hoi: text, truoc: last ? [last.hoi!, last.loi] : null, da_noi: [...(more?.daNoi ?? []), ...heard].slice(-6), thay: voice.gioi === "nam" }, place.memberToken);
      setTurns((t) => [...t, { key: r.id, id: r.id, so_doan: r.so_doan, hoi: more?.hien ?? text, loi: r.loi, loai: r.loai, cau: r.cau === null ? undefined : passage.sentences[r.cau]?.text }]);
      strike(r.loai === "tra_loi" ? "y" : "hoi", 6000);
      // Chữ hiện trước, cô đọc luôn ngay sau đó.
      if (hasVoice && readAloud() !== "0") void speakReply(r.id, r.loi, r.so_doan, voice.id);
      return true;
    } catch (e) {
      setPose("nghi");
      setTurns((t) => [...t, { key: `loi-${t.length}`, hoi: more?.hien ?? text, loi: (e as Error).message, loai: "loi" }]);
      return false;
    } finally {
      setBusy(false);
    }
  };

  const value: Companion = {
    guide, setGuide,
    on, open: open && on, setOpen, pose, speaking: !!now, busy, place, setPlace, turns, aloud, setAloud, hush, canAsk, ask,
    quick: on ? lines.loi.filter((l) => l.hoi && l.o === place.o && (!l.muc || l.muc === place.muc) && (canAsk || !spent(l))) : [],
    askLine: (l) => {
      // Đã nghe hết các cách soạn sẵn mà em vẫn hỏi: AI trả lời theo đúng bài và câu em đang làm.
      if (canAsk && spent(l)) return void ask(l.hoi!);
      const s = nextWay(l);
      setTurns((t) => [...t, { key: `${s.id}-${t.length}`, tu: l.id, noi: s, hoi: l.hoi, loi: fill(s.loi, voice.gioi) }]);
      if (aloud) void speakLine(s, voice).then((sec) => strike("y", sec * 1000));
      else strike("y", 3000);
    },
    replay: (t) => {
      if (t.noi) return () => void speakLine(t.noi!, voice);
      return t.id && t.so_doan && hasVoice && !t.baoSai ? () => void speakReply(t.id!, t.loi, t.so_doan!, voice.id) : null;
    },
    sample: (v) => {
      const l = lines?.loi.find((x) => x.id === "chao");
      if (l) void speakLine(l, v);
    },
    react: (m) => {
      if (!on) return;
      strike(POSE_AT[m], 3600);
      const l = lines.loi.find((x) => x.id === m);
      if (l && aloud) void speakLine(nextWay(l), voice);
    },
    report: (t) => {
      if (!t.id) return;
      setTurns((all) => all.map((x) => (x.key === t.key ? { ...x, baoSai: true, loi: `Cảm ơn em đã báo. Em đừng dùng lời này nhé, thầy cô sẽ xem lại. ${who["Cô"]} xin lỗi em.`, cau: undefined } : x)));
      hush();
      strike("tiec", 3000);
      void api.reportTeacher(t.id).catch(none);
    },
  };
  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}
