import { describe, expect, it } from "vitest";
import type { Sentence } from "./api";
import { addSpans, coverage, partsToSpans, removeSpan, segments, toAnswerEvidence, toggleSentence, utf16ToCodePoint } from "./highlight";

// Bánh trôi nước, mỗi dòng thơ một câu (như máy chủ tách).
const BANH_TROI: Sentence[] = [
  "Thân em vừa trắng lại vừa tròn,",
  "Bảy nổi ba chìm với nước non.",
  "Rắn nát mặc dầu tay kẻ nặn,",
  "Mà em vẫn giữ tấm lòng son.",
].map((text) => ({ text, para: 0 }));

describe("đổi vùng chọn thành cụm", () => {
  it("cụm giữa câu: đúng vị trí và trích dẫn", () => {
    const text = BANH_TROI[3].text;
    const k = text.indexOf("tấm lòng son");
    expect(partsToSpans(BANH_TROI, [{ i: 3, start: k, end: k + "tấm lòng son".length }])).toEqual([
      { i: 3, start: 14, end: 26, quote: "tấm lòng son" },
    ]);
  });

  it("cụm vắt hai câu được tách theo ranh giới câu", () => {
    // Trình duyệt trả một phần cho mỗi câu giao với vùng chọn; dấu câu, khoảng trắng ở đầu cuối bị bỏ.
    const a = BANH_TROI[1].text;
    const spans = partsToSpans(BANH_TROI, [
      { i: 1, start: a.indexOf("nước non"), end: a.length },
      { i: 2, start: 0, end: "Rắn nát".length },
    ]);
    expect(spans).toEqual([
      { i: 1, start: 20, end: 28, quote: "nước non" },
      { i: 2, start: 0, end: 7, quote: "Rắn nát" },
    ]);
  });

  it("kéo chuột cắt giữa chữ thì nới ra cho trọn từ", () => {
    const text = BANH_TROI[3].text;
    const k = text.indexOf("ấm lòng s");
    expect(partsToSpans(BANH_TROI, [{ i: 3, start: k, end: k + "ấm lòng s".length }])[0].quote).toBe("tấm lòng son");
  });

  it("chuỗi NFD: vị trí đếm theo code point, trích dẫn dựng NFC", () => {
    const nfd = "Mà em vẫn giữ tấm lòng son.".normalize("NFD");
    const sentences = [{ text: nfd, para: 0 }];
    const k = nfd.indexOf("lòng".normalize("NFD"));
    const [span] = partsToSpans(sentences, [{ i: 0, start: k, end: k + "lòng".normalize("NFD").length }]);
    expect(span.quote).toBe("lòng".normalize("NFC"));
    expect(Array.from(nfd).slice(span.start, span.end).join("")).toBe("lòng".normalize("NFD"));
  });

  it("đổi vị trí UTF-16 sang code point khi có ký tự ngoài BMP", () => {
    const text = "😀 tấm lòng son";
    expect(utf16ToCodePoint(text, text.indexOf("tấm"))).toBe(2);
    const [span] = partsToSpans([{ text, para: 0 }], [{ i: 0, start: text.indexOf("tấm"), end: text.length }]);
    expect(span).toEqual({ i: 0, start: 2, end: 14, quote: "tấm lòng son" });
  });

  it("phần chỉ có dấu câu và khoảng trắng bị bỏ", () => {
    const text = BANH_TROI[0].text;
    expect(partsToSpans(BANH_TROI, [{ i: 0, start: text.length - 1, end: text.length }])).toEqual([]);
  });
});

describe("thêm, bỏ, bấm cả câu", () => {
  const lòng = { i: 3, start: 18, end: 22, quote: "lòng" };
  const tấmLòng = { i: 3, start: 14, end: 22, quote: "tấm lòng" };

  it("cụm chồng nhau trong cùng câu được gộp", () => {
    const merged = addSpans(BANH_TROI, [lòng], [{ i: 3, start: 18, end: 26, quote: "lòng son" }]);
    expect(merged).toEqual([{ i: 3, start: 18, end: 26, quote: "lòng son" }]);
    expect(addSpans(BANH_TROI, [lòng], [{ i: 2, start: 0, end: 3, quote: "Rắn" }]).map((s) => s.i)).toEqual([2, 3]);
  });

  it("bỏ một cụm", () => {
    expect(removeSpan([lòng, { i: 0, start: 0, end: 3, quote: "Thân" }], lòng)).toEqual([{ i: 0, start: 0, end: 3, quote: "Thân" }]);
  });

  it("bấm vào câu: tô cả câu, bấm lại thì bỏ", () => {
    const once = toggleSentence(BANH_TROI, [tấmLòng], 3);
    expect(once).toEqual([{ i: 3, start: 0, end: 27, quote: "Mà em vẫn giữ tấm lòng son." }]);
    expect(coverage(BANH_TROI, once, 3)).toBe("full");
    expect(toggleSentence(BANH_TROI, once, 3)).toEqual([]);
    expect(coverage(BANH_TROI, [tấmLòng], 3)).toBe("partial");
  });

  it("chia câu thành đoạn thường và đoạn tô", () => {
    expect(segments(BANH_TROI[3].text, [tấmLòng])).toEqual([
      { text: "Mà em vẫn giữ " },
      { text: "tấm lòng", span: tấmLòng },
      { text: " son." },
    ]);
  });

  it("cụm quá 300 ký tự gửi theo số câu", () => {
    const long = { i: 5, start: 0, end: 320, quote: "a".repeat(320) };
    expect(toAnswerEvidence([lòng, long])).toEqual({ evidence: [5], highlights: [lòng] });
  });
});
