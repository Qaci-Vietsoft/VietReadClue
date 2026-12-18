import { GENRES, SKILLS, genreName, skillName } from "../labels";

/// Bảng kỹ năng (hàng) × thể loại (cột), tô màu theo điểm trung bình.
export function SkillGenreTable({ cells }: { cells: Record<string, { avg: number; n: number }> }) {
  return (
    <div className="table-wrap">
      <table>
        <thead>
          <tr>
            <th>Kỹ năng</th>
            {GENRES.map((g) => <th key={g} style={{ textAlign: "center" }}>{genreName[g]}</th>)}
          </tr>
        </thead>
        <tbody>
          {SKILLS.map((s) => (
            <tr key={s}>
              <th scope="row">{skillName[s]}</th>
              {GENRES.map((g) => <HeatCell key={g} cell={cells[`${s}|${g}`]} />)}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export function HeatCell({ cell }: { cell?: { avg: number; n: number } }) {
  if (!cell) return <td className="cell muted">–</td>;
  const heat = cell.avg >= 0.8 ? 2 : cell.avg >= 0.6 ? 1 : 0;
  return (
    <td className={`cell heat-${heat}`} title={`${cell.n} câu`}>
      {Math.round(cell.avg * 100)}%
    </td>
  );
}
