// DỮ LIỆU GIẢ cho kho đề, chỉ để phát triển và thử tay giao diện khi máy chủ chưa có API kho đề
// (T38-2). Chỉ nạp khi build với VITE_FAKE_EXAM_BANK=1 (xem `bankSource` trong `examBank.ts`); test
// dùng trực tiếp các hàm ở đây.
//
// - Đề làm được ("Tỉnh mẫu A/B", "Thành phố mẫu"): văn bản, câu hỏi và hướng dẫn chấm do nhóm TỰ
//   VIẾT, không chép đề thật nào.
// - Hai thẻ thông tin (Hà Nội 2026, Huế 2026) chỉ có thông tin công khai trong danh mục
//   `content/exams/catalog/2026.csv` (tên tác phẩm, tác giả, link), không có toàn văn, `co_the_lam = false`.

import type {
  AnswerSource, BankExam, BankGradeIn, BankGradeResult, BankQuestion, BankQuestionQuery, BankQuestions, ExamBankList,
  ExamBankQuery, ExamDetail, ExamKind, Genre, QuestionType, Skill,
} from "./api";
import { ApiError } from "./api";
import { fold, QUESTION_TYPE_NAME } from "./examBank";

interface FakeQuestion {
  so: number;
  van_ban: number;
  dang: string;
  muc: Skill;
  diem: number;
  de_bai: string;
  /** Hướng dẫn chấm từng ý (tự viết). */
  y: string[];
  /** Số câu căn cứ trong văn bản. */
  can_cu: number[];
}

interface FakePassage {
  ten: string;
  tac_gia: string;
  xuat_xu: string | null;
  the_loai: Genre;
  /** Mỗi phần tử: [câu, đoạn]. */
  lines: [string, number][];
}

interface FakeBankExam {
  ma: string;
  exam_id: string;
  loai: ExamKind;
  nam: number;
  dia_phuong: string;
  don_vi: string;
  nguon_url: string;
  dap_an_loai: AnswerSource;
  dap_an_nguon: string | null;
  phut: number;
  van_ban: FakePassage[];
  cau: FakeQuestion[];
}

const DONG_CHIEU: FakePassage = {
  ten: "Đồng chiều",
  tac_gia: "Văn bản giả",
  xuat_xu: "(Văn bản do nhóm ReadClue tự viết để thử giao diện)",
  the_loai: "tho",
  lines: [
    ["Chiều về trên cánh đồng xa,", 0],
    ["Lúa vàng nghiêng xuống như là cúi chào.", 0],
    ["Mẹ đi gặt, nón nghiêng cao,", 0],
    ["Mồ hôi mẹ đổ thấm vào đất quê.", 0],
    ["Con theo chân mẹ lối về,", 1],
    ["Ôm bó lúa nhỏ mà nghe ấm lòng.", 1],
    ["Trăng lên soi khắp ruộng đồng,", 1],
    ["Thơm mùi rơm mới, thơm trong bếp nhà.", 1],
  ],
};

const CAU_TRE: FakePassage = {
  ten: "Cây cầu tre",
  tac_gia: "Văn bản giả",
  xuat_xu: "(Văn bản do nhóm ReadClue tự viết để thử giao diện)",
  the_loai: "truyen",
  lines: [
    ["Con suối đầu bản mùa mưa nào cũng dâng nước, lũ trẻ phải nghỉ học mấy hôm liền.", 0],
    ["Năm ấy, ông Sáu bàn với cả bản chặt tre già về bắc một cây cầu.", 0],
    ["Tôi theo ông vác từng cây tre, vai đỏ ửng mà không dám kêu.", 1],
    ["Ông bảo: \"Cầu chắc là nhờ từng cây tre nhỏ, cháu ạ.\"", 1],
    ["Hôm cầu xong, bọn trẻ chạy qua chạy lại, cười vang cả một khúc suối.", 1],
    ["Bây giờ ở bản đã có cầu bê tông, nhưng tôi vẫn nhớ cây cầu tre của ông.", 2],
  ],
};

