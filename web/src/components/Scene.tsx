import type { Genre } from "../api";
import { BY_CONTENT } from "./scenes";

/**
 * Tranh nhỏ cho từng bài, tự vẽ cùng nét phẳng với cô Mây. Bài trong kho có tranh theo nội dung (scenes.tsx); bài khác
 * dùng tranh chung của thể loại. `wide` cho dải tranh thấp và rộng: thấy cả hình, nền kéo ra hai bên. Tranh chỉ để trang trí nên trình đọc màn hình bỏ qua. Phần chính nằm giữa khung (x 60–180)
 * để thẻ hẹp cắt hai bên vẫn còn đủ hình.
 */
export function Scene({ slug, genre, wide = false }: { slug?: string; genre: Genre; wide?: boolean }) {
  return (
    <svg className="scene" viewBox="0 0 240 150" preserveAspectRatio={`xMidYMid ${wide ? "meet" : "slice"}`} aria-hidden="true" focusable="false">
      {(slug && (BY_SLUG[slug] ?? BY_CONTENT[slug])) || BY_GENRE[genre]}
    </svg>
  );
}

const line = { fill: "none", strokeLinecap: "round", strokeLinejoin: "round" } as const;
/** Chiếc lá dài 40, gốc ở (0,0), ngọn hướng sang phải. */
const Leaf = ({ x, y, r, c, s = 1 }: { x: number; y: number; r: number; c: string; s?: number }) => (
  <g transform={`translate(${x} ${y}) rotate(${r}) scale(${s})`}>
    <path d="M0 0C8-15 29-15 40 0 29 15 8 15 0 0Z" fill={c} />
    <path d="M3 0h29" stroke="#ffffff" strokeOpacity=".55" strokeWidth="2" {...line} />
  </g>
);

const BY_GENRE: Record<Genre, JSX.Element> = {
  // Trăng và sen trên mặt đầm.
  tho: (
    <>
      <path fill="#ffd3e3" d="M-400 0h1040v150H-400z" />
      <circle cx="146" cy="46" r="27" fill="#fff6dc" />
      <path fill="#f3a3c2" d="M-400 98H640v52H-400z" />
      <path d="M124 110h44M132 120h28M22 116h26M196 128h28M-60 128h34M-130 112h40M262 112h36M330 130h40" stroke="#ffe3ee" strokeWidth="4" {...line} />
      <path d="M104 126C102 108 100 98 98 86" stroke="#3f8f74" strokeWidth="5" {...line} />
      <g transform="translate(98 84)">
        <path d="M0 2C-34 0-38-18-36-28-20-26-6-16 0 2ZM0 2C34 0 38-18 36-28 20-26 6-16 0 2Z" fill="#e2588f" />
        <path d="M0 2C-24-10-24-32-16-42-4-34 2-18 0 2ZM0 2C24-10 24-32 16-42 4-34-2-18 0 2Z" fill="#f47fac" />
        <path d="M0 2C-14-14-12-38 0-50 12-38 14-14 0 2Z" fill="#ffb3cf" />
      </g>
      <ellipse cx="72" cy="128" rx="36" ry="9" fill="#3f8f74" />
      <ellipse cx="146" cy="136" rx="30" ry="8" fill="#54ab8c" />
      <path d="M72 128 96 123M146 136l-20-4" stroke="#2f755d" strokeWidth="2.5" {...line} />
    </>
  ),
  // Mái nhà bên sông.
  truyen: (
    <>
      <path fill="#cbe5ff" d="M0 0h240v150H0z" />
      <circle cx="176" cy="36" r="17" fill="#ffd978" />
      <path d="M0 96C40 62 78 66 112 88 150 60 200 62 240 90v60H0Z" fill="#7fc0a0" />
      <path d="M0 118c60-12 160-12 240 0v32H0Z" fill="#3b93dd" />
      <path d="M44 132h38M112 138h46M176 130h30" stroke="#a9d6ff" strokeWidth="4" {...line} />
      <path d="M86 78h66v36H86z" fill="#fff3df" />
      <path d="M74 82 98 54h42l24 28Z" fill="#d9603f" />
      <path d="M111 90h17v24h-17z" fill="#8a4b33" />
      <path d="M93 90h11v11H93zM135 90h11v11h-11z" fill="#6db4ee" />
      <path d="M66 114C68 90 64 72 58 58" stroke="#8a5a3c" strokeWidth="5" {...line} />
      <path d="M58 58C46 48 34 50 28 60M58 58C50 42 40 38 30 40M58 58C62 42 74 38 82 44M58 58C70 52 78 56 80 66" stroke="#2f8a63" strokeWidth="6" {...line} />
    </>
  ),
  // Hai ý kiến trao đổi với nhau.
  nghi_luan: (
    <>
      <path fill="#ffdfbf" d="M0 0h240v150H0z" />
      <circle cx="42" cy="122" r="34" fill="#ffcd9b" />
      <circle cx="206" cy="24" r="40" fill="#ffcd9b" />
      <path d="M72 22h70a16 16 0 0 1 16 16v26a16 16 0 0 1-16 16H94L74 96V80h-2a16 16 0 0 1-16-16V38a16 16 0 0 1 16-16Z" fill="#ffffff" />
      <path d="M76 42h60M76 58h38" stroke="#f0a25c" strokeWidth="7" {...line} />
      <path d="M110 74h56a16 16 0 0 1 16 16v20a16 16 0 0 1-16 16v16l-20-16h-36a16 16 0 0 1-16-16V90a16 16 0 0 1 16-16Z" fill="#e0701c" />
      <path d="m122 101 11 11 22-22" stroke="#ffffff" strokeWidth="8" {...line} />
    </>
  ),
  // Mầm cây dưới kính lúp.
  thong_tin: (
    <>
      <path fill="#c8f0e2" d="M0 0h240v150H0z" />
      <path d="M0 118c70-14 170-14 240 0v32H0Z" fill="#9a6b48" />
      <path d="M30 134h12M96 140h14M170 136h16M208 142h10" stroke="#c0936c" strokeWidth="5" {...line} />
      <path d="M112 114c2-22 0-36-2-50" stroke="#1f8f6d" strokeWidth="6" {...line} />
      <Leaf x={111} y={74} r={-152} c="#2fb489" s={0.95} />
      <Leaf x={111} y={66} r={-32} c="#47cc9f" s={0.95} />
      <path d="m148 92 26 28" stroke="#164a57" strokeWidth="12" {...line} />
      <circle cx="120" cy="62" r="42" fill="#ffffff" fillOpacity=".35" stroke="#164a57" strokeWidth="8" />
      <path d="M94 50c4-10 11-16 20-18" stroke="#ffffff" strokeWidth="6" {...line} />
    </>
  ),
};

