// Kho đề thật có nguồn (add-exam-bank, T38-3/T38-4): nhãn hiển thị, lịch sử trên máy và nguồn dữ liệu.
//
// Lịch sử làm đề thật và luyện theo dạng nằm trong tiến độ trên máy (`readclue.progress.v1`, hai
// trường tuỳ chọn `bankQuestions`, `bankExams`), không gửi lên máy chủ khi tự luyện. Tiến độ cũ
// không có hai trường này vẫn đọc được nên không cần đổi phiên bản.

import {
  api, type AnswerSource, type BankGradeIn, type BankGradeResult, type BankQuestionQuery, type BankQuestions,
  type ExamBankList, type ExamBankQuery, type ExamKind, type ExamResult, type ExamSourceInfo, type QuestionType,
} from "./api";
import { MIN_OBS, type BankExamRecord, type BankQuestionRecord, type Progress } from "./progress";

// ---------- Nhãn ----------

export const EXAM_KIND_NAME: Record<ExamKind, string> = {
  chinh_thuc: "Đề chính thức",
  minh_hoa: "Đề minh họa",
  tham_khao: "Đề tham khảo",
  thi_thu: "Đề thi thử",
  ai_tao: "Đề do AI tạo",
};

export const KY_THI_NAME: Record<string, string> = {
  vao_10: "Vào 10",
  tot_nghiep_thpt: "Tốt nghiệp THPT",
  giua_ky: "Giữa kỳ",
  cuoi_ky: "Cuối kỳ",
  hsg: "Học sinh giỏi",
  luyen_tap: "Luyện tập",
};

/** Tên dạng câu hỏi (`content/taxonomy/question-types.json`), dùng khi chưa tải được bảng dạng từ máy chủ. */
export const QUESTION_TYPE_NAME: Record<string, string> = {
  the_loai_the_tho: "Thể loại, thể thơ, đặc điểm hình thức",
  phuong_thuc_bieu_dat: "Phương thức biểu đạt",
  ngoi_ke_diem_nhin: "Ngôi kể, điểm nhìn, người kể chuyện",
  chi_tiet_hinh_anh: "Chi tiết, hình ảnh, từ ngữ được nhắc trong văn bản",
  nghia_tu_cau: "Nghĩa của từ, câu, hình ảnh trong ngữ cảnh",
  bien_phap_tu_tu: "Biện pháp tu từ và tác dụng",
  noi_dung_chu_de: "Nội dung chính, chủ đề, nhan đề",
  cam_xuc_thai_do: "Cảm xúc, tâm trạng, thái độ của nhân vật hoặc tác giả",
  luan_de_luan_diem: "Luận đề, luận điểm, lí lẽ, bằng chứng (nghị luận)",
  thong_tin_trinh_bay: "Cách trình bày thông tin, phương tiện phi ngôn ngữ (thông tin)",
  tieng_viet: "Kiến thức tiếng Việt: từ loại, câu, liên kết, dẫn trực tiếp/gián tiếp",
  thong_diep_bai_hoc: "Thông điệp, bài học rút ra",
  lien_he_ban_than: "Liên hệ bản thân, nêu ý kiến đồng tình/không đồng tình",
};

export const typeName = (ma: string, types?: QuestionType[] | null): string =>
  types?.find((t) => t.ma === ma)?.ten ?? QUESTION_TYPE_NAME[ma] ?? ma;

export const kyThiName = (k: string) => KY_THI_NAME[k] ?? k;
export const examKindName = (k: string) => EXAM_KIND_NAME[k as ExamKind] ?? k;

/** "Đề chính thức · Vào 10 · Hà Nội 2026 · Sở GD&ĐT Hà Nội" (design mục 8). */
export function sourceLine(x: Pick<ExamSourceInfo, "loai" | "ky_thi" | "dia_phuong" | "nam" | "don_vi"> & { khoi?: number | null }): string {
  // Đề vào 10 luôn là lớp 9 nên không ghi lớp.
  const ky = x.khoi && x.ky_thi !== "vao_10" ? `${kyThiName(x.ky_thi)} lớp ${x.khoi}` : kyThiName(x.ky_thi);
  return [examKindName(x.loai), ky, `${x.dia_phuong} ${x.nam}`, x.don_vi].filter(Boolean).join(" · ");
}

