import { Tip } from "../components/Tip";
import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { api, type Genre } from "../api";
import { BackLink, useFieldErrors } from "../components/forms";
import { ErrorBox } from "../components/common";
import { TeacherOnly } from "../components/teacher/TeacherOnly";
import { GENRES, genreName } from "../labels";

const MIN = 50;
const MAX = 6000;

/** Nhập văn bản riêng (T32): dán chữ hoặc chọn PDF, xem lại, rồi nhờ AI soạn nháp câu hỏi. */
export function Import() {
  return <TeacherOnly>{(token) => <ImportForm token={token} />}</TeacherOnly>;
}

function ImportForm({ token }: { token: string }) {
  const go = useNavigate();
  const [body, setBody] = useState("");
  // Mốc bắt đầu soạn: lần đầu dán chữ hoặc chọn tệp. Dùng để đo số phút soạn bài.
  const [pastedAt, setPastedAt] = useState<string | null>(null);
  const [title, setTitle] = useState("");
  const [genre, setGenre] = useState<Genre | "">("");
  const [grade, setGrade] = useState("");
  const [author, setAuthor] = useState("");
  const [source, setSource] = useState("");
  const [rights, setRights] = useState(false);
  const [reading, setReading] = useState(false);
  const [fileNote, setFileNote] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);
  const length = Array.from(body.trim()).length;
  const fields = useFieldErrors({
    body: length < MIN ? (length === 0 ? "Dán văn bản hoặc chọn tệp PDF." : `Văn bản cần ít nhất ${MIN} ký tự.`) : length > MAX && "Văn bản dài quá 6.000 ký tự, thầy cô cắt bớt.",
    title: !title.trim() && "Ghi tên văn bản.",
    genre: !genre && "Chọn thể loại.",
    grade: !grade && "Chọn lớp.",
    rights: !rights && "Đánh dấu ô này để xác nhận được dùng văn bản.",
  });
  const start = () => setPastedAt((t) => t ?? new Date().toISOString());

  // Rời trang khi đang soạn dở: trình duyệt hỏi lại để không mất chữ đã dán.
  const dirty = length > 0 && !busy;
  useEffect(() => {
    if (!dirty) return;
    const ask = (e: BeforeUnloadEvent) => e.preventDefault();
    window.addEventListener("beforeunload", ask);
    return () => window.removeEventListener("beforeunload", ask);
  }, [dirty]);

  const pick = async (file: File | undefined) => {
    if (!file) return;
    if (body.trim() && !window.confirm("Thay chữ đang có bằng chữ trong tệp?")) return;
    start();
    setReading(true);
    setFileNote(null);
    try {
      const { pdfText } = await import("../pdfText");
      setBody(await pdfText(file));
      setFileNote({ ok: true, text: "Đã lấy chữ từ tệp. Thầy cô đọc lại và sửa chỗ ngắt đoạn nếu cần." });
    } catch (e) {
      setFileNote({ ok: false, text: (e as Error).message });
    } finally {
      setReading(false);
    }
  };

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!fields.check() || !genre) return;
    setBusy(true);
    setErr(null);
    try {
      const out = await api.importPassage(token, { title: title.trim(), genre, grade: Number(grade), author: author.trim() || undefined, source: source.trim() || undefined, body, pasted_at: pastedAt, confirm_rights: rights });
      go(`/giao-vien/van-ban/${out.passage_id}`, { state: { drafted: out.drafted, draftError: out.draft_error } });
    } catch (x) {
      setErr((x as Error).message);
      setBusy(false);
    }
  };

  return (
    <form className="stack form-page" onSubmit={submit} noValidate autoComplete="off">
      <BackLink to="/giao-vien">Lớp của tôi</BackLink>
      <div>
        <h1>Nhập văn bản</h1>
        <p className="muted tip-line">AI soạn nháp 5 câu hỏi, thầy cô duyệt rồi giao.<Tip about="ai xem được bài này">Học sinh chỉ thấy câu thầy cô đã duyệt, và chỉ lớp được giao mới mở được bài.</Tip></p>
      </div>
      <div className="stack">
        <div className="field">
          <label htmlFor="pdf">Lấy chữ từ tệp PDF (không bắt buộc)</label>
          <input id="pdf" type="file" accept="application/pdf,.pdf" disabled={reading} onChange={(e) => { void pick(e.target.files?.[0]); e.target.value = ""; }} />
          <span className={`small ${fileNote && !fileNote.ok ? "bad-text" : "muted"}`} role="status">{reading ? "Đang đọc tệp…" : fileNote?.text ?? "Tệp được đọc ngay trên máy này, không gửi đi đâu."}</span>
        </div>
        <div className="field">
          <label htmlFor="body">Văn bản</label>
          <textarea id="body" className="import-body" value={body} onPaste={start} onChange={(e) => { if (e.target.value.trim()) start(); setBody(e.target.value); }} placeholder="Dán văn bản vào đây. Cách một dòng trống để tách đoạn; thơ thì mỗi câu thơ một dòng." {...fields.aria("body", "dem-chu")} />
          {fields.message("body")}
          <span id="dem-chu" className={`small ${length > MAX ? "bad-text" : "muted"}`}>{length.toLocaleString("vi-VN")}/6.000 ký tự</span>
        </div>
        <div className="field"><label htmlFor="title">Tên văn bản</label><input id="title" type="text" value={title} onChange={(e) => setTitle(e.target.value)} maxLength={200} {...fields.aria("title")} />{fields.message("title")}</div>
        <div className="grid grid-4">
          <div className="field">
            <label htmlFor="genre">Thể loại</label>
            <select id="genre" value={genre} onChange={(e) => setGenre(e.target.value as Genre)} {...fields.aria("genre")}>
              <option value="" disabled>Chọn thể loại</option>
              {GENRES.map((g) => <option key={g} value={g}>{genreName[g]}</option>)}
            </select>
            {fields.message("genre")}
          </div>
          <div className="field">
            <label htmlFor="grade">Lớp</label>
            <select id="grade" value={grade} onChange={(e) => setGrade(e.target.value)} {...fields.aria("grade")}>
              <option value="" disabled>Chọn lớp</option>
              {[6, 7, 8, 9].map((g) => <option key={g} value={g}>Lớp {g}</option>)}
            </select>
            {fields.message("grade")}
          </div>
          <div className="field"><label htmlFor="author">Tác giả</label><input id="author" type="text" value={author} onChange={(e) => setAuthor(e.target.value)} maxLength={300} /></div>
          <div className="field"><label htmlFor="source">Nguồn</label><input id="source" type="text" value={source} onChange={(e) => setSource(e.target.value)} maxLength={300} placeholder="VD: tên báo, tên sách…" /></div>
        </div>
        <label className="check-row">
          <input id="rights" type="checkbox" checked={rights} onChange={(e) => setRights(e.target.checked)} {...fields.aria("rights")} />
          <span>Tôi được dùng văn bản này để dạy trong lớp mình.</span>
        </label>
        {fields.message("rights")}
        {err && <ErrorBox message={err} />}
        <div className="row">
          <button className="btn primary" disabled={busy || reading}>{busy ? "Đang lưu và soạn câu hỏi…" : "Lưu và soạn câu hỏi"}</button>
          {busy && <span className="small muted" role="status">AI soạn có thể mất tới một phút.</span>}
        </div>
      </div>
    </form>
  );
}
