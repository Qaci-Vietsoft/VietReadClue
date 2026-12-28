import { Link, Navigate } from "react-router-dom";
import { api } from "../api";
import { useAsync } from "../components/common";
import { ExamInvite } from "../components/ExamInvite";
import { MissionCard } from "../components/MissionCard";
import { WeekCard } from "../components/WeekCard";
import { WeekSummary } from "../components/WeekSummary";
import type { LucideIcon } from "lucide-react";
import { Highlighter, Icon, Route, ShieldCheck, Target } from "../components/icons";
import { defaultProfile, lowKeyExams, type Profile } from "../progress";
import { useProgress } from "../store";

export function Home() {
  const { progress, update } = useProgress();
  const passages = useAsync(() => api.passages(), []);

  // Máy trống (chưa hồ sơ, chưa bài, chưa mức): đưa vào làm quen 3 bước trước mọi nội dung khác.
  if (!progress.profile && progress.attempts.length === 0 && progress.level === null) {
    return <Navigate to="/lam-quen" replace />;
  }

  return (
    <div className="stack">
      {!progress.profile && (
        // Tiến độ từ bản cũ, chưa có hồ sơ: mời chọn lớp và mục tiêu, không bắt buộc.
        <div className="notice invite" role="region" aria-label="Lời mời chọn lớp và mục tiêu">
          <span style={{ flex: 1, minWidth: "14rem" }}>Chọn lớp và mục tiêu để ReadClue gợi ý bài vừa sức em hơn.</span>
          <Link className="btn sm primary" to="/lam-quen">Chọn lớp và mục tiêu</Link>
          <button type="button" className="btn sm" onClick={() => update((p) => ({ ...p, profile: defaultProfile(null) }))}>
            Để sau
          </button>
        </div>
      )}
      <h1 className="hello">Chào em, <Greeting profile={progress.profile} /></h1>
      <WeekSummary />
      <ExamInvite />
      <div className="today">
        <MissionCard passages={passages.data} error={passages.error} onRetry={passages.reload} />
        <WeekCard progress={progress} />
      </div>
      <p className="home-more">Muốn đọc bài khác? <Link to="/thu-vien">Xem thư viện bài đọc</Link></p>

      <details className="about">
        <summary>ReadClue giúp em luyện đọc thế nào?</summary>
        <p>
          Đọc văn bản ngoài sách giáo khoa, trả lời theo ba mức nhận biết, thông hiểu, vận dụng, và tô câu căn cứ cho
          từng câu trả lời. ReadClue gợi ý để em tự sửa, không làm hộ.
        </p>
        <div className="about-list">
          {!lowKeyExams(progress) && (
            <Feature icon={Target} title="Đúng cấu trúc đề">
              Câu hỏi theo ba mức như đề Hà Nội, TP.HCM: trắc nghiệm khởi động và trả lời ngắn.
            </Feature>
          )}
          <Feature icon={Highlighter} title="Tô câu căn cứ">
            Em chỉ ra câu trong văn bản làm bằng chứng. Sai thì ReadClue tô vàng đúng chỗ cần đọc lại.
          </Feature>
          <Feature icon={Route} title="Lộ trình theo kỹ năng">
            Theo dõi từng ô kỹ năng × thể loại, gợi ý bài vào chỗ em còn yếu.
          </Feature>
          <Feature icon={ShieldCheck} title="An toàn cho học sinh">
            Luyện tự do không cần tài khoản, tiến độ lưu ngay trên máy này. Vào lớp chỉ cần biệt danh và phụ huynh đồng ý.
          </Feature>
        </div>
      </details>
    </div>
  );
}

/** Lời chào theo lớp và mục tiêu; vế chính được tô như bút dạ quang, việc em làm trong mỗi bài. */
function Greeting({ profile }: { profile?: Profile }) {
  if (profile?.goal === "on_thi_10") return <><span className="marker">cùng ôn đọc hiểu</span> vào lớp 10 nhé!</>;
  if (profile?.grade === 6 || profile?.grade === 7) return <>hôm nay mình <span className="marker">đọc gì nào?</span></>;
  return <>cùng <span className="marker">luyện đọc</span> nhé!</>;
}

function Feature({ icon, title, children }: { icon: LucideIcon; title: string; children: React.ReactNode }) {
  return (
    <div className="feature">
      <Icon as={icon} size={20} />
      <div>
        <h3>{title}</h3>
        <p>{children}</p>
      </div>
    </div>
  );
}
