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
  /** Câu mở đầu của văn bản, để danh sách bài cho em nếm trước. Máy chủ cũ không gửi. */
  opening?: string | null;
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
  /** Các ý cần có của câu trả lời ngắn; chỉ có khi câu đã sửa xong hoặc bỏ sửa. */
  dap_an?: string[] | null;
  /** Lời cô chữa câu đã chốt, kèm câu trong bài cô chỉ vào. */
  loi_co?: SpokenLine[];
  /** `loi_co` là lời giải thứ mấy trong kho của câu (0, 1: lời gốc; từ 2: AI sinh thêm). */
  giai?: number;
  correct_index: number | null;
  graded_by: "rule" | "model";
  /** Chỉ trắc nghiệm: giải thích của phương án đã chọn khi chọn sai (design D9). */
  choice_explanation?: string | null;
  /** Kết quả theo từng ý (chỉ câu trả lời ngắn), hình dạng ở design D1 của add-rubric-item-grading. */
  cham_y?: ChamY | null;
  /** Vòng sửa (design D3 của add-revise-loop). Câu `cho_sua` không kèm đáp án, giải thích, căn cứ đúng. */
  trang_thai?: TrangThai;
}

export interface SpokenLine { loi: string; cau: number | null }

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
    dap_an?: string[] | null;
    loi_co?: SpokenLine[];
    giai?: number;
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
  /** `false` khi bài được chấm nhưng chưa lưu (đang chờ phiếu của phụ huynh). */
  stored?: boolean;
  reason?: "cho_xac_nhan";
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
  /** Học sinh hỏi được cô ảo (`READCLUE_TUTOR`); `voice`: máy đọc và máy nghe đang bật. */
  tutor?: boolean;
  voice?: boolean;
  /** Cô đọc được lời chữa bài: có máy đọc hoặc đã thu sẵn tiếng. */
  doc_loi_chua?: boolean;
}

export interface TeacherAsk {
  passage_id: string;
  question_id?: string;
  lan_lam?: string | null;
  hoi: string;
  /** Lượt hỏi đáp ngay trước. */
  truoc: [string, string] | null;
  /** Những lời em đã nghe về chỗ này, để cô nói cách khác chứ không nhắc lại. */
  da_noi: string[];
  /** Em chọn giọng thầy. */
  thay: boolean;
}
/** `cau`: số thứ tự câu trong bài làm chỗ dựa, máy chủ đã kiểm là có thật. */
export interface TeacherReply {
  id: string;
  loai: "tra_loi" | "goi_mo" | "ngoai_bai" | "khong_chac";
  loi: string;
  cau: number | null;
  /** Lời chia thành mấy đoạn để đọc: đoạn nào xong thì phát trước. */
  so_doan: number;
}
/** Một lời giải AI đã sinh, kèm số lần hiện và số lần học sinh bấm "Chưa hiểu". */
export type VariantStatus = "cho_duyet" | "dung" | "an";
/** Một cách giải thích ngoài hai lời gốc, cho người duyệt. `doi_dap_an`: đã duyệt nhưng đáp án của câu đổi sau đó. */
export interface ExplainVariant {
  id: string; bai_id: string; bai: string; lop: number; cau_id: string; cau_so: number; cau: string; dap_an: string[]; loi_giai: string | null;
  loi: string[]; ai_sinh: boolean; hien: number; chua_hieu: number; trang_thai: VariantStatus; doi_dap_an: boolean;
}
export interface TutorReport { id: string; bai: string; hoi: string; loi: string; luc: string }

export class ApiError extends Error {
  constructor(public status: number, message: string) {
    super(message);
  }
}

/** Gửi yêu cầu và trả phản hồi thành công; lỗi mạng hay mã lỗi đều thành `ApiError` tiếng Việt. */
async function send(method: string, path: string, body?: unknown, headers: Record<string, string> = {}, signal?: AbortSignal): Promise<Response> {
  let res: Response;
  try {
    res = await fetch(path, {
      method,
      headers: { ...(body !== undefined ? { "content-type": "application/json" } : {}), ...headers },
      body: body !== undefined ? JSON.stringify(body) : undefined,
      signal,
    });
  } catch {
    throw new ApiError(0, "Không kết nối được máy chủ. Kiểm tra mạng rồi thử lại.");
  }
  if (!res.ok) {
    const data = await res.json().catch(() => ({}));
    // Phiên giáo viên hết hạn hoặc đã đăng xuất ở máy khác: báo trang Giáo viên về màn đăng nhập.
    if (res.status === 401 && "authorization" in headers) sessionExpired?.();
    throw new ApiError(res.status, data.error ?? `Lỗi ${res.status}`);
  }
  return res;
}