const TRUA_HE: FakePassage = {
  ten: "Trưa hè",
  tac_gia: "Văn bản giả",
  xuat_xu: null,
  the_loai: "tho",
  lines: [
    ["Trưa hè ve gọi trên cành,", 0],
    ["Tiếng ve như sợi chỉ xanh kéo dài.", 0],
    ["Lá me rắc nắng trên vai,", 0],
    ["Bà ngồi quạt mát cho con giấc nồng.", 0],
  ],
};

const DOC_CHAM: FakePassage = {
  ten: "Đọc chậm",
  tac_gia: "Văn bản giả",
  xuat_xu: null,
  the_loai: "nghi_luan",
  lines: [
    ["Nhiều bạn trẻ đọc rất nhanh nhưng nhớ rất ít.", 0],
    ["Đọc chậm không phải là đọc lười, mà là đọc để hiểu.", 0],
    ["Khi đọc chậm, ta dừng lại ở một câu hay, tự hỏi vì sao tác giả viết như thế.", 1],
    ["Nhờ vậy, mỗi trang sách trở thành một cuộc trò chuyện chứ không chỉ là những dòng chữ.", 1],
    ["Đọc ít mà hiểu sâu còn hơn đọc nhiều mà quên ngay.", 2],
  ],
};

const FAKE_URL = "https://example.com/de-gia";

