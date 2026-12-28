// Gọi API máy chủ ReadClue. Mọi lỗi trả về câu tiếng Việt đọc được.

export type Genre = "tho" | "truyen" | "nghi_luan" | "thong_tin";
export type Skill = "nhan_biet" | "thong_hieu" | "van_dung";

export interface Sentence {
  text: string;
  para: number;
}

export interface PassageSummary {
  id: string;
  slug: string;
  title: string;
  author: string | null;
  genre: Genre;
  grade: number;
  level: number;
  license: string;
  question_count: number;
}

export interface Question {
  id: string;
  kind: "mcq" | "short";
  skill: Skill;
  prompt: string;
  choices: string[] | null;
}

export interface Passage extends Omit<PassageSummary, "question_count"> {
  source: string | null;
  sentences: Sentence[];
  questions: Question[];
}

/// Cụm tô căn cứ: số câu, vị trí code point `[start, end)` trong câu và trích dẫn.
export interface HighlightIn {
  i: number;
  start: number;
  end: number;
  quote: string;
}

export interface AnswerIn {
  question_id: string;
  choice?: number;
  text?: string;
  /// Cách cũ: số câu tô cả câu.
  evidence?: number[];
  /// Tô theo cụm từ. Máy chủ quy về câu, gộp với `evidence`.
  highlights?: HighlightIn[];
}

export interface GradedAnswer {
  question_id: string;
  kind: "mcq" | "short";
  skill: Skill;
  score: number;
  correct: boolean;
  feedback: string[];
  evidence_ok: boolean | null;
  /// Câu căn cứ máy chủ đã hiểu (gộp số câu cũ và câu quy từ cụm tô).
  evidence: number[];
  /// Cụm tô máy chủ đã nhận (cụm có trích dẫn không có trong bài bị bỏ).
  highlights: HighlightIn[];
  expected_evidence: number[];
  explanation: string | null;
  correct_index: number | null;
  graded_by: "rule" | "model";
  /** Chỉ trắc nghiệm: giải thích của phương án đã chọn khi chọn sai (design D9). */
  choice_explanation?: string | null;
  /** Kết quả theo từng ý (chỉ câu trả lời ngắn), hình dạng ở design D1 của add-rubric-item-grading. */
  cham_y?: ChamY | null;
  /** Vòng sửa (design D3 của add-revise-loop). Câu `cho_sua` không kèm đáp án, giải thích, căn cứ đúng. */
  trang_thai?: TrangThai;
}

/** `chot`: xong ngay lần đầu; `cho_sua`: được sửa một lần; `da_sua`: đã sửa; `bo_sua`: bỏ sửa, xem đáp án. */
export type TrangThai = "chot" | "cho_sua" | "da_sua" | "bo_sua";

export interface ReviseResult {
  results: { question_id: string; lan_dau: { score: number; correct: boolean }; lan_sua: GradedAnswer }[];
  score_lan_dau: number;
  score_sau_sua: number;
  lan_lam: string;
}

export interface RevealResult {
  results: {
    question_id: string;
    trang_thai: "bo_sua";
    correct_index: number | null;
    explanation: string | null;
    expected_evidence: number[];
    cham_y_day_du: ChamY | null;
  }[];
  score_lan_dau: number;
  score_sau_sua: number;
  lan_lam: string;
}

/** Gợi ý một bậc (design D7). Bậc 1: `doan`; bậc 2: `cau_hoi`; bậc 3: `can_cu`. */
export interface HintResult {
  level: 1 | 2 | 3;
  doan: number | null;
  cau_hoi: string | null;
  can_cu: number[] | null;
  cach_goi_y: "rule" | "model";
  du_phong: Fallback | null;
}

/** Một ý rubric trong kết quả trả cho học sinh: chỉ có gợi ý, không có nội dung ý hay từ khoá. */
export interface ItemResult {
  i: number;
  goi_y: string;
  dat: boolean;
  trich: string;
}

