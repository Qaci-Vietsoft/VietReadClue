import { describe, expect, it } from "vitest";
import {
  answerLabel, doneQuestionIds, fold, queryFromSearch, questionSource, recordBankExam, recordBankQuestion, sourceLine, typeName, weakTypes,
} from "./examBank";
import { BANK_QUESTIONS, fakeBankQuestions, fakeExamBank } from "./examBank.fake";
import { empty, KEEP_BANK_QUESTIONS, trim, type BankQuestionRecord, type Progress } from "./progress";

const rec = (id: string, dang: string, diem: number, toi_da = 1): BankQuestionRecord => ({
  id, dang, diem, toi_da, ngay: "2026-12-20T08:00:00.000Z", ma_de: "vao-10-ha-noi-2026-chinh-thuc",
});

describe("nhãn kho đề (design mục 8)", () => {
  it("dong_nguon_de_day_du", () => {
    expect(sourceLine({ loai: "chinh_thuc", ky_thi: "vao_10", dia_phuong: "Hà Nội", nam: 2026, don_vi: "Sở GD&ĐT Hà Nội" }))
      .toBe("Đề chính thức · Vào 10 · Hà Nội 2026 · Sở GD&ĐT Hà Nội");
    expect(sourceLine({ loai: "minh_hoa", ky_thi: "vao_10", dia_phuong: "Huế", nam: 2025, don_vi: null })).toBe("Đề minh họa · Vào 10 · Huế 2025");
  });

  it("nhan_dap_an_ba_loai_va_khong_bao_gio_ghi_chinh_thuc_cho_tham_khao", () => {
    expect(answerLabel("chinh_thuc", null, "ngan")).toBe("Hướng dẫn chấm chính thức");
    expect(answerLabel("tham_khao", "HOCMAI", "ngan")).toBe("Đáp án tham khảo · HOCMAI");
    expect(answerLabel("tham_khao", "HOCMAI", "day")).toBe("Đáp án tham khảo (nguồn: HOCMAI)");
    expect(answerLabel("tham_khao", null)).toBe("Đáp án tham khảo");
    expect(answerLabel("ai_soan_da_duyet", null, "ngan")).toBe("Barem AI soạn, GV đã duyệt");
    expect(answerLabel("ai_soan_da_duyet", null, "day")).toBe("Barem do AI soạn, giáo viên đã duyệt");
    for (const f of ["ngan", "day"] as const) {
      expect(answerLabel("tham_khao", "Sở", f)).not.toMatch(/chính thức/i);
      expect(answerLabel("ai_soan_da_duyet", null, f)).not.toMatch(/chính thức/i);
    }
  });

  it("nguon_cau_luyen_theo_dang", () => {
    expect(questionSource({ ma: "vao-10-ha-noi-2026-chinh-thuc", dia_phuong: "Hà Nội", nam: 2026, loai: "chinh_thuc" })).toBe("Vào 10 · Hà Nội 2026");
    expect(questionSource({ ma: "vao-10-hue-2026-minh-hoa", dia_phuong: "Huế", nam: 2026, loai: "minh_hoa" })).toBe("Vào 10 · Huế 2026 · Đề minh họa");
  });

  it("ten_dang_co_du_phong_khi_chua_tai_bang_dang", () => {
    expect(typeName("bien_phap_tu_tu")).toBe("Biện pháp tu từ và tác dụng");
    expect(typeName("bien_phap_tu_tu", [{ ma: "bien_phap_tu_tu", ten: "Tên từ máy chủ" }])).toBe("Tên từ máy chủ");
    expect(typeName("ma_la")).toBe("ma_la");
  });

  it("bo_dau", () => {
    expect(fold("Thanh Thảo")).toBe("thanh thao");
    expect(fold("Đồng chiều")).toBe("dong chieu");
  });

  it("bo_loc_doc_tu_url_bo_tham_so_rong_va_la", () => {
    const q = queryFromSearch(new URLSearchParams("nam=2026&the_loai=tho&q=%20&khac=1"));
    expect(q).toEqual({ nam: "2026", the_loai: "tho" });
  });
});

describe("dữ liệu giả của kho đề", () => {
  it("loc_tho_2026_chi_con_de_2026_co_van_ban_tho", async () => {
    const r = await fakeExamBank({ nam: "2026", the_loai: "tho" });
    expect(r.de.length).toBeGreaterThan(0);
    for (const e of r.de) {
      expect(e.nam).toBe(2026);
      expect(e.van_ban.some((v) => v.the_loai === "tho")).toBe(true);
      expect(sourceLine(e)).toMatch(/ 2026/);
    }
  });

  it("tim_khong_dau_thanh_thao_ra_ha_noi_2026", async () => {
    const r = await fakeExamBank({ q: "thanh thao" });
    expect(r.de.map((e) => `${e.dia_phuong} ${e.nam}`)).toContain("Hà Nội 2026");
  });

  it("van_ban_gia_khong_trung_de_that", () => {
    // Đề làm được trong dữ liệu giả chỉ dùng văn bản tự viết, ghi rõ "Văn bản giả".
    for (const q of BANK_QUESTIONS) expect(q.van_ban.tac_gia).toBe("Văn bản giả");
  });

  it("het_cau_that_khi_bo_qua_het", async () => {
    const all = await fakeBankQuestions({ dang: "bien_phap_tu_tu", the_loai: "tho", limit: 10 });
    expect(all.cau.length).toBeGreaterThan(0);
    expect(all.het_cau_that).toBe(true);
    const after = await fakeBankQuestions({ dang: "bien_phap_tu_tu", the_loai: "tho", limit: 10, bo_qua: all.cau.map((c) => c.id) });
    expect(after).toEqual({ cau: [], het_cau_that: true });
  });
});

