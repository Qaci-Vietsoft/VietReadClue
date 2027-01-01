import type { Genre } from "./api";

/**
 * Buổi học với cô ảo: cô không giảng sẵn mà dẫn em đi năm bước, nhận ra điều lạ, hỏi vì sao, tìm căn cứ, nối thành ý, soát
 * lại. Mỗi bài là một thư mục trong `public/giang/<slug>/`: `bai.json` là kịch bản, `<giọng>/<id>.m4a` là tiếng dựng sẵn,
 * `<giọng>/nhip.json` là độ mở miệng và giờ bắt đầu từng câu. `{cô}`, `{Cô}`, `{Tên}` đổi theo giọng (`voices.ts`).
 * Buổi học không gọi AI: rẽ nhánh theo câu em bấm, nên thầy cô duyệt được mọi lời trước khi học sinh nghe.
 */
export interface Speech { id: string; loi: string }

/** Em bấm một câu trong bài. Mỗi câu có lời đáp riêng: `duoc` là câu dùng được, còn lại thì cô chỉ hướng tìm tiếp. */
export interface Find {
  dap: (Speech & { cau: number[]; duoc?: boolean; /** Chữ đáng chú ý trong câu, để tô và ghi lên bảng. */ chu?: string })[];
  /** Lời đáp cho những câu không kể ở trên. */
  khac?: Speech;
  /** Em chưa tìm ra: thu lại còn vài câu, trong đó đúng một câu dùng được. */
  hep: Speech & { cau: number[] };
}

/** Em viết ý của mình rồi so với cách cô nghĩ. Không chấm. */
export interface Write {
  /** Vài chữ mở đầu câu, hiện mờ trong ô viết. */
  mo: string;
  goi_y: Speech[];
  /** Gợi ý cuối: trò nối, mỗi cặp là [chi tiết trong bài, điều nó nói tới]. */
  tro?: Speech & { cot: [string, string]; cap: [string, string][]; xong: Speech };
  co: Speech;
  /** Câu cô viết, ghi lên bảng để em so. */
  mau: string;
}

export interface Step extends Speech {
  dang: "chao" | "doc" | "tim" | "viet" | "soat" | "ket";
  /** Tên bước nghĩ. */
  viec?: string;
  tim?: Find;
  viet?: Write;
  /** Em tự soát câu vừa viết: trả lời "chưa" thì cô chỉ cách sửa. */
  soat?: { hoi: (Speech & { chua: Speech })[]; xong: Speech };
  /** Cách nghĩ mang sang bài khác, hiện ở cuối buổi. */
  nho?: string[];
}

/** "Em vướng một câu": cô hỏi (`thu`) trước, em nghĩ xong mới nghe cô nói (`loi`), chưa hiểu thì còn các cách nói khác. */
export interface LineHelp extends Speech { dong: number[]; bang: string; thu: Speech; ro_hon: Speech[] }

export interface Lesson { slug: string; ten: string; tac_gia: string; duyet: string | null; buoc: Step[]; cau: LineHelp[] }

/** `dai`: số giây; `mieng`: mỗi chữ số là độ mở miệng (0–9) của 50 ms; `dong`: giây bắt đầu từng dòng thơ; `chu`: dấu của lời đã đọc, để biết tiếng còn khớp chữ. */
export interface Beat { dai: number; mieng: string; dong?: number[]; chu?: string }
export type Beats = Record<string, Beat>;

/** Lời của người đi cùng (`dong-hanh/bai.json`) đã được duyệt chưa; chưa thì chỉ bản trình diễn mới tải và hiện. */
export const COMPANION_APPROVED = true;

/** Mục lục sách lớp 6 (`content/sgk/lop-6.json`) đã có người duyệt chưa; phải khớp `duyet` trong tệp. */
export const TEXTBOOK_APPROVED = false;

/** Bài đã có buổi học. `duyet` ghi ai duyệt, ngày nào; ở đây phải khớp `bai.json`; chưa duyệt thì chỉ bản trình diễn mới hiện. */
export const LESSONS: { slug: string; ten: string; the_loai: Genre; duyet: boolean }[] = [
  { slug: "banh-troi-nuoc", ten: "Bánh trôi nước", the_loai: "tho", duyet: true },
  { slug: "chiec-ao-len", ten: "Chiếc áo len xanh rêu", the_loai: "truyen", duyet: true },
  { slug: "la-cay-doi-mau", ten: "Vì sao lá cây đổi màu?", the_loai: "thong_tin", duyet: true },
  { slug: "ca-dao-cong-cha", ten: "Công cha như núi Thái Sơn", the_loai: "tho", duyet: true },
  { slug: "dung-ngai-hoi", ten: "Đừng ngại hỏi", the_loai: "nghi_luan", duyet: true },
  { slug: "thu-dieu", ten: "Thu điếu", the_loai: "tho", duyet: true },
  { slug: "le-xuong-danh-khoa-dinh-dau", ten: "Lễ xướng danh khoa Đinh Dậu", the_loai: "tho", duyet: true },
  { slug: "ca-dao-trao-phung", ten: "Chùm ca dao trào phúng", the_loai: "tho", duyet: true },
  { slug: "truyen-cuoi-dan-gian", ten: "Chùm truyện cười dân gian Việt Nam", the_loai: "truyen", duyet: true },
  { slug: "nam-quoc-son-ha", ten: "Nam quốc sơn hà", the_loai: "tho", duyet: true },
  { slug: "thien-truong-van-vong", ten: "Thiên Trường vãn vọng", the_loai: "tho", duyet: true },
  { slug: "hich-tuong-si", ten: "Hịch tướng sĩ (trích)", the_loai: "nghi_luan", duyet: true },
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
  if (!r.ok || !(r.headers.get("content-type") ?? "").includes("json")) throw new Error("Chưa tải được buổi học. Em thử lại nhé.");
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

/** Tách lời nói thành từng câu để làm phụ đề. Ngoặc đóng đi liền câu trước nó. */
export const sentencesOf = (loi: string) => loi.match(/[^.!?\n]+(?:[.!?]+[”’)]*)*/g)?.map((s) => s.trim()).filter(Boolean) ?? [];

/** Phần câu hỏi trong lời cô, để giữ trên ô viết khi cô đã nói sang gợi ý. */
export const questionOf = (loi: string) => sentencesOf(loi).filter((s) => s.endsWith("?")).join(" ");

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
