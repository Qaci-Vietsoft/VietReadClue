import { momentOf, useCompanion } from "../companion";
import { useVoice } from "../voices";
import { Teacher } from "./Teacher";

/** Thầy cô đứng cạnh điểm: điểm cao thì reo lên, chưa cao thì mời em xem lại, không bao giờ chê. */
export function ScoreTeacher({ score }: { score: number }) {
  const { on, speaking } = useCompanion();
  const { voice } = useVoice();
  if (!on) return null;
  return <span className={`mark-teacher${speaking ? " talking" : ""}`}><Teacher gender={voice.gioi} pose={momentOf(score) === "kq-thap" ? "hoi" : "khen"} /></span>;
}
