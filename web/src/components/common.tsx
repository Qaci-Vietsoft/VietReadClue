import { useCallback, useEffect, useState } from "react";
import { genreName, skillName } from "../labels";
import type { Genre, Skill } from "../api";

export function useAsync<T>(fn: () => Promise<T>, deps: unknown[]) {
  const [data, setData] = useState<T | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const run = useCallback(fn, deps);
  const reload = useCallback(() => {
    setLoading(true);
    setError(null);
    run()
      .then(setData)
      .catch((e: Error) => setError(e.message))
      .finally(() => setLoading(false));
  }, [run]);
  useEffect(reload, [reload]);
  return { data, error, loading, reload, setData };
}

export function Loading({ label = "Đang tải…" }: { label?: string }) {
  return <p className="muted" role="status">{label}</p>;
}

export function ErrorBox({ message, onRetry }: { message: string; onRetry?: () => void }) {
  return (
    <div className="error row" role="alert">
      <span>{message}</span>
      {onRetry && <button className="btn sm" onClick={onRetry}>Thử lại</button>}
    </div>
  );
}

export const GenreChip = ({ genre }: { genre: Genre }) => <span className="chip">{genreName[genre]}</span>;
export const SkillChip = ({ skill }: { skill: Skill }) => <span className="chip">{skillName[skill]}</span>;
export const LevelChip = ({ level }: { level: number }) => <span className="chip level">Mức {level}</span>;

export function ScoreChip({ score }: { score: number }) {
  const cls = score >= 0.9 ? "good" : score >= 0.6 ? "warn" : "bad";
  return <span className={`chip ${cls}`}>{Math.round(score * 100)}%</span>;
}
