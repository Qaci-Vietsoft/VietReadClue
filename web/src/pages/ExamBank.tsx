import { useEffect, useState, type FormEvent } from "react";
import { Link, useSearchParams } from "react-router-dom";
import type { BankExam, ExamBankFilters, ExamBankQuery, Genre } from "../api";
import { ErrorBox, Loading, useAsync } from "../components/common";
import { AnswerChip, OriginalLink } from "../components/ExamSource";
import { Icon, Layers, Search } from "../components/icons";
import { examSource, firstResult, formatClock, formatPoints, loadStore, remainingSeconds } from "../exam";
import { bankSource, examKindName, FILTER_KEYS, kyThiName, lastBankExam, queryFromSearch, sourceLine } from "../examBank";
import { genreName } from "../labels";
import { useProgress } from "../store";

const SEARCH_DELAY = 300;

/**
 * Kho đề (`/de-thi`): đề thật đã công bố có nguồn, lọc theo năm, địa phương, kỳ thi, loại, thể loại,
 * dạng câu hỏi và tìm theo tác phẩm, tác giả. Bộ lọc nằm trên URL nên gửi link là thấy đúng kết quả.
 * Đề chưa làm được (chưa xác nhận quyền sử dụng văn bản) chỉ có thẻ thông tin. Đề thi thử ReadClue
 * (T31) vẫn ở cuối trang khi không lọc.
 */