async function request<T>(method: string, path: string, body?: unknown, headers?: Record<string, string>): Promise<T> {
  const res = await send(method, path, body, headers);
  return (await res.json().catch(() => ({}))) as T;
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
  askTeacher: (q: TeacherAsk, memberToken?: string | null) => request<TeacherReply>("POST", "/api/hoi-co", q, member(memberToken)),
  reportTeacher: (id: string) => request<{ ok: boolean }>("POST", `/api/hoi-co/${id}/bao-sai`),
  /** Tiếng 16 kHz em vừa nói, máy chủ chép thành chữ rồi bỏ tiếng. */
  hearQuestion: async (pcm: Int16Array, passageId: string, memberToken?: string | null): Promise<{ chu: string }> => {
    const r = await fetch(`/api/nghe?bai=${passageId}`, { method: "POST", headers: { "content-type": "application/octet-stream", ...member(memberToken) }, body: pcm.buffer as ArrayBuffer });
    const d = await r.json().catch(() => ({}));
    if (!r.ok) throw new ApiError(r.status, d.error ?? "Chưa nghe được. Em gõ câu hỏi nhé.");
    return d;
  },
  tutorReports: (c: ReviewerCred) => request<TutorReport[]>("GET", "/api/review/tutor-reports", undefined, reviewer(c)),
  explainVariants: (c: ReviewerCred) => request<ExplainVariant[]>("GET", "/api/review/giai-thich", undefined, reviewer(c)),
  reviewVariants: (c: ReviewerCred, ids: string[], dung: boolean, loi?: string[]) => request<{ ok: boolean }>("PATCH", "/api/review/giai-thich", { ids, dung, loi }, reviewer(c)),
  tutorReportDone: (c: ReviewerCred, id: string) => request<{ ok: boolean }>("POST", `/api/review/tutor-reports/${id}/done`, undefined, reviewer(c)),
  passages: (q: { genre?: Genre; grade?: number } = {}) => {
    const params = new URLSearchParams();
    if (q.genre) params.set("genre", q.genre);
    if (q.grade) params.set("grade", String(q.grade));
    const s = params.toString();
    return request<PassageSummary[]>("GET", `/api/passages${s ? `?${s}` : ""}`);
  },
  /** Văn bản riêng của giáo viên chỉ mở được bằng thẻ học sinh của lớp được giao. */
  passage: (id: string, memberToken?: string | null) => request<Passage>("GET", `/api/passages/${id}`, undefined, member(memberToken)),
  grade: (id: string, answers: AnswerIn[], opts: { memberToken?: string | null; assignmentId?: string | null } = {}) =>
    request<GradeResult>("POST", `/api/passages/${id}/grade`, { answers, assignment_id: opts.assignmentId ?? null }, member(opts.memberToken)),
  revise: (id: string, lanLam: string, answers: AnswerIn[], memberToken?: string | null) =>
    request<ReviseResult>("POST", `/api/passages/${id}/revise`, { lan_lam: lanLam, answers }, member(memberToken)),
  reveal: (id: string, lanLam: string, questionIds: string[], memberToken?: string | null) =>
    request<RevealResult>("POST", `/api/passages/${id}/reveal`, { lan_lam: lanLam, question_ids: questionIds }, member(memberToken)),
  hint: (questionId: string, body: { lan_lam: string; level: number; draft?: string }, memberToken?: string | null) =>
    request<HintResult>("POST", `/api/questions/${questionId}/hint`, body, member(memberToken)),
  /** Tiếng cô đọc một lời: lời thứ mấy của câu đã chốt, hoặc chính lời gợi ý đang hiện của câu chờ sửa. */
  readSolution: (questionId: string, lanLam: string, what: number | string, giong: string, memberToken?: string | null, signal?: AbortSignal, giai?: { giai: number; lan: number }) =>
    send("POST", `/api/questions/${questionId}/co-doc`, { lan_lam: lanLam, giong, ...giai, ...(typeof what === "number" ? { doan: what } : { loi: what }) }, member(memberToken), signal),
  /** Em bấm "Chưa hiểu": `daNghe` là những lời giải đã nghe, lời cuối là lời vừa nghe. */
  explainAgain: (questionId: string, lanLam: string, daNghe: number[], memberToken?: string | null) =>
    request<{ het: true } | { het: false; giai: number; loi_co: SpokenLine[] }>("POST", `/api/questions/${questionId}/giai-thich`, { lan_lam: lanLam, da_nghe: daNghe }, member(memberToken)),
  placementItems: () => request<PlacementItem[]>("GET", "/api/placement/items"),
  /** Bài xếp mức: chấm một câu tự luận ngắn, chỉ trả đạt hay chưa. */
  check: (questionId: string, text: string) => request<{ correct: boolean }>("POST", `/api/questions/${questionId}/check`, { text }),

  join: (code: string, nickname: string, parentConsent: boolean) =>
    request<{ member_token: string; class_name: string; nickname: string }>("POST", "/api/join", { code, nickname, parent_consent: parentConsent }),
  /** Tên lớp của một mã, cho trang vào lớp bằng liên kết hoặc mã QR. */
  lookupClass: (code: string) => request<{ name: string }>("GET", `/api/classes/lookup?code=${encodeURIComponent(code)}`),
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
  /** Đổi phán định một ý của một câu; trả điểm câu và điểm bài mới. */
  reviewItem: (token: string, classId: string, id: string, body: { question_id: string; attempt: 1 | 2; item_index: number; dat: boolean }) =>
    request<{ answer_score: number; score: number; revised_score: number | null }>("PUT", cls(classId, `/submissions/${id}/items`), body, session(token)),
  /** "Đã kiểm": các ý chưa đổi được ghi là đồng ý với máy. */
  markReviewed: (token: string, classId: string, id: string) =>
    request<{ reviewed_at: string }>("POST", cls(classId, `/submissions/${id}/reviewed`), undefined, session(token)),
  /** "Duyệt xong" một bài giao; trả số phút tính từ bài nộp đầu tiên. */
  assignmentDone: (token: string, classId: string, id: string) =>
    request<{ reviewed_at: string; review_minutes: number }>("POST", cls(classId, `/assignments/${id}/done`), undefined, session(token)),
  agreement: (token: string, classId: string) => request<Agreement>("GET", cls(classId, "/ai-agreement"), undefined, session(token)),
  exportCsv: async (token: string, classId: string, assignment: string | null): Promise<{ blob: Blob; name: string }> => {
    const res = await send("GET", cls(classId, `/export.csv${assignment ? `?assignment=${encodeURIComponent(assignment)}` : ""}`), undefined, session(token));
    const name = /filename="([^"]+)"/.exec(res.headers.get("content-disposition") ?? "")?.[1] ?? "readclue.csv";
    return { blob: await res.blob(), name };
  },
  assignExam: (token: string, classId: string, examId: string, dueAt: string | null) =>
    request<{ id: string }>("POST", cls(classId, "/exam-assignments"), { exam_id: examId, due_at: dueAt }, session(token)),
  /** Mã, liên kết và QR cũ hết hiệu lực ngay; học sinh đã vào lớp không bị ảnh hưởng. */
  rotateCode: (token: string, classId: string) => request<{ code: string }>("POST", cls(classId, "/rotate-code"), undefined, session(token)),
  /** Xoá học sinh cùng mọi bài làm của em đó; trả số bài đã xoá. `withdraw`: phụ huynh rút đồng ý. */
  deleteMember: (token: string, classId: string, memberId: string, withdraw = false) =>
    request<{ nickname: string; deleted_submissions: number }>("DELETE", cls(classId, `/members/${encodeURIComponent(memberId)}${withdraw ? "?rut_dong_y=true" : ""}`), undefined, session(token)),
  confirmConsent: (token: string, classId: string, memberId: string, body: { form_kind: FormKind; report_channel: ReportChannel }) =>
    request<unknown>("POST", cls(classId, `/members/${memberId}/consent`), body, session(token)),
  dismissDeletion: (token: string, classId: string, id: string) => request<unknown>("DELETE", cls(classId, `/deletion-requests/${id}`), undefined, session(token)),
  accountFootprint: (token: string) => request<Footprint>("GET", "/api/teacher/account", undefined, session(token)),
  /** Xoá tài khoản giáo viên cùng mọi lớp; máy chủ từ chối nếu hai con số không còn đúng. */
  deleteAccount: (token: string, seen: Footprint) => request<unknown>("DELETE", "/api/teacher/account", seen, session(token)),

  parentReport: (token: string, classId: string, memberId: string, q: { week?: string; next?: string } = {}) =>
    request<ParentReport>("GET", cls(classId, `/members/${memberId}/report${queryString(q)}`), undefined, session(token)),
  reviewReport: (token: string, classId: string, memberId: string, body: { week: string; next_passage_id: string | null }) =>
    request<{ id: string }>("POST", cls(classId, `/members/${memberId}/report/review`), body, session(token)),
  reportSent: (token: string, classId: string, reportId: string, failed: boolean) =>
    request<unknown>("POST", cls(classId, `/reports/${reportId}/sent`), { loi: failed }, session(token)),

  // Văn bản riêng của giáo viên (add-teacher-import).
  myPassages: (token: string) => request<MyPassage[]>("GET", "/api/teacher/passages", undefined, session(token)),
  importPassage: (token: string, body: ImportIn) => request<DraftOutcome>("POST", "/api/teacher/passages", body, session(token)),
  myQuestions: (token: string, id: string) =>
    request<{ passage: Omit<Passage, "questions">; questions: ReviewQuestion[] }>("GET", `/api/teacher/passages/${id}/questions`, undefined, session(token)),
  addMyQuestion: (token: string, id: string, body: { kind: "mcq" | "short"; skill: Skill } & Partial<ReviewPatch>) =>
    request<{ id: string }>("POST", `/api/teacher/passages/${id}/questions`, body, session(token)),
  updateMyQuestion: (token: string, id: string, patch: Partial<ReviewPatch>) => request<unknown>("PATCH", `/api/teacher/questions/${id}`, patch, session(token)),
  draftMine: (token: string, id: string) => request<DraftOutcome>("POST", `/api/teacher/passages/${id}/draft-questions`, undefined, session(token)),
  deleteMyPassage: (token: string, id: string) => request<unknown>("DELETE", `/api/teacher/passages/${id}`, undefined, session(token)),

  // Chính sách, yêu cầu xoá, thử nghiệm và đặt trước (prepare-pilot).
  policy: () => request<{ version: string | null; approved_on: string | null }>("GET", "/api/policy"),
  requestDeletion: (code: string, nickname: string) => request<unknown>("POST", "/api/deletion-requests", { code, nickname }),
  /** Báo có một lần tự luyện, chỉ gửi khi em ở lớp thử nghiệm. Không kèm nội dung bài. */
  pilotEvent: (memberToken: string) => request<unknown>("POST", "/api/pilot/events", { kind: "nop_bai_luyen" }, member(memberToken)),
  pilotStats: (key: string) => request<PilotStats>("GET", "/api/pilot/stats", undefined, { "x-pilot-key": key }),
  pilotBaseline: (token: string, body: PilotBaseline) => request<unknown>("PUT", "/api/teacher/pilot/baseline", body, session(token)),
  timeAdjust: (token: string, classId: string, assignmentId: string, body: { wait_min: number; outside_min: number }) =>
    request<unknown>("PUT", cls(classId, `/assignments/${assignmentId}/time-adjust`), body, session(token)),
  preorder: (code: string) => request<PreorderState>("GET", `/api/preorder/${encodeURIComponent(code)}`),
  answerPreorder: (code: string, chon: "chap_nhan" | "tu_choi" | "dat_truoc") => request<PreorderState>("POST", `/api/preorder/${encodeURIComponent(code)}`, { chon }),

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
  /** Chữa bài: mỗi câu sửa một lần sau khi đã có điểm lần đầu. */
  reviseExam: (id: string, lanLam: string, answers: AnswerIn[], memberToken?: string | null) =>
    request<ReviseResult & ExamRevision>("POST", `/api/exams/${id}/revise`, { lan_lam: lanLam, answers }, member(memberToken)),
  revealExam: (id: string, lanLam: string, questionIds: string[], memberToken?: string | null) =>
    request<RevealResult & ExamRevision>("POST", `/api/exams/${id}/reveal`, { lan_lam: lanLam, question_ids: questionIds }, member(memberToken)),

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
  /** Lớp, kỳ thi và loại đề. Máy chủ bản cũ chưa trả thì coi như không rõ. */
  khoi?: number | null;
  ky_thi?: string;
  loai?: ExamKind;
  /** Nguồn của đề thật trong kho đề; `null` (hoặc không có) với đề tự soạn. */
  nguon?: ExamSourceInfo | null;
  /** Tác giả của bài đọc có thật (không phải văn bản do nhóm hay AI viết). Không có thì coi như bài đọc tự soạn. */
  tac_gia_that?: string | null;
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
  cau: { so: number; question_id: string; muc: Skill; diem_toi_da: number; diem: number; evidence_ok: boolean | null; cham_y?: ChamY | null; dang?: string; ket_qua?: GradedAnswer | null }[];
  submission_id?: string | null;
  /** Mã lần làm để chữa bài. Đề thật có hướng dẫn chấm nên mọi câu đã chốt: nghe chữa được, không sửa được. */
  lan_lam?: string | null;
  stored?: boolean;
  reason?: "cho_xac_nhan";
  /** Hướng dẫn chấm từng câu của đề thật, kèm nhãn nguồn đáp án. */
  huong_dan?: ExamGuide[];
}

