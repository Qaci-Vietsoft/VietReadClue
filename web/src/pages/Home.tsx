import { Link } from "react-router-dom";
import { api } from "../api";
import { useAsync } from "../components/common";
import type { LucideIcon } from "lucide-react";
import { Highlighter, Icon, Route, ShieldCheck, Target } from "../components/icons";
import { dueReviews, recommend, streak } from "../progress";
import { useProgress } from "../store";

export function Home() {
  const { progress } = useProgress();
  const passages = useAsync(() => api.passages(), []);
  const next = passages.data ? recommend(passages.data, progress) : null;
  const due = dueReviews(progress).length;
  const days = streak(progress);

  return (
    <div className="stack">
      <section className="hero">
        <div>
          <h1>Luyện đọc hiểu đúng dạng đề thi vào lớp 10</h1>
          <p className="lead">
            Đọc văn bản ngoài sách giáo khoa, trả lời theo ba mức nhận biết, thông hiểu, vận dụng, và tô câu căn cứ cho
            từng câu trả lời. ReadClue gợi ý để em tự sửa, không làm hộ.
          </p>
          <div className="row">
            {progress.level === null ? (
              <Link className="btn primary" to="/xep-muc">Làm bài xếp mức (8 câu)</Link>
            ) : next ? (
              <Link className="btn primary" to={`/luyen/${next.id}`}>Luyện bài tiếp theo</Link>
            ) : null}
            <Link className="btn" to="/thu-vien">Xem thư viện bài đọc</Link>
          </div>
          <p className="small muted" style={{ marginTop: "0.75rem" }}>
            Không cần tài khoản. Tiến độ lưu ngay trên máy này.
          </p>
        </div>
        <div className="card stack">
          <div className="row" style={{ justifyContent: "space-between" }}>
            <div className="stat"><span className="muted small">Mức đọc</span><b>{progress.level ?? "–"}</b></div>
            <div className="stat"><span className="muted small">Chuỗi ngày</span><b>{days}</b></div>
            <div className="stat"><span className="muted small">Bài đã làm</span><b>{progress.attempts.length}</b></div>
          </div>
          {due > 0 ? (
            <Link className="btn" to="/on-tap">Ôn {due} câu đến hạn</Link>
          ) : (
            <p className="small muted" style={{ margin: 0 }}>Câu làm sai sẽ quay lại sau 1, 3 và 7 ngày để em ôn.</p>
          )}
          {next && progress.level !== null && (
            <p className="small" style={{ margin: 0 }}>
              Gợi ý: <b>{next.title}</b> (mức {next.level})
            </p>
          )}
        </div>
      </section>

      <section className="grid grid-4">
        <Feature icon={Target} title="Đúng cấu trúc đề">
          Câu hỏi theo ba mức như đề Hà Nội, TP.HCM: trắc nghiệm khởi động và trả lời ngắn.
        </Feature>
        <Feature icon={Highlighter} title="Tô câu căn cứ">
          Em chỉ ra câu trong văn bản làm bằng chứng. Sai thì ReadClue tô vàng đúng chỗ cần đọc lại.
        </Feature>
        <Feature icon={Route} title="Lộ trình theo kỹ năng">
          Theo dõi từng ô kỹ năng × thể loại, gợi ý bài vào chỗ em còn yếu.
        </Feature>
        <Feature icon={ShieldCheck} title="An toàn cho học sinh">
          Luyện tự do không cần tài khoản. Vào lớp chỉ cần biệt danh và phụ huynh đồng ý.
        </Feature>
      </section>
    </div>
  );
}

function Feature({ icon, title, children }: { icon: LucideIcon; title: string; children: React.ReactNode }) {
  return (
    <div className="card feature">
      <h3><span className="num"><Icon as={icon} size={18} /></span>{title}</h3>
      <p className="muted" style={{ margin: 0 }}>{children}</p>
    </div>
  );
}
