import { Tip } from "../Tip";
import { useState, type ReactNode } from "react";
import { Link } from "react-router-dom";
import { api, type ClassConsent, type ClassMember, type FormKind, type ReportChannel, type TeacherClass } from "../../api";
import { day } from "../../labels";
import { ErrorBox } from "../common";
import { useFieldErrors } from "../forms";
import { ClassInvite } from "./ClassInvite";

export const CHANNEL_NAME: Record<ReportChannel, string> = { zalo: "Zalo", email: "Email", giay: "Bản giấy", khong: "Không nhận báo cáo" };
const FORM_NAME: Record<FormKind, string> = { giay: "Phiếu giấy", bieu_mau: "Biểu mẫu trực tuyến" };

/** Thẻ "Học sinh": mời vào lớp, phiếu đồng ý của phụ huynh, báo cáo phụ huynh và xoá học sinh. */
export function Members({ token, cls: c, onChanged }: { token: string; cls: TeacherClass; onChanged: () => void }) {
  const [msg, setMsg] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [open, setOpen] = useState<string | null>(null);
  const consent = c.dong_y?.bat_buoc ? c.dong_y : null;

  const run = async (key: string, work: () => Promise<string>) => {
    setErr(null);
    setMsg(null);
    setBusy(key);
    try {
      setMsg(await work());
      setOpen(null);
      onChanged();
    } catch (e) {
      setErr((e as Error).message);
    } finally {
      setBusy(null);
    }
  };

  const remove = (m: Pick<ClassMember, "id" | "nickname" | "submission_count">, withdraw: boolean) => {
    const lost = m.submission_count > 0 ? `${m.submission_count} bài làm của em sẽ bị xoá vĩnh viễn khỏi máy chủ và bảng điểm.` : "Em chưa nộp bài nào.";
    const ask = withdraw ? `Rút đồng ý và xoá dữ liệu của “${m.nickname}”?` : `Xoá “${m.nickname}” khỏi lớp ${c.name}?`;
    if (!window.confirm(`${ask}\n\n${lost} Không hoàn tác được.`)) return;
    void run(m.id, async () => {
      const out = await api.deleteMember(token, c.id, m.id, withdraw);
      return `Đã xoá “${out.nickname}” cùng ${out.deleted_submissions} bài làm.`;
    });
  };

  return (
    <>
      <ClassInvite token={token} classId={c.id} code={c.code} onChanged={onChanged} />
      {consent && consent.yeu_cau_xoa.length > 0 && (
        <DeletionRequests
          requests={consent.yeu_cau_xoa}
          busy={busy !== null}
          onDelete={(id) => { const m = c.members.find((x) => x.id === id); if (m) remove(m, true); }}
          onDismiss={(r) => {
            if (!window.confirm(`Bỏ yêu cầu xoá dữ liệu của “${r.nickname}”? Chỉ bỏ khi thầy cô đã hỏi phụ huynh và biết đây không phải yêu cầu của gia đình.`)) return;
            void run(r.id, async () => { await api.dismissDeletion(token, c.id, r.id); return "Đã bỏ yêu cầu."; });
          }}
        />
      )}
      <section className="card stack" aria-labelledby="ds-hoc-sinh">
        <div>
          <h2 id="ds-hoc-sinh">Học sinh</h2>
          {consent && <ConsentSummary consent={consent} />}
        </div>
        {msg && <div className="notice small" role="status">{msg}</div>}
        {err && <ErrorBox message={err} />}
        {c.members.length === 0 ? <p className="muted">Chưa có học sinh nào vào lớp.</p> : (
          <ul className="assign-list">
            {c.members.map((m) => (
              <li key={m.id}>
                <span className="assign-main">
                  <b>{m.nickname}</b>
                  <span className="small muted">Vào lớp {day(m.joined_at)} · {m.submission_count > 0 ? `${m.submission_count} bài đã nộp` : "chưa nộp bài"}</span>
                  {consent && <ConsentLine m={m} />}
                </span>
                <span className="row member-actions">
                  {consent?.chinh_sach && (
                    <button type="button" className={`btn sm${m.confirmed_at ? " ghost" : ""}`} aria-expanded={open === m.id} aria-label={`${m.confirmed_at ? "Phiếu" : "Xác nhận phiếu"} của ${m.nickname}`} onClick={() => setOpen(open === m.id ? null : m.id)}>
                      {m.confirmed_at ? "Phiếu" : "Xác nhận phiếu"}
                    </button>
                  )}
                  <Link className="btn sm" to={`/giao-vien/bao-cao/${c.id}/${m.id}`} aria-label={`Báo cáo cho phụ huynh của ${m.nickname}`}>Báo cáo</Link>
                  {!consent?.chinh_sach && <RemoveButton m={m} busy={busy} onRemove={remove} />}
                </span>
                {open === m.id && (
                  <ConsentForm m={m} busy={busy === m.id} onSave={(body) => void run(m.id, async () => { await api.confirmConsent(token, c.id, m.id, body); return `Đã ghi phiếu của “${m.nickname}”.`; })}>
                    <RemoveButton m={m} busy={busy} onRemove={remove} />
                  </ConsentForm>
                )}
              </li>
            ))}
          </ul>
        )}
      </section>
    </>
  );
}