/** Điểm theo thang của đề sau mỗi lần sửa hoặc bỏ sửa. */
export interface ExamRevision {
  thang: number;
  tong_lan_dau: number;
  tong_sau_sua: number;
  cau: { so: number; diem_sau_sua: number }[];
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
  /** Lớp của đề; máy chủ cũ chưa trả thì bỏ trống. */
  khoi?: number | null;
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
  assignments: StudentAssignment[];
  /** Chưa có phiếu đồng ý của phụ huynh: bài vẫn được chấm nhưng chưa lưu. */
  cho_xac_nhan?: boolean;
  han_xac_nhan?: string | null;
  pilot?: { nhom: "gv_giao" | "tu_chon" | null; de_truoc: PilotExam | null; de_sau: PilotExam | null } | null;
}

export interface StudentAssignment {
  id: string;
  passage_id: string;
  title: string;
  genre: Genre;
  level: number;
  due_at: string | null;
  best_score: number | null;
  /** Có thì bài giao là một đề thi thử, điểm hiện theo thang của đề. */
  exam_id?: string | null;
  thang?: number | null;
}

/** Đề trước hoặc đề sau của lớp thử nghiệm. */
export interface PilotExam {
  assignment: StudentAssignment;
  mo_ngay: string;
  dang_mo: boolean;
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
  members: ClassMember[];
  assignments: ClassAssignment[];
  dong_y?: ClassConsent;
  pilot?: { day1: string; da_chia_nhom: boolean; mo_gia: boolean; moc: { [K in keyof PilotBaseline]: number | null } } | null;
}