const DOABLE: FakeBankExam[] = [
  {
    ma: "vao-10-tinh-mau-a-2026-chinh-thuc",
    exam_id: "kho-gia-a-2026",
    loai: "chinh_thuc",
    nam: 2026,
    dia_phuong: "Tỉnh mẫu A",
    don_vi: "Sở GD&ĐT Tỉnh mẫu A",
    nguon_url: `${FAKE_URL}/a-2026`,
    dap_an_loai: "tham_khao",
    dap_an_nguon: "Trang tổng hợp đề (giả)",
    phut: 30,
    van_ban: [DONG_CHIEU],
    cau: [
      { so: 1, van_ban: 1, dang: "the_loai_the_tho", muc: "nhan_biet", diem: 0.5, de_bai: "Xác định thể thơ của đoạn trích.", y: ["Thể thơ lục bát (dòng sáu chữ xen dòng tám chữ)."], can_cu: [0, 1] },
      { so: 2, van_ban: 1, dang: "chi_tiet_hinh_anh", muc: "nhan_biet", diem: 0.5, de_bai: "Tìm những hình ảnh miêu tả người mẹ trong khổ thơ thứ nhất.", y: ["Mẹ đi gặt, nón nghiêng cao.", "Mồ hôi mẹ đổ thấm vào đất quê."], can_cu: [2, 3] },
      {
        so: 3, van_ban: 1, dang: "bien_phap_tu_tu", muc: "thong_hieu", diem: 1,
        de_bai: "Chỉ ra và nêu tác dụng của biện pháp tu từ trong dòng thơ \"Lúa vàng nghiêng xuống như là cúi chào\".",
        y: ["Biện pháp so sánh, kết hợp nhân hoá (lúa nghiêng xuống như cúi chào).", "Cánh đồng lúa chín hiện lên sinh động, gần gũi, có hồn.", "Thể hiện niềm vui trước thành quả lao động."],
        can_cu: [1],
      },
      { so: 4, van_ban: 1, dang: "cam_xuc_thai_do", muc: "thong_hieu", diem: 1, de_bai: "Cảm xúc của người con trong khổ thơ thứ hai là gì?", y: ["Thấy ấm áp, hạnh phúc khi cùng mẹ trở về.", "Biết ơn sự vất vả của mẹ."], can_cu: [4, 5] },
      { so: 5, van_ban: 1, dang: "thong_diep_bai_hoc", muc: "van_dung", diem: 1, de_bai: "Từ đoạn thơ, em rút ra thông điệp gì về lao động? Trả lời trong 5–7 dòng.", y: ["Lao động vất vả nhưng đem lại thành quả và niềm vui.", "Trân trọng người lao động và thành quả lao động.", "Liên hệ việc làm của bản thân."], can_cu: [3, 7] },
    ],
  },
  {
    ma: "vao-10-tinh-mau-b-2025-chinh-thuc",
    exam_id: "kho-gia-b-2025",
    loai: "chinh_thuc",
    nam: 2025,
    dia_phuong: "Tỉnh mẫu B",
    don_vi: "Sở GD&ĐT Tỉnh mẫu B",
    nguon_url: `${FAKE_URL}/b-2025`,
    dap_an_loai: "chinh_thuc",
    dap_an_nguon: "Sở GD&ĐT Tỉnh mẫu B",
    phut: 30,
    van_ban: [CAU_TRE],
    cau: [
      { so: 1, van_ban: 1, dang: "ngoi_ke_diem_nhin", muc: "nhan_biet", diem: 0.5, de_bai: "Xác định ngôi kể của đoạn trích.", y: ["Ngôi thứ nhất, người kể xưng \"tôi\"."], can_cu: [2] },
      { so: 2, van_ban: 1, dang: "chi_tiet_hinh_anh", muc: "nhan_biet", diem: 0.5, de_bai: "Vì sao lũ trẻ trong bản phải nghỉ học mỗi mùa mưa?", y: ["Con suối đầu bản dâng nước, không qua được."], can_cu: [0] },
      { so: 3, van_ban: 1, dang: "nghia_tu_cau", muc: "thong_hieu", diem: 1, de_bai: "Em hiểu thế nào về câu nói của ông Sáu: \"Cầu chắc là nhờ từng cây tre nhỏ\"?", y: ["Việc lớn thành công nhờ góp sức của nhiều người.", "Mỗi đóng góp nhỏ đều quan trọng."], can_cu: [3] },
      { so: 4, van_ban: 1, dang: "noi_dung_chu_de", muc: "thong_hieu", diem: 1, de_bai: "Nêu nội dung chính của đoạn trích.", y: ["Kể chuyện cả bản cùng bắc cầu tre qua suối.", "Ca ngợi tinh thần đoàn kết và kỷ niệm về người ông."], can_cu: [1, 4] },
      { so: 5, van_ban: 1, dang: "lien_he_ban_than", muc: "van_dung", diem: 1, de_bai: "Em có đồng tình rằng việc nhỏ cũng có ý nghĩa không? Vì sao?", y: ["Nêu rõ ý kiến đồng tình hoặc không đồng tình.", "Lí giải hợp lí, có ví dụ từ đời sống."], can_cu: [3] },
    ],
  },
  {
    ma: "vao-10-thanh-pho-mau-2026-minh-hoa",
    exam_id: "kho-gia-tp-2026",
    loai: "minh_hoa",
    nam: 2026,
    dia_phuong: "Thành phố mẫu",
    don_vi: "Sở GD&ĐT Thành phố mẫu",
    nguon_url: `${FAKE_URL}/tp-2026`,
    dap_an_loai: "ai_soan_da_duyet",
    dap_an_nguon: null,
    phut: 35,
    van_ban: [TRUA_HE, DOC_CHAM],
    cau: [
      { so: 1, van_ban: 1, dang: "the_loai_the_tho", muc: "nhan_biet", diem: 0.5, de_bai: "Văn bản 1 được viết theo thể thơ nào?", y: ["Thể thơ lục bát."], can_cu: [0, 1] },
      {
        so: 2, van_ban: 1, dang: "bien_phap_tu_tu", muc: "thong_hieu", diem: 1,
        de_bai: "Chỉ ra biện pháp tu từ trong dòng thơ \"Tiếng ve như sợi chỉ xanh kéo dài\" và nêu tác dụng.",
        y: ["So sánh tiếng ve với sợi chỉ xanh.", "Gợi tiếng ve kéo dài, đều đều của trưa hè.", "Làm câu thơ giàu hình ảnh, gợi cảm."],
        can_cu: [1],
      },
      { so: 3, van_ban: 2, dang: "luan_de_luan_diem", muc: "nhan_biet", diem: 0.5, de_bai: "Xác định luận đề của Văn bản 2.", y: ["Nên đọc chậm để hiểu sâu."], can_cu: [1] },
      {
        so: 4, van_ban: 2, dang: "bien_phap_tu_tu", muc: "thong_hieu", diem: 1,
        de_bai: "Câu \"Đọc ít mà hiểu sâu còn hơn đọc nhiều mà quên ngay\" dùng biện pháp tu từ nào? Nêu tác dụng.",
        y: ["Biện pháp đối lập (ít – nhiều, hiểu sâu – quên ngay).", "Nhấn mạnh giá trị của việc đọc để hiểu.", "Câu văn ngắn gọn, dễ nhớ."],
        can_cu: [4],
      },
      { so: 5, van_ban: 2, dang: "thong_diep_bai_hoc", muc: "van_dung", diem: 1, de_bai: "Em rút ra bài học gì về cách đọc sách cho bản thân?", y: ["Đọc chậm, suy nghĩ về điều đọc được.", "Chọn sách phù hợp, đọc đều đặn."], can_cu: [2, 3] },
    ],
  },
];

