import { scoreTone } from "../labels";

/// Ô điểm trung bình tô màu theo mức, dùng ở bảng lớp của giáo viên.
export function HeatCell({ cell }: { cell?: { avg: number; n: number } }) {
  if (!cell) return <td className="cell muted">–</td>;
  return (
    <td className={`cell heat-${scoreTone(cell.avg)}`} title={`${cell.n} câu`}>
      {Math.round(cell.avg * 100)}%
    </td>
  );
}
