import { NavLink, Route, Routes } from "react-router-dom";
import { ProgressProvider, useProgress } from "./store";
import { dueReviews } from "./progress";
import { Home } from "./pages/Home";
import { Library } from "./pages/Library";
import { Practice } from "./pages/Practice";
import { Placement } from "./pages/Placement";
import { Review } from "./pages/Review";
import { ProgressPage } from "./pages/ProgressPage";
import { ClassPage } from "./pages/ClassPage";
import { Teacher } from "./pages/Teacher";
import { ReviewQuestions } from "./pages/ReviewQuestions";

export function App() {
  return (
    <ProgressProvider>
      <TopBar />
      <main>
        <Routes>
          <Route path="/" element={<Home />} />
          <Route path="/thu-vien" element={<Library />} />
          <Route path="/luyen/:id" element={<Practice />} />
          <Route path="/xep-muc" element={<Placement />} />
          <Route path="/on-tap" element={<Review />} />
          <Route path="/tien-do" element={<ProgressPage />} />
          <Route path="/lop" element={<ClassPage />} />
          <Route path="/giao-vien" element={<Teacher />} />
          <Route path="/duyet" element={<ReviewQuestions />} />
          <Route path="*" element={<p>Không tìm thấy trang. <a href="/">Về trang chủ</a></p>} />
        </Routes>
      </main>
    </ProgressProvider>
  );
}

function TopBar() {
  const { progress } = useProgress();
  const due = dueReviews(progress).length;
  return (
    <header className="topbar">
      <div className="topbar-inner">
        <NavLink to="/" className="brand" aria-label="ReadClue, trang chủ">
          <img src="/icon.svg" alt="" />
          <span>ReadClue</span>
        </NavLink>
        <nav className="nav" aria-label="Điều hướng chính">
          <NavLink to="/thu-vien">Luyện đọc</NavLink>
          <NavLink to="/on-tap">
            Ôn tập{due > 0 && <span className="badge-dot" aria-label={`${due} câu đến hạn`}>{due}</span>}
          </NavLink>
          <NavLink to="/tien-do">Tiến độ</NavLink>
          <NavLink to="/lop"><span className="long">Lớp của em</span><span className="short">Lớp</span></NavLink>
          <NavLink to="/giao-vien">Giáo viên</NavLink>
        </nav>
      </div>
    </header>
  );
}