/** Thẻ thông tin: chỉ thông tin công khai trong danh mục, không có toàn văn. */
const INFO_ONLY: BankExam[] = [
  {
    ma: "vao-10-ha-noi-2026-chinh-thuc",
    exam_id: null,
    ky_thi: "vao_10",
    loai: "chinh_thuc",
    nam: 2026,
    dia_phuong: "Hà Nội",
    don_vi: "Sở GD&ĐT Hà Nội",
    nguon_url: "https://huongnghiep.hocmai.vn/ha-noi-van-2026",
    dap_an_loai: "tham_khao",
    dap_an_nguon: "HOCMAI",
    van_ban: [{ ten: "Trăng trong rừng và những đứa trẻ", tac_gia: "Thanh Thảo", the_loai: "tho" }],
    so_cau: 5,
    tong_diem: 4,
    dang: [],
    co_the_lam: false,
    ly_do: "Chưa xác nhận quyền sử dụng văn bản, nên ReadClue chỉ có thông tin đề.",
  },
  {
    ma: "vao-10-hue-2026-chinh-thuc",
    exam_id: null,
    ky_thi: "vao_10",
    loai: "chinh_thuc",
    nam: 2026,
    dia_phuong: "Huế",
    don_vi: "Sở GD&ĐT Huế",
    nguon_url: "https://huongnghiep.hocmai.vn/hue-van-2026",
    dap_an_loai: "tham_khao",
    dap_an_nguon: "HOCMAI",
    van_ban: [{ ten: "Nói với con về bà ngoại", tac_gia: "Tuyết Nga", the_loai: "tho" }],
    so_cau: 5,
    tong_diem: 4,
    dang: [],
    co_the_lam: false,
    ly_do: "Chưa xác nhận quyền sử dụng văn bản, nên ReadClue chỉ có thông tin đề.",
  },
];

const sum = (xs: number[]) => xs.reduce((s, x) => s + x, 0);
const qid = (e: FakeBankExam, so: number) => `${e.exam_id}-q${so}`;
const sentencesOf = (p: FakePassage) => p.lines.map(([text, para], i) => ({ i, text, para }));

function card(e: FakeBankExam): BankExam {
  return {
    ma: e.ma,
    exam_id: e.exam_id,
    ky_thi: "vao_10",
    loai: e.loai,
    nam: e.nam,
    dia_phuong: e.dia_phuong,
    don_vi: e.don_vi,
    nguon_url: e.nguon_url,
    dap_an_loai: e.dap_an_loai,
    dap_an_nguon: e.dap_an_nguon,
    van_ban: e.van_ban.map((v) => ({ ten: v.ten, tac_gia: v.tac_gia, the_loai: v.the_loai })),
    so_cau: e.cau.length,
    tong_diem: sum(e.cau.map((c) => c.diem)),
    dang: [...new Set(e.cau.map((c) => c.dang))],
    co_the_lam: true,
    ly_do: null,
  };
}