const BY_SLUG: Record<string, JSX.Element> = {
  "banh-troi-nuoc": (
    <>
      <path fill="#ffd3e3" d="M0 0h240v150H0z" />
      <path fill="#c96a4a" d="M0 112h240v38H0z" />
      <path d="M0 126h240" stroke="#b25638" strokeWidth="3" />
      <path d="M92 38c-8-8 8-14 0-24M120 34c-8-8 8-14 0-24M148 38c-8-8 8-14 0-24" stroke="#ffffff" strokeWidth="5" {...line} />
      <path d="M58 70h124c0 34-24 56-62 56S58 104 58 70Z" fill="#ffffff" />
      <path d="M64 88c22 12 90 12 112 0" stroke="#3f7fd0" strokeWidth="5" {...line} />
      <path d="M94 124h52v8H94z" fill="#dfe8f5" />
      <ellipse cx="120" cy="70" rx="62" ry="17" fill="#e8c07a" />
      <circle cx="96" cy="64" r="16" fill="#fffaf2" /><circle cx="144" cy="64" r="16" fill="#fffaf2" /><circle cx="120" cy="70" r="17" fill="#ffffff" />
      <path d="M110 62c3-4 7-5 11-5M88 57c2-3 5-4 8-4M136 57c2-3 5-4 8-4" stroke="#f0dcc4" strokeWidth="3.5" {...line} />
      <path d="M116 74h.1M126 70h.1M121 80h.1M98 70h.1M146 72h.1" stroke="#a5733c" strokeWidth="4" {...line} />
    </>
  ),
  "chiec-ao-len": (
    <>
      <path fill="#cbe5ff" d="M0 0h240v150H0z" />
      <path d="M0 28h240" stroke="#8d6a4f" strokeWidth="6" />
      <path d="M120 28v14M120 42 92 56M120 42l28 14" stroke="#5c6b80" strokeWidth="4" {...line} />
      <path d="M96 48 66 62 46 112l20 9 15-31v48h78V90l15 31 20-9-20-50-30-14c-6 10-42 10-48 0Z" fill="#6f8b4a" />
      <path d="M96 48c6 16 42 16 48 0" stroke="#546c36" strokeWidth="7" {...line} />
      <path d="M81 128h78" stroke="#546c36" strokeWidth="9" />
      <path d="m90 84 10 9 10-9 10 9 10-9 10 9 10-9M90 102l10 9 10-9 10 9 10-9 10 9 10-9" stroke="#a5bf7e" strokeWidth="4" {...line} />
      <circle cx="206" cy="124" r="19" fill="#e8707f" />
      <path d="M192 116c10-4 22 0 28 10M190 126c8-2 18 4 22 14M200 108c8 6 14 16 14 28" stroke="#c24d5e" strokeWidth="3" {...line} />
      <path d="m190 96 18 28M222 94l-14 30" stroke="#f6d9a8" strokeWidth="5" {...line} />
    </>
  ),
  "la-cay-doi-mau": (
    <>
      <path fill="#c8f0e2" d="M0 0h240v150H0z" />
      <circle cx="196" cy="34" r="20" fill="#ffe08a" />
      <path d="M0 58c50 6 90-2 128-22 14-8 26-18 34-30M62 58c14 10 26 22 32 40M112 44c12 6 24 12 38 14" stroke="#8a5a3c" strokeWidth="6" {...line} />
      <Leaf x={36} y={60} r={70} c="#2fa673" />
      <Leaf x={66} y={52} r={-60} c="#3dbb84" s={0.9} />
      <Leaf x={94} y={98} r={58} c="#f2c230" s={1.05} />
      <Leaf x={82} y={74} r={150} c="#8fc34a" s={0.85} />
      <Leaf x={150} y={58} r={28} c="#ee8a2c" s={1.1} />
      <Leaf x={126} y={36} r={-50} c="#f2c230" s={0.85} />
      <Leaf x={148} y={96} r={-22} c="#d9432f" s={1.05} />
      <path d="M136 84c-6 6-4 12 4 14M200 118c8 2 12-2 12-8" stroke="#ffffff" strokeWidth="4" {...line} />
      <Leaf x={182} y={128} r={-10} c="#c93550" s={0.75} />
    </>
  ),
  "ca-dao-cong-cha": (
    <>
      <path fill="#ffd3e3" d="M0 0h240v150H0z" />
      <circle cx="178" cy="40" r="20" fill="#ffe9a8" />
      <path d="m0 112 46-46 34 32 46-78 52 74 24-22 38 40v38H0Z" fill="#a96fc4" />
      <path d="m126 20 24 34-14-4-12 10-10-12-9 9Z" fill="#fff4fa" />
      <path d="m0 124 40-24 44 20 62-22 94 28v24H0Z" fill="#5fae86" />
      <path d="M124 60c-6 14 10 20 2 34-8 12-24 16-18 30 4 10 22 14 26 26h36c-2-18-30-22-32-34 0-10 16-14 16-28 0-12-20-14-30-28Z" fill="#dff1ff" />
      <path d="M126 82c2 8-4 12-8 18M122 126c6 6 14 10 18 18" stroke="#8cc4f0" strokeWidth="4" {...line} />
    </>
  ),
  "dung-ngai-hoi": (
    <>
      <path fill="#ffdfbf" d="M0 0h240v150H0z" />
      <rect x="24" y="12" width="192" height="80" rx="8" fill="#2f7a5f" stroke="#a8683a" strokeWidth="6" />
      <path d="M104 36c2-14 30-14 30 2 0 12-15 11-15 24M119 74h.1" stroke="#ffffff" strokeWidth="8" {...line} />
      <path d="M44 36h34M44 50h24M164 36h30M172 50h22" stroke="#8fc7ae" strokeWidth="5" {...line} />
      <path d="M150 118 162 62" stroke="#ffffff" strokeWidth="17" {...line} />
      <circle cx="163" cy="54" r="10" fill="#f3bf95" />
      <path d="M158 48l-3-10M163 45v-11M168 48l4-10" stroke="#f3bf95" strokeWidth="5.5" {...line} />
      <path d="M84 150c0-26 12-38 38-38s38 12 38 38Z" fill="#ffffff" />
      <circle cx="122" cy="96" r="21" fill="#2a1a3a" />
      <path d="M8 150c0-22 10-32 30-32s32 10 32 32Z" fill="#5aa7e8" /><circle cx="39" cy="106" r="18" fill="#4a2c22" />
      <path d="M174 150c0-22 10-32 30-32s32 10 32 32Z" fill="#e8707f" /><circle cx="205" cy="106" r="18" fill="#2a1a3a" />
    </>
  ),
  "thu-dieu": (
    <>
      <path fill="#cfe8f3" d="M0 0h240v150H0z" />
      <path d="M0 74c60-10 180-10 240 0v76H0Z" fill="#5fb3b8" />
      <path d="M34 0v78M52 0v70M212 0v76" stroke="#5c9a4b" strokeWidth="8" {...line} />
      <path d="M30 26h8M30 54h8M48 40h8M208 22h8M208 50h8" stroke="#3f7a34" strokeWidth="3" {...line} />
      <Leaf x={52} y={22} r={28} c="#79b85c" s={0.8} /><Leaf x={52} y={48} r={16} c="#5c9a4b" s={0.75} /><Leaf x={212} y={28} r={156} c="#79b85c" s={0.8} />
      <path d="M72 100h104c-8 20-20 26-52 26s-44-6-52-26Z" fill="#8a5a3c" />
      <path d="M72 100h104" stroke="#b57b54" strokeWidth="6" {...line} />
      <path d="M104 98c0-20 6-30 18-30s18 10 18 30Z" fill="#6a4a86" />
      <circle cx="122" cy="62" r="10" fill="#f3bf95" />
      <path d="M96 60 122 38l26 22Z" fill="#f1cf86" />
      <path d="m134 84 56-40" stroke="#7a4f2f" strokeWidth="4" {...line} />
      <path d="M190 44v68" stroke="#ffffff" strokeWidth="2" />
      <path d="M178 114h24M40 118h26M96 138h50M196 134h26" stroke="#bfe6e6" strokeWidth="4" {...line} />
      <Leaf x={78} y={84} r={-24} c="#f2c230" s={0.6} />
    </>
  ),
};

