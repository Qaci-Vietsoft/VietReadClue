import { api } from "../../api";
import { pct } from "../../labels";
import { useAsync } from "../common";

const share = (edited: number, checked: number) => (checked ? `${edited}/${checked} ý (${pct(edited / checked)})` : "chưa kiểm ý nào");

/** Máy chấm khớp với thầy cô đến đâu: số ý thầy cô phải sửa trong các ý đã kiểm, và câu bị sửa nhiều nhất. */
export function AgreementCard({ token, classId, refresh }: { token: string; classId: string; refresh: unknown }) {
  const { data } = useAsync(() => api.agreement(token, classId), [token, classId, refresh]);
  if (!data || data.total === 0) return null;
  const often = data.questions.filter((q) => q.edited > 0).slice(0, 3);
  return (
    <section className="card stack" aria-labelledby="do-khop">
      <h2 id="do-khop">Máy chấm có khớp với thầy cô không?</h2>
      {data.checked === 0 ? (
        <p className="muted">Mở một bài làm, kiểm từng ý rồi bấm “Đã kiểm”. Phần này sẽ cho biết thầy cô phải sửa bao nhiêu.</p>
      ) : (
        <>
          <p>
            Thầy cô đã kiểm <b>{data.checked}/{data.total}</b> ý.
            {data.rule.checked > 0 && <> Phần chấm theo từ khoá phải sửa <b>{share(data.rule.edited, data.rule.checked)}</b>.</>}
            {data.model.checked > 0 && <> Phần AI chấm phải sửa <b>{share(data.model.edited, data.model.checked)}</b>.</>}
          </p>
          {often.length > 0 && (
            <div>
              <h3>Câu phải sửa nhiều nhất</h3>
              <ul className="assign-list">
                {often.map((q) => (
                  <li key={`${q.question_id}${q.cach_cham}`}>
                    <span className="assign-main"><b>{q.prompt}</b><span className="small muted">{q.title}</span></span>
                    <span className="small">Sửa {share(q.edited, q.checked)}</span>
                  </li>
                ))}
              </ul>
            </div>
          )}
        </>
      )}
    </section>
  );
}