/** Lý do phải chấm theo từ khoá dù AI chấm đang bật. `null` khi chấm đúng đường đã định. */
export type Fallback = "het_tran_ngay" | "qua_nhanh" | "ban" | "loi_mo_hinh";

export interface ChamY {
  y: ItemResult[];
  diem: number;
  nhan_xet: string;
  goi_y: string;
  cach_cham: "rule" | "model";
  du_phong: Fallback | null;
}

export interface GradeResult {
  score: number;
  results: GradedAnswer[];
  /** Mã lần làm: cần cho sửa, bỏ sửa và gợi ý. Bản máy chủ cũ không có. */
  lan_lam?: string;
}

export interface PlacementItem extends Omit<Passage, "questions"> {
  question: Question;
}

/** `GET /api/health`: 503 khi cơ sở dữ liệu không trả lời (khi đó `request` ném lỗi). */
export interface Health {
  ok: boolean;
  db?: boolean;
  model: boolean;
  ai_grading?: boolean;
  auth: "google" | "dev" | null;
  /** Bản trình diễn dữ liệu giả lập (`READCLUE_DEMO_MODE`). */
  demo?: boolean;
  version?: string;
}

export class ApiError extends Error {
  constructor(public status: number, message: string) {
    super(message);
  }
}

async function request<T>(method: string, path: string, body?: unknown, headers: Record<string, string> = {}): Promise<T> {
  let res: Response;
  try {
    res = await fetch(path, {
      method,
      headers: { ...(body !== undefined ? { "content-type": "application/json" } : {}), ...headers },
      body: body !== undefined ? JSON.stringify(body) : undefined,
    });
  } catch {
    throw new ApiError(0, "Không kết nối được máy chủ. Kiểm tra mạng rồi thử lại.");
  }
  const data = await res.json().catch(() => ({}));
  if (!res.ok) {
    // Phiên giáo viên hết hạn hoặc đã đăng xuất ở máy khác: báo trang Giáo viên về màn đăng nhập.
    if (res.status === 401 && "authorization" in headers) sessionExpired?.();
    throw new ApiError(res.status, data.error ?? `Lỗi ${res.status}`);
  }
  return data as T;
}

let sessionExpired: (() => void) | null = null;

/** Gọi `fn` khi một yêu cầu kèm phiên giáo viên bị trả 401. Trả hàm huỷ đăng ký. */
export function onTeacherSessionExpired(fn: () => void): () => void {
  sessionExpired = fn;
  return () => {
    if (sessionExpired === fn) sessionExpired = null;
  };
}

const member = (token?: string | null): Record<string, string> => (token ? { "x-member-token": token } : {});
/** Người duyệt: khoá duyệt, hoặc phiên giáo viên quản trị. */
export type ReviewerCred = { key: string } | { session: string };
const reviewer = (c: ReviewerCred): Record<string, string> => ("key" in c ? { "x-reviewer-key": c.key } : { authorization: `Bearer ${c.session}` });
const session = (token: string) => ({ authorization: `Bearer ${token}` });
const cls = (id: string, rest = "") => `/api/teacher/classes/${encodeURIComponent(id)}${rest}`;

