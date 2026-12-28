import { createContext, useCallback, useContext, useMemo, useState, type ReactNode } from "react";
import { load, save, type Progress } from "./progress";

interface Ctx {
  progress: Progress;
  update: (fn: (p: Progress) => Progress) => void;
}

const ProgressCtx = createContext<Ctx | null>(null);

export function ProgressProvider({ children }: { children: ReactNode }) {
  const [progress, setProgress] = useState<Progress>(load);
  const update = useCallback((fn: (p: Progress) => Progress) => {
    setProgress((p) => {
      const next = fn(p);
      save(next);
      return next;
    });
  }, []);
  const value = useMemo(() => ({ progress, update }), [progress, update]);
  return <ProgressCtx.Provider value={value}>{children}</ProgressCtx.Provider>;
}

export function useProgress(): Ctx {
  const ctx = useContext(ProgressCtx);
  if (!ctx) throw new Error("useProgress cần ProgressProvider");
  return ctx;
}

// Thẻ học sinh trong lớp, khoá duyệt: lưu trên máy này. Khoá giáo viên cũ (trước T27) chỉ còn
// để điền sẵn ô "Nhận lớp bằng khoá cũ", xoá đi sau khi nhận lớp.
const MEMBER = "readclue.member.v1";
const TEACHER = "readclue.teacher.v1";
const REVIEWER = "readclue.reviewer.v1";
// Mã phiên giáo viên đăng nhập Google (máy chủ chỉ giữ băm, hạn 30 ngày).
const TEACHER_SESSION = "readclue.teacher-session.v1";

export interface MemberCard {
  token: string;
  className: string;
  nickname: string;
  /** Em ở lớp thử nghiệm (trang lớp ghi lại): mỗi lần tự luyện được báo ẩn danh. */
  pilot?: boolean;
}

function read<T>(key: string): T | null {
  try {
    const raw = localStorage.getItem(key);
    return raw ? (JSON.parse(raw) as T) : null;
  } catch {
    return null;
  }
}
function write(key: string, value: unknown) {
  try {
    if (value === null) localStorage.removeItem(key);
    else localStorage.setItem(key, JSON.stringify(value));
  } catch {
    /* trình duyệt chặn lưu */
  }
}

export const memberCard = { get: () => read<MemberCard>(MEMBER), set: (c: MemberCard | null) => write(MEMBER, c) };
export const legacyTeacherKey = { get: () => read<string>(TEACHER), set: (k: string | null) => write(TEACHER, k) };
export const reviewerKey = { get: () => read<string>(REVIEWER), set: (k: string | null) => write(REVIEWER, k) };
export const teacherSession = { get: () => read<string>(TEACHER_SESSION), set: (t: string | null) => write(TEACHER_SESSION, t) };
