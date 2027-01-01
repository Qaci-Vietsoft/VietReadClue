import { lazy, Suspense, useState, type ReactNode } from "react";
import { Link, NavLink, Route, Routes, useLocation } from "react-router-dom";
import type { LucideIcon } from "lucide-react";
import { RouteEffects } from "./pageTitle";
import { legacyTeacherKey, ProgressProvider, reviewerKey, teacherSession, useProgress } from "./store";
import { ServerBanner } from "./serverStatus";
import { dueReviews, lowKeyExams } from "./progress";
import { nextTheme, setTheme, THEME_LABEL, useTheme } from "./theme";
import {
  BookOpen,
  ChartColumn,
  ClipboardCheck,
  FileStack,
  GraduationCap,
  House,
  Icon,
  Info,
  MonitorSmartphone,
  Moon,
  PanelLeftClose,
  PanelLeftOpen,
  RotateCcw,
  Sun,
  Users,
} from "./components/icons";
import { Home } from "./pages/Home";
import { About } from "./pages/About";
import { Library } from "./pages/Library";
import { Practice } from "./pages/Practice";
import { Placement } from "./pages/Placement";
import { Onboarding } from "./pages/Onboarding";
import { Review } from "./pages/Review";
import { ProgressPage } from "./pages/ProgressPage";
import { ClassPage } from "./pages/ClassPage";
import { Teacher } from "./pages/Teacher";
import { ReviewQuestions } from "./pages/ReviewQuestions";
import { ExamBank } from "./pages/ExamBank";
import { TypePractice } from "./pages/TypePractice";
import { Loading } from "./components/common";
import { Exam } from "./pages/Exam";
import { CompanionPanel, SideCompanion, TopCompanion } from "./components/Companion";
import { CompanionProvider, useCompanion } from "./companion";

// Trang ít người mở: tải riêng để máy học sinh không phải tải mã của thầy cô.
const Import = lazy(() => import("./pages/Import").then((m) => ({ default: m.Import })));
const TeacherPassage = lazy(() => import("./pages/TeacherPassage").then((m) => ({ default: m.TeacherPassage })));
const ParentReport = lazy(() => import("./pages/ParentReport").then((m) => ({ default: m.ParentReport })));
const LiveLesson = lazy(() => import("./pages/LiveLesson").then((m) => ({ default: m.LiveLesson })));
const Textbook = lazy(() => import("./pages/Textbook").then((m) => ({ default: m.Textbook })));
const Policy = lazy(() => import("./pages/Policy").then((m) => ({ default: m.Policy })));
const Preorder = lazy(() => import("./pages/Preorder").then((m) => ({ default: m.Preorder })));
const PilotStats = lazy(() => import("./pages/PilotStats").then((m) => ({ default: m.PilotStats })));

/**
 * Khung trang: thanh bên trắng (máy tính) với các mục có biểu tượng; điện thoại (≤ 760px) bỏ thanh
 * bên, dùng thanh trên gọn và thanh mục nổi dưới đáy cho dễ bấm bằng ngón cái. Hai bộ điều hướng cùng trỏ một nhóm đường dẫn; CSS chỉ hiện một
 * bộ tuỳ cỡ màn hình (bộ bị ẩn bằng `display: none` nên trình đọc màn hình cũng bỏ qua).
 */
export function App() {
  return (
    <ProgressProvider>
      <CompanionProvider>
      <RouteEffects />
      <a className="skip-link" href="#noi-dung">Bỏ qua phần điều hướng</a>
      <Shell>
        <Sidebar />
        <div className="app-main">
          <TopBar />
          <ServerBanner />
          <main id="noi-dung" tabIndex={-1}>
            <Suspense fallback={<Loading />}>
            <Routes>
              <Route path="/" element={<Home />} />
              <Route path="/thu-vien" element={<Library />} />
              <Route path="/thu-vien/sach-lop-6" element={<Textbook />} />
              <Route path="/luyen/:id" element={<Practice />} />
              <Route path="/hoc-voi-co/:slug" element={<LiveLesson />} />
              <Route path="/xep-muc" element={<Placement />} />
              <Route path="/lam-quen" element={<Onboarding />} />
              <Route path="/de-thi" element={<ExamBank />} />
              <Route path="/de-thi/:id" element={<Exam />} />
              <Route path="/luyen-dang" element={<TypePractice />} />
              <Route path="/on-tap" element={<Review />} />
              <Route path="/tien-do" element={<ProgressPage />} />
              <Route path="/lop" element={<ClassPage />} />
              <Route path="/vao-lop/:code" element={<ClassPage />} />
              <Route path="/giao-vien" element={<Teacher />} />
              <Route path="/giao-vien/nhap" element={<Import />} />
              <Route path="/giao-vien/van-ban/:id" element={<TeacherPassage />} />
              <Route path="/giao-vien/bao-cao/:lop/:hs" element={<ParentReport />} />
              <Route path="/gioi-thieu" element={<About />} />
              <Route path="/chinh-sach" element={<Policy />} />
              <Route path="/dat-truoc/:code" element={<Preorder />} />
              <Route path="/thong-ke-thu-nghiem" element={<PilotStats />} />
              <Route path="/duyet" element={<ReviewQuestions />} />
              <Route path="*" element={<NotFound />} />
            </Routes>
            </Suspense>
          </main>
          <footer className="foot"><Link className="foot-about" to="/gioi-thieu">Về ReadClue</Link><Link to="/chinh-sach">Chính sách quyền riêng tư</Link></footer>
        </div>
        <BottomNav />
        <CompanionPanel />
      </Shell>
      </CompanionProvider>
    </ProgressProvider>
  );
}

