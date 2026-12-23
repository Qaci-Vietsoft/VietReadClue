// DỮ LIỆU GIẢ, chỉ để phát triển và thử tay giao diện làm đề khi máy chủ chưa có API đề thi thử
// (T31-1/T31-4). Không phải đề thật, văn bản do nhóm tự viết. Chỉ nạp khi build với
// VITE_FAKE_EXAMS=1 (xem `examSource` trong `exam.ts`); test dùng trực tiếp `FAKE_EXAM`.

import type { ExamDetail, ExamQuestion, ExamResult, ExamSubmitIn, ExamSummary } from "./api";
import { ApiError } from "./api";
import { BANK_EXAMS, fakeGuide, fakeScore } from "./examBank.fake";

const sentences = [
  "Sáng nào bà cũng dậy từ khi trời còn tối, nhóm bếp rồi ra vườn tưới mấy luống rau.",
  "Tôi hỏi bà sao không ngủ thêm, bà cười bảo cây cũng như người, phải được chăm từ sớm mới lớn.",
  "Năm ấy hạn kéo dài, giếng cạn gần hết, cả xóm lo mất mùa.",
  "Bà vẫn gánh từng thùng nước từ con suối đầu làng về, mỗi luống chỉ dám tưới một ít.",
  "Đến cuối mùa, vườn nhà bà là vườn duy nhất còn xanh.",
  "Bà hái rau chia cho hàng xóm, không lấy của ai đồng nào.",
  "Giờ bà không còn nữa, nhưng mỗi lần thấy ai lặng lẽ làm việc tốt, tôi lại nhớ đến những buổi sáng sớm trong vườn của bà.",
].map((text, i) => ({ text, para: i < 2 ? 0 : i < 6 ? 1 : 2 }));

const baseTemplate = {
  code: "gia-ha-noi",
  tinh: "Hà Nội",
  nam_thi: 2026,
  nam_hoc: "2026–2027",
  tong: 4,
  so_cau: 5,
  phan_viet: "Đề thật còn phần Viết, ReadClue chưa chấm phần này.",
};

const cau: ExamDetail["cau"] = ([
  { so: 1, van_ban: 1, question_id: "gia-q1", kind: "short", muc: "nhan_biet", diem: 0.5, prompt: "Xác định ngôi kể của đoạn trích." },
  { so: 2, van_ban: 1, question_id: "gia-q2", kind: "short", muc: "nhan_biet", diem: 0.5, prompt: "Năm ấy làng gặp chuyện gì?" },
  { so: 3, van_ban: 1, question_id: "gia-q3", kind: "short", muc: "thong_hieu", diem: 1, prompt: "Câu nói của bà \"cây cũng như người, phải được chăm từ sớm mới lớn\" cho thấy bà là người thế nào?" },
  { so: 4, van_ban: 1, question_id: "gia-q4", kind: "short", muc: "thong_hieu", diem: 1, prompt: "Vì sao cuối mùa vườn nhà bà vẫn còn xanh?" },
  { so: 5, van_ban: 1, question_id: "gia-q5", kind: "short", muc: "van_dung", diem: 1, prompt: "Từ việc làm của bà, em rút ra bài học gì cho bản thân? Trả lời trong 5–7 dòng." },
] as Omit<ExamQuestion, "choices">[]).map((q) => ({ ...q, choices: null }));

/** Ba đề giả cùng nội dung, khác thời gian: 40 phút (như mẫu), 2 phút (thử hết giờ), 6 phút (thử nhắc 5 phút). */
const EXAMS: ExamDetail[] = [
  { minutes: 40, slug: "gia-de-40", ten: "Đề giả Hà Nội (40 phút)" },
  { minutes: 2, slug: "gia-de-2", ten: "Đề giả thử hết giờ (2 phút)" },
  { minutes: 6, slug: "gia-de-6", ten: "Đề giả thử nhắc 5 phút (6 phút)" },
].map(({ minutes, slug, ten }) => ({
  id: slug,
  slug,
  ten,
  mau: { ...baseTemplate, ten: "Hà Nội · tuyển sinh 10 năm 2026 (giả)", thoi_gian_phut: minutes },
  van_ban: [{ so: 1, passage: { id: "gia-van-ban-1", title: "Vườn của bà", author: "Văn bản giả", source: null, genre: "truyen", sentences } }],
  cau,
}));

export const FAKE_EXAM: ExamDetail = EXAMS[0];

const summary = ({ van_ban: _v, cau: _c, ...rest }: ExamDetail): ExamSummary => rest;

export async function fakeExamList(): Promise<ExamSummary[]> {
  return EXAMS.map(summary);
}

export async function fakeExam(id: string): Promise<ExamDetail> {
  // Đề thật giả của kho đề (examBank.fake.ts) mở được qua cùng đường như đề thi thử.
  const e = [...EXAMS, ...BANK_EXAMS].find((x) => x.id === id);
  if (!e) throw new ApiError(404, "Không tìm thấy đề.");
  return e;
}

/**
 * Chấm giả: câu đã viết được nửa số điểm, câu trống 0 điểm. Đề thật giả chấm theo độ dài
 * (`fakeScore`) và trả kèm hướng dẫn chấm có nhãn. Chỉ để thấy luồng nộp bài.
 */
export async function fakeSubmit(id: string, body: ExamSubmitIn): Promise<ExamResult> {
  const e = await fakeExam(id);
  const graded = e.cau.map((q) => {
    const a = body.answers.find((x) => x.question_id === q.question_id);
    const done = (a?.text ?? "").trim().length > 0 || a?.choice !== undefined;
    const guide = e.nguon ? fakeGuide(q.question_id) : null;
    const diem = guide ? fakeScore(a?.text, q.diem, guide.y.length).diem : done ? q.diem / 2 : 0;
    return { so: q.so, question_id: q.question_id, muc: q.muc, diem_toi_da: q.diem, diem, evidence_ok: null, ...(q.dang ? { dang: q.dang } : {}) };
  });
  const huong_dan = e.nguon
    ? e.cau.flatMap((q) => {
        const g = fakeGuide(q.question_id);
        return g ? [{ question_id: q.question_id, ...g }] : [];
      })
    : undefined;
  const muc = [...new Set(e.cau.map((q) => q.muc))];
  return {
    lan: "dau",
    tong: graded.reduce((s, c) => s + c.diem, 0),
    thang: e.mau.tong,
    theo_muc: muc.map((m) => ({
      muc: m,
      diem: graded.filter((c) => c.muc === m).reduce((s, c) => s + c.diem, 0),
      toi_da: graded.filter((c) => c.muc === m).reduce((s, c) => s + c.diem_toi_da, 0),
    })),
    cau: graded,
    ...(huong_dan ? { huong_dan } : {}),
  };
}
