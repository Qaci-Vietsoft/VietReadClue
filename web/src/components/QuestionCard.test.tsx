// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import type { ChamY, GradedAnswer, Question } from "../api";
import { choiceExplanations } from "../pages/ReviewQuestions";
import { FALLBACK_NOTICE, QuestionCard, type Draft } from "./QuestionCard";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

// Dữ liệu giả theo mẫu `cham_y` ở design D1 của add-rubric-item-grading (câu 4 "Bánh trôi nước").
const SHORT: Question = { id: "q4", kind: "short", skill: "thong_hieu", prompt: "Hình ảnh “tấm lòng son” nói lên phẩm chất gì?", choices: null };
const MCQ: Question = { id: "q1", kind: "mcq", skill: "nhan_biet", prompt: "Bài thơ được viết theo thể thơ nào?", choices: ["Thất ngôn bát cú", "Thơ tự do", "Lục bát", "Thất ngôn tứ tuyệt"] };
const GOI_Y_1 = "Dù bị “rắn nát” thế nào, người phụ nữ vẫn giữ điều gì không đổi?";
const GOI_Y_2 = "Câu thơ thứ ba cho thấy số phận người phụ nữ do ai định đoạt?";

function chamY(dat: [boolean, boolean], over: Partial<ChamY> = {}): ChamY {
  const trich = ["thủy chung", "do người khác định đoạt"];
  return {
    y: [
      { i: 0, goi_y: GOI_Y_1, dat: dat[0], trich: dat[0] ? trich[0] : "" },
      { i: 1, goi_y: GOI_Y_2, dat: dat[1], trich: dat[1] ? trich[1] : "" },
    ],
    diem: (Number(dat[0]) + Number(dat[1])) / 2,
    nhan_xet: dat[0] && dat[1] ? "Em đã nêu đủ các ý chính." : "",
    goi_y: [dat[0] ? null : GOI_Y_1, dat[1] ? null : GOI_Y_2].filter(Boolean).join(" "),
    cach_cham: "rule",
    du_phong: null,
    ...over,
  };
}

function graded(q: Question, over: Partial<GradedAnswer>): GradedAnswer {
  return {
    question_id: q.id, kind: q.kind, skill: q.skill, score: 0, correct: false, feedback: [],
    evidence_ok: null, evidence: [], highlights: [], expected_evidence: [], explanation: null,
    correct_index: null, graded_by: "rule", choice_explanation: null, cham_y: null, ...over,
  };
}

/** Kết quả câu trả lời ngắn như máy chủ trả khi chấm từ khoá: góp ý là gợi ý của ý thiếu. */
function shortResult(dat: [boolean, boolean], over: Partial<ChamY> = {}): GradedAnswer {
  const cy = chamY(dat, over);
  const hints = cy.y.filter((x) => !x.dat).map((x) => x.goi_y);
  return graded(SHORT, {
    score: cy.diem, correct: cy.diem >= 0.6, graded_by: cy.cach_cham, cham_y: cy,
    feedback: [...(cy.nhan_xet ? [cy.nhan_xet] : []), ...hints, "Lần sau hãy tô câu trong văn bản làm căn cứ cho câu trả lời."],
  });
}

let host: HTMLDivElement;
let root: Root;

function render(question: Question, result: GradedAnswer | undefined, draft: Draft = { evidence: [] }) {
  act(() => root.render(<QuestionCard index={0} question={question} draft={draft} active={false} result={result} onActivate={() => {}} onChange={() => {}} />));
}

const texts = (sel: string) => Array.from(host.querySelectorAll(sel)).map((el) => el.textContent ?? "");
const count = (needle: string) => (host.textContent ?? "").split(needle).length - 1;

