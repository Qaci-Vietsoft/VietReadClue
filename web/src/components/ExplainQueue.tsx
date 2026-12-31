import { useMemo, useState } from "react";
import { Link } from "react-router-dom";
import { api, type ExplainVariant, type ReviewerCred, type VariantStatus } from "../api";
import { ErrorBox, Loading, useAsync } from "./common";
import { Tabs } from "./Tabs";

const STATUS: [VariantStatus, string][] = [["cho_duyet", "Chờ duyệt"], ["dung", "Đang dùng"], ["an", "Đã ẩn"]];
const NONE: Record<VariantStatus, string> = {
  cho_duyet: "Không còn lời nào chờ duyệt.",
  dung: "Chưa có lời nào được duyệt. Học sinh đang nghe hai lời ghép từ đáp án.",
  an: "Chưa ẩn lời nào.",
};

/** Gom các phần tử liền nhau cùng khoá. */
function groups<T>(list: T[], key: (t: T) => string): T[][] {
  const out: T[][] = [];
  for (const t of list) {
    const last = out[out.length - 1];
    if (last && key(last[0]) === key(t)) last.push(t);
    else out.push([t]);
  }
  return out;
}

/**
 * Duyệt các cách giải thích cô nói khi học sinh bấm "Chưa hiểu". Mỗi bài một ngăn, mở ra thì thấy từng câu kèm đáp án để đối
 * chiếu. Học sinh chỉ nghe lời ở mục "Đang dùng".
 */
export function ExplainQueue({ reviewer }: { reviewer: ReviewerCred }) {
  const [status, setStatus] = useState<VariantStatus>("cho_duyet");
  const { data, error, loading, reload } = useAsync(() => api.explainVariants(reviewer), [reviewer]);
  // Kết quả vừa bấm, chồng lên danh sách đã tải: dòng ở yên tại chỗ, bấm nhầm thì bấm lại được ngay.
  const [now, setNow] = useState<Record<string, Partial<ExplainVariant>>>({});
  const all = useMemo(() => data?.map((v) => ({ ...v, ...now[v.id], was: v.trang_thai })) ?? [], [data, now]);
  const count = (s: VariantStatus) => all.filter((v) => v.trang_thai === s).length;
  const shown = data ? groups(all.filter((v) => v.was === status), (v) => v.bai_id) : [];

  const decide = async (list: ExplainVariant[], dung: boolean, loi?: string[]) => {
    await api.reviewVariants(reviewer, list.map((v) => v.id), dung, loi);
    setNow((old) => ({ ...old, ...Object.fromEntries(list.map((v) => [v.id, { ...old[v.id], trang_thai: dung ? "dung" : "an", doi_dap_an: false, ...(loi && { loi }) } as Partial<ExplainVariant>])) }));
  };

  if (loading && !data) return <Loading />;
  if (error) return <ErrorBox message={error} onRetry={reload} />;
  return (
    <>
      <p className="muted" style={{ margin: 0 }}>Khi học sinh bấm “Chưa hiểu”, cô nói một cách khác lấy từ đây. Học sinh chỉ nghe những lời đang dùng.</p>
      <Tabs id="loi-giai" label="Trạng thái lời giải" tabs={STATUS.map(([s, name]) => [s, `${name} (${count(s)})`] as [VariantStatus, string])} value={status} onChange={(s) => { setStatus(s); reload(); }}>
        {shown.length === 0 && <p className="muted">{NONE[status]}</p>}
        {shown.map((bai) => <Passage key={`${status}|${bai[0].bai_id}`} list={bai} open={shown.length === 1} decide={decide} />)}
      </Tabs>
    </>
  );
}

type Decide = (list: ExplainVariant[], dung: boolean, loi?: string[]) => Promise<void>;