/** Khung hỏi cô đang mở thì đứng vào chỗ thanh bên. Trạng thái ghi thẳng thành lớp CSS, không để trình duyệt tự dò. */
function Shell({ children }: { children: ReactNode }) {
  return <div className={`app${useCompanion().open ? " asking" : ""}`}>{children}</div>;
}

function NotFound() {
  return (
    <div className="stack">
      <h1 style={{ margin: 0 }}>Không tìm thấy trang này</h1>
      <p style={{ margin: 0 }}>Đường dẫn có thể đã đổi hoặc gõ thiếu. <Link to="/">Về trang Hôm nay</Link></p>
    </div>
  );
}

/**
 * Máy này có đang dùng cho giáo viên không: đang mở trang giáo viên, hoặc đã đăng nhập / có khoá.
 * Máy của học sinh thì chỉ thấy một lối vào nhỏ, không thấy "Duyệt câu".
 */
function useTeacherMode(): boolean {
  const { pathname } = useLocation();
  return pathname.startsWith("/giao-vien") || pathname === "/duyet" || !!(teacherSession.get() || reviewerKey.get() || legacyTeacherKey.get());
}

/** Số câu ôn đến hạn, hiện cạnh mục Ôn tập. */
function DueBadge() {
  const { progress } = useProgress();
  const due = dueReviews(progress).length;
  if (due === 0) return null;
  return <span className="badge-dot" aria-label={`${due} câu đến hạn`}>{due}</span>;
}

/** Biểu trưng, tên app, dưới là lớp em đang học (nếu em đã chọn). */
function Brand() {
  const grade = useProgress().progress.profile?.grade;
  return (
    <NavLink to="/" className="brand" translate="no">
      <img src="/icon.svg" alt="" />
      <span className="brand-label">
        <span className="brand-name">ReadClue<span className="sr-only">, trang chủ. </span></span>
        <span className="brand-sub">Đọc hiểu{grade ? ` lớp ${grade}` : ""}</span>
      </span>
    </NavLink>
  );
}

/** Một mục của thanh bên. Khi thu gọn chỉ còn biểu tượng; `label` thành chú thích khi rê chuột. */
function SideItem({ to, icon, label, extra }: { to: string; icon: LucideIcon; label: string; extra?: ReactNode }) {
  return (
    <NavLink to={to} className="side-item" title={label}>
      <span className="side-icon"><Icon as={icon} size={18} /></span>
      <span className="side-label side-text">{label}</span>
      {extra}
    </NavLink>
  );
}

const SIDE_KEY = "readclue.sideCollapsed";

function useSideCollapsed() {
  const [collapsed, setCollapsed] = useState(() => {
    try {
      return localStorage.getItem(SIDE_KEY) === "1";
    } catch {
      return false;
    }
  });
  const toggle = () =>
    setCollapsed((c) => {
      try {
        localStorage.setItem(SIDE_KEY, c ? "0" : "1");
      } catch {
        /* chế độ riêng tư: vẫn thu gọn được trong phiên này */
      }
      return !c;
    });
  return [collapsed, toggle] as const;
}

/**
 * Thanh bên trái cho máy tính: mục của học sinh, nhóm riêng cho giáo viên, nút giao diện ở dưới.
 * Thu gọn được thành dải biểu tượng (như Orca) để màn luyện đọc rộng hơn; nhớ trên máy.
 */
