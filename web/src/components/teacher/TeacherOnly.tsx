import { useEffect, useState, type ReactNode } from "react";
import { Link } from "react-router-dom";
import { onTeacherSessionExpired } from "../../api";
import { teacherSession } from "../../store";

/** Trang cần đăng nhập giáo viên: chưa đăng nhập hoặc phiên hết hạn thì chỉ đường về trang Giáo viên. */
export function TeacherOnly({ children }: { children: (token: string) => ReactNode }) {
  const [token, setToken] = useState(teacherSession.get());
  useEffect(() => onTeacherSessionExpired(() => { teacherSession.set(null); setToken(null); }), []);
  if (token) return <>{children(token)}</>;
  return (
    <div className="stack">
      <h1 style={{ margin: 0 }}>Trang dành cho giáo viên</h1>
      <p>Thầy cô <Link to="/giao-vien">đăng nhập ở trang Giáo viên</Link> rồi mở lại trang này.</p>
    </div>
  );
}