export const api = {
  health: () => request<Health>("GET", "/api/health"),
  passages: (q: { genre?: Genre; grade?: number } = {}) => {
    const params = new URLSearchParams();
    if (q.genre) params.set("genre", q.genre);
    if (q.grade) params.set("grade", String(q.grade));
    const s = params.toString();
    return request<PassageSummary[]>("GET", `/api/passages${s ? `?${s}` : ""}`);
  },
  passage: (id: string) => request<Passage>("GET", `/api/passages/${id}`),
  grade: (id: string, answers: AnswerIn[], opts: { memberToken?: string | null; assignmentId?: string | null } = {}) =>
    request<GradeResult>("POST", `/api/passages/${id}/grade`, { answers, assignment_id: opts.assignmentId ?? null }, member(opts.memberToken)),
  revise: (id: string, lanLam: string, answers: AnswerIn[], memberToken?: string | null) =>
    request<ReviseResult>("POST", `/api/passages/${id}/revise`, { lan_lam: lanLam, answers }, member(memberToken)),
  reveal: (id: string, lanLam: string, questionIds: string[], memberToken?: string | null) =>
    request<RevealResult>("POST", `/api/passages/${id}/reveal`, { lan_lam: lanLam, question_ids: questionIds }, member(memberToken)),
  hint: (questionId: string, body: { lan_lam: string; level: number; draft?: string }, memberToken?: string | null) =>
    request<HintResult>("POST", `/api/questions/${questionId}/hint`, body, member(memberToken)),
  placementItems: () => request<PlacementItem[]>("GET", "/api/placement/items"),
  check: (questionId: string, choice: number) => request<{ correct: boolean }>("POST", `/api/questions/${questionId}/check`, { choice }),

  join: (code: string, nickname: string, parentConsent: boolean) =>
    request<{ member_token: string; class_name: string; nickname: string }>("POST", "/api/join", { code, nickname, parent_consent: parentConsent }),
  me: (token: string) => request<StudentHome>("GET", "/api/me", undefined, member(token)),

  // Giáo viên: mọi đường kèm mã phiên (`Authorization: Bearer`) và theo lớp.
  teacherClasses: (token: string) => request<ClassSummary[]>("GET", "/api/teacher/classes", undefined, session(token)),
  createClass: (token: string, name: string) => request<ClassRef>("POST", "/api/teacher/classes", { name }, session(token)),
  /** Nhận lớp tạo bằng khoá giáo viên cũ về tài khoản; khoá hết hiệu lực sau đó. */
  claimClass: (token: string, teacherKey: string) => request<ClassRef>("POST", "/api/teacher/claim", { teacher_key: teacherKey }, session(token)),
  teacherClass: (token: string, classId: string) => request<TeacherClass>("GET", cls(classId), undefined, session(token)),
  assign: (token: string, classId: string, passageId: string, dueAt: string | null) =>
    request<{ id: string }>("POST", cls(classId, "/assignments"), { passage_id: passageId, due_at: dueAt }, session(token)),
  /** Bảng điểm, danh sách bài làm và thẻ "ai cần chú ý"; `assignment` lọc theo một bài giao. */
  gradebook: (token: string, classId: string, assignment: string | null = null) =>
    request<Gradebook>("GET", cls(classId, `/gradebook${assignment ? `?assignment=${encodeURIComponent(assignment)}` : ""}`), undefined, session(token)),
  submission: (token: string, classId: string, id: string) =>
    request<SubmissionDetail>("GET", cls(classId, `/submissions/${encodeURIComponent(id)}`), undefined, session(token)),
  /** Xoá học sinh cùng mọi bài làm của em đó; trả số bài đã xoá. */
  deleteMember: (token: string, classId: string, memberId: string) =>
    request<{ nickname: string; deleted_submissions: number }>("DELETE", cls(classId, `/members/${encodeURIComponent(memberId)}`), undefined, session(token)),

  // Giáo viên đăng nhập: Google gửi `id_token`, đăng nhập thử (máy phát triển) gửi `subject`.
  login: (cred: { id_token: string } | { subject: string }) => request<{ token: string; teacher: TeacherAccount }>("POST", "/api/auth/login", cred),
  authMe: (token: string) => request<TeacherAccount>("GET", "/api/auth/me", undefined, session(token)),
  logout: (token: string) => request<unknown>("POST", "/api/auth/logout", undefined, session(token)),

  reviewQuestions: (key: ReviewerCred, status: string) => request<ReviewQuestion[]>("GET", `/api/review/questions?status=${status}`, undefined, reviewer(key)),
  updateQuestion: (key: ReviewerCred, id: string, patch: Partial<ReviewPatch>) => request<{ ok: boolean }>("PATCH", `/api/review/questions/${id}`, patch, reviewer(key)),
  draftQuestions: (key: ReviewerCred, passageId: string) => request<{ drafted: number }>("POST", `/api/review/passages/${passageId}/draft-questions`, undefined, reviewer(key)),

  // Đề thi thử (add-mock-exam, design mục 4). `GET /api/exams` đã có (T31-1); xem đề và nộp bài
  // thuộc T31-4. Khi chưa có, build với VITE_FAKE_EXAMS=1 để dùng đề giả `exam.fake.ts` (xem `exam.ts`).
  exams: () => request<ExamSummary[]>("GET", "/api/exams"),
  exam: (id: string) => request<ExamDetail>("GET", `/api/exams/${id}`),
  submitExam: (id: string, body: ExamSubmitIn, opts: { memberToken?: string | null } = {}) =>
    request<ExamResult>("POST", `/api/exams/${id}/submit`, body, member(opts.memberToken)),

  // Kho đề thật (add-exam-bank, design mục 6). Khi máy chủ chưa có các đường này, build với
  // VITE_FAKE_EXAM_BANK=1 để dùng dữ liệu giả `examBank.fake.ts` (xem `bankSource` trong `examBank.ts`).
  examBank: (q: ExamBankQuery = {}) => request<ExamBankList>("GET", `/api/exam-bank${queryString(q)}`),
  questionTypes: () => request<QuestionType[]>("GET", "/api/exam-bank/question-types"),
  bankQuestions: (q: BankQuestionQuery) =>
    request<BankQuestions>(
      "GET",
      `/api/exam-bank/questions${queryString({ dang: q.dang, the_loai: q.the_loai, limit: q.limit, bo_qua: q.bo_qua?.length ? q.bo_qua.join(",") : undefined })}`,
    ),
  /** Chấm một câu luyện theo dạng. Tự luyện: máy chủ không ghi bài làm. */
  gradeBankQuestion: (id: string, body: BankGradeIn) => request<BankGradeResult>("POST", `/api/exam-bank/questions/${encodeURIComponent(id)}/grade`, body),
};

