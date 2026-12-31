import { Tip } from "../components/Tip";
import { useState } from "react";
import { Link, useParams, useSearchParams } from "react-router-dom";
import { api, type ReportContent } from "../api";
import { CopyButton } from "../components/CopyButton";
import { ErrorBox, Loading, useAsync } from "../components/common";
import { ChevronLeft, ChevronRight, Icon, Printer } from "../components/icons";
import { BackLink } from "../components/forms";
import { CHANNEL_NAME } from "../components/teacher/Members";
import { TeacherOnly } from "../components/teacher/TeacherOnly";
import { day, dayTime } from "../labels";
import { usePageTitle } from "../pageTitle";

/** Cộng ngày trên chuỗi `YYYY-MM-DD`, không đụng múi giờ của máy. */
export function addDays(date: string, n: number): string {
  const d = new Date(`${date}T00:00:00Z`);
  d.setUTCDate(d.getUTCDate() + n);
  return d.toISOString().slice(0, 10);
}

/** Báo cáo tuần cho phụ huynh (T30): thầy cô đọc, chọn bài tuần tới, chốt, rồi tự chép hoặc in để gửi. */
export function ParentReport() {
  return <TeacherOnly>{(token) => <Report token={token} />}</TeacherOnly>;
}

function Report({ token }: { token: string }) {
  const { lop = "", hs = "" } = useParams();
  const [search, setSearch] = useSearchParams();
  const week = search.get("tuan") ?? undefined;
  const [next, setNext] = useState<string | undefined>(undefined);
  const { data: r, error, loading, reload } = useAsync(() => api.parentReport(token, lop, hs, { week, next }), [token, lop, hs, week, next]);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);
  usePageTitle(r ? `Báo cáo của ${r.nickname}` : null);

  if (loading && !r) return <Loading />;
  if (error || !r) return <ErrorBox message={error ?? "Không mở được báo cáo."} onRetry={reload} />;

  const latest = r.versions[0];
  // Đã chốt thì hiện bản đã chốt, trừ khi có bài mới hoặc thầy cô vừa đổi bài tuần tới.
  const editing = !latest || r.has_new_data;
  const content = editing ? r.draft : latest.content;
  const go = (n: number) => { setNext(undefined); setErr(null); setSearch({ tuan: addDays(r.week, n) }, { replace: true }); };
  const thisWeek = addDays(r.week, 7) > new Date().toLocaleDateString("sv-SE");
  const act = async (work: () => Promise<unknown>) => {
    setBusy(true);
    setErr(null);
    try {
      await work();
      reload();
    } catch (e) {
      setErr((e as Error).message);
    } finally {
      setBusy(false);
    }
  };
  const head = `Báo cáo đọc hiểu của ${r.nickname}, lớp ${r.class_name}`;

  return (
    <div className="stack report-page">
      <BackLink className="no-print" to={`/giao-vien?lop=${lop}&phan=hoc-sinh`}>{r.class_name}</BackLink>
      <article className="card report-paper" aria-labelledby="ten-bao-cao">
        <h1 id="ten-bao-cao">{head}</h1>
        <div className="row week-nav">
          <button type="button" className="btn ghost icon-button no-print" aria-label="Tuần trước" onClick={() => go(-7)}><Icon as={ChevronLeft} size={20} /></button>
          <span>Tuần {day(`${r.week}T00:00:00`)} đến {day(`${addDays(r.week, 6)}T00:00:00`)}</span>
          <button type="button" className="btn ghost icon-button no-print" aria-label="Tuần sau" disabled={thisWeek} onClick={() => go(7)}><Icon as={ChevronRight} size={20} /></button>
        </div>
        {r.demo && <p className="notice warn small">Dữ liệu giả lập, không phải học sinh thật.</p>}
        <Sections c={content} />
      </article>

      <section className="card stack no-print" aria-labelledby="gui-bao-cao">
        <h2 id="gui-bao-cao">{editing ? "Chốt báo cáo" : "Gửi cho gia đình"}</h2>
        {editing ? (
          <>
            {latest && <p>Có dữ liệu mới sau bản chốt ngày {dayTime(latest.reviewed_at)}. Thầy cô đọc lại rồi chốt bản mới.</p>}
            {r.options.length > 0 && (
              <div className="field due-field">
                <label htmlFor="bai-toi">Bài nên làm tuần tới</label>
                <select id="bai-toi" value={next ?? r.draft.next_passage_id ?? ""} onChange={(e) => setNext(e.target.value || undefined)}>
                  {!r.draft.next_passage_id && <option value="">Chưa chọn bài</option>}
                  {r.options.map((o) => <option key={o.id} value={o.id}>{o.title}{o.da_giao ? " (đã giao)" : ""}</option>)}
                </select>
              </div>
            )}
            {!r.can_review && <p className="notice warn">Còn {r.pending_items} ý trong đề thi thử thầy cô chưa kiểm. <Link to={`/giao-vien?lop=${lop}&phan=bai-lam`}>Kiểm bài</Link> xong mới chốt được, để điểm gửi gia đình là điểm thầy cô đã xem.</p>}
            <div><button type="button" className="btn primary" disabled={busy || loading || !r.can_review} onClick={() => act(() => api.reviewReport(token, lop, hs, { week: r.week, next_passage_id: r.draft.next_passage_id }))}>{busy ? "Đang lưu…" : "Đã đọc, chốt báo cáo"}</button></div>
          </>
        ) : (
          <>
            <p>
              Bản {latest.version}, chốt {dayTime(latest.reviewed_at)}.
              {latest.sent_at && latest.sent_channel && <> Đã ghi là gửi qua {CHANNEL_NAME[latest.sent_channel as keyof typeof CHANNEL_NAME] ?? latest.sent_channel} ngày {day(latest.sent_at)}.</>}
              {r.send_failed && <> Lần gửi gần nhất không tới gia đình.</>}
            </p>
            <div className="row">
              <CopyButton text={latest.content.text} label="Chép nội dung" primary />
              <button type="button" className="btn" onClick={() => window.print()}><Icon as={Printer} />In</button>
            </div>
            <p className="small muted">ReadClue không tự gửi. Thầy cô dán vào kênh gia đình đã chọn, rồi ghi lại ở đây.</p>
            {r.channel ? (
              <div className="row">
                {!latest.sent_at && <button type="button" className="btn" disabled={busy} onClick={() => act(() => api.reportSent(token, lop, latest.id, false))}>Đã gửi qua {CHANNEL_NAME[r.channel]}</button>}
                <button type="button" className="btn ghost" disabled={busy || r.send_failed} onClick={() => act(() => api.reportSent(token, lop, latest.id, true))}>Gửi không tới</button>
              </div>
            ) : (
              <p className="small muted">Chưa ghi là đã gửi được: {r.send_block_reason}</p>
            )}
          </>
        )}
        {err && <ErrorBox message={err} />}
      </section>
      {r.offer_code && !editing && (
        <section className="card stack no-print" aria-labelledby="hoi-gia">
          <div className="tip-line"><h2 id="hoi-gia">Liên kết hỏi ý kiến về giá</h2><Tip about="liên kết này">Tin riêng của lớp thử nghiệm, gửi tách khỏi báo cáo. Mỗi gia đình một liên kết.</Tip></div>
          <p className="muted">Gia đình trả lời trong 3 ngày.</p>
          <p className="keybox">{`${window.location.origin}/dat-truoc/${r.offer_code}`}</p>
          <div className="row"><CopyButton text={`${window.location.origin}/dat-truoc/${r.offer_code}`} label="Chép liên kết" /></div>
        </section>
      )}
    </div>
  );
}

function Sections({ c }: { c: ReportContent }) {
  return (
    <>
      <h2>Điểm đề thi thử</h2>
      <p>{c.diem}</p>
      <h2>Kỹ năng nên luyện</h2>
      <p>{c.ky_nang}</p>
      <h2>Việc nên làm tuần tới</h2>
      <p>{c.viec}</p>
      <p className="small muted">Tính trên {c.tong_cau} câu con làm trong tuần. Điểm dùng để biết nên luyện gì, không dự báo điểm thi thật.</p>
    </>
  );
}