function Sidebar() {
  const [collapsed, toggle] = useSideCollapsed();
  const teacher = useTeacherMode();
  const examsLast = lowKeyExams(useProgress().progress);
  const exams = <SideItem to="/de-thi" icon={FileStack} label="Kho đề" />;
  return (
    <aside className={`side${collapsed ? " collapsed" : ""}`} aria-label="Thanh bên">
      <div className="side-top">
        <Brand />
        <button
          type="button"
          className="side-toggle"
          onClick={toggle}
          aria-expanded={!collapsed}
          aria-label={collapsed ? "Mở rộng thanh bên" : "Thu gọn thanh bên"}
          title={collapsed ? "Mở rộng thanh bên" : "Thu gọn thanh bên"}
        >
          <Icon as={collapsed ? PanelLeftOpen : PanelLeftClose} size={18} />
        </button>
      </div>
      <nav className="side-nav" aria-label="Điều hướng chính">
        <SideItem to="/" icon={House} label="Hôm nay" />
        <SideItem to="/thu-vien" icon={BookOpen} label="Luyện đọc" />
        <SideItem to="/on-tap" icon={RotateCcw} label="Ôn tập" extra={<DueBadge />} />
        {!examsLast && exams}
        <SideItem to="/tien-do" icon={ChartColumn} label="Tiến độ" />
        <SideItem to="/lop" icon={Users} label="Lớp của em" />
        {examsLast && exams}
      </nav>
      <nav className="side-nav side-more" aria-label="Giới thiệu">
        <SideItem to="/gioi-thieu" icon={Info} label="Về ReadClue" />
      </nav>
      {teacher && <nav className="side-nav" aria-labelledby="nhom-giao-vien">
        <h2 id="nhom-giao-vien" className="side-group"><span className="side-text">Dành cho giáo viên</span></h2>
        <SideItem to="/giao-vien" icon={GraduationCap} label="Giáo viên" />
        <SideItem to="/duyet" icon={ClipboardCheck} label="Duyệt câu" />
      </nav>}
      <SideCompanion />
      <div className="side-foot">
        {!teacher && <Link className="side-teacher side-text" to="/giao-vien">Dành cho thầy cô</Link>}
        <ThemeButton withLabel />
      </div>
    </aside>
  );
}

/** Thanh trên gọn cho điện thoại: logo, lối vào của giáo viên (chỉ trên máy của thầy cô) và nút giao diện. */
function TopBar() {
  const teacher = useTeacherMode();
  return (
    <header className="topbar">
      <Brand />
      <span className="spacer" />
      <TopCompanion />
      {teacher && <NavLink to="/giao-vien" className="topbar-link"><Icon as={GraduationCap} size={18} />Giáo viên</NavLink>}
      <ThemeButton />
    </header>
  );
}

/**
 * Thanh mục dưới đáy cho điện thoại: các mục của học sinh, có biểu tượng. Lớp 6–7 chưa ôn thi thì bỏ
 * mục Kho đề cho đỡ chật; lối vào nằm cuối trang Thư viện.
 */
function BottomNav() {
  const hideExams = lowKeyExams(useProgress().progress);
  const item = (to: string, icon: LucideIcon, label: ReactNode) => (
    <NavLink to={to}>
      <span className="nav-icon"><Icon as={icon} size={20} /></span>
      <span className="nav-label">{label}</span>
    </NavLink>
  );
  return (
    <nav className="nav" aria-label="Điều hướng chính">
      {item("/", House, "Hôm nay")}
      {item("/thu-vien", BookOpen, <><span className="wide">Luyện đọc</span><span className="tiny">Đọc</span></>)}
      {item("/on-tap", RotateCcw, <>Ôn tập<DueBadge /></>)}
      {!hideExams && item("/de-thi", FileStack, "Kho đề")}
      {item("/tien-do", ChartColumn, "Tiến độ")}
      {item("/lop", Users, <><span className="long">Lớp của em</span><span className="short">Lớp</span></>)}
    </nav>
  );
}

/** Nút Giao diện: bấm để đổi Sáng → Tối → Theo máy. */
function ThemeButton({ withLabel = false }: { withLabel?: boolean }) {
  const { choice } = useTheme();
  const next = nextTheme(choice);
  const glyph = choice === "light" ? Sun : choice === "dark" ? Moon : MonitorSmartphone;
  return (
    <button
      type="button"
      className={`theme-button${withLabel ? " with-label" : " icon-button"}`}
      aria-label={`Giao diện: ${THEME_LABEL[choice]}. Bấm để chuyển sang ${THEME_LABEL[next]}`}
      title={`Giao diện: ${THEME_LABEL[choice]}`}
      onClick={() => setTheme(next)}
    >
      <Icon as={glyph} size={18} />
      {withLabel && <span className="side-text">Giao diện: {THEME_LABEL[choice]}</span>}
    </button>
  );
}
