import { useState } from "react";
import { useParams } from "react-router-dom";
import { api, type PreorderState } from "../api";
import { ErrorBox, Loading, useAsync } from "../components/common";

const vnd = (x: number) => `${x.toLocaleString("vi-VN")} đồng`;

/** Trang hỏi giá cho phụ huynh lớp thử nghiệm (T29). Không có dữ liệu học sinh và không thu tiền. */
export function Preorder() {
  const { code = "" } = useParams();
  const { data, error, loading, reload, setData } = useAsync(() => api.preorder(code), [code]);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  const answer = async (chon: "chap_nhan" | "tu_choi" | "dat_truoc") => {
    setBusy(true);
    setErr(null);
    try {
      setData(await api.answerPreorder(code, chon));
    } catch (e) {
      setErr((e as Error).message);
    } finally {
      setBusy(false);
    }
  };

  if (loading && !data) return <Loading />;
  if (error || !data) {
    return (
      <div className="stack form-page">
        <h1>Hỏi ý kiến phụ huynh</h1>
        <ErrorBox message={error ?? "Không mở được trang."} onRetry={reload} />
        <p className="muted">Phụ huynh xin lại liên kết từ thầy cô phụ trách lớp.</p>
      </div>
    );
  }
  return (
    <div className="stack form-page">
      <h1>Gói luyện thi ReadClue, {vnd(data.gia)} mỗi tháng</h1>
      <p className="notice"><b>Chưa thu tiền.</b> Chúng tôi chỉ hỏi ý kiến để biết mức giá có hợp với gia đình không. Con vẫn dùng phần hiện có dù anh chị chọn gì.</p>
      <div>
        <h2>Gói dự kiến có</h2>
        <ul>
          <li>Luyện chuyên sâu các dạng câu đọc hiểu trong đề thi.</li>
          <li>Báo cáo hằng tuần cho gia đình, thầy cô đã kiểm.</li>
          <li>Lộ trình 12 tuần theo mức đọc của con.</li>
        </ul>
      </div>
      <Answer state={data} busy={busy} onAnswer={answer} />
      {err && <ErrorBox message={err} />}
    </div>
  );
}

function Answer({ state, busy, onAnswer }: { state: PreorderState; busy: boolean; onAnswer: (c: "chap_nhan" | "tu_choi" | "dat_truoc") => void }) {
  if (state.response === null) {
    return (
      <div className="stack">
        <h2 style={{ margin: 0 }}>Mức giá này có hợp với gia đình không?</h2>
        <div className="row">
          <button type="button" className="btn" disabled={busy} onClick={() => onAnswer("chap_nhan")}>Hợp, tôi sẽ trả mức này</button>
          <button type="button" className="btn" disabled={busy} onClick={() => onAnswer("tu_choi")}>Không hợp</button>
        </div>
      </div>
    );
  }
  const yes = state.response === "chap_nhan";
  return (
    <div className="stack" aria-live="polite">
      <p style={{ margin: 0 }}>Đã ghi lựa chọn: <b>{yes ? "mức giá hợp" : "mức giá không hợp"}</b>. Cảm ơn anh chị.</p>
      {yes && (state.preordered ? (
        <p className="notice" style={{ margin: 0 }}>Đã giữ chỗ. Khi gói mở, thầy cô sẽ báo; lúc đó anh chị mới quyết định trả tiền.</p>
      ) : (
        <div><button type="button" className="btn primary" disabled={busy} onClick={() => onAnswer("dat_truoc")}>Giữ chỗ trước, chưa trả tiền</button></div>
      ))}
      <div><button type="button" className="btn ghost" disabled={busy} onClick={() => onAnswer(yes ? "tu_choi" : "chap_nhan")}>Đổi lựa chọn</button></div>
    </div>
  );
}