BY_SLUG["em-chua-biet"] = BY_SLUG["dung-ngai-hoi"];
BY_SLUG["son-tinh-thuy-tinh"] = BY_SLUG["ca-dao-cong-cha"];

type Hour = "ngay" | "chieu" | "toi";
const hourOf = (h: number): Hour => (h >= 5 && h < 17 ? "ngay" : h >= 17 && h < 19 ? "chieu" : "toi");
const SKY: Record<Hour, string> = { ngay: "#a9dcff", chieu: "#ffb98a", toi: "#241a63" };

/** Góc lớp sau lưng cô trong thẻ tím: trời ngoài cửa sổ theo đúng giờ trên máy em. */
export function Room({ hour = new Date().getHours() }: { hour?: number }) {
  const t = hourOf(hour);
  return (
    <svg viewBox="0 0 320 400" preserveAspectRatio="xMaxYMid meet" aria-hidden="true" focusable="false" data-troi={t}>
      {/* cửa sổ */}
      <rect x="34" y="52" width="136" height="164" rx="16" fill="#ffffff" />
      <rect x="44" y="62" width="116" height="144" rx="8" fill={SKY[t]} />
      {t === "toi"
        ? <><path d="M84 84a21 21 0 1 0 21 28 17 17 0 0 1-21-28Z" fill="#fff0b8" /><path d="M126 82h.1M142 108h.1M118 126h.1M62 136h.1M140 146h.1" stroke="#ffffff" strokeWidth="5" {...line} /></>
        : <><circle cx="82" cy={t === "chieu" ? 146 : 96} r="19" fill={t === "chieu" ? "#ff7d4d" : "#ffe07a"} /><path d="M112 106h30M104 118h26" stroke="#ffffff" strokeWidth="9" {...line} /></>}
      <path d="M44 176c30-22 56-22 76-6 14-10 28-10 40-4v32a8 8 0 0 1-8 8H52a8 8 0 0 1-8-8Z" fill={t === "toi" ? "#3d7a6c" : "#64bd8f"} />
      <path d="M102 62v144M44 132h116" stroke="#ffffff" strokeWidth="7" />
      <rect x="24" y="212" width="156" height="13" rx="6.5" fill="#e4dbff" />
      {/* kệ sách */}
      <rect x="196" y="128" width="112" height="11" rx="5.5" fill="#e4dbff" />
      <rect x="206" y="78" width="16" height="50" rx="4" fill="#ff7d6b" /><rect x="224" y="88" width="14" height="40" rx="4" fill="#ffd45e" /><rect x="240" y="72" width="17" height="56" rx="4" fill="#2fcba4" />
      <path d="M210 90h8M244 86h9M227 100h8" stroke="#ffffff" strokeWidth="3" {...line} />
      <path d="M270 106h28l-4 22h-20z" fill="#ffffff" />
      <path d="M284 106c0-14-2-24-4-32M284 106c4-12 10-20 18-24M283 100c-6-10-10-14-16-16" stroke="#54c795" strokeWidth="6" {...line} />
    </svg>
  );
}
