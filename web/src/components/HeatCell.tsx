/// Ô điểm trung bình tô màu theo mức, dùng ở bảng lớp của giáo viên.
export function HeatCell({ cell }: { cell?: { avg: number; n: number } }) {
  if (!cell) return <td className="cell muted">–</td>;
  const heat = cell.avg >= 0.8 ? 2 : cell.avg >= 0.6 ? 1 : 0;
  return (
    <td className={`cell heat-${heat}`} title={`${cell.n} câu`}>
      {Math.round(cell.avg * 100)}%
    </td>
  );
}
