import { useCallback, useRef, useState } from "react";
import { api, type GradedAnswer, type SpokenLine } from "./api";
import { isRight } from "./chuaBai";

/** Những cách giải thích em đã nghe cho một câu. `goc`: `loi_co` ban đầu; em làm lại bài thì nó đổi và sổ này bỏ đi. */
interface Told { goc?: SpokenLine[]; nghe: { giai: number; loi_co?: SpokenLine[] }[]; /** Đang nghe cách thứ mấy trong `nghe`. */ dang: number; het: boolean; busy: boolean; error: string | null }

/** Phần "Chưa hiểu" của một câu đã chốt mà chưa đúng. */
export interface Explain {
  again: () => void;
  busy: boolean;
  /** Đã nghe hết mọi cách trong kho và không có thêm. */
  het: boolean;
  error: string | null;
  /** Số cách đã nghe, cách đang nghe, và nút nghe lại một cách. */
  so: number;
  dang: number;
  replay: (k: number) => void;
  /** Lời giải đang nghe, khi khác với lời giải ghi sẵn trên thẻ. */
  loi: string[];
}

/**
 * Kho lời giải: `view(r)` trả câu `r` với lời giải em đang nghe, cách tải tiếng của lời ấy, và nút "Chưa hiểu". Máy chủ
 * chọn lời theo trọng số và sinh thêm khi hết (`routes/explain.rs`).
 */
export function useExplain(lanLam: string | null, memberToken?: string | null) {
  const [told, setTold] = useState<Record<string, Told>>({});
  const busy = useRef(new Set<string>());

  const again = useCallback(async (r: GradedAnswer, old: Told) => {
    const id = r.question_id;
    if (!lanLam || busy.current.has(id)) return;
    busy.current.add(id);
    setTold((m) => ({ ...m, [id]: { ...old, busy: true, error: null } }));
    let next: Told;
    try {
      const got = await api.explainAgain(id, lanLam, old.nghe.map((n) => n.giai), memberToken);
      next = got.het ? { ...old, het: true, busy: false, error: null } : { ...old, nghe: [...old.nghe, { giai: got.giai, loi_co: got.loi_co }], dang: old.nghe.length, busy: false, error: null };
    } catch (e) {
      next = { ...old, busy: false, error: (e as Error).message };
    }
    busy.current.delete(id);
    setTold((m) => ({ ...m, [id]: next }));
  }, [lanLam, memberToken]);

  return (first: GradedAnswer) => {
    const mine = told[first.question_id];
    const t: Told = mine && mine.goc === first.loi_co ? mine : { goc: first.loi_co, nghe: [{ giai: first.giai ?? 0, loi_co: first.loi_co }], dang: 0, het: false, busy: false, error: null };
    const { giai, loi_co } = t.nghe[t.dang];
    const lan = t.dang;
    const r: GradedAnswer = { ...first, loi_co, giai };
    const settled = !!first.trang_thai && first.trang_thai !== "cho_sua";
    const explain: Explain | undefined = lanLam && settled && !isRight(first) && first.loi_co?.length
      ? { again: () => void again(first, t), busy: t.busy, het: t.het, error: t.error, so: t.nghe.length, dang: lan, replay: (k) => setTold((m) => ({ ...m, [first.question_id]: { ...t, dang: k } })), loi: giai === 0 ? [] : (loi_co ?? []).slice(1).map((l) => l.loi) }
      : undefined;
    return {
      r, lan, explain,
      read: lanLam ? (what: number | string, giong: string, huy?: AbortSignal) => api.readSolution(first.question_id, lanLam, what, giong, memberToken, huy, settled ? { giai, lan } : undefined) : undefined,
    };
  };
}
