import { Link } from "react-router-dom";
import lop6 from "../../../content/sgk/lop-6.json";
import { api, type Genre } from "../api";
import { ErrorBox, Loading, useAsync } from "../components/common";
import { ArrowLeft, Icon } from "../components/icons";
import { Sec } from "../components/Sec";
import { genreName } from "../labels";
import { usePageTitle } from "../pageTitle";
import { useServerStatus } from "../serverStatus";
import { useProgress } from "../store";

interface Work { ten: string; tac_gia: string | null; the_loai: string; slug: string | null; cau_hoi?: string[] }
interface Book { sach: string; duyet: unknown; bai: { so: number; ten: string; van_ban: Work[] }[] }
const BOOK: Book = lop6;

/**
 * Mục lục sách giáo khoa: bài nào có trong kho thì luyện ngay; bài còn bản quyền thì em đọc trong sách và dùng ba câu
 * gợi ý. Mục lục chưa có người duyệt thì chỉ bản trình diễn mới mở.
 */
export function Textbook() {
  const { demo, phase } = useServerStatus();
  const { progress } = useProgress();
  const { data, error, loading, reload } = useAsync(() => api.passages(), []);
  usePageTitle(BOOK.sach);
  if (!BOOK.duyet && !demo) {
    return phase === "ready" ? <div className="page"><h1>Theo sách Ngữ văn 6</h1><p>Phần này đang chờ thầy cô duyệt.</p><div><Link className="btn" to="/thu-vien">Về thư viện</Link></div></div> : <Loading />;
  }
  const idOf = new Map((data ?? []).map((p) => [p.slug, p.id]));
  const done = new Set(progress.attempts.map((a) => a.passageId));
  return (
    <div className="page textbook">
      <Link className="back-link" to="/thu-vien"><Icon as={ArrowLeft} />Thư viện</Link>
      <div>
        <h1>Theo sách Ngữ văn 6</h1>
        <p>Bộ Kết nối tri thức với cuộc sống. Em học tới bài nào thì mở bài đó.</p>
      </div>
      {loading && <Loading />}
      {error && <ErrorBox message={error} onRetry={reload} />}
      {data && (
        <div className="textbook-list">
          {BOOK.bai.filter((b) => b.van_ban.length > 0).map((b) => (
            <Sec key={b.so} id={`bai-${b.so}`} title={`Bài ${b.so}. ${b.ten}`} panel>
              <ul className="assign-list">
                {b.van_ban.map((v) => {
                  const id = v.slug ? idOf.get(v.slug) : undefined;
                  return (
                    <li key={v.ten}>
                      <span className="assign-main work"><b>{v.ten}</b><span className="muted small">{/^Truy/.test(v.tac_gia ?? "") ? v.tac_gia : [genreName[v.the_loai as Genre], v.tac_gia].filter(Boolean).join(", ")}</span></span>
                      {id && <Link className={`btn${done.has(id) ? "" : " primary"}`} to={`/luyen/${id}`} aria-label={`${done.has(id) ? "Luyện lại" : "Luyện bài"} ${v.ten}`}>{done.has(id) ? "Luyện lại" : "Luyện bài"}</Link>}
                      {!id && !v.cau_hoi?.length && <span className="muted small">Bài này sắp có</span>}
                      {!!v.cau_hoi?.length && (
                        <details className="textbook-ask">
                          <summary>Đọc trong sách, trả lời {v.cau_hoi.length} câu</summary>
                          <ol>{v.cau_hoi.map((q) => <li key={q}>{q}</li>)}</ol>
                        </details>
                      )}
                    </li>
                  );
                })}
              </ul>
            </Sec>
          ))}
        </div>
      )}
    </div>
  );
}