export type FormKind = "giay" | "bieu_mau";
export type ReportChannel = "zalo" | "email" | "giay" | "khong";

export interface ClassMember {
  id: string;
  nickname: string;
  joined_at: string;
  submission_count: number;
  confirmed_at?: string | null;
  consent_due_at?: string | null;
  form_kind?: FormKind | null;
  report_channel?: ReportChannel | null;
}

export interface ClassAssignment {
  id: string;
  passage_id: string;
  title: string;
  genre: Genre;
  level: number;
  due_at: string | null;
  submitted: number;
  reviewed_at?: string | null;
  /** Phút từ bài nộp đầu tiên đến lúc bấm "Duyệt xong". */
  review_minutes?: number | null;
  exam_id?: string | null;
}

export interface ClassConsent {
  /** Máy chủ chỉ lưu bài của em đã có phiếu. */
  bat_buoc: boolean;
  /** Phiên bản chính sách đã duyệt; `null` thì chưa xác nhận phiếu được. */
  chinh_sach: string | null;
  da_xac_nhan: number;
  tong: number;
  yeu_cau_xoa: { id: string; nickname: string; created_at: string; member_id: string | null }[];
}

export interface Footprint {
  so_lop: number;
  so_hoc_sinh: number;
}

export interface PilotBaseline {
  prep_min: number;
  grading_min: number;
  class_size: number;
  essay_questions: number;
}

