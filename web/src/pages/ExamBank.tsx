import { useEffect, useState, type FormEvent } from "react";
import { Link, useSearchParams } from "react-router-dom";
import type { BankExam, ExamBankFilters, ExamBankQuery, ExamSummary, Genre } from "../api";
import { ErrorBox, useAsync } from "../components/common";
import { OriginalLink } from "../components/ExamSource";
import { FileText, Icon, Search, SlidersHorizontal } from "../components/icons";
import { Sec } from "../components/Sec";
import { aiListNote, bankFits, examFits, examSource, firstResult, formatClock, formatPoints, loadStore, remainingSeconds } from "../exam";
import { answerLabel, bankSource, examKindName, FILTER_KEYS, isOldProgram, kyThiName, lastBankExam, queryFromSearch, sourceLine } from "../examBank";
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
  // Đề làm được lên trên, đề chỉ có thẻ thông tin xuống dưới; còn lại giữ thứ tự máy chủ trả.
  // Đề đúng lớp (hoặc đúng kỳ vào 10 em đang ôn) đứng trước, đề chương trình cũ đứng sau.
  const order = (e: BankExam) => (bankFits(e, progress.profile) ? 0 : 2) + (isOldProgram(e) ? 1 : 0);
  const sorted = [...de].sort((a, b) => order(a) - order(b));
  const ready = sorted.filter(isDoable);
  const waiting = sorted.filter((e) => !isDoable(e));
  // Lý do trùng nhau ở nhiều đề thì ghi một lần đầu nhóm, thẻ chỉ ghi khi khác.
  const counts = new Map<string, number>();
  for (const e of waiting) counts.set(reasonOf(e), (counts.get(reasonOf(e)) ?? 0) + 1);
  const common = [...counts].sort((x, y) => y[1] - x[1]).find(([, n]) => n >= 3)?.[0] ?? null;
  return (
    <div className="page">
      <div>
        <h1 style={{ margin: 0 }}>Kho đề</h1>
        <p className="muted" style={{ margin: "0.25rem 0 0" }}>
          Em làm cả đề, hoặc <Link to="/luyen-dang">luyện riêng từng dạng câu hỏi</Link>.
        </p>
      </div>

      {young && own.data && bank.data && !mocks.some(fits) && !de.some((e) => bankFits(e, progress.profile)) && (
        <div className="notice row">
          <span>Đây là đề dành cho lớp 9. Em xem cho biết cũng được, còn hằng ngày cứ đọc bài vừa sức mình nhé.</span>
          <Link className="btn sm" to="/thu-vien">Về Thư viện</Link>
        </div>
      )}
      <InProgressNotice />

      {!filtering && mocks.length > 0 && <MockExams list={mocks} fits={fits} />}

      <Sec id="de-cong-bo" title={filtering ? "Tìm đề" : "Đề thi đã công bố"} panel>
        {bank.error && <ErrorBox message={bank.error} onRetry={bank.reload} />}
        {/* Kho chưa có đề nào thì không bày bộ lọc rỗng. */}
        {bank.data && de.length === 0 && !filtering ? <p className="muted">Chưa có đề nào trong mục này.</p> : <>
        <form className="bank-filters" role="search" aria-label="Lọc kho đề" onSubmit={submitSearch}>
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
          <span role="status" aria-live="polite" className="muted">
            {bank.loading && !bank.data ? "Đang tải kho đề…" : `${de.length} đề, ${ready.length} làm được ngay`}
          </span>
          {filtering && <button type="button" className="btn sm" onClick={clear}>Xoá lọc</button>}
        </div>
        {bank.data && de.length === 0 && <p className="muted">Không có đề nào khớp bộ lọc. Em thử bỏ bớt điều kiện nhé.</p>}
        </>}
      </Sec>

      {ready.length > 0 && (
        <Sec id="kho-lam-duoc" title="Làm được ngay" note={`${ready.length} đề`} className="bank-group">
          <div className="bank-rows">
            {ready.map((e) => <BankCard key={e.ma} exam={e} />)}
          </div>
        </Sec>
      )}
      {waiting.length > 0 && (
        <Sec id="kho-cho-duyet" title="Chưa làm được, xem đề gốc" note={`${waiting.length} đề`} className="bank-group">
          {common && <p className="muted">{common} Em vẫn xem được đề gốc.</p>}
          {/* Em chưa làm được các đề này nên gập lại; đang lọc hoặc chưa có đề nào làm được thì mở sẵn. */}
          <details className="bank-waiting" open={filtering || ready.length === 0}>
            <summary>Xem {waiting.length} đề</summary>
            <div className="bank-rows">
              {waiting.map((e) => <BankCard key={e.ma} exam={e} hideReason={reasonOf(e) === common} />)}
            </div>
          </details>
        </Sec>
      )}

      {!filtering && own.error && <ErrorBox message={own.error} onRetry={own.reload} />}
      {!filtering && own.data && mocks.length === 0 && (
        <p className="muted">Chưa có đề luyện ReadClue nào mở. Giáo viên đang chuẩn bị đề.</p>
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

/** Một dòng đề thật: nguồn, tác phẩm, tác giả, nhãn đáp án, link đề gốc; làm được thì có nút làm. */
const reasonOf = (e: BankExam) => e.ly_do ?? "Đề này chưa làm được trên ReadClue.";
const isDoable = (e: BankExam) => e.co_the_lam && !!e.exam_id;

export function BankCard({ exam: e, hideReason = false }: { exam: BankExam; hideReason?: boolean }) {
  const { progress } = useProgress();
  const doable = isDoable(e);
  const last = lastBankExam(progress, e.ma);
  const authors = [...new Set(e.van_ban.map((v) => v.tac_gia).filter(Boolean))];
  return (
    <article className={`bank-card${doable ? "" : " info-only"}`} aria-label={`${sourceLine(e)}`}>
      <span className="tile-icon" data-genre={e.van_ban[0]?.the_loai ?? "de"}><Icon as={FileText} size={22} /></span>
      <div className="bank-main">
        <h3>{e.van_ban.map((v) => v.ten).join(" / ") || "Chưa rõ tác phẩm"}</h3>
        <p className="bank-meta">
          {[...new Set(e.van_ban.map((v) => v.the_loai))].map((g) => <span key={g} className="genre-word" data-genre={g}>{genreName[g] ?? g}</span>)}
          {authors.length > 0 && <span className="bank-author">{authors.join(", ")}</span>}
          <span>{e.so_cau} câu, {e.tong_diem > 0 ? `${formatPoints(e.tong_diem)} điểm` : "chưa rõ điểm"}</span>
          {last && <span className="done-note good">Đã làm {formatPoints(last.diem)}/{formatPoints(last.tong)}</span>}
        </p>
        <p className="bank-source">{sourceLine(e)}{isOldProgram(e) && " · Chương trình cũ"}</p>
        {/* Barem AI chỉ mang nhãn "GV đã duyệt" khi đề đã mở; trước đó đề chưa có hướng dẫn chấm. */}
        <p className="bank-answer">
          {e.dap_an_loai === "ai_soan_da_duyet" && !doable
            ? "Chưa có hướng dẫn chấm"
            : <span className="answer-chip">{answerLabel(e.dap_an_loai, e.dap_an_nguon, "ngan")}</span>}
        </p>
        {!doable && !hideReason && <p className="bank-reason">{reasonOf(e)}</p>}
      </div>
      <div className="bank-actions">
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
  const note = aiListNote(list);
  return (
    <Sec
      id="de-luyen"
      title="Đề luyện ReadClue"
      note="Phần Đọc hiểu theo cấu trúc đề thật, làm có giờ. Nộp xong em mới xem điểm và nhận xét."
    >
      <MockRows list={mine.length > 0 ? mine : list} />
      {note && <p className="muted small">{note}</p>}
      {others.length > 0 && (
        <details className="about">
          <summary>Đề của lớp khác ({others.length})</summary>
          <MockRows list={others} />
        </details>
      )}
    </Sec>
  );
}

/** Tên đề có dạng "Cuối kì I lớp 6 · Đề luyện 1": phần đầu là tên nhóm, phần sau là tên trên thẻ. */
const splitName = (ten: string) => {
  const k = ten.lastIndexOf(" · ");
  return k < 0 ? { nhom: "", ten } : { nhom: ten.slice(0, k), ten: ten.slice(k + 3) };
};

/** Đề luyện xếp theo nhóm cùng cấu trúc, mỗi đề một thẻ: tên đề, số câu, thời gian, điểm. */
function MockRows({ list }: { list: ExamSummary[] }) {
  const [store] = useState(loadStore);
  const ip = store.inProgress;
  const groups = new Map<string, ExamSummary[]>();
  for (const e of list) groups.set(splitName(e.ten).nhom, [...(groups.get(splitName(e.ten).nhom) ?? []), e]);
  return (
    <>
      {[...groups].map(([nhom, des]) => (
        <div key={nhom} className="mock-group">
          {nhom && <h3>{nhom} <span className="muted">({des.length} đề)</span></h3>}
          <ul className="courses mock-rows">
            {des.map((e) => {
              const first = firstResult(store, e.id);
              return (
                <li key={e.id}>
                  <Link to={`/de-thi/${e.id}`} className="course" data-genre="de">
                    <span className="course-block"><Icon as={FileText} size={28} /></span>
                    <span className="course-body">
                      <h4 className="course-title">{nhom && <span className="sr-only">{nhom}, </span>}{splitName(e.ten).ten}</h4>
                      <span className="course-sub">{e.mau.so_cau} câu, {e.mau.thoi_gian_phut} phút, {formatPoints(e.mau.tong)} điểm</span>
                      {ip?.examId === e.id && <span className="done-note again">Đang làm dở</span>}
                      {first && <span className="done-note good">Lần đầu {formatPoints(first.tong)}/{formatPoints(first.thang)}</span>}
                    </span>
                  </Link>
                </li>
              );
            })}
          </ul>
        </div>
      ))}
    </>
  );
}