export const FAKE_BANK_LIST: BankExam[] = [...DOABLE.map(card), ...INFO_ONLY];

/** Đề thật làm được, dạng `GET /api/exams/:id` (có `nguon`). `exam.fake.ts` dùng để mở và chấm. */
export const BANK_EXAMS: ExamDetail[] = DOABLE.map((e) => ({
  id: e.exam_id,
  slug: e.exam_id,
  ten: `Đề Ngữ văn vào 10 · ${e.dia_phuong} ${e.nam}`,
  mau: {
    code: e.exam_id,
    ten: `${e.dia_phuong} · tuyển sinh 10 năm ${e.nam} (giả)`,
    tinh: e.dia_phuong,
    nam_thi: e.nam,
    thoi_gian_phut: e.phut,
    tong: sum(e.cau.map((c) => c.diem)),
    so_cau: e.cau.length,
    so_van_ban: e.van_ban.length,
    phan_viet: "Đề thật còn phần Viết (6 điểm), ReadClue chưa chấm phần này.",
  },
  van_ban: e.van_ban.map((v, i) => ({
    so: i + 1,
    passage: { id: `${e.exam_id}-vb${i + 1}`, title: v.ten, author: v.tac_gia, source: v.xuat_xu, genre: v.the_loai, sentences: v.lines.map(([text, para]) => ({ text, para })) },
  })),
  cau: e.cau.map((c) => ({ so: c.so, van_ban: c.van_ban, question_id: qid(e, c.so), kind: "short", muc: c.muc, diem: c.diem, prompt: c.de_bai, choices: null, dang: c.dang })),
  nguon: {
    ma: e.ma, ky_thi: "vao_10", loai: e.loai, nam: e.nam, dia_phuong: e.dia_phuong, don_vi: e.don_vi, nguon_url: e.nguon_url,
    dap_an_loai: e.dap_an_loai, dap_an_nguon: e.dap_an_nguon,
  },
}));

/** Mọi câu thật làm được, dạng `GET /api/exam-bank/questions`. */
export const BANK_QUESTIONS: BankQuestion[] = DOABLE.flatMap((e) =>
  e.cau.map((c) => {
    const v = e.van_ban[c.van_ban - 1];
    return {
      id: qid(e, c.so),
      so: c.so,
      de_bai: c.de_bai,
      dang: c.dang,
      muc: c.muc,
      diem: c.diem,
      nguon: { ma: e.ma, dia_phuong: e.dia_phuong, nam: e.nam, loai: e.loai, nguon_url: e.nguon_url },
      van_ban: { ten: v.ten, tac_gia: v.tac_gia, xuat_xu: v.xuat_xu, the_loai: v.the_loai, is_poem: v.the_loai === "tho", sentences: sentencesOf(v) },
    };
  }),
);

function findQuestion(id: string): { e: FakeBankExam; c: FakeQuestion } | null {
  for (const e of DOABLE) for (const c of e.cau) if (qid(e, c.so) === id) return { e, c };
  return null;
}

/** Hướng dẫn chấm của một câu (đề giả). */
export function fakeGuide(questionId: string): { loai: AnswerSource; nguon: string | null; y: string[] } | null {
  const f = findQuestion(questionId);
  return f ? { loai: f.e.dap_an_loai, nguon: f.e.dap_an_nguon, y: f.c.y } : null;
}

/**
 * Chấm giả theo độ dài câu trả lời: trống 0 ý, ngắn (dưới 40 ký tự) nửa số ý, dài đủ ý. Điểm làm
 * tròn 0,25 theo thang của câu. Chỉ để thấy luồng giao diện, không phải cách chấm thật.
 */
export function fakeScore(text: string | undefined, diem: number, items: number): { dat: number; diem: number } {
  const t = (text ?? "").trim();
  const dat = !t ? 0 : t.length >= 40 ? items : Math.ceil(items / 2);
  return { dat, diem: Math.round(((diem * dat) / items) * 4) / 4 };
}

