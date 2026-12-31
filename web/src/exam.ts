// Đề thi thử trên máy học sinh (add-mock-exam, design mục 5): bài đang làm dở và lịch sử điểm.
// Khoá riêng `readclue.exam.v1`, tách khỏi `readclue.progress.v1` của tiến độ luyện đọc.
//
// Đồng hồ không lưu số giây đếm mà lưu MỐC BẮT ĐẦU: thời gian còn lại luôn tính lại từ
// `startedAt + phút × 60 − bây giờ`, nên tải lại trang, đóng tab hay ngủ máy đều không làm
// đồng hồ dừng hay chạy lại từ đầu.

import { api, type BankExam, type ExamDetail, type ExamResult, type ExamRevision, type ExamSubmitIn, type ExamSummary, type Skill } from "./api";
import type { Profile } from "./progress";

const KEY = "readclue.exam.v1";
/** Còn bấy nhiêu giây thì nhắc "Còn 5 phút". */
export const WARN_SECONDS = 5 * 60;

export interface ExamAnswer {
  text?: string;
  choice?: number;
}

export interface InProgress {
  examId: string;
  /** Tên đề, để trang danh sách hiện "đang làm dở" mà không cần tải đề. */
  ten: string;
  /** Mốc bắt đầu (ISO). */
  startedAt: string;
  /** Thời gian của mẫu lúc bắt đầu, chụp lại để đổi mẫu sau đó không ảnh hưởng bài đang làm. */
  minutes: number;
  answers: Record<string, ExamAnswer>;
  evidence: Record<string, number[]>;
  assignmentId?: string | null;
  /** Luyện không tính giờ (đề thật trong kho đề): không đồng hồ, không tự nộp; điểm vẫn theo thang của đề. */
  untimed?: boolean;
}

export interface ExamHistoryEntry {
  examId: string;
  ten: string;
  thang: number;
  at: string;
  lan: "dau" | "lam_lai";
  tong: number;
  theoMuc: { muc: Skill; diem: number; toiDa: number }[];
  cau: { so: number; diem: number; diemSauSua?: number }[];
  tongSauSua?: number;
  timedOut: boolean;
  untimed?: boolean;
}

export interface ExamStore {
  inProgress: InProgress | null;
  history: ExamHistoryEntry[];
}

export const emptyStore = (): ExamStore => ({ inProgress: null, history: [] });

// Bản trong bộ nhớ: khi trình duyệt chặn lưu (chế độ riêng tư, hết chỗ) em vẫn làm được đề,
// chỉ mất bài nếu tải lại trang.
let memory: ExamStore | null = null;

export function loadStore(): ExamStore {
  try {
    const raw = localStorage.getItem(KEY);
    if (raw) {
      const s = JSON.parse(raw) as Partial<ExamStore>;
      memory = { inProgress: s.inProgress ?? null, history: Array.isArray(s.history) ? s.history : [] };
      return memory;
    }
    if (memory) return memory;
  } catch {
    if (memory) return memory;
  }
  return emptyStore();
}

export function saveStore(s: ExamStore): void {
  memory = s;
  try {
    localStorage.setItem(KEY, JSON.stringify(s));
  } catch {
    /* trình duyệt chặn lưu: giữ bản trong bộ nhớ */
  }
}

/** Xoá bài dở dang và lịch sử đề trên máy này (nút "Xoá tiến độ"). */
export function clearAll(): void {
  memory = null;
  try {
    localStorage.removeItem(KEY);
  } catch {
    /* bỏ qua */
  }
}

const endsAt = (ip: InProgress) => new Date(ip.startedAt).getTime() + ip.minutes * 60_000;

/** Số giây còn lại (làm tròn lên, không âm). */
export function remainingSeconds(ip: InProgress, now: Date = new Date()): number {
  return Math.max(0, Math.ceil((endsAt(ip) - now.getTime()) / 1000));
}

/** Số giây đã làm, kẹp trong [0, thời gian đề] để gửi máy chủ. */
export function elapsedSeconds(ip: InProgress, now: Date = new Date()): number {
  const s = Math.round((now.getTime() - new Date(ip.startedAt).getTime()) / 1000);
  return Math.min(Math.max(0, s), ip.minutes * 60);
}

/** Hiện nhắc 5 phút: đề dài hơn 5 phút, đã xuống còn ≤ 5 phút và chưa hết giờ. */
export function shouldWarn(ip: InProgress, now: Date = new Date()): boolean {
  const left = remainingSeconds(ip, now);
  return ip.minutes * 60 > WARN_SECONDS && left <= WARN_SECONDS && left > 0;
}