/** Độ khớp giữa máy chấm và thầy cô trên các ý đã kiểm. */
export interface Agreement {
  model: { checked: number; edited: number };
  rule: { checked: number; edited: number };
  checked: number;
  total: number;
  questions: { question_id: string; prompt: string; title: string; cach_cham: "rule" | "model"; checked: number; edited: number }[];
}

export interface ReportContent {
  diem: string;
  ky_nang: string;
  viec: string;
  tong_cau: number;
  text: string;
  next_passage_id: string | null;
}

export interface ParentReport {
  nickname: string;
  class_name: string;
  /** Thứ Hai của tuần (`YYYY-MM-DD`). */
  week: string;
  demo: boolean;
  draft: ReportContent;
  options: { id: string; title: string; da_giao: boolean }[];
  pending_items: number;
  can_review: boolean;
  has_new_data: boolean;
  versions: { id: string; version: number; content: ReportContent; reviewed_at: string; sent_channel: string | null; sent_at: string | null }[];
  channel: ReportChannel | null;
  send_block_reason: string | null;
  offer_code: string | null;
  send_failed: boolean;
}

export interface MyPassage {
  id: string;
  title: string;
  author: string | null;
  genre: Genre;
  grade: number;
  level: number;
  created_at: string;
  draft: number;
  approved: number;
  classes: string[];
  /** Phút từ lúc dán văn bản đến lần giao đầu. */
  prep_minutes: number | null;
  submissions: number;
}