// Không dùng setTimeout để test với đồng hồ giả vẫn chạy được.
const delay = <T,>(v: T): Promise<T> => Promise.resolve(v);

export async function fakeExamBank(q: ExamBankQuery = {}): Promise<ExamBankList> {
  const all = FAKE_BANK_LIST;
  const needle = q.q ? fold(q.q) : "";
  const de = all
    .filter((e) => !q.nam || String(e.nam) === q.nam)
    .filter((e) => !q.dia_phuong || e.dia_phuong === q.dia_phuong)
    .filter((e) => !q.ky_thi || e.ky_thi === q.ky_thi)
    .filter((e) => !q.loai || e.loai === q.loai)
    .filter((e) => !q.the_loai || e.van_ban.some((v) => v.the_loai === q.the_loai))
    .filter((e) => !q.dang || e.dang.includes(q.dang))
    .filter((e) => !needle || e.van_ban.some((v) => fold(`${v.ten} ${v.tac_gia ?? ""}`).includes(needle)))
    .sort((a, b) => b.nam - a.nam || a.dia_phuong.localeCompare(b.dia_phuong, "vi"));
  const dang = [...new Set(all.flatMap((e) => e.dang))];
  return delay({
    de,
    bo_loc: {
      nam: [...new Set(all.map((e) => e.nam))].sort((a, b) => b - a),
      dia_phuong: [...new Set(all.map((e) => e.dia_phuong))].sort((a, b) => a.localeCompare(b, "vi")),
      ky_thi: [...new Set(all.map((e) => e.ky_thi))],
      loai: [...new Set(all.map((e) => e.loai))],
      the_loai: [...new Set(all.flatMap((e) => e.van_ban.map((v) => v.the_loai)))],
      dang: dang.map((ma) => ({ ma, ten: QUESTION_TYPE_NAME[ma] ?? ma })),
    },
  });
}

export async function fakeQuestionTypes(): Promise<QuestionType[]> {
  return delay(Object.entries(QUESTION_TYPE_NAME).map(([ma, ten]) => ({ ma, ten, mo_ta: null })));
}

/** Câu thật theo dạng (và thể loại), bỏ câu đã làm. Hết câu sau lượt này thì `het_cau_that`. */
export async function fakeBankQuestions(q: BankQuestionQuery, pool: BankQuestion[] = BANK_QUESTIONS): Promise<BankQuestions> {
  const skip = new Set(q.bo_qua ?? []);
  const limit = q.limit ?? 10;
  const left = pool.filter((c) => c.dang === q.dang && (!q.the_loai || c.van_ban.the_loai === q.the_loai) && !skip.has(c.id));
  return delay({ cau: left.slice(0, limit), het_cau_that: left.length <= limit });
}

export async function fakeGradeBankQuestion(id: string, body: BankGradeIn): Promise<BankGradeResult> {
  const f = findQuestion(id);
  if (!f) throw new ApiError(404, "Không tìm thấy câu hỏi.");
  const { dat, diem } = fakeScore(body.text, f.c.diem, f.c.y.length);
  const y = f.c.y.map((_, i) => ({ i, goi_y: `Ý ${i + 1} của hướng dẫn chấm`, dat: i < dat, trich: i < dat ? body.text.trim().slice(0, 40) : "" }));
  const nhan_xet = dat === 0 ? "Em chưa viết câu trả lời." : dat === f.c.y.length ? "Em nêu đủ các ý." : "Em nêu được một phần ý.";
  return delay({
    diem,
    toi_da: f.c.diem,
    cham_y: { y, diem: diem / f.c.diem, nhan_xet, goi_y: "", cach_cham: "rule", du_phong: null },
    huong_dan: { loai: f.e.dap_an_loai, nguon: f.e.dap_an_nguon, y: f.c.y },
    expected_evidence: f.c.can_cu,
    feedback: [nhan_xet],
  });
}