/** `?a=1&b=x` từ các trường có giá trị (bỏ trường rỗng), giữ thứ tự khai báo. */
function queryString(q: { [k: string]: string | number | undefined | null } | ExamBankQuery): string {
  const params = new URLSearchParams();
  for (const [k, v] of Object.entries(q)) if (v !== undefined && v !== null && v !== "") params.set(k, String(v));
  const s = params.toString();
  return s ? `?${s}` : "";
}

/** Mẫu đề kèm theo đề: tên, tỉnh, năm, thời gian phần Đọc hiểu, thang điểm. */
export interface ExamTemplateInfo {
  code: string;
  ten: string;
  tinh: string;
  nam_thi: number;
  nam_hoc?: string;
  thoi_gian_phut: number;
  /** Tổng điểm phần Đọc hiểu theo thang của mẫu (ví dụ 4). */
  tong: number;
  so_cau: number;
  so_van_ban?: number;
  /** Dòng nhắc đề thật còn phần Viết. */
  phan_viet?: string | null;
}

export interface ExamSummary {
  id: string;
  slug: string;
  ten: string;
  mau: ExamTemplateInfo;
}

export interface ExamPassage {
  so: number;
  passage: { id: string; title: string; author: string | null; source: string | null; genre: Genre; sentences: Sentence[] };
}

/** Câu công khai của đề: không có rubric, đáp án hay căn cứ. */
export interface ExamQuestion {
  so: number;
  van_ban: number;
  question_id: string;
  kind: "mcq" | "short";
  muc: Skill;
  diem: number;
  prompt: string;
  choices: string[] | null;
  /** Mã dạng câu hỏi (đề thật trong kho đề). Có thì lịch sử trên máy tính được dạng hay mất điểm. */
  dang?: string;
}

export interface ExamDetail extends ExamSummary {
  van_ban: ExamPassage[];
  cau: ExamQuestion[];
  /** Nguồn của đề thật trong kho đề; `null` (hoặc không có) với đề thi thử tự soạn. */
  nguon?: ExamSourceInfo | null;
}

export interface ExamSubmitIn {
  answers: AnswerIn[];
  elapsed_seconds: number;
  timed_out: boolean;
  assignment_id?: string | null;
}

