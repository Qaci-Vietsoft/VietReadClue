import { api } from "./api";
import { memberCard } from "./store";

/** Em ở lớp thử nghiệm vừa tự luyện: báo ẩn danh là có luyện, không kèm bài. Em khác thì không gửi gì. */
export function reportPractice() {
  const card = memberCard.get();
  if (card?.pilot) void api.pilotEvent(card.token).catch(() => undefined);
}