describe("lịch sử kho đề trên máy (T38-4)", () => {
  it("dang_hay_mat_diem_xep_tu_thap_len_chi_dang_tu_3_cau", () => {
    // Scenario "Dạng hay mất điểm": 5 câu biện pháp tu từ đạt 40%, 4 câu thông điệp đạt 90%.
    let p: Progress = empty();
    for (let i = 0; i < 5; i++) p = recordBankQuestion(p, rec(`bp${i}`, "bien_phap_tu_tu", 0.4));
    for (let i = 0; i < 4; i++) p = recordBankQuestion(p, rec(`td${i}`, "thong_diep_bai_hoc", 0.9));
    for (let i = 0; i < 2; i++) p = recordBankQuestion(p, rec(`nk${i}`, "ngoi_ke_diem_nhin", 0)); // chưa đủ 3 câu
    const w = weakTypes(p);
    expect(w.map((t) => t.dang)).toEqual(["bien_phap_tu_tu", "thong_diep_bai_hoc"]);
    expect(w[0].ti_le).toBeCloseTo(0.4);
    expect(w[0].n).toBe(5);
    expect(w[1].ti_le).toBeCloseTo(0.9);
  });

  it("ti_le_tinh_theo_thang_cua_tung_cau", () => {
    let p = empty();
    p = recordBankQuestion(p, rec("a", "bien_phap_tu_tu", 0.5, 0.5));
    p = recordBankQuestion(p, rec("b", "bien_phap_tu_tu", 0, 1));
    p = recordBankQuestion(p, rec("c", "bien_phap_tu_tu", 0.5, 1));
    expect(weakTypes(p)[0].ti_le).toBeCloseTo(1 / 2.5);
  });

  it("id_da_lam_khong_trung_va_loc_theo_dang", () => {
    let p = empty();
    p = recordBankQuestion(p, rec("a", "bien_phap_tu_tu", 1));
    p = recordBankQuestion(p, rec("a", "bien_phap_tu_tu", 0));
    p = recordBankQuestion(p, rec("b", "thong_diep_bai_hoc", 1));
    expect(doneQuestionIds(p)).toEqual(["a", "b"]);
    expect(doneQuestionIds(p, "bien_phap_tu_tu")).toEqual(["a"]);
  });

  it("ghi_de_that_va_tung_cau_co_dang", () => {
    const now = new Date("2026-12-23T08:00:00Z");
    const p = recordBankExam(
      empty(),
      "vao-10-ha-noi-2026-chinh-thuc",
      {
        lan: "dau", tong: 2.5, thang: 4, theo_muc: [],
        cau: [
          { so: 1, question_id: "q1", muc: "nhan_biet", diem_toi_da: 0.5, diem: 0.5, evidence_ok: null, dang: "the_loai_the_tho" },
          { so: 2, question_id: "q2", muc: "thong_hieu", diem_toi_da: 1, diem: 0.5, evidence_ok: null },
          { so: 3, question_id: "q3", muc: "thong_hieu", diem_toi_da: 1, diem: 0, evidence_ok: null },
        ],
      },
      { q2: "bien_phap_tu_tu" },
      now,
    );
    expect(p.bankExams).toEqual([{ ma: "vao-10-ha-noi-2026-chinh-thuc", diem: 2.5, tong: 4, ngay: now.toISOString() }]);
    // Câu không rõ dạng (q3) không vào thống kê dạng.
    expect(p.bankQuestions!.map((r) => [r.id, r.dang])).toEqual([["q1", "the_loai_the_tho"], ["q2", "bien_phap_tu_tu"]]);
  });

  it("tien_do_cu_khong_co_truong_kho_de_van_doc_duoc_va_cat_bot_khi_qua_dai", () => {
    const old: Progress = { version: 1, level: 3, attempts: [], review: [] };
    expect(weakTypes(old)).toEqual([]);
    expect(doneQuestionIds(old)).toEqual([]);
    const many = { ...old, bankQuestions: Array.from({ length: KEEP_BANK_QUESTIONS + 5 }, (_, i) => rec(`q${i}`, "bien_phap_tu_tu", 1)) };
    const t = trim(many);
    expect(t.bankQuestions).toHaveLength(KEEP_BANK_QUESTIONS);
    expect(t.bankQuestions![0].id).toBe("q5");
  });
});