/** Kết quả nộp đề. Phần chấm theo thang thuộc T31-4; trang làm đề chỉ cần tổng và theo mức. */
export interface ExamResult {
  lan: "dau" | "lam_lai";
  tong: number;
  thang: number;
  theo_muc: { muc: Skill; diem: number; toi_da: number }[];
  cau: { so: number; question_id: string; muc: Skill; diem_toi_da: number; diem: number; evidence_ok: boolean | null; cham_y?: unknown; dang?: string }[];
  submission_id?: string | null;
  /** Hướng dẫn chấm từng câu của đề thật, kèm nhãn nguồn đáp án. */
  huong_dan?: ExamGuide[];
}

export interface ExamGuide {
  question_id: string;
  loai: AnswerSource;
  nguon: string | null;
  y: string[];
}

// ---------- Kho đề thật (add-exam-bank) ----------

/** Nguồn của đáp án: hướng dẫn chấm chính thức, đáp án tham khảo, barem AI soạn đã duyệt. */
export type AnswerSource = "chinh_thuc" | "tham_khao" | "ai_soan_da_duyet";
/** Loại đề (design mục 1). `ai_tao` dành cho Phase 2. */
export type ExamKind = "chinh_thuc" | "minh_hoa" | "tham_khao" | "thi_thu" | "ai_tao";

/** Thông tin nguồn của một đề thật (`GET /api/exams/:id` → `nguon`). */
export interface ExamSourceInfo {
  ma: string;
  ky_thi: string;
  loai: ExamKind;
  nam: number;
  dia_phuong: string;
  don_vi: string | null;
  nguon_url: string | null;
  dap_an_loai: AnswerSource;
  dap_an_nguon: string | null;
}

/** Một thẻ đề trong kho. `co_the_lam = false`: chỉ có thông tin, kèm `ly_do`. */
export interface BankExam extends ExamSourceInfo {
  exam_id: string | null;
  van_ban: { ten: string; tac_gia: string | null; the_loai: Genre }[];
  so_cau: number;
  tong_diem: number;
  dang: string[];
  co_the_lam: boolean;
  ly_do: string | null;
}

export interface ExamBankFilters {
  nam: number[];
  dia_phuong: string[];
  ky_thi: string[];
  loai: string[];
  the_loai: string[];
  dang: { ma: string; ten: string }[];
}

export interface ExamBankList {
  de: BankExam[];
  bo_loc: ExamBankFilters;
}

/** Bộ lọc kho đề, cùng tên với tham số URL của trang và của API. */
export interface ExamBankQuery {
  nam?: string;
  dia_phuong?: string;
  ky_thi?: string;
  loai?: string;
  the_loai?: string;
  dang?: string;
  q?: string;
}

export interface QuestionType {
  ma: string;
  ten: string;
  mo_ta?: string | null;
}

export interface BankQuestionQuery {
  dang: string;
  the_loai?: string;
  limit?: number;
  /** Id câu đã làm trên máy, để máy chủ không đưa lại. */
  bo_qua?: string[];
}

/** Một câu thật để luyện theo dạng: kèm văn bản và nguồn đề, không có rubric hay đáp án. */
export interface BankQuestion {
  id: string;
  so: number;
  de_bai: string;
  dang: string;
  muc: Skill;
  diem: number;
  nguon: { ma: string; dia_phuong: string; nam: number; loai: ExamKind; nguon_url: string | null };
  van_ban: {
    ten: string;
    tac_gia: string | null;
    xuat_xu: string | null;
    the_loai: Genre;
    is_poem: boolean;
    sentences: { i: number; text: string; para: number }[];
  };
}

export interface BankQuestions {
  cau: BankQuestion[];
  /** Không còn câu thật nào khác cho lựa chọn này (Phase 2 nối AI tạo câu tương đương ở đây). */
  het_cau_that: boolean;
}

export interface BankGradeIn {
  text: string;
  evidence: number[];
  highlights: HighlightIn[];
}

export interface BankGradeResult {
  diem: number;
  toi_da: number;
  cham_y: ChamY | null;
  huong_dan: { loai: AnswerSource; nguon: string | null; y: string[] };
  expected_evidence: number[];
  feedback: string[];
}