function Passage({ list, open, decide }: { list: ExplainVariant[]; open: boolean; decide: Decide }) {
  const left = list.filter((v) => v.trang_thai === "cho_duyet").length;
  const [first] = list;
  return (
    <details className="explain-passage" open={open || undefined}>
      <summary><b>{first.bai}</b><span className="muted small">lớp {first.lop}, {left ? `còn ${left} lời chờ duyệt` : `${list.length} lời`}</span></summary>
      <Link className="small" to={`/luyen/${first.bai_id}`} target="_blank" rel="noreferrer">Mở bài đọc ở thẻ mới</Link>
      {groups(list, (v) => v.cau_id).map((cau) => <Question key={cau[0].cau_id} list={cau} decide={decide} />)}
    </details>
  );
}

function Question({ list, decide }: { list: ExplainVariant[]; decide: Decide }) {
  const [q] = list;
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);
  const left = list.filter((v) => v.trang_thai === "cho_duyet");
  const both = async () => {
    setBusy(true);
    setErr(null);
    await decide(left, true).catch((e: Error) => setErr(e.message));
    setBusy(false);
  };
  return (
    <section className="explain-question">
      <h2>Câu {q.cau_so}. {q.cau}</h2>
      <p className="muted small">Đáp án: {q.dap_an.join("; ")}.{q.loi_giai && ` ${q.loi_giai}`}</p>
      <ul>{list.map((v, i) => <Variant key={v.id} v={v} n={i + 1} decide={decide} />)}</ul>
      {err && <p className="error" role="alert">{err}</p>}
      {left.length > 1 && <button className="btn sm" style={{ marginTop: "0.6rem" }} disabled={busy} onClick={() => void both()}>Duyệt cả {left.length} cách của câu {q.cau_so}</button>}
    </section>
  );
}

function Variant({ v, n, decide }: { v: ExplainVariant; n: number; decide: Decide }) {
  const [draft, setDraft] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);
  const run = async (dung: boolean, loi?: string[]) => {
    setBusy(true);
    setErr(null);
    try {
      await decide([v], dung, loi);
      setDraft(null);
    } catch (e) {
      setErr((e as Error).message);
    }
    setBusy(false);
  };
  const lines = draft?.split("\n").map((l) => l.trim()).filter(Boolean) ?? [];
  const what = `cách ${n}, câu ${v.cau_so}`;
  return (
    <li>
      {draft === null
        ? <p>{v.loi.join(" ")}</p>
        : <div className="field"><label htmlFor={`sua-${v.id}`}>Sửa cách {n}, mỗi dòng cô nói một lượt</label><textarea id={`sua-${v.id}`} value={draft} rows={Math.max(4, v.loi.length + 1)} onChange={(e) => setDraft(e.target.value)} /></div>}
      <p className="muted small" role="status">
        {[
          v.trang_thai === "dung" ? "Đang dùng" : v.trang_thai === "an" ? "Đã ẩn" : v.doi_dap_an ? "Đáp án của câu đã đổi, cần xem lại" : "Chờ duyệt",
          v.ai_sinh && "AI sinh khi học sinh hỏi",
          v.hien > 0 && `đã nghe ${v.hien} lần, ${v.chua_hieu} lần chưa hiểu`,
        ].filter(Boolean).join(" · ")}
      </p>
      {err && <p className="error" role="alert">{err}</p>}
      <div className="row">
        {draft === null ? (
          <>
            {v.trang_thai !== "dung" && <button className="btn sm primary" disabled={busy} aria-label={`Duyệt ${what}`} onClick={() => void run(true)}>Duyệt</button>}
            <button className="btn sm" disabled={busy} aria-label={`Sửa ${what}`} onClick={() => setDraft(v.loi.join("\n"))}>Sửa</button>
            {v.trang_thai !== "an" && <button className="btn sm" disabled={busy} aria-label={`Ẩn ${what}`} onClick={() => void run(false)}>Ẩn</button>}
          </>
        ) : (
          <>
            <button className="btn sm primary" disabled={busy || !lines.length} onClick={() => void run(true, lines)}>Lưu và duyệt</button>
            <button className="btn sm" disabled={busy} onClick={() => setDraft(null)}>Thôi</button>
          </>
        )}
      </div>
    </li>
  );
}
