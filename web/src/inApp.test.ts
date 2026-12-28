import { describe, expect, it } from "vitest";
import { inAppName, realBrowser } from "./inApp";

const IOS = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko)";
const ANDROID = "Mozilla/5.0 (Linux; Android 14; SM-A155F; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/130.0 Mobile Safari/537.36";

describe("trình duyệt trong ứng dụng khác", () => {
  it.each([
    [`${ANDROID} Zalo android/24.11.01 ZaloTheme/light`, "Zalo", "Chrome"],
    [`${IOS} Mobile/15E148 Zalo iOS/600`, "Zalo", "Safari"],
    [`${IOS} Mobile/15E148 [FBAN/FBIOS;FBAV/480.0]`, "Facebook", "Safari"],
    [`${ANDROID} [FB_IAB/Orca-Android;FBAV/480.0;]`, "Messenger", "Chrome"],
  ])("%s", (ua, app, browser) => expect([inAppName(ua), realBrowser(ua)]).toEqual([app, browser]));

  it("trình duyệt thường thì không hiện hướng dẫn", () => {
    expect(inAppName(`${IOS} Version/18.0 Mobile/15E148 Safari/604.1`)).toBeNull();
    expect(inAppName("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/130.0 Safari/537.36")).toBeNull();
  });
});