export interface TeacherAccount {
  id: string;
  email: string;
  display_name: string | null;
  /** Quản trị: thấy mọi lớp, duyệt câu hỏi không cần khoá duyệt. */
  is_admin?: boolean;
}

export interface StudentHome {
  nickname: string;
  class_name: string;
  assignments: { id: string; passage_id: string; title: string; genre: Genre; level: number; due_at: string | null; best_score: number | null }[];
}

export interface ClassRef {
  id: string;
  name: string;
  code: string;
}

/** Một lớp trong danh sách lớp của giáo viên. */
export interface ClassSummary extends ClassRef {
  member_count: number;
  assignment_count: number;
  /** `false`: lớp của giáo viên khác (chỉ quản trị thấy). */
  mine?: boolean;
}

export interface TeacherClass {
  id: string;
  name: string;
  code: string;
  /** `submission_count`: số bài đã nộp, sẽ mất khi xoá học sinh. */
  members: { id: string; nickname: string; joined_at: string; submission_count: number }[];
  assignments: { id: string; passage_id: string; title: string; genre: Genre; level: number; due_at: string | null; submitted: number }[];
}

export interface Gradebook {
  /** Bài giao đang lọc, `null` khi tính mọi bài nộp của lớp. */
  assignment: string | null;
  members: { id: string; nickname: string; cells: Record<string, { avg: number; n: number }> }[];
  submissions: { id: string; nickname: string; title: string; score: number; created_at: string }[];
  attention: Attention;
}

export interface AssignmentRef {
  id: string;
  title: string;
  due_at: string | null;
  overdue: boolean;
}

/** Ba thẻ "ai cần chú ý" đầu bảng điểm. */
export interface Attention {
  /** Ô kỹ năng × thể loại thấp nhất trong các ô đủ ngưỡng; `cell` rỗng khi chưa ô nào đủ. */
  weakest: {
    cell: { skill: Skill; genre: Genre; avg: number; n: number; students: number } | null;
    min_questions: number;
    min_students: number;
  };
  /** Học sinh chưa nộp bài giao đang lọc (hoặc mới nhất); `null` khi lớp chưa giao bài. */
  unsubmitted: { assignment: AssignmentRef; students: { id: string; nickname: string; missing: AssignmentRef[] }[] } | null;
  declining: {
    students: { id: string; nickname: string; before: number; recent: number; drop: number; assignments: number }[];
    min_assignments: number;
    min_drop: number;
  };
}

export interface SubmissionDetail extends Omit<Passage, "questions"> {
  nickname: string;
  score: number;
  answers: {
    question_id: string;
    kind: "mcq" | "short";
    skill: Skill;
    prompt: string;
    choice: number | null;
    text: string | null;
    evidence: number[];
    expected_evidence: number[];
    score: number;
    evidence_ok: boolean | null;
    feedback: string | null;
    graded_by: string;
  }[];
}

export interface RubricPoint {
  y: string;
  tu_khoa: string[];
  goi_y: string;
  trong_so?: number;
}

export interface ReviewQuestion {
  id: string;
  passage_id: string;
  passage_title: string;
  position: number;
  kind: "mcq" | "short";
  skill: Skill;
  prompt: string;
  choices: string[] | null;
  answer_index: number | null;
  /** Giải thích từng phương án, `null` ở vị trí đáp án (design D9). */
  choice_explanations: (string | null)[] | null;
  rubric: RubricPoint[] | null;
  evidence: number[];
  explanation: string | null;
  status: "draft" | "approved" | "rejected";
  origin: "seed" | "ai" | "teacher" | "exam";
  sentences: Sentence[];
}

export interface ReviewPatch {
  prompt: string;
  choices: string[];
  answer_index: number;
  /** `null` thì xoá giải thích từng phương án. */
  choice_explanations: (string | null)[] | null;
  rubric: RubricPoint[];
  evidence: number[];
  explanation: string;
  status: "draft" | "approved" | "rejected";
}
