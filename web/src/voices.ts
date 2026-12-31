import { useSyncExternalStore } from "react";
import list from "./giong.json";

export type Gender = "nu" | "nam";
export type Region = "bac" | "trung" | "nam";
/** Một giọng dựng sẵn bằng VieNeu-TTS. `web/scripts/dung-giong.py` đọc cùng danh sách này. */
export interface Voice { id: string; vung: Region; gioi: Gender; vieneu: string }

export const VOICES = list as Voice[];
export const REGION: Record<Region, string> = { bac: "Miền Bắc", trung: "Miền Trung", nam: "Miền Nam" };

/** Cách xưng hô theo giọng: giọng nữ là cô Mây, giọng nam là thầy Phong. */
export const WHO = {
  nu: { ten: "cô Mây", Ten: "Cô Mây", "cô": "cô", "Cô": "Cô", "Tên": "Mây" },
  nam: { ten: "thầy Phong", Ten: "Thầy Phong", "cô": "thầy", "Cô": "Thầy", "Tên": "Phong" },
} as const;

/** Kịch bản viết `{cô}`, `{Cô}`, `{Tên}`; đổi theo giọng em chọn. */
export const fill = (s: string, g: Gender) => s.replace(/\{(cô|Cô|Tên)\}/g, (_, k: "cô" | "Cô" | "Tên") => WHO[g][k]);

export const voiceOf = (vung: Region, gioi: Gender) => VOICES.find((v) => v.vung === vung && v.gioi === gioi) ?? VOICES[0];

/**
 * Cả web dùng một giọng: cô Mây miền Bắc (người dùng chốt 31/12/2026). Tiếng và hình của các giọng khác vẫn để đó;
 * muốn cho em chọn lại thì đổi thành `true`, ô chọn giọng tự hiện.
 */
export const CHOOSE_VOICE = false;

const KEY = "readclue.voice";
const subs = new Set<() => void>();
let picked: Voice | null = null;

function read(): Voice {
  if (!CHOOSE_VOICE) return VOICES[0];
  if (picked) return picked;
  let id: string | null = null;
  try {
    id = localStorage.getItem(KEY);
  } catch {
    /* trình duyệt chặn lưu: dùng giọng mặc định */
  }
  return (picked = VOICES.find((v) => v.id === id) ?? VOICES[0]);
}

/** Giọng đang dùng; khi cho chọn thì nhớ trên máy này, dùng chung cho buổi học và người đi cùng. */
export function useVoice() {
  const voice = useSyncExternalStore((f) => (subs.add(f), () => void subs.delete(f)), read);
  const setVoice = (v: Voice) => {
    picked = v;
    try {
      localStorage.setItem(KEY, v.id);
    } catch {
      /* vẫn đổi được trong phiên này */
    }
    subs.forEach((f) => f());
  };
  return { voice, setVoice, who: WHO[voice.gioi] };
}
