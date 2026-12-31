// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ExamResult } from "./api";
import {
  aiExamNote, aiListNote, buildSubmit, clearAll, elapsedSeconds, emptyStore, firstResult, formatClock, formatPoints, isRetake, loadStore, recordResult,
  remainingSeconds, saveStore, setAnswer, shouldWarn, startExam,
} from "./exam";
import { FAKE_EXAM } from "./exam.fake";

const t0 = new Date("2026-12-22T08:00:00Z");
const after = (min: number) => new Date(t0.getTime() + min * 60_000);
const exam = { id: FAKE_EXAM.id, ten: FAKE_EXAM.ten, minutes: 40 };

const result = (tong: number, extra: Partial<ExamResult> = {}): ExamResult => ({
  lan: "dau", tong, thang: 4, theo_muc: [{ muc: "nhan_biet", diem: 1, toi_da: 1 }], cau: [{ so: 1, question_id: "gia-q1", muc: "nhan_biet", diem_toi_da: 0.5, diem: 0.5, evidence_ok: null }], ...extra,
});

describe("nhãn đề do AI soạn", () => {
  it("đề dùng tác phẩm có thật ghi tên tác giả, không nói bài đọc do AI soạn", () => {
    expect(aiExamNote({ tac_gia_that: "Nam Cao" })).toBe("Tác phẩm của Nam Cao; câu hỏi do AI soạn, giáo viên đã duyệt.");
    expect(aiExamNote({ tac_gia_that: null })).toBe("Bài đọc và câu hỏi do AI soạn, giáo viên đã duyệt.");
  });

  it("nhãn chung đúng với danh sách có cả hai loại", () => {
    const that = { loai: "ai_tao" as const, tac_gia_that: "Nam Cao" };
    const ai = { loai: "ai_tao" as const, tac_gia_that: null };
    expect(aiListNote([{ loai: "chinh_thuc" }])).toBeNull();
    expect(aiListNote([ai])).toContain("Bài đọc và câu hỏi do AI soạn");
    expect(aiListNote([that])).toContain("Bài đọc là tác phẩm đã công bố");
    expect(aiListNote([that, ai])).toContain("một số bài đọc do AI soạn");
  });
});

describe("đồng hồ tính từ mốc bắt đầu", () => {
  beforeEach(() => {
    localStorage.clear();
    clearAll();
  });

  it("tai_lai_o_phut_12_con_dung_28_phut", () => {
    saveStore(setAnswer(startExam(emptyStore(), exam, t0), "gia-q3", { text: "Bà chăm chỉ" }));
    // Tải lại trang: đọc lại từ máy, không có số giây đếm nào được lưu.
    const ip = loadStore().inProgress!;
    expect(remainingSeconds(ip, after(12))).toBe(28 * 60);
    expect(formatClock(remainingSeconds(ip, after(12)))).toBe("28:00");
    expect(ip.answers["gia-q3"].text).toBe("Bà chăm chỉ");
  });

  it("khong_am_va_thoi_gian_lam_bi_kep", () => {
    const ip = startExam(emptyStore(), exam, t0).inProgress!;
    expect(remainingSeconds(ip, after(55))).toBe(0);
    expect(elapsedSeconds(ip, after(55))).toBe(40 * 60);
    expect(elapsedSeconds(ip, new Date(t0.getTime() - 5000))).toBe(0);
  });

  it("nhac_5_phut_chi_khi_de_dai_hon_5_phut", () => {
    const six = startExam(emptyStore(), { ...exam, minutes: 6 }, t0).inProgress!;
    expect(shouldWarn(six, after(0.5))).toBe(false);
    expect(shouldWarn(six, after(1))).toBe(true);
    expect(shouldWarn(six, after(6))).toBe(false); // hết giờ thì thôi nhắc
    const two = startExam(emptyStore(), { ...exam, minutes: 2 }, t0).inProgress!;
    expect(shouldWarn(two, after(1))).toBe(false);
  });

  it("than_nop_bai_gom_ca_cau_trong", () => {
    const ip = setAnswer(startExam(emptyStore(), exam, t0), "gia-q1", { text: "Ngôi thứ nhất" }).inProgress!;
    const body = buildSubmit(FAKE_EXAM, ip, true, after(41));
    expect(body.answers).toHaveLength(5);
    expect(body.answers[0]).toMatchObject({ question_id: "gia-q1", text: "Ngôi thứ nhất", evidence: [] });
    expect(body.answers[1].text).toBeUndefined();
    expect(body).toMatchObject({ elapsed_seconds: 2400, timed_out: true, assignment_id: null });
  });
});

describe("lưu trên máy", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    localStorage.clear();
    clearAll();
  });

  it("trinh_duyet_chan_luu_van_lam_duoc", () => {
    vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
      throw new DOMException("chặn", "SecurityError");
    });
    vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
      throw new DOMException("chặn", "SecurityError");
    });
    saveStore(setAnswer(startExam(loadStore(), exam, t0), "gia-q1", { text: "vẫn còn" }));
    expect(loadStore().inProgress?.answers["gia-q1"].text).toBe("vẫn còn");
  });

  it("lam_lai_khong_doi_diem_lan_dau_trong_lich_su", () => {
    let s = startExam(emptyStore(), exam, t0);
    s = recordResult(s, FAKE_EXAM, result(2.5), false, after(30));
    expect(s.inProgress).toBeNull();
    expect(s.history[0].lan).toBe("dau");
    expect(isRetake(s, exam.id)).toBe(true);
    s = recordResult(startExam(s, exam, after(60)), FAKE_EXAM, result(3.5), true, after(100));
    expect(s.history[1].lan).toBe("lam_lai");
    expect(firstResult(s, exam.id)?.tong).toBe(2.5);
  });

  it("hoc_sinh_trong_lop_lay_lan_tu_may_chu", () => {
    const s = recordResult(startExam(emptyStore(), exam, t0), FAKE_EXAM, result(2, { lan: "lam_lai", submission_id: "s1" }), false);
    expect(s.history[0].lan).toBe("lam_lai");
  });

  it("xoa_tien_do_xoa_ca_de", () => {
    saveStore(startExam(emptyStore(), exam, t0));
    clearAll();
    expect(loadStore()).toEqual(emptyStore());
  });
});

describe("hiển thị điểm theo thang", () => {
  it("dau_phay_toi_da_2_chu_so", () => {
    expect(formatPoints(2.5)).toBe("2,5");
    expect(formatPoints(2 / 3)).toBe("0,67");
    expect(formatPoints(4)).toBe("4");
  });
});
