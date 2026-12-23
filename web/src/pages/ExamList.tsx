import { useState } from "react";
import { Link } from "react-router-dom";
import { ErrorBox, Loading, useAsync } from "../components/common";
import { examSource, firstResult, formatClock, formatPoints, loadStore, remainingSeconds } from "../exam";

/** Danh sách đề thi thử đang mở (`/de-thi`), kèm bài đang làm dở và điểm lần đầu trên máy. */
export function ExamList() {
  const { data, error, loading, reload } = useAsync(() => examSource.list(), []);
  const [store] = useState(loadStore);
  const ip = store.inProgress;

  return (
    <div className="stack">
      <div>
        <h1>Đề thi thử</h1>
        <p className="muted" style={{ margin: 0 }}>
          Phần Đọc hiểu theo đúng mẫu đề tuyển sinh vào lớp 10, làm có giờ. Nộp xong mới có điểm và nhận xét.
        </p>
      </div>
      {ip && (
        <div className="notice row">
          <span>
            Em đang làm dở <b>{ip.ten}</b>
            {remainingSeconds(ip) > 0 ? <>, còn {formatClock(remainingSeconds(ip))}.</> : ", đã hết giờ: mở lại để nộp bài."}
          </span>
          <Link className="btn sm primary" to={`/de-thi/${ip.examId}${ip.assignmentId ? `?bai-giao=${ip.assignmentId}` : ""}`}>Làm tiếp</Link>
        </div>
      )}
      {loading && <Loading />}
      {error && <ErrorBox message={error} onRetry={reload} />}
      {data && data.length === 0 && <p className="muted">Chưa có đề nào mở. Giáo viên đang chuẩn bị đề.</p>}
      <div className="grid">
        {(data ?? []).map((e) => {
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
    </div>
  );
}