/**
 * Nguồn ngắn của một câu luyện theo dạng: "Vào 10 · Hà Nội 2026". Câu không mang kỳ thi nên lấy
 * từ mã đề (`vao-10-ha-noi-2026-chinh-thuc`); đề loại khác đề chính thức thì ghi thêm loại.
 */
export function questionSource(n: { ma: string; dia_phuong: string; nam: number; loai: ExamKind }): string {
  const ky = Object.keys(KY_THI_NAME).find((k) => n.ma.startsWith(`${k.replace(/_/g, "-")}-`));
  const parts = [ky ? KY_THI_NAME[ky] : null, `${n.dia_phuong} ${n.nam}`, n.loai !== "chinh_thuc" ? examKindName(n.loai) : null];
  return parts.filter(Boolean).join(" · ");
}

/**
 * Nhãn đáp án. `ngan` cho thẻ đề, `day` cho phần chữa. Đáp án tham khảo và barem AI không bao giờ
 * mang chữ "chính thức".
 */
export function answerLabel(loai: AnswerSource, nguon: string | null, form: "ngan" | "day" = "day"): string {
  if (loai === "chinh_thuc") return "Hướng dẫn chấm chính thức";
  if (loai === "tham_khao") {
    if (!nguon) return "Đáp án tham khảo";
    return form === "ngan" ? `Đáp án tham khảo · ${nguon}` : `Đáp án tham khảo (nguồn: ${nguon})`;
  }
  return form === "ngan" ? "Barem AI soạn, GV đã duyệt" : "Barem do AI soạn, giáo viên đã duyệt";
}

/** Màu chip của nhãn đáp án. */
export const answerTone = (loai: AnswerSource) => (loai === "chinh_thuc" ? "good" : loai === "tham_khao" ? "warn" : "level");

/** Bỏ dấu, chữ thường: "Thanh Thảo" → "thanh thao". Dùng cho ô tìm ở Thư viện và dữ liệu giả của kho đề. */
export function fold(s: string): string {
  return s.normalize("NFD").replace(/[̀-ͯ]/g, "").replace(/đ/g, "d").replace(/Đ/g, "D").toLowerCase().trim();
}

/** Số câu mỗi lượt luyện theo dạng. */
export const PRACTICE_SIZES = [5, 10, 15] as const;

/** Các tham số lọc của trang Kho đề, cùng tên với API. */
export const FILTER_KEYS = ["nam", "dia_phuong", "ky_thi", "loai", "the_loai", "dang", "q"] as const satisfies readonly (keyof ExamBankQuery)[];

export function queryFromSearch(search: URLSearchParams): ExamBankQuery {
  const q: ExamBankQuery = {};
  for (const k of FILTER_KEYS) {
    const v = search.get(k)?.trim();
    if (v) q[k] = v;
  }
  return q;
}

/** Đề vào 10 trước 2025 ra theo chương trình cũ, cấu trúc khác đề em sẽ thi. */
export const isOldProgram = (e: Pick<ExamSourceInfo, "ky_thi" | "nam">) => e.ky_thi === "vao_10" && e.nam < 2025;

// ---------- Lịch sử trên máy ----------

/** Ghi một câu đã làm (luyện theo dạng hoặc trong đề thật). */
export function recordBankQuestion(p: Progress, rec: BankQuestionRecord): Progress {
  return { ...p, bankQuestions: [...(p.bankQuestions ?? []), rec] };
}

/**
 * Ghi một đề thật đã nộp: điểm cả đề, và từng câu có mã dạng (để tính dạng hay mất điểm).
 * Máy chủ chưa gửi `dang` cho câu thì chỉ ghi điểm đề.
 */