function ConsentSummary({ consent }: { consent: ClassConsent }) {
  if (!consent.chinh_sach) {
    return <p className="notice warn small">Chính sách quyền riêng tư chưa được duyệt nên chưa xác nhận phiếu được. Bài của lớp vẫn được chấm, nhưng chưa lưu vào bảng điểm.</p>;
  }
  return (
    <p className="small muted tip-line">
      <span><b>{consent.da_xac_nhan}/{consent.tong}</b> em đã có phiếu đồng ý của phụ huynh. Chưa có phiếu thì bài không được lưu.{" "}
      <a href="/phieu-dong-y.html" target="_blank" rel="noopener">Mẫu phiếu để in</a></span>
      <Tip about="phiếu đồng ý">Em chưa có phiếu thì bài vẫn được chấm nhưng không lưu vào bảng điểm. Quá 7 ngày chưa có phiếu, em phải vào lớp lại.</Tip>
    </p>
  );
}

function ConsentLine({ m }: { m: ClassMember }) {
  if (m.confirmed_at) {
    return <span className="small muted">Đã có phiếu {day(m.confirmed_at)}{m.report_channel && `, báo cáo: ${m.report_channel === "khong" ? "không nhận" : m.report_channel === "giay" ? "bản giấy" : CHANNEL_NAME[m.report_channel]}`}</span>;
  }
  return <span className="small consent-wait">Đang chờ phiếu{m.consent_due_at && `, hạn ${day(m.consent_due_at)}`}</span>;
}

function RemoveButton({ m, busy, onRemove }: { m: ClassMember; busy: string | null; onRemove: (m: ClassMember, withdraw: boolean) => void }) {
  const withdraw = !!m.confirmed_at;
  const name = withdraw ? "Rút đồng ý và xoá" : "Xoá";
  return (
    <button type="button" className="btn sm ghost danger" onClick={() => onRemove(m, withdraw)} disabled={busy !== null} aria-label={withdraw ? `${name} ${m.nickname} khỏi lớp` : `Xoá khỏi lớp: ${m.nickname}`}>
      {busy === m.id ? "Đang lưu…" : withdraw ? name : "Xoá khỏi lớp"}
    </button>
  );
}

function ConsentForm({ m, busy, onSave, children }: { m: ClassMember; busy: boolean; children: ReactNode; onSave: (b: { form_kind: FormKind; report_channel: ReportChannel }) => void }) {
  const [form, setForm] = useState<FormKind>(m.form_kind ?? "giay");
  const [channel, setChannel] = useState<ReportChannel | "">(m.report_channel ?? "");
  const channelId = `k-${m.id}`;
  const { check, aria, message } = useFieldErrors({ [channelId]: !channel && "Chọn cách gia đình ghi trong phiếu." });
  return (
    <form className="consent-form" noValidate onSubmit={(e) => { e.preventDefault(); if (check() && channel) onSave({ form_kind: form, report_channel: channel }); }}>
      <div className="field">
        <label htmlFor={`f-${m.id}`}>Phiếu nhận bằng</label>
        <select id={`f-${m.id}`} value={form} onChange={(e) => setForm(e.target.value as FormKind)}>
          {(Object.keys(FORM_NAME) as FormKind[]).map((k) => <option key={k} value={k}>{FORM_NAME[k]}</option>)}
        </select>
      </div>
      <div className="field">
        <label htmlFor={channelId}>Gia đình nhận báo cáo qua</label>
        <select id={channelId} value={channel} onChange={(e) => setChannel(e.target.value as ReportChannel)} required {...aria(channelId)}>
          <option value="" disabled>Chọn theo phiếu</option>
          {(Object.keys(CHANNEL_NAME) as ReportChannel[]).map((k) => <option key={k} value={k}>{CHANNEL_NAME[k]}</option>)}
        </select>
        {message(channelId)}
      </div>
      <button className="btn primary" disabled={busy}>{busy ? "Đang lưu…" : "Tôi đã có phiếu này"}</button>
      <div className="consent-more">{children}</div>
    </form>
  );
}

function DeletionRequests({ requests, busy, onDelete, onDismiss }: {
  requests: ClassConsent["yeu_cau_xoa"];
  busy: boolean;
  onDelete: (memberId: string) => void;
  onDismiss: (r: ClassConsent["yeu_cau_xoa"][number]) => void;
}) {
  return (
    <section className="card stack" aria-labelledby="yeu-cau-xoa">
      <div>
        <div className="tip-line"><h2 id="yeu-cau-xoa">Yêu cầu xoá dữ liệu</h2><Tip about="yêu cầu xoá">Yêu cầu gửi từ trang chính sách. Ai có mã lớp cũng gửi được nên cần hỏi lại trước.</Tip></div>
        <p className="small muted">Thầy cô hỏi lại phụ huynh trước khi xoá.</p>
      </div>
      <ul className="assign-list">
        {requests.map((r) => (
          <li key={r.id}>
            <span className="assign-main"><b>{r.nickname}</b><span className="small muted">Gửi ngày {day(r.created_at)}</span></span>
            <span className="row member-actions">
              {r.member_id && <button type="button" className="btn sm danger" disabled={busy} onClick={() => onDelete(r.member_id!)}>Đã hỏi phụ huynh, xoá</button>}
              <button type="button" className="btn sm ghost" disabled={busy} onClick={() => onDismiss(r)}>Bỏ yêu cầu</button>
            </span>
          </li>
        ))}
      </ul>
    </section>
  );
}