/** "mm:ss" (hoặc "h:mm:ss" khi đề từ 1 giờ). */
export function formatClock(seconds: number): string {
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = seconds % 60;
  const mm = String(m).padStart(2, "0");
  const ss = String(s).padStart(2, "0");
  return h > 0 ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
}

/** Câu đọc cho trình đọc màn hình: "còn 12 phút 5 giây". */
export function spokenClock(seconds: number): string {
  const m = Math.floor(seconds / 60);
  const s = seconds % 60;
  if (m === 0) return `${s} giây`;
  return s === 0 ? `${m} phút` : `${m} phút ${s} giây`;
}

export function startExam(
  s: ExamStore,
  exam: { id: string; ten: string; minutes: number },
  now: Date = new Date(),
  assignmentId: string | null = null,
  untimed = false,
): ExamStore {
  return {
    ...s,
    inProgress: {
      examId: exam.id, ten: exam.ten, startedAt: now.toISOString(), minutes: exam.minutes, answers: {}, evidence: {}, assignmentId,
      ...(untimed ? { untimed: true } : {}),
    },
  };
}

export function setAnswer(s: ExamStore, questionId: string, answer: ExamAnswer): ExamStore {
  if (!s.inProgress) return s;
  return { ...s, inProgress: { ...s.inProgress, answers: { ...s.inProgress.answers, [questionId]: answer } } };
}

export function setEvidence(s: ExamStore, questionId: string, evidence: number[]): ExamStore {
  if (!s.inProgress) return s;
  return { ...s, inProgress: { ...s.inProgress, evidence: { ...s.inProgress.evidence, [questionId]: evidence } } };
}

export function isAnswered(kind: "mcq" | "short", a: ExamAnswer | undefined): boolean {
  if (!a) return false;
  return kind === "mcq" ? a.choice !== undefined : (a.text ?? "").trim().length > 0;
}

/** Đã có lần làm đề này trên máy thì lần mới là làm lại. */
export function isRetake(s: ExamStore, examId: string): boolean {
  return s.history.some((h) => h.examId === examId);
}

/** Điểm lần đầu của một đề: lần ghi sớm nhất, không đổi khi làm lại. */
export function firstResult(s: ExamStore, examId: string): ExamHistoryEntry | null {
  return s.history.find((h) => h.examId === examId) ?? null;
}

/** Thân yêu cầu nộp bài từ bài đang làm. Câu bỏ trống vẫn gửi (máy chủ tính 0 điểm). */
export function buildSubmit(exam: ExamDetail, ip: InProgress, timedOut: boolean, now: Date = new Date()): ExamSubmitIn {
  return {
    answers: exam.cau.map((q) => {
      const a = ip.answers[q.question_id] ?? {};
      return { question_id: q.question_id, choice: a.choice, text: a.text, evidence: ip.evidence[q.question_id] ?? [] };
    }),
    elapsed_seconds: elapsedSeconds(ip, now),
    timed_out: timedOut,
    assignment_id: ip.assignmentId ?? null,
  };
}

/**
 * Ghi kết quả vào lịch sử và xoá bài dở dang. Tự luyện: máy chủ không giữ trạng thái nên
 * lần đầu/làm lại lấy từ lịch sử trên máy; học sinh trong lớp (có `submission_id`, hoặc máy chủ báo
 * `lam_lai` vì bài lớp chỉ ghi lần đầu): máy chủ quyết định.
 */
export function recordResult(s: ExamStore, exam: ExamSummary, r: ExamResult, timedOut: boolean, now: Date = new Date()): ExamStore {
  const lan = r.submission_id || r.lan === "lam_lai" ? r.lan : isRetake(s, exam.id) ? "lam_lai" : "dau";
  const entry: ExamHistoryEntry = {
    examId: exam.id,
    ten: exam.ten,
    thang: r.thang,
    at: now.toISOString(),
    lan,
    tong: r.tong,
    theoMuc: r.theo_muc.map((m) => ({ muc: m.muc, diem: m.diem, toiDa: m.toi_da })),
    cau: r.cau.map((c) => ({ so: c.so, diem: c.diem })),
    timedOut,
    ...(s.inProgress?.examId === exam.id && s.inProgress.untimed ? { untimed: true } : {}),
  };
  return { inProgress: null, history: [...s.history, entry] };
}

