/**
 * Ba thẻ "ai cần chú ý" đầu bảng điểm giáo viên (T33-2): ô kỹ năng × thể loại yếu nhất của lớp,
 * học sinh chưa nộp bài giao, học sinh tụt điểm; kèm bộ chọn bài giao để lọc bảng điểm.
 * Số liệu tính ở máy chủ (`routes/attention.rs`), ở đây chỉ hiển thị.
 */
import { useState } from "react";
import { ChevronDown, ClipboardX, Target, TrendingDown } from "lucide-react";
import type { AssignmentRef, Attention, TeacherClass } from "../api";
import { Icon } from "./icons";
import { genreName, pct, skillName } from "../labels";

const dueText = (a: AssignmentRef) => (a.due_at ? `hạn ${new Date(a.due_at).toLocaleString("vi-VN", { dateStyle: "short", timeStyle: "short" })}` : "không đặt hạn");

/** Chọn một bài giao để bảng điểm, danh sách bài làm và ba thẻ chỉ tính bài nộp của bài đó. */
export function AssignmentFilter({ assignments, value, onChange }: { assignments: TeacherClass["assignments"]; value: string | null; onChange: (id: string | null) => void }) {
  if (assignments.length === 0) return null;
  return (
    <div className="field assignment-filter">
      <label htmlFor="assignment-filter">Tính theo bài giao</label>
      <select id="assignment-filter" value={value ?? ""} onChange={(e) => onChange(e.target.value || null)}>
        <option value="">Tất cả bài nộp của lớp</option>
        {assignments.map((a) => <option key={a.id} value={a.id}>{a.title}</option>)}
      </select>
    </div>
  );
}

export function AttentionCards({ attention, filtered, onFilter }: { attention: Attention; filtered: boolean; onFilter: (id: string) => void }) {
  return (
    <section className="stack attention" aria-labelledby="attention-title">
      <h2 id="attention-title" style={{ margin: 0 }}>Ai cần chú ý</h2>
      <div className="attention-grid">
        <WeakestCard weakest={attention.weakest} />
        <UnsubmittedCard unsubmitted={attention.unsubmitted} onFilter={onFilter} />
        <DecliningCard declining={attention.declining} filtered={filtered} />
      </div>
    </section>
  );
}

function CardHead({ icon, title }: { icon: typeof Target; title: string }) {
  return <h3 className="attention-head"><span className="attention-icon"><Icon as={icon} /></span>{title}</h3>;
}

function WeakestCard({ weakest }: { weakest: Attention["weakest"] }) {
  const c = weakest.cell;
  return (
    <article className="card attention-card">
      <CardHead icon={Target} title="Kỹ năng yếu nhất của lớp" />
      {c ? (
        <>
          <p className="attention-big">{skillName[c.skill]} · {genreName[c.genre]}</p>
          <p className="row" style={{ margin: 0, gap: "0.5rem" }}>
            <span className={`chip ${c.avg >= 0.8 ? "good" : c.avg >= 0.6 ? "warn" : "bad"}`}>{pct(c.avg)}</span>
            <span className="small muted">{c.n} câu · {c.students} học sinh</span>
          </p>
        </>
      ) : (
        <p className="attention-big muted">Chưa đủ bài để nhận xét</p>
      )}
      <p className="small muted attention-note">Chỉ xét ô có ít nhất {weakest.min_questions} câu của {weakest.min_students} học sinh.</p>
    </article>
  );
}

function UnsubmittedCard({ unsubmitted, onFilter }: { unsubmitted: Attention["unsubmitted"]; onFilter: (id: string) => void }) {
  const [open, setOpen] = useState<string | null>(null);
  if (!unsubmitted) {
    return (
      <article className="card attention-card">
        <CardHead icon={ClipboardX} title="Chưa nộp bài" />
        <p className="muted" style={{ margin: 0 }}>Lớp chưa giao bài nào.</p>
      </article>
    );
  }
  const a = unsubmitted.assignment;
  return (
    <article className="card attention-card">
      <CardHead icon={ClipboardX} title="Chưa nộp bài" />
      <p className="small" style={{ margin: 0 }}>
        <b>{a.title}</b> <span className="muted">· {dueText(a)}</span> {a.overdue && <span className="chip bad">Quá hạn</span>}
      </p>
      {unsubmitted.students.length === 0 ? (
        <p className="muted" style={{ margin: 0 }}>Cả lớp đã nộp.</p>
      ) : (
        <ul className="attention-list">
          {unsubmitted.students.map((s) => (
            <li key={s.id}>
              <button
                type="button"
                className="attention-name"
                aria-expanded={open === s.id}
                aria-controls={`missing-${s.id}`}
                onClick={() => setOpen(open === s.id ? null : s.id)}
              >
                <span>{s.nickname}</span>
                <span className="small muted">{s.missing.length} bài chưa nộp</span>
                <Icon as={ChevronDown} className="attention-chevron" />
              </button>
              {open === s.id && (
                <ul id={`missing-${s.id}`} className="attention-missing">
                  {s.missing.map((m) => (
                    <li key={m.id}>
                      <button type="button" className="link-button" onClick={() => onFilter(m.id)} title="Lọc bảng điểm theo bài này">{m.title}</button>
                      <span className="small muted"> · {dueText(m)}</span> {m.overdue && <span className="chip bad">Quá hạn</span>}
                    </li>
                  ))}
                </ul>
              )}
            </li>
          ))}
        </ul>
      )}
    </article>
  );
}

function DecliningCard({ declining, filtered }: { declining: Attention["declining"]; filtered: boolean }) {
  return (
    <article className="card attention-card">
      <CardHead icon={TrendingDown} title="Tụt điểm" />
      {declining.students.length > 0 ? (
        <ul className="attention-list">
          {declining.students.map((s) => (
            <li key={s.id} className="attention-row">
              <span className="attention-row-name">{s.nickname}</span>
              <span className="small muted">{pct(s.before)} → {pct(s.recent)}</span>
              <span className="chip bad">−{Math.round(s.drop * 100)} điểm</span>
            </li>
          ))}
        </ul>
      ) : (
        <p className="muted" style={{ margin: 0 }}>
          {filtered ? "Đang xem một bài giao nên chưa so được. Chọn “Tất cả bài nộp của lớp” để xem." : `Không em nào tụt từ ${Math.round(declining.min_drop * 100)} điểm trở lên.`}
        </p>
      )}
      <p className="small muted attention-note">
        So điểm lần đầu của 2 bài giao gần nhất với các bài trước; chỉ xét em đã làm ít nhất {declining.min_assignments} bài giao.
      </p>
    </article>
  );
}
