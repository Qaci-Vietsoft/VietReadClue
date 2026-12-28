/**
 * Trình duyệt nằm trong ứng dụng khác (Zalo, Facebook, Messenger, Instagram, TikTok). Google chặn
 * đăng nhập ở đó (`disallowed_useragent`), nên trang phải hướng dẫn mở bằng trình duyệt thật.
 */
const APPS: [RegExp, string][] = [
  [/\bZalo/i, "Zalo"],
  [/Messenger|MessengerForiOS|Orca-Android/i, "Messenger"],
  [/FBAN|FBAV|FB_IAB/i, "Facebook"],
  [/Instagram/i, "Instagram"],
  [/musical_ly|TikTok|BytedanceWebview/i, "TikTok"],
];

export function inAppName(ua: string = navigator.userAgent): string | null {
  return APPS.find(([re]) => re.test(ua))?.[1] ?? null;
}

/** Trình duyệt nên mở trên máy này. */
export const realBrowser = (ua: string = navigator.userAgent) => (/iPhone|iPad|iPod/.test(ua) ? "Safari" : "Chrome");