export function ExamBank() {
  const [search, setSearch] = useSearchParams();
  const query = queryFromSearch(search);
  const key = FILTER_KEYS.map((k) => query[k] ?? "").join("|");
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const bank = useAsync(() => bankSource.list(query), [key]);
  const filtering = FILTER_KEYS.some((k) => query[k]);

  const setFilter = (k: keyof ExamBankQuery, v: string) =>
    setSearch(
      (prev) => {
        const next = new URLSearchParams(prev);
        if (v) next.set(k, v);
        else next.delete(k);
        return next;
      },
      { replace: true },
    );

  // Ô tìm: gõ tới đâu lọc tới đó, chờ em ngừng gõ một chút rồi mới ghi lên URL.
  const [text, setText] = useState(query.q ?? "");
  useEffect(() => {
    const t = window.setTimeout(() => {
      if ((search.get("q") ?? "") !== text.trim()) setFilter("q", text.trim());
    }, SEARCH_DELAY);
    return () => window.clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [text]);
  const submitSearch = (e: FormEvent) => {
    e.preventDefault();
    setFilter("q", text.trim());
  };
  const clear = () => {
    setText("");
    setSearch(new URLSearchParams(), { replace: true });
  };

  const de = bank.data?.de ?? [];
  // Đề làm được lên trên, đề chỉ có thẻ thông tin xuống dưới; trong mỗi nhóm giữ thứ tự máy chủ trả.
  const ready = de.filter(isDoable);
  const waiting = de.filter((e) => !isDoable(e));
  return (
    <div className="stack">
      <div className="row bank-head">
        <div className="bank-title">
          <h1 style={{ margin: 0 }}>Kho đề</h1>
          <p className="muted" style={{ margin: 0 }}>
            Đề Ngữ văn vào 10 đã công bố, có ghi nguồn. Em làm cả đề hoặc luyện riêng từng dạng câu hỏi.
          </p>
        </div>
        <span className="spacer" />
        <Link className="btn" to="/luyen-dang"><Icon as={Layers} /> Luyện theo dạng</Link>
      </div>

      <InProgressNotice />

      <form className="card bank-filters" role="search" aria-label="Lọc kho đề" onSubmit={submitSearch}>
        <div className="field bank-search">
          <label htmlFor="kho-tim">Tìm tác phẩm, tác giả</label>
          <div className="bank-search-box">
            <Icon as={Search} size={18} className="bank-search-icon" />
            <input
              id="kho-tim"
              type="search"
              value={text}
              placeholder="Ví dụ: thanh thao, bà ngoại"
              autoComplete="off"
              onChange={(e) => setText(e.target.value)}
            />
          </div>
        </div>
        <Filters filters={bank.data?.bo_loc ?? null} query={query} onChange={setFilter} />
      </form>

      <div className="row bank-count">
        <span role="status" aria-live="polite" className="muted small">
          {bank.loading && !bank.data ? "Đang tải kho đề…" : `${de.length} đề · ${ready.length} làm được`}
        </span>
        <span className="spacer" />
        {filtering && <button type="button" className="btn sm ghost" onClick={clear}>Xoá lọc</button>}
      </div>

      {bank.error && <ErrorBox message={bank.error} onRetry={bank.reload} />}
      {bank.loading && !bank.data && <Loading />}
      {bank.data && de.length === 0 && (
        <p className="muted">Không có đề nào khớp bộ lọc. Em thử bỏ bớt điều kiện nhé.</p>
      )}
      {ready.length > 0 && (
        <section className="stack bank-group" aria-labelledby="kho-lam-duoc">
          <h2 id="kho-lam-duoc" className="bank-group-title">Làm được ngay <span className="chip good">{ready.length}</span></h2>
          <div className="grid bank-grid">
            {ready.map((e) => <BankCard key={e.ma} exam={e} />)}
          </div>
        </section>
      )}
      {waiting.length > 0 && (
        <section className="stack bank-group" aria-labelledby="kho-cho-duyet">
          <h2 id="kho-cho-duyet" className="bank-group-title">
            Chưa làm được <span className="chip">{waiting.length}</span>
          </h2>
          <p className="muted small" style={{ margin: 0 }}>
            Đề đang chờ giáo viên duyệt hướng dẫn chấm hoặc chưa xác nhận quyền dùng văn bản. Em vẫn xem được đề gốc.
          </p>
          <div className="grid bank-grid">
            {waiting.map((e) => <BankCard key={e.ma} exam={e} />)}
          </div>
        </section>
      )}

      {!filtering && <MockExams hide={new Set(de.map((e) => e.exam_id).filter((x): x is string => !!x))} />}
    </div>
  );
}

const SELECTS: { k: Exclude<keyof ExamBankQuery, "q">; label: string }[] = [
  { k: "nam", label: "Năm" },
  { k: "dia_phuong", label: "Địa phương" },
  { k: "ky_thi", label: "Kỳ thi" },
  { k: "loai", label: "Loại đề" },
  { k: "the_loai", label: "Thể loại" },
  { k: "dang", label: "Dạng câu hỏi" },
];

function optionsOf(f: ExamBankFilters | null, k: Exclude<keyof ExamBankQuery, "q">): { v: string; t: string }[] {
  if (!f) return [];
  switch (k) {
    case "nam": return f.nam.map((n) => ({ v: String(n), t: String(n) }));
    case "dia_phuong": return f.dia_phuong.map((d) => ({ v: d, t: d }));
    case "ky_thi": return f.ky_thi.map((x) => ({ v: x, t: kyThiName(x) }));
    case "loai": return f.loai.map((x) => ({ v: x, t: examKindName(x) }));
    case "the_loai": return f.the_loai.map((x) => ({ v: x, t: genreName[x as Genre] ?? x }));
    case "dang": return f.dang.map((d) => ({ v: d.ma, t: d.ten }));
  }
}

function Filters({ filters, query, onChange }: { filters: ExamBankFilters | null; query: ExamBankQuery; onChange: (k: keyof ExamBankQuery, v: string) => void }) {
  return (
    <div className="bank-selects">
      {SELECTS.map(({ k, label }) => {
        const opts = optionsOf(filters, k);
        const cur = query[k] ?? "";
        // Giá trị lấy từ link chia sẻ mà kho chưa có vẫn hiện để em thấy đang lọc gì.
        if (cur && !opts.some((o) => o.v === cur)) opts.unshift({ v: cur, t: cur });
        return (
          <div className="field" key={k}>
            <label htmlFor={`kho-${k}`}>{label}</label>
            <select id={`kho-${k}`} value={cur} onChange={(e) => onChange(k, e.target.value)}>
              <option value="">Tất cả</option>
              {opts.map((o) => <option key={o.v} value={o.v}>{o.t}</option>)}
            </select>
          </div>
        );
      })}
    </div>
  );
}

/** Thẻ một đề thật: nguồn, tác phẩm, tác giả, nhãn đáp án, link đề gốc; làm được thì có nút làm. */
const isDoable = (e: BankExam) => e.co_the_lam && !!e.exam_id;

export function BankCard({ exam: e }: { exam: BankExam }) {
  const { progress } = useProgress();
  const doable = isDoable(e);
  const last = lastBankExam(progress, e.ma);
  const authors = [...new Set(e.van_ban.map((v) => v.tac_gia).filter(Boolean))];
  return (
    <article className={`card bank-card${doable ? "" : " info-only"}`} aria-label={`${sourceLine(e)}`}>
      <p className="bank-source">{sourceLine(e)}</p>
      <div>
        <h3>{e.van_ban.map((v) => v.ten).join(" / ") || "Chưa rõ tác phẩm"}</h3>
        {authors.length > 0 && <p className="muted small" style={{ margin: "0.15rem 0 0" }}>{authors.join(", ")}</p>}
      </div>
      <div className="row bank-chips">
        {[...new Set(e.van_ban.map((v) => v.the_loai))].map((g) => <span key={g} className="chip">{genreName[g] ?? g}</span>)}
        <span className="chip">{e.so_cau} câu · {e.tong_diem > 0 ? `${formatPoints(e.tong_diem)} điểm` : "chưa rõ điểm"}</span>
        {/* Barem AI chỉ mang nhãn "GV đã duyệt" khi đề đã mở; trước đó đề chưa có hướng dẫn chấm. */}
        {e.dap_an_loai === "ai_soan_da_duyet" && !doable
          ? <span className="chip">Chưa có hướng dẫn chấm</span>
          : <AnswerChip loai={e.dap_an_loai} nguon={e.dap_an_nguon} />}
        {last && <span className="chip good">Đã làm {formatPoints(last.diem)}/{formatPoints(last.tong)}</span>}
      </div>
      {!doable && <p className="bank-reason small">{e.ly_do ?? "Đề này chưa làm được trên ReadClue."}</p>}
      <div className="row bank-actions">
        {doable && <Link className="btn sm primary" to={`/de-thi/${e.exam_id}`}>{last ? "Làm lại đề" : "Làm đề"}</Link>}
        <OriginalLink url={e.nguon_url} />
      </div>
    </article>
  );
}

function InProgressNotice() {
  const [store] = useState(loadStore);
  const ip = store.inProgress;
  if (!ip) return null;
  const left = remainingSeconds(ip);
  return (
    <div className="notice row">
      <span>
        Em đang làm dở <b>{ip.ten}</b>
        {ip.untimed ? ", không tính giờ." : left > 0 ? <>, còn {formatClock(left)}.</> : ", đã hết giờ: mở lại để nộp bài."}
      </span>
      <Link className="btn sm primary" to={`/de-thi/${ip.examId}${ip.assignmentId ? `?bai-giao=${ip.assignmentId}` : ""}`}>Làm tiếp</Link>
    </div>
  );
}

/** Đề thi thử ReadClue (T31): phần Đọc hiểu theo mẫu, làm có giờ. Bỏ đề đã có trong kho đề. */
function MockExams({ hide }: { hide: Set<string> }) {
  const { data, error, loading, reload } = useAsync(() => examSource.list(), []);
  const [store] = useState(loadStore);
  const ip = store.inProgress;
  const list = (data ?? []).filter((e) => !hide.has(e.id));
  return (
    <section className="stack" aria-labelledby="de-thi-thu">
      <div>
        <h2 id="de-thi-thu" style={{ margin: 0 }}>Đề thi thử ReadClue</h2>
        <p className="muted small" style={{ margin: 0 }}>
          Phần Đọc hiểu theo đúng mẫu đề tuyển sinh vào lớp 10, làm có giờ. Nộp xong mới có điểm và nhận xét.
        </p>
      </div>
      {loading && <Loading />}
      {error && <ErrorBox message={error} onRetry={reload} />}
      {data && list.length === 0 && <p className="muted" style={{ margin: 0 }}>Chưa có đề thi thử nào mở. Giáo viên đang chuẩn bị đề.</p>}
      <div className="grid">
        {list.map((e) => {
          const first = firstResult(store, e.id);
          return (
            <Link key={e.id} to={`/de-thi/${e.id}`} className="card passage-card">
              <div className="row" style={{ gap: "0.4rem" }}>
                <span className="chip level">{e.mau.thoi_gian_phut} phút</span>
                <span className="chip">{e.mau.so_cau} câu</span>
                <span className="chip">/{formatPoints(e.mau.tong)} điểm</span>
                {ip?.examId === e.id && <span className="chip warn">Đang làm dở</span>}
                {first && <span className="chip good">Lần đầu {formatPoints(first.tong)}/{formatPoints(first.thang)}</span>}
              </div>
              <h3>{e.ten}</h3>
              <span className="muted small">{e.mau.ten}</span>
            </Link>
          );
        })}
      </div>
    </section>
  );
}
