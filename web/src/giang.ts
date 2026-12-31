import type { Genre } from "./api";

/**
 * Bài giảng với cô ảo (thử nghiệm). Mỗi bài là một thư mục trong `public/giang/<slug>/`: `bai.json` là
 * kịch bản, `<giọng>/<id>.m4a` là tiếng dựng sẵn, `<giọng>/nhip.json` là độ mở miệng và giờ bắt đầu từng câu.
 * Trong kịch bản, `{cô}`, `{Cô}`, `{Tên}` đổi theo giọng em chọn (`voices.ts`).
 * Lời giảng cố định chứ không để AI nói tự do, nên thầy cô duyệt được từng câu trước khi học sinh nghe.
 */
export interface Speech { id: string; loi: string }

export interface Step extends Speech {
  dang: "chao" | "doc" | "hoi" | "giang" | "choi" | "ket";
  /** Các dòng văn bản đang nói tới. */
  dong?: number[];
  /** Câu cô hỏi trước khi giảng, để em nói thử. Em hiểu rồi thì khỏi nghe giảng lại. */
  thu?: Speech;
  /** Ý chính ghi lên bảng sau khi giảng. */
  bang?: string;
  /** Các cách giảng khác khi em bấm "Em chưa hiểu": mỗi lần bấm nói một cách, không lặp lại lời cũ. */
  ro_hon?: Speech[];
  hoi?: { kieu: "chon-cau"; dung: number[]; khen: Speech; goi_y: Speech[] };
  /** Trò nối: [chi tiết trong bài, điều nó nói tới]. */
  cap?: [string, string][];
  /** Tên hai cột của trò nối. */
  cot?: [string, string];
  xong?: Speech;
}

export interface Lesson { slug: string; ten: string; tac_gia: string; duyet: string | null; buoc: Step[] }

/** `dai`: số giây; `mieng`: mỗi chữ số là độ mở miệng (0–9) của 50 ms; `dong`: giây bắt đầu từng dòng thơ; `chu`: dấu của lời đã đọc, để biết tiếng còn khớp chữ. */
export interface Beat { dai: number; mieng: string; dong?: number[]; chu?: string }
export type Beats = Record<string, Beat>;

/** Lời của người đi cùng (`dong-hanh/bai.json`) đã được duyệt chưa; chưa thì chỉ bản trình diễn mới tải và hiện. */
export const COMPANION_APPROVED = true;

/** Bài đã có lời giảng. `duyet` ghi ai duyệt, ngày nào; ở đây phải khớp `bai.json`; chưa duyệt thì chỉ bản trình diễn mới hiện. */
export const LESSONS: { slug: string; ten: string; the_loai: Genre; duyet: boolean }[] = [
  { slug: "banh-troi-nuoc", ten: "Bánh trôi nước", the_loai: "tho", duyet: true },
  { slug: "chiec-ao-len", ten: "Chiếc áo len xanh rêu", the_loai: "truyen", duyet: true },
  { slug: "la-cay-doi-mau", ten: "Vì sao lá cây đổi màu?", the_loai: "thong_tin", duyet: true },
  { slug: "ca-dao-cong-cha", ten: "Công cha như núi Thái Sơn", the_loai: "tho", duyet: true },
  { slug: "dung-ngai-hoi", ten: "Đừng ngại hỏi", the_loai: "nghi_luan", duyet: true },
  { slug: "thu-dieu", ten: "Thu điếu", the_loai: "tho", duyet: true },
];

const DONE = "readclue.learned";
/** Buổi học em đã nghe hết trên máy này, để lần sau mời bài khác. */
export function learned(): string[] {
  try {
    const v = JSON.parse(localStorage.getItem(DONE) ?? "[]");
    return Array.isArray(v) ? v.filter((x) => typeof x === "string") : [];
  } catch {
    return [];
  }
}
export function markLearned(slug: string) {
  try {
    localStorage.setItem(DONE, JSON.stringify([...new Set([...learned(), slug])]));
  } catch {
    /* không lưu được thì lần sau vẫn mời lại */
  }
}

export const lessonFor = (slug: string | undefined, demo: boolean) => LESSONS.find((l) => l.slug === slug && (l.duyet || demo)) ?? null;

const base = (slug: string) => `/giang/${encodeURIComponent(slug)}`;
export const clipUrl = (slug: string, voice: string, id: string) => `${base(slug)}/${voice}/${id}.m4a`;

async function get<T>(path: string): Promise<T> {
  const r = await fetch(path);
  if (!r.ok || !(r.headers.get("content-type") ?? "").includes("json")) throw new Error("Chưa tải được bài giảng. Em thử lại nhé.");
  return r.json();
}

export const loadLesson = (slug: string) => get<Lesson>(`${base(slug)}/bai.json`);

/** Tiếng của một bài: `giong` là giọng thật sự có tệp. */
export interface Track { giong: string; beats: Beats }

/** Giọng em chọn chưa dựng cho bài này thì dùng giọng miền Bắc của cùng người dạy; vẫn không có thì chỉ hiện chữ. */
export async function loadTrack(slug: string, voice: { id: string; gioi: string }): Promise<Track | null> {
  for (const giong of new Set([voice.id, `bac-${voice.gioi}`])) {
    const beats = await get<Beats>(`${base(slug)}/${giong}/nhip.json`).catch(() => null);
    if (beats) return { giong, beats };
  }
  return null;
}
/** Dấu của bản thu: độ mở miệng đo từ chính tệp tiếng, nên thu lại thì dấu đổi và trình duyệt tải tiếng mới. */
export function takeMark(b: Beat): string {
  let h = 5381;
  for (const c of `${b.dai}|${b.mieng}`) h = (Math.imul(h, 33) ^ c.charCodeAt(0)) >>> 0;
  return h.toString(36);
}
/** Tiếng và nhịp của một câu; câu chưa dựng thì không có, để màn hình chạy bằng chữ. */
export const clipOf = (slug: string, t: Track | null | undefined, id: string) => (t?.beats[id] ? { url: `${clipUrl(slug, t.giong, id)}?v=${takeMark(t.beats[id])}`, beat: t.beats[id] } : {});

export const mouthAt = (b: Beat | undefined, t: number) => (b ? Number(b.mieng[Math.floor(t * 20)] ?? 0) : 0);

/** Dòng thơ đang đọc ở giây `t`. */
export function lineAt(starts: number[] | undefined, t: number): number {
  if (!starts) return -1;
  let i = -1;
  while (i + 1 < starts.length && starts[i + 1] <= t) i++;
  return i;
}

/** Tách lời nói thành từng câu để làm phụ đề. */
export const sentencesOf = (loi: string) => loi.match(/[^.!?\n]+[.!?]*/g)?.map((s) => s.trim()).filter(Boolean) ?? [];

/** Câu phụ đề ở giây `t`: chia thời gian theo độ dài chữ, đủ khớp cho lời nói đều. */
export function captionAt(loi: string, dai: number, t: number): string {
  const parts = sentencesOf(loi);
  const total = parts.reduce((n, s) => n + s.length, 0) || 1;
  let end = 0;
  for (const s of parts) {
    end += (s.length / total) * dai;
    if (t < end) return s;
  }
  return parts[parts.length - 1] ?? "";
}
