import { Tip } from "../Tip";
import { useState } from "react";
import { api, type PilotBaseline as Baseline, type TeacherClass } from "../../api";
import { day } from "../../labels";
import { ErrorBox } from "../common";

const FIELDS: [keyof Baseline, string][] = [
  ["prep_min", "Phút soạn và giao một bài"],
  ["grading_min", "Phút chấm và trả bài cả lớp"],
  ["class_size", "Sĩ số lớp"],
  ["essay_questions", "Số câu tự luận mỗi bài"],
];

/** Lớp thử nghiệm: thầy cô ghi thời gian mình vẫn mất trước khi dùng ReadClue, để so sau hai tuần. */
export function PilotBaseline({ token, pilot, onSaved }: { token: string; pilot: NonNullable<TeacherClass["pilot"]>; onSaved: () => void }) {
  const [v, setV] = useState<Record<keyof Baseline, string>>({
    prep_min: String(pilot.moc.prep_min ?? ""),
    grading_min: String(pilot.moc.grading_min ?? ""),
    class_size: String(pilot.moc.class_size ?? ""),
    essay_questions: String(pilot.moc.essay_questions ?? ""),
  });
  const [err, setErr] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);
  const missing = pilot.moc.prep_min === null || pilot.moc.grading_min === null;
  return (
    <details className="card settings" open={missing}>
      <summary>Lớp thử nghiệm từ {day(pilot.day1)}{missing && ": thầy cô ghi giúp thời gian đang mất"}</summary>
      <form
        className="stack pilot-form"
        onSubmit={async (e) => {
          e.preventDefault();
          setErr(null);
          try {
            await api.pilotBaseline(token, { prep_min: Number(v.prep_min), grading_min: Number(v.grading_min), class_size: Number(v.class_size), essay_questions: Number(v.essay_questions) });
            setSaved(true);
            onSaved();
          } catch (x) {
            setErr((x as Error).message);
          }
        }}
      >
        <p className="muted tip-line">Ghi theo bài đọc hiểu gần nhất, trước khi dùng ReadClue.<Tip about="số liệu này dùng làm gì">Sau hai tuần, ReadClue so số này với thời gian thầy cô làm trên ứng dụng.</Tip></p>
        <div className="grid grid-4">
          {FIELDS.map(([k, label]) => (
            <div className="field" key={k}>
              <label htmlFor={`moc-${k}`}>{label}</label>
              <input id={`moc-${k}`} type="number" inputMode="numeric" min={0} max={10000} value={v[k]} onChange={(e) => { setV({ ...v, [k]: e.target.value }); setSaved(false); }} required />
            </div>
          ))}
        </div>
        {err && <ErrorBox message={err} />}
        <div className="row"><button className="btn">Lưu</button>{saved && <span className="small" role="status">Đã lưu.</span>}</div>
      </form>
    </details>
  );
}