beforeEach(() => {
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe("kết quả câu trả lời ngắn theo từng ý (FR-015, TC-015-1)", () => {
  it("bai_b_mot_y_da_neu_kem_cum_tu_mot_y_con_thieu_kem_goi_y", () => {
    render(SHORT, shortResult([true, false]));
    const got = texts(".item.got");
    const missing = texts(".item.missing");
    expect(got).toHaveLength(1);
    expect(got[0]).toContain(GOI_Y_1);
    expect(got[0]).toContain("«thủy chung»");
    expect(missing).toHaveLength(1);
    expect(missing[0]).toBe(GOI_Y_2);
    expect(texts(".items-head")).toEqual(["Đã nêu · 1/2 ý", "Còn thiếu · 1 ý"]);
    // Gợi ý của ý thiếu chỉ hiện một lần (không lặp ở danh sách góp ý cũ), dòng về căn cứ vẫn còn.
    expect(count(GOI_Y_2)).toBe(1);
    expect(host.textContent).toContain("Lần sau hãy tô câu");
  });

  it("bai_a_hai_y_da_neu_khong_co_muc_con_thieu", () => {
    render(SHORT, shortResult([true, true]));
    expect(texts(".item.got")).toHaveLength(2);
    expect(host.querySelector(".item.missing")).toBeNull();
    expect(host.textContent).not.toContain("Còn thiếu");
    expect(host.textContent).toContain("Em đã nêu đủ các ý chính.");
  });

  it("bai_d_hai_y_con_thieu_khong_hien_trich_dan_nao", () => {
    render(SHORT, shortResult([false, false]));
    expect(texts(".item.missing")).toEqual([GOI_Y_1, GOI_Y_2]);
    expect(host.querySelector(".item.got")).toBeNull();
    expect(host.textContent).not.toContain("Em viết");
    expect(host.textContent).not.toContain("Đã nêu");
  });

  it("goi_y_chung_cua_mo_hinh_hien_mot_lan_va_ghi_ai_goi_y", () => {
    const r = shortResult([true, false], { cach_cham: "model", nhan_xet: "Em đã nêu được phẩm chất.", goi_y: "Em thử đọc lại câu thơ thứ ba." });
    r.feedback = ["Em đã nêu được phẩm chất.", "Em thử đọc lại câu thơ thứ ba."];
    render(SHORT, r);
    expect(count("Em đã nêu được phẩm chất.")).toBe(1);
    expect(count("Em thử đọc lại câu thơ thứ ba.")).toBe(1);
    expect(host.textContent).toContain("Nhận xét do AI gợi ý");
  });

  it("may_chu_cu_khong_co_cham_y_thi_hien_gop_y_nhu_truoc", () => {
    render(SHORT, graded(SHORT, { score: 0.5, feedback: ["Gợi ý cũ."] }));
    expect(host.querySelector(".items-result")).toBeNull();
    expect(texts(".feedback li")).toEqual(["Gợi ý cũ."]);
  });
});

describe("thông báo chấm dự phòng (task 6.3, TC-015-3)", () => {
  it("du_phong_het_tran_ngay_thi_bao_ai_tam_nghi_va_nhan_cham_tu_khoa", () => {
    render(SHORT, shortResult([true, false], { du_phong: "het_tran_ngay" }));
    expect(host.querySelector('[role="status"]')?.textContent).toBe(FALLBACK_NOTICE);
    expect(FALLBACK_NOTICE).toBe("AI chấm đang tạm nghỉ, câu này được chấm theo từ khoá.");
    expect(texts(".qhead .chip")).toContain("Chấm theo từ khoá");
  });

  it("du_phong_null_thi_khong_co_thong_bao", () => {
    render(SHORT, shortResult([true, false]));
    expect(host.textContent).not.toContain("AI chấm đang tạm nghỉ");
    expect(host.textContent).not.toContain("Chấm theo từ khoá");
  });
});

describe("giải thích phương án sai (FR-014, TC-014-1)", () => {
  const wrongC = graded(MCQ, {
    correct_index: 3,
    choice_explanation: "Lục bát có câu sáu chữ xen câu tám chữ. Bài này mỗi câu đều bảy chữ.",
    feedback: ["Chưa đúng. Đọc lại câu được tô vàng trong văn bản rồi thử nghĩ vì sao đáp án đúng lại hợp hơn."],
  });

  it("chon_c_sai_thi_giai_thich_nam_ngay_duoi_phuong_an_c", () => {
    render(MCQ, wrongC, { choice: 2, evidence: [] });
    const wraps = Array.from(host.querySelectorAll(".choice-wrap"));
    expect(wraps).toHaveLength(4);
    const why = wraps[2].querySelector(".choice-why");
    expect(why?.textContent).toContain("Lục bát có câu sáu chữ");
    expect(host.querySelectorAll(".choice-why")).toHaveLength(1);
    // Phương án C mang mô tả cho trình đọc màn hình.
    expect(wraps[2].querySelector("button")!.getAttribute("aria-describedby")).toBe(why!.id);
    expect(wraps[2].querySelector("button")!.className).toContain("wrong");
  });

  it("chon_dung_hoac_khong_co_giai_thich_thi_khong_hien", () => {
    render(MCQ, graded(MCQ, { correct: true, score: 1, correct_index: 3 }), { choice: 3, evidence: [] });
    expect(host.querySelector(".choice-why")).toBeNull();
    render(MCQ, graded(MCQ, { correct_index: 3, feedback: ["Chưa đúng."] }), { choice: 0, evidence: [] });
    expect(host.querySelector(".choice-why")).toBeNull();
    expect(host.textContent).toContain("Chưa đúng.");
  });

  it("chua_nop_thi_khong_co_giai_thich", () => {
    render(MCQ, undefined, { choice: 2, evidence: [] });
    expect(host.querySelector(".choice-why")).toBeNull();
  });
});

describe("người duyệt gửi giải thích phương án", () => {
  it("vi_tri_dap_an_la_null_trong_het_thi_xoa", () => {
    expect(choiceExplanations(["A", "B", "C"], 1, [" a ", "bỏ qua", ""])).toEqual(["a", null, null]);
    expect(choiceExplanations(["A", "B"], 0, ["", "  "])).toBeNull();
    expect(choiceExplanations(["A", "B"], 0, [])).toBeNull();
  });
});