/** Ghi điểm sau khi chữa bài vào lần làm mới nhất của đề. Điểm lần đầu giữ nguyên. */
export function recordExamRevision(s: ExamStore, examId: string, rev: ExamRevision): ExamStore {
  const at = s.history.map((h) => h.examId).lastIndexOf(examId);
  if (at < 0) return s;
  const after = new Map(rev.cau.map((c) => [c.so, c.diem_sau_sua]));
  const entry = s.history[at];
  const next = { ...entry, tongSauSua: rev.tong_sau_sua, cau: entry.cau.map((c) => ({ ...c, diemSauSua: after.get(c.so) ?? c.diem })) };
  return { ...s, history: s.history.map((h, i) => (i === at ? next : h)) };
}

/** Điểm theo thang, dấu phẩy thập phân, tối đa 2 chữ số, bỏ số 0 thừa: 2,5 · 0,67 · 4. */
export function formatPoints(x: number): string {
  return (Math.round(x * 100) / 100).toLocaleString("vi-VN", { maximumFractionDigits: 2, useGrouping: false });
}

// ---------- Đề hợp với em ----------

/** Đề có đúng lớp và mục tiêu của em không: ôn vào 10 (hoặc lớp 9) thì đề vào 10, còn lại thì đề kiểm tra của lớp mình. */
export function examFits(e: ExamSummary, profile: Profile | undefined): boolean {
  if (!profile) return false;
  if (profile.goal === "on_thi_10") return e.ky_thi === "vao_10";
  return profile.grade !== null && e.khoi === profile.grade;
}

/** Như `examFits`, cho thẻ của kho đề đã công bố. */
export function bankFits(e: Pick<BankExam, "ky_thi" | "khoi">, profile: Profile | undefined): boolean {
  if (!profile) return false;
  if (profile.goal === "on_thi_10") return e.ky_thi === "vao_10";
  return profile.grade !== null && e.khoi === profile.grade;
}

/** Đề mời em làm ở trang chủ: đề hợp đầu tiên em chưa làm. Đang làm dở một đề thì mời làm tiếp đề đó. */
export function suggestExam(list: ExamSummary[], profile: Profile | undefined, s: ExamStore): ExamSummary | null {
  const open = list.find((e) => e.id === s.inProgress?.examId);
  return open ?? list.find((e) => examFits(e, profile) && !isRetake(s, e.id)) ?? null;
}

/** Nhãn bắt buộc của đề do AI soạn (đề chỉ mở khi giáo viên đã duyệt từng câu). Đề dùng tác phẩm có thật thì ghi tên tác giả. */
export function aiExamNote(e: Pick<ExamSummary, "tac_gia_that">): string {
  return e.tac_gia_that
    ? `Tác phẩm của ${e.tac_gia_that}; câu hỏi do AI soạn, giáo viên đã duyệt.`
    : "Bài đọc và câu hỏi do AI soạn, giáo viên đã duyệt.";
}

/** Nhãn chung dưới danh sách đề luyện, đúng với cả danh sách lẫn hai loại. `null` khi không có đề AI. */
export function aiListNote(list: Pick<ExamSummary, "loai" | "tac_gia_that">[]): string | null {
  const ai = list.filter((e) => e.loai === "ai_tao");
  if (ai.length === 0) return null;
  const real = ai.filter((e) => e.tac_gia_that).length;
  if (real === 0) return aiExamNote({});
  return real === ai.length
    ? "Bài đọc là tác phẩm đã công bố; câu hỏi do AI soạn, giáo viên đã duyệt."
    : "Câu hỏi và một số bài đọc do AI soạn, giáo viên đã duyệt.";
}

// ---------- Nguồn dữ liệu đề ----------
// Khi máy chủ chưa có API đề (T31-1/T31-4 chưa merge), build với VITE_FAKE_EXAMS=1 để dùng đề giả
// trong `exam.fake.ts`. VITE_FAKE_EXAM_BANK=1 (kho đề giả) cũng bật cờ này để mở được đề thật giả.
// Bản phát hành không bật cờ nào nên không bao giờ thấy đề giả.
const FAKE = import.meta.env.VITE_FAKE_EXAMS === "1" || import.meta.env.VITE_FAKE_EXAM_BANK === "1";

export const examSource = {
  list: (): Promise<ExamSummary[]> => (FAKE ? import("./exam.fake").then((m) => m.fakeExamList()) : api.exams()),
  get: (id: string): Promise<ExamDetail> => (FAKE ? import("./exam.fake").then((m) => m.fakeExam(id)) : api.exam(id)),
  submit: (id: string, body: ExamSubmitIn, memberToken?: string | null): Promise<ExamResult> =>
    FAKE ? import("./exam.fake").then((m) => m.fakeSubmit(id, body)) : api.submitExam(id, body, { memberToken }),
};