export function recordBankExam(p: Progress, ma: string, r: ExamResult, dangOf: Record<string, string | undefined>, now = new Date()): Progress {
  const ngay = now.toISOString();
  const exam: BankExamRecord = { ma, diem: r.tong, tong: r.thang, ngay };
  const questions: BankQuestionRecord[] = r.cau.flatMap((c) => {
    const dang = c.dang ?? dangOf[c.question_id];
    return dang ? [{ id: c.question_id, dang, diem: c.diem, toi_da: c.diem_toi_da, ngay, ma_de: ma }] : [];
  });
  return { ...p, bankExams: [...(p.bankExams ?? []), exam], bankQuestions: [...(p.bankQuestions ?? []), ...questions] };
}

/** Id các câu đã làm (không trùng), lọc theo dạng nếu có. Gửi lên làm `bo_qua`. */
export function doneQuestionIds(p: Progress, dang?: string): string[] {
  const ids = (p.bankQuestions ?? []).filter((r) => !dang || r.dang === dang).map((r) => r.id);
  return [...new Set(ids)];
}

/** Lần làm gần nhất của một đề thật trên máy này. */
export function lastBankExam(p: Progress, ma: string): BankExamRecord | null {
  const list = (p.bankExams ?? []).filter((e) => e.ma === ma);
  return list.length ? list[list.length - 1] : null;
}

export interface TypeStat {
  dang: string;
  n: number;
  diem: number;
  toi_da: number;
  /** Tỉ lệ điểm 0–1. */
  ti_le: number;
}

/**
 * Dạng hay mất điểm: tỉ lệ điểm (tổng điểm / tổng điểm tối đa) theo dạng, chỉ xét dạng đã làm ít
 * nhất `min` câu, sắp từ thấp lên (hoà thì dạng làm nhiều câu hơn đứng trước, rồi theo mã).
 */
export function weakTypes(p: Progress, min = MIN_OBS): TypeStat[] {
  const by = new Map<string, TypeStat>();
  for (const r of p.bankQuestions ?? []) {
    const s = by.get(r.dang) ?? { dang: r.dang, n: 0, diem: 0, toi_da: 0, ti_le: 0 };
    s.n += 1;
    s.diem += r.diem;
    s.toi_da += r.toi_da;
    by.set(r.dang, s);
  }
  return [...by.values()]
    .filter((s) => s.n >= min && s.toi_da > 0)
    .map((s) => ({ ...s, ti_le: s.diem / s.toi_da }))
    .sort((a, b) => a.ti_le - b.ti_le || b.n - a.n || a.dang.localeCompare(b.dang));
}

// ---------- Nguồn dữ liệu ----------
// Khi máy chủ chưa có API kho đề (T38-2), build với VITE_FAKE_EXAM_BANK=1 để dùng dữ liệu giả trong
// `examBank.fake.ts` (ngữ liệu tự viết). Bản phát hành không bật cờ này.
export const FAKE_BANK = import.meta.env.VITE_FAKE_EXAM_BANK === "1";

const fake = () => import("./examBank.fake");

export const bankSource = {
  list: (q: ExamBankQuery): Promise<ExamBankList> => (FAKE_BANK ? fake().then((m) => m.fakeExamBank(q)) : api.examBank(q)),
  types: (): Promise<QuestionType[]> => (FAKE_BANK ? fake().then((m) => m.fakeQuestionTypes()) : api.questionTypes()),
  questions: (q: BankQuestionQuery): Promise<BankQuestions> => (FAKE_BANK ? fake().then((m) => m.fakeBankQuestions(q)) : api.bankQuestions(q)),
  grade: (id: string, body: BankGradeIn): Promise<BankGradeResult> =>
    FAKE_BANK ? fake().then((m) => m.fakeGradeBankQuestion(id, body)) : api.gradeBankQuestion(id, body),
};
