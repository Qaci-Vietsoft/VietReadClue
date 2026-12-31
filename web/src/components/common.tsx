import { useCallback, useEffect, useState } from "react";
import { scoreTone } from "../labels";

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

export function ScoreChip({ score }: { score: number }) {
  return <span className={`chip ${scoreTone(score)}`}>{Math.round(score * 100)}%</span>;
}
