import type { Sound } from "../companion";
import { useVoice } from "../voices";
import { Icon, Volume2, VolumeX } from "./icons";

/** Nút tiếng trong bong bóng của cô. Đang tắt, hoặc trình duyệt đang chờ em bấm, thì viết hẳn ra chữ để em biết vì sao im. */
export function SoundButton({ sound: { on, waiting, toggle } }: { sound: Sound }) {
  const { who } = useVoice();
  const held = on && waiting;
  const text = held ? `Nghe ${who["cô"]} nói` : on ? null : "Bật tiếng";
  // Lúc chờ, chính cú bấm này đã cho phép phát tiếng (`useSpeech`), nên không đổi bật/tắt.
  return (
    <button type="button" className={`co-loud${text ? " named" : ""}`} aria-label={text ? undefined : `Tắt tiếng ${who["cô"]}`} onClick={held ? undefined : toggle}>
      <Icon as={on ? Volume2 : VolumeX} size={18} />{text}
    </button>
  );
}
