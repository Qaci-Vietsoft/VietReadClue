import { useEffect, useState, type FormEvent } from "react";
import { Link, useSearchParams } from "react-router-dom";
import type { BankExam, ExamBankFilters, ExamBankQuery, ExamSummary, Genre } from "../api";
import { ErrorBox, Loading, useAsync } from "../components/common";
import { OriginalLink } from "../components/ExamSource";
import { Icon, Layers, Search, SlidersHorizontal } from "../components/icons";
import { AI_EXAM_NOTE, examFits, examSource, firstResult, formatClock, formatPoints, loadStore, remainingSeconds } from "../exam";
import { answerLabel, bankSource, examKindName, FILTER_KEYS, kyThiName, lastBankExam, queryFromSearch, sourceLine } from "../examBank";
import { genreName } from "../labels";
import { lowKeyExams } from "../progress";
import { useProgress } from "../store";

const SEARCH_DELAY = 300;

/**
 * Kho đề (`/de-thi`): đề thật đã công bố có nguồn, lọc theo năm, địa phương, kỳ thi, loại, thể loại,
 * dạng câu hỏi và tìm theo tác phẩm, tác giả. Bộ lọc nằm trên URL nên gửi link là thấy đúng kết quả.
 * Đề chưa làm được (chưa xác nhận quyền sử dụng văn bản) chỉ có thẻ thông tin. Đề ReadClue tự soạn
 * (T31, add-exam-style) làm được ngay nên đứng đầu trang khi không lọc, đề đúng lớp của em lên trước.
 */
export function ExamBank() {
  const [search, setSearch] = useSearchParams();
  const query = queryFromSearch(search);
  const { progress } = useProgress();
  const young = lowKeyExams(progress);
  const own = useAsync(() => examSource.list(), []);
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

  // Đề tự soạn có mục riêng ở đầu trang, đề của lớp khác gập lại.
  // Kho cũng trả các đề này: không lọc thì bỏ khỏi kho cho khỏi lặp, đang lọc thì chúng là thẻ trong kho.
  const fits = (e: ExamSummary) => examFits(e, progress.profile);
  const mocks = (own.data ?? []).filter((e) => !e.nguon);
  const ownIds = new Set(filtering ? [] : mocks.map((e) => e.id));
  const de = (bank.data?.de ?? []).filter((e) => !e.exam_id || !ownIds.has(e.exam_id));
  // Đề làm được lên trên, đề chỉ có thẻ thông tin xuống dưới; trong mỗi nhóm giữ thứ tự máy chủ trả.
  const ready = de.filter(isDoable);
  const waiting = de.filter((e) => !isDoable(e));
  // Lý do trùng nhau ở nhiều đề thì ghi một lần đầu nhóm, thẻ chỉ ghi khi khác.
  const counts = new Map<string, number>();
  for (const e of waiting) counts.set(reasonOf(e), (counts.get(reasonOf(e)) ?? 0) + 1);
  const common = [...counts].sort((x, y) => y[1] - x[1]).find(([, n]) => n >= 3)?.[0] ?? null;
  return (
    <div className="stack">
      <div className="row bank-head">
        <div className="bank-title">
          <h1 style={{ margin: 0 }}>Kho đề</h1>
          <p className="muted" style={{ margin: 0 }}>
            Em làm cả đề hoặc luyện riêng từng dạng câu hỏi. Đề thi đã công bố đều có ghi nguồn.
          </p>
        </div>
        <span className="spacer" />
        <Link className="btn" to="/luyen-dang"><Icon as={Layers} /> Luyện theo dạng</Link>
      </div>

      {young && own.data && !mocks.some(fits) && (
        <div className="notice row">
          <span>Đây là đề dành cho lớp 9. Em xem cho biết cũng được, còn hằng ngày cứ đọc bài vừa sức mình nhé.</span>
          <Link className="btn sm" to="/thu-vien">Về Thư viện</Link>
        </div>
      )}
      <InProgressNotice />

      {!filtering && mocks.length > 0 && <MockExams list={mocks} fits={fits} />}
      {!filtering && mocks.length > 0 && <h2 className="bank-group-title">Đề thi vào 10 đã công bố</h2>}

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
        <section className="bank-group" aria-labelledby="kho-cho-duyet">
          {/* Em chưa làm được các đề này nên gập lại; đang lọc hoặc chưa có đề nào làm được thì mở sẵn. */}
          <details className="card bank-waiting" open={filtering || ready.length === 0}>
            <summary>
              <h2 id="kho-cho-duyet" className="bank-group-title">Chưa làm được, xem đề gốc <span className="chip">{waiting.length}</span></h2>
            </summary>
            {common && <p className="muted small bank-common">{common} Em vẫn xem được đề gốc.</p>}
            <div className="bank-rows">
              {waiting.map((e) => <BankCard key={e.ma} exam={e} hideReason={reasonOf(e) === common} />)}
            </div>
          </details>
        </section>
      )}

      {!filtering && own.error && <ErrorBox message={own.error} onRetry={own.reload} />}
      {!filtering && own.data && mocks.length === 0 && (
        <p className="muted" style={{ margin: 0 }}>Chưa có đề luyện ReadClue nào mở. Giáo viên đang chuẩn bị đề.</p>
      )}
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
  // Điện thoại: sáu ô chọn gập lại để thấy đề ngay; máy tính luôn hiện (CSS ẩn nút này).
  const used = SELECTS.filter(({ k }) => query[k]).length;
  const [open, setOpen] = useState(used > 0);
  return (
    <>
    <button type="button" className="btn bank-toggle" aria-expanded={open} aria-controls="kho-bo-loc" onClick={() => setOpen(!open)}>
      <Icon as={SlidersHorizontal} />{open ? "Ẩn bộ lọc" : "Bộ lọc"}{used > 0 && ` (${used})`}
    </button>
    <div id="kho-bo-loc" className={`bank-selects${open ? " open" : ""}`}>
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
    </>
  );
}