export interface ImportIn {
  title: string;
  genre: Genre;
  grade: number;
  author?: string;
  source?: string;
  body: string;
  pasted_at: string | null;
  confirm_rights: boolean;
}

export type DraftError = "no_model" | "cap_reached" | "model_failed";
export interface DraftOutcome {
  passage_id: string;
  drafted: number;
  draft_error: DraftError | null;
}

export interface PreorderState {
  gia: number;
  response: "chap_nhan" | "tu_choi" | null;
  preordered: boolean;
}

/** Một chỉ số thử nghiệm: tử, mẫu, tỉ lệ, ngưỡng và số trường hợp thiếu dữ liệu. */
export interface Metric {
  tu: number;
  mau: number;
  ty_le: number | null;
  nguong?: number | null;
  thieu?: number;
}

export interface Gradebook {
  /** Bài giao đang lọc, `null` khi tính mọi bài nộp của lớp. */
  assignment: string | null;
  members: { id: string; nickname: string; cells: Record<string, { avg: number; n: number }> }[];
  submissions: { id: string; nickname: string; title: string; score: number; created_at: string; reviewed?: boolean }[];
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
  revised_score?: number | null;
  reviewed_at?: string | null;
  /** Các văn bản của bài; đề thi có thể có hai. */
  passages?: Omit<Passage, "questions">[];
  exam?: { ten: string; thang: number; elapsed_seconds: number | null; timed_out: boolean } | null;
  answers: SubmissionAnswer[];
}

/** Một ý trong rubric khi giáo viên kiểm bài. */
export interface ReviewItem {
  i: number;
  y: string;
  trong_so: number;
  /** Phán định của máy. */
  dat: boolean;
  trich: string;
  cach_cham: "rule" | "model";
  /** Phán định của giáo viên, `null` khi chưa kiểm. */
  teacher_dat: boolean | null;
}

export interface SubmissionAnswer {
  question_id: string;
  passage_id?: string;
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
  y?: ReviewItem[];
  highlights?: HighlightIn[];
  diem_toi_da?: number | null;
  lan_sua?: {
    choice: number | null;
    text: string | null;
    evidence: number[] | null;
    score: number | null;
    evidence_ok: boolean | null;
    feedback: string | null;
    graded_by: string | null;
    revised_at: string | null;
    skipped_at: string | null;
    y: ReviewItem[];
  } | null;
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

export interface PilotClassStats {
  lop: string;
  day1: string;
  ket_thuc: string | null;
  xac_nhan: Metric;
  ngay7: { chung: Metric; gv_giao: Metric; tu_chon: Metric; bat_dau_muon: number };
  e1: { phut_cu: number | null; phut_moi: number | null; tiet_kiem: number | null; nguong: number; chua_duyet_xong: number; can_do_lai: boolean };
  e2: { sua: Metric; do_phu: Metric; tu_khoa: Metric };
  duyet_ai: { nguyen: Metric; sua_roi_duyet: Metric; loai: Metric };
  truoc_sau: { du_hai_de: number; bo_do: number; truoc: number | null; sau: number | null };
  gia: { chap_nhan: Metric; gui_loi: number; phan_hoi_muon: number; luot_xem: number; dat_truoc: number };
}

export interface PilotStats {
  lop: PilotClassStats[];
  tiet_kiem_trung_vi: number | null;
}
