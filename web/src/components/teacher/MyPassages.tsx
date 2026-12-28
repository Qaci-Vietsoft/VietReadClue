import { useState } from "react";
import { Link } from "react-router-dom";
import { api, type MyPassage } from "../../api";
import { genreName } from "../../labels";
import { ErrorBox, Loading, useAsync } from "../common";
import { Icon, Plus } from "../icons";
import { minutesText } from "./Assign";

/** "Văn bản của tôi": văn bản riêng thầy cô nhập, số câu chờ duyệt và lớp đã giao. */
export function MyPassages({ token }: { token: string }) {
  const { data, error, loading, reload } = useAsync(() => api.myPassages(token), [token]);
  const [err, setErr] = useState<string | null>(null);

  const remove = async (p: MyPassage) => {
    if (!window.confirm(`Xoá “${p.title}” cùng ${p.draft + p.approved} câu hỏi? Không hoàn tác được.`)) return;
    setErr(null);
    try {
      await api.deleteMyPassage(token, p.id);
      reload();
    } catch (e) {
      setErr((e as Error).message);
    }
  };

  return (
    <section className="card stack" aria-labelledby="van-ban-cua-toi">
      <div className="row">
        <h2 id="van-ban-cua-toi" style={{ margin: 0 }}>Văn bản của tôi</h2>
        <span className="spacer" />
        <Link className="btn sm" to="/giao-vien/nhap"><Icon as={Plus} />Nhập văn bản</Link>
      </div>
      {loading && !data && <Loading />}
      {error && <ErrorBox message={error} onRetry={reload} />}
      {err && <ErrorBox message={err} />}
      {data?.length === 0 && <p className="muted">Dán một bài đọc của thầy cô, AI soạn nháp câu hỏi, thầy cô sửa và duyệt rồi giao. Chỉ lớp được giao mới thấy.</p>}
      {data && data.length > 0 && (
        <ul className="assign-list">
          {data.map((p) => (
            <li key={p.id}>
              <span className="assign-main">
                <b>{p.title}</b>
                <span className="small muted">
                  {genreName[p.genre]} · Lớp {p.grade} · {p.approved} câu đã duyệt{p.draft > 0 && `, ${p.draft} câu chờ duyệt`}
                </span>
                {p.classes.length > 0 && <span className="small muted">Đã giao {p.classes.join(", ")}{p.prep_minutes !== null && `, soạn trong ${minutesText(p.prep_minutes)}`}</span>}
              </span>
              <span className="row member-actions">
                <Link className="btn sm" to={`/giao-vien/van-ban/${p.id}`} aria-label={`${p.approved === 0 ? "Duyệt câu hỏi" : "Mở"}: ${p.title}`}>{p.approved === 0 ? "Duyệt câu hỏi" : "Mở"}</Link>
                {p.submissions === 0 && <button type="button" className="btn sm ghost danger" onClick={() => remove(p)} aria-label={`Xoá văn bản ${p.title}`}>Xoá</button>}
              </span>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
