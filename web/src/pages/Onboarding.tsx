import { Tip } from "../components/Tip";
import { useEffect, useRef, useState } from "react";
import { Link, useNavigate } from "react-router-dom";
import {
  currentLevel, defaultGoal, defaultLevelForGrade, GRADES, MINUTES,
  type DailyMinutes, type Goal, type Grade, type Profile,
} from "../progress";
import { Welcome } from "../components/Welcome";
import { GOAL_NAME } from "../labels";
import { useProgress } from "../store";

const GOAL_HINT: Record<Goal, string> = {
  on_thi_10: "Ưu tiên văn bản và câu hỏi giống đề đọc hiểu vào lớp 10.",
  moi_ngay: "Đọc đều đặn mỗi ngày, bài vừa sức lớp em.",
};

/// Làm quen khi mở app lần đầu: chọn lớp → mục tiêu và số phút mỗi ngày → xếp mức.
/// Bước nào cũng có "Để sau"; không hỏi tên, tuổi hay trường. Hồ sơ chỉ lưu trên máy (qua
/// `useProgress`), không gửi lên máy chủ. Máy đã có mức đọc (bản cũ, hoặc mở lại từ trang tiến
/// độ) thì bỏ bước xếp mức.
export function Onboarding() {
  const { progress, update } = useProgress();
  const navigate = useNavigate();
  const old = progress.profile;
  const total = progress.level === null ? 3 : 2;

  const [step, setStep] = useState(1);
  const [grade, setGrade] = useState<Grade | null>(old?.grade ?? null);
  const [goal, setGoal] = useState<Goal>(old?.goal ?? defaultGoal(null));
  const [minutes, setMinutes] = useState<DailyMinutes>(old?.minutesPerDay ?? 15);
  // Em đã tự chọn ít nhất một mục chưa: chưa thì hồ sơ ghi "skipped".
  const [chose, setChose] = useState(false);
  const heading = useRef<HTMLHeadingElement>(null);

  // Mỗi bước mới đưa con trỏ về tiêu đề để trình đọc màn hình đọc câu hỏi.
  // Lần đầu mở app thì phần giới thiệu đứng trước, nên không nhảy qua nó.
  const isNew = !old && progress.level === null && progress.attempts.length === 0;
  const lastStep = useRef(isNew ? step : 0);
  useEffect(() => {
    if (lastStep.current === step) return;
    lastStep.current = step;
    heading.current?.focus();
  }, [step]);
  const intro = isNew && step === 1;
  const Ask = intro ? "h2" : "h1";

  const finish = (placement: boolean) => {
    const profile: Profile = {
      grade,
      goal,
      minutesPerDay: minutes,
      weeklyDays: old?.weeklyDays ?? 5,
      status: chose || old?.status === "done" ? "done" : "skipped",
      at: new Date().toISOString(),
    };
    update((p) => ({ ...p, profile }));
    navigate(placement ? "/xep-muc?tu=lam-quen" : "/", { replace: true });
  };

  const next = () => (step >= total ? finish(false) : setStep(step + 1));

  const gradeNext = () => {
    setChose(true);
    // Lần đầu chọn lớp thì mục tiêu mặc định theo lớp; mở lại thì giữ mục tiêu em đã chọn.
    if (!old) setGoal(defaultGoal(grade));
    next();
  };

  const card = (
    <div className="label-card stack onboard">
      <div className="row">
        <span className="muted small" aria-live="polite">Bước {step}/{total}</span>
        <span className="spacer" />
        <button type="button" className="btn ghost sm" onClick={() => finish(false)}>Bỏ qua làm quen</button>
      </div>
      <div className="scorebar" aria-hidden><span style={{ width: `${(step / total) * 100}%` }} /></div>

      {step === 1 && (
        <>
          <Ask ref={heading} tabIndex={-1} id="lam-quen-lop">Em đang học lớp mấy?</Ask>
          <p className="muted" style={{ margin: 0 }}>ReadClue chọn bài đọc vừa sức theo lớp của em.</p>
          <fieldset className="picks" aria-labelledby="lam-quen-lop">
            {GRADES.map((g) => (
              <label key={g} className="pick">
                <input type="radio" name="grade" checked={grade === g} onChange={() => setGrade(g)} />
                Lớp {g}
              </label>
            ))}
          </fieldset>
          <Actions onSkip={() => { setGrade(old?.grade ?? null); next(); }}>
            <button type="button" className="btn primary" disabled={grade === null} onClick={gradeNext}>Tiếp</button>
          </Actions>
        </>
      )}

      {step === 2 && (
        <>
          <h1 ref={heading} tabIndex={-1}>Em luyện để làm gì?</h1>
          <fieldset className="picks wide">
            <legend>Mục tiêu</legend>
            {(["on_thi_10", "moi_ngay"] as Goal[]).map((g) => (
              <label key={g} className="pick">
                <input type="radio" name="goal" checked={goal === g} onChange={() => setGoal(g)} />
                <span>{GOAL_NAME[g]}<small>{GOAL_HINT[g]}</small></span>
              </label>
            ))}
          </fieldset>
          <fieldset className="picks">
            <legend>Mỗi ngày em muốn luyện bao lâu?</legend>
            {MINUTES.map((m) => (
              <label key={m} className="pick">
                <input type="radio" name="minutes" checked={minutes === m} onChange={() => setMinutes(m)} />
                {m} phút
              </label>
            ))}
          </fieldset>
          <Actions onBack={() => setStep(1)} onSkip={next}>
            <button type="button" className="btn primary" onClick={() => { setChose(true); next(); }}>
              {step >= total ? "Xong" : "Tiếp"}
            </button>
          </Actions>
        </>
      )}

      {step === 3 && (
        <>
          <h1 ref={heading} tabIndex={-1}>Làm bài xếp mức?</h1>
          <p className="tip-line" style={{ margin: 0 }}>
            8 bài đọc ngắn, mỗi bài một câu. Không tính điểm, câu nào khó thì bỏ qua.
            <Tip about="bài xếp mức">
              ReadClue dựa vào đây để chọn bài vừa sức em. Để sau cũng được: ReadClue sẽ gợi ý bài quanh mức {grade ? `${defaultLevelForGrade(grade)}, mức thường gặp ở lớp ${grade}` : currentLevel(progress)}.
            </Tip>
          </p>
          <Actions onBack={() => setStep(2)} onSkip={() => finish(false)}>
            <button type="button" className="btn primary" onClick={() => { setChose(true); finish(true); }}>Làm bài xếp mức</button>
          </Actions>
        </>
      )}

      <p className="small muted tip-line" style={{ margin: 0 }}>
        ReadClue không hỏi tên, tuổi hay trường.
        <Tip about="lựa chọn của em lưu ở đâu">Lựa chọn của em chỉ lưu trên máy này, đổi lại được ở trang Tiến độ.</Tip>
      </p>
    </div>
  );
  // Khung ngoài giữ nguyên khi sang bước 2 để thẻ câu hỏi không bị dựng lại (mất lựa chọn, mất tiêu điểm).
  return <div className={intro ? "first-visit" : undefined}>{intro && <Welcome />}{card}{intro && <p className="small muted welcome-teacher">Thầy cô muốn tạo lớp và giao bài? <Link to="/giao-vien">Vào trang giáo viên</Link></p>}</div>;
}

function Actions({ onBack, onSkip, children }: { onBack?: () => void; onSkip: () => void; children: React.ReactNode }) {
  return (
    <div className="row">
      {onBack && <button type="button" className="btn ghost" onClick={onBack}>Quay lại</button>}
      <span className="spacer" />
      <button type="button" className="btn" onClick={onSkip}>Để sau</button>
      {children}
    </div>
  );
}