/** Thẻ một đề thật: nguồn, tác phẩm, tác giả, nhãn đáp án, link đề gốc; làm được thì có nút làm. */
const reasonOf = (e: BankExam) => e.ly_do ?? "Đề này chưa làm được trên ReadClue.";
const isDoable = (e: BankExam) => e.co_the_lam && !!e.exam_id;

export function BankCard({ exam: e, hideReason = false }: { exam: BankExam; hideReason?: boolean }) {
  const { progress } = useProgress();
  const doable = isDoable(e);
  const last = lastBankExam(progress, e.ma);
  const authors = [...new Set(e.van_ban.map((v) => v.tac_gia).filter(Boolean))];
  return (
    <article className={`${doable ? "card " : ""}bank-card${doable ? "" : " info-only"}`} aria-label={`${sourceLine(e)}`}>
      <div className="row bank-chips">
        {[...new Set(e.van_ban.map((v) => v.the_loai))].map((g) => <span key={g} className="chip genre" data-genre={g}>{genreName[g] ?? g}</span>)}
        <span className="muted small">{e.so_cau} câu · {e.tong_diem > 0 ? `${formatPoints(e.tong_diem)} điểm` : "chưa rõ điểm"}</span>
        {last && <span className="chip good">Đã làm {formatPoints(last.diem)}/{formatPoints(last.tong)}</span>}
      </div>
      <div className="bank-main">
        <h3>{e.van_ban.map((v) => v.ten).join(" / ") || "Chưa rõ tác phẩm"}</h3>
        {authors.length > 0 && <p className="bank-author">{authors.join(", ")}</p>}
        <p className="bank-source">{sourceLine(e)}</p>
        {/* Barem AI chỉ mang nhãn "GV đã duyệt" khi đề đã mở; trước đó đề chưa có hướng dẫn chấm. */}
        <p className="bank-answer">
          {e.dap_an_loai === "ai_soan_da_duyet" && !doable
            ? "Chưa có hướng dẫn chấm"
            : <span className="answer-chip">{answerLabel(e.dap_an_loai, e.dap_an_nguon, "ngan")}</span>}
        </p>
        {!doable && !hideReason && <p className="bank-reason">{reasonOf(e)}</p>}
      </div>
      <div className="row bank-actions">
        {doable && <Link className="btn primary" to={`/de-thi/${e.exam_id}`}>{last ? "Làm lại đề" : "Làm đề"}</Link>}
        <OriginalLink url={e.nguon_url} className="btn sm ghost" />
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

/** Đề luyện ReadClue tự soạn theo mẫu đề thật, làm có giờ. Có đề đúng lớp em thì đề lớp khác gập lại. */
function MockExams({ list, fits }: { list: ExamSummary[]; fits: (e: ExamSummary) => boolean }) {
  const mine = list.filter(fits);
  const others = mine.length > 0 ? list.filter((e) => !fits(e)) : [];
  return (
    <section className="stack" aria-labelledby="de-luyen">
      <div>
        <h2 id="de-luyen" style={{ margin: 0 }}>Đề luyện ReadClue</h2>
        <p className="muted small" style={{ margin: 0 }}>
          Phần Đọc hiểu theo cấu trúc đề thật, làm có giờ. Nộp xong em mới xem điểm và nhận xét.
          {list.some((e) => e.loai === "ai_tao") && ` ${AI_EXAM_NOTE}`}
        </p>
      </div>
      <MockGrid list={mine.length > 0 ? mine : list} />
      {others.length > 0 && (
        <details className="about">
          <summary>Đề của lớp khác ({others.length})</summary>
          <MockGrid list={others} />
        </details>
      )}
    </section>
  );
}

function MockGrid({ list }: { list: ExamSummary[] }) {
  const [store] = useState(loadStore);
  const ip = store.inProgress;
  return (
    <div className="grid">
      {list.map((e) => {
        const first = firstResult(store, e.id);
        return (
          <Link key={e.id} to={`/de-thi/${e.id}`} className="card passage-card">
            <h3>{e.ten}</h3>
            <span className="muted small">{e.mau.so_cau} câu · {e.mau.thoi_gian_phut} phút · {formatPoints(e.mau.tong)} điểm</span>
            {(ip?.examId === e.id || first) && (
              <span className="row" style={{ gap: "0.4rem" }}>
                {ip?.examId === e.id && <span className="chip warn">Đang làm dở</span>}
                {first && <span className="chip good">Lần đầu {formatPoints(first.tong)}/{formatPoints(first.thang)}</span>}
              </span>
            )}
          </Link>
        );
      })}
    </div>
  );
}
