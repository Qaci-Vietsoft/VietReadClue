import { useEffect, useState, type ReactNode } from "react";
import { Link } from "react-router-dom";
import { api, type PassageSummary } from "../api";
import { genreName, skillName } from "../labels";
import { applyEstimate, dayKey, MISSION_TEXT as T, missionFor, missionStatus, reasonText, REVIEW_MIN, todayMission, totalMinutes } from "../mission";
import { useProgress } from "../store";
import { ErrorBox, GenreTile } from "./common";
import { Circle, CircleCheck, Icon } from "./icons";

/// Thẻ "Nhiệm vụ hôm nay" ở đầu trang chủ: bài mới + lý do + phút, câu ôn đến hạn, trạng thái xong.
/// Nhiệm vụ chọn một lần mỗi ngày và lưu trên máy; trạng thái xong suy ra từ bài đã làm và nhật ký ôn.
export function MissionCard({ passages, error, onRetry }: { passages: PassageSummary[] | null; error: string | null; onRetry: () => void }) {
  const { progress, update } = useProgress();
  const today = dayKey(new Date());
  const [estimateFailed, setEstimateFailed] = useState<string | null>(null);

  // Chọn nhiệm vụ (một lần mỗi ngày) khi danh sách bài về.
  const needPick = !!passages && todayMission(progress, passages).progress !== null;
  useEffect(() => {
    if (passages && needPick) update((p) => todayMission(p, passages).progress ?? p);
  }, [passages, needPick, update]);

  // Ước lượng phút cần chi tiết bài mới (số âm tiết, loại câu); chỉ gọi khi hôm nay chưa ước lượng.
  const mission = missionFor(progress, today);
  const pendingId = mission?.passageId && !mission.minutes ? mission.passageId : null;
  useEffect(() => {
    if (!pendingId) return;
    let live = true;
    api
      .passage(pendingId)
      .then((d) => live && update((p) => applyEstimate(p, d)))
      .catch(() => live && setEstimateFailed(pendingId));
    return () => {
      live = false;
    };
  }, [pendingId, update]);

  if (error && !passages) {
    return (
      <Shell>
        <ErrorBox message={error} onRetry={onRetry} />
      </Shell>
    );
  }
  if (passages && !passages.length) {
    return (
      <Shell>
        <p className="muted" style={{ margin: 0 }}>{T.emptyKho}</p>
      </Shell>
    );
  }
  if (!passages || !mission || needPick) {
    return (
      <Shell>
        <p className="muted" role="status" style={{ margin: 0 }}>{T.loading}</p>
      </Shell>
    );
  }

  const status = missionStatus(progress, mission);
  const summary = passages.find((x) => x.id === mission.passageId) ?? null;
  const m = mission.minutes;
  const minutesLabel = m ? T.about(totalMinutes(m)) : estimateFailed === pendingId ? T.noEstimate : T.estimating;

  return (
    <Shell aside={<span className="chip" aria-live="polite">{minutesLabel}</span>}>
      <ul className="mission-list">
        {summary && (
          <li className={status.newDone ? "mission-item main done" : "mission-item main"}>
            {status.newDone ? <Check done /> : <GenreTile genre={summary.genre} />}
            <div className="mission-body">
              <span className="muted small">{status.redo ? T.redo : T.newPassage}</span>
              <b className="mission-title">{summary.title}</b>
              <span className="small">{reasonText(mission.reason)}</span>
              <span className="muted small">
                {genreName[summary.genre]} · mức {summary.level}
                {m && ` · khoảng ${m.read + m.questions} phút`}
              </span>
            </div>
            {status.newDone ? (
              <span className="chip good">{T.done}</span>
            ) : (
              <Link className="btn primary big" to={`/luyen/${summary.id}`} aria-label={`${T.start} bài ${summary.title}`}>{T.start}</Link>
            )}
          </li>
        )}
        {m &&
          status.reviews.map(({ questionId, item, done }) => (
            <li key={questionId} className={done ? "mission-item done" : "mission-item"}>
              <Check done={done} />
              <div className="mission-body">
                <span className="muted small">{T.review}</span>
                <b>{item?.title ?? "Câu đã ôn"}</b>
                {item && <span className="muted small">{skillName[item.skill]} · khoảng {REVIEW_MIN} phút</span>}
              </div>
              {done ? (
                <span className="chip good">{T.done}</span>
              ) : (
                <Link className="btn sm" to={`/on-tap?cau=${encodeURIComponent(questionId)}`} aria-label={`${T.reviewThis}: ${item?.title ?? ""}`}>{T.reviewThis}</Link>
              )}
            </li>
          ))}
      </ul>
      {m && status.reviews.length === 0 && <p className="muted small" style={{ margin: 0 }}>{T.noReview}</p>}
      {status.allDone && (
        <div className="notice invite" role="status">
          <span style={{ flex: 1, minWidth: "12rem" }}>
            <b>{T.allDone}</b> {T.more}
          </span>
          <Link className="btn sm" to="/thu-vien">{T.moreLink}</Link>
        </div>
      )}
    </Shell>
  );
}

function Shell({ children, aside }: { children: ReactNode; aside?: ReactNode }) {
  return (
    <section className="card stack mission" aria-labelledby="nhiem-vu">
      <div className="row" style={{ justifyContent: "space-between" }}>
        <h2 id="nhiem-vu" style={{ margin: 0 }}>{T.title}</h2>
        {aside}
      </div>
      {children}
    </section>
  );
}

/// Vòng tròn trang trí; trạng thái đọc được nằm ở chữ "Đã xong" hoặc nút bắt đầu bên phải.
const Check = ({ done }: { done: boolean }) => (
  <span className="mission-check">
    <Icon as={done ? CircleCheck : Circle} size={20} />
  </span>
);
