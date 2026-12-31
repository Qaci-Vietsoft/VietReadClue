import { CHOOSE_VOICE, REGION, voiceOf, WHO, useVoice, type Gender, type Region, type Voice } from "../voices";

/** Chọn người dạy (cô Mây, thầy Phong) và giọng vùng miền. Đổi xong thì `onPick` cho nghe thử ngay. */
export function VoicePicker({ onPick }: { onPick?: (v: Voice) => void }) {
  const { voice, setVoice } = useVoice();
  if (!CHOOSE_VOICE) return null;
  const pick = (vung: Region, gioi: Gender) => {
    const v = voiceOf(vung, gioi);
    if (v.id === voice.id) return;
    setVoice(v);
    onPick?.(v);
  };
  return (
    <div className="voice-pick">
      <fieldset>
        <legend>Người dạy</legend>
        {(["nu", "nam"] as const).map((g) => (
          <label key={g}><input type="radio" name="nguoi-day" checked={voice.gioi === g} onChange={() => pick(voice.vung, g)} /><span>{WHO[g].Ten}</span></label>
        ))}
      </fieldset>
      <fieldset>
        <legend>Giọng</legend>
        {(Object.keys(REGION) as Region[]).map((r) => (
          <label key={r}><input type="radio" name="vung-mien" checked={voice.vung === r} onChange={() => pick(r, voice.gioi)} /><span>{REGION[r]}</span></label>
        ))}
      </fieldset>
    </div>
  );
}
