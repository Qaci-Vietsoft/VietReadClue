import type { CSSProperties } from "react";
import type { Gender } from "../voices";

/** Việc thầy cô đang làm: đứng chờ, đọc thơ, chỉ bảng, hỏi, nảy ý, khen, động viên khi em chưa đúng. */
export type Pose = "nghi" | "doc" | "chi" | "hoi" | "y" | "khen" | "tiec";

const M = { hair: "#241a38", shine: "#4a3a70", skin: "#f8ceb1", shade: "#e9ad8c", top: "#7fe0d2", topShade: "#54c2b3", under: "#2f2d86", underShade: "#201e62", sleeve: "#7fe0d2", cuff: "#54c2b3", rim: "#2c2145", lip: "#cf4a5d", iris: "#5a3524" };
const P = { hair: "#3a2418", shine: "#6a4630", skin: "#efbf98", shade: "#d79a71", top: "#f98b5f", topShade: "#da6a40", under: "#fffaf2", underShade: "#e5dccd", sleeve: "#fffaf2", cuff: "#e5dccd", rim: "#2c2145", lip: "#a8483f", iris: "#4a2f1d" };
type Ink = typeof M;

/**
 * Cô Mây và thầy Phong, thầy cô ảo: hình vẽ, không giả người thật. Tay là khớp vai và khuỷu, mỗi tư thế chỉ đổi
 * góc trong CSS nên cử chỉ chuyển liền nhau. `--mo` (miệng) do trình phát đặt, `--ex`/`--ey` (mắt nhìn) do `gaze.ts` đặt.
 */
export function Teacher({ gender, pose = "nghi", name, className = "", legs = false, aim }: { gender: Gender; pose?: Pose; /** Bỏ trống thì hình chỉ để trang trí. */ name?: string; className?: string; /** Vẽ cả người, để đi lại được trong bài. */ legs?: boolean; /** Góc vai và khuỷu tay phải (độ), khi que phải chỉ đúng một chỗ. */ aim?: { ra: number; rf: number } | null }) {
  const c = gender === "nu" ? M : P;
  const label = name ? { role: "img", "aria-label": `${name}, ${gender === "nu" ? "cô" : "thầy"} giáo ảo` } : { "aria-hidden": true as const };
  return (
    <svg className={`teacher ${gender} ${pose} ${className}`.trim()} viewBox={legs ? "0 0 480 640" : "0 0 480 460"} focusable="false" style={aim ? ({ "--ra": aim.ra, "--rf": aim.rf } as CSSProperties) : undefined} {...label}>
      <g transform="translate(40 0)">
        {legs && <Legs c={c} gender={gender} />}
        <g className="t-body">
          {gender === "nu" && (
            <g className="t-back">
              <path d="M200 30c-52 0-82 38-82 92 0 38-2 62-14 92-5 13 6 24 24 24h144c18 0 29-11 24-24-12-30-14-54-14-92 0-54-30-92-82-92Z" fill={c.hair} />
              <path d="M116 226c10 6 24 4 34-8M284 226c-10 6-24 4-34-8" stroke={c.shine} strokeWidth="4" strokeLinecap="round" fill="none" />
            </g>
          )}
          <path d="M180 180h40v44c0 18-40 18-40 0Z" fill={c.shade} />
          {gender === "nu" ? <Cardigan c={c} /> : <Vest c={c} />}
          <g className="t-head">
            <ellipse cx="145" cy="134" rx="10" ry="15" fill={c.skin} /><ellipse cx="255" cy="134" rx="10" ry="15" fill={c.skin} />
            <path d="M143 129q6 4 4 11M257 129q-6 4-4 11" stroke={c.shade} strokeWidth="2.500" strokeLinecap="round" fill="none" />
            {gender === "nu"
              ? <path d="M146 116c0-46 22-66 54-66s54 20 54 66c0 52-26 86-54 86s-54-34-54-86Z" fill={c.skin} />
              : <path d="M146 112c0-42 22-62 54-62s54 20 54 62v34c0 34-26 58-54 58s-54-24-54-58Z" fill={c.skin} />}
            <Face c={c} gender={gender} />
            {gender === "nu" ? (
              <g className="t-hair">
                <path d="M142 138c-10-62 16-104 62-104 44 0 66 38 56 104-3-28-14-48-34-62-14 16-44 30-68 32-9 8-14 18-16 30Z" fill={c.hair} />
                <path d="M160 62c14-15 34-20 52-16M150 84c4-6 8-11 14-15" stroke={c.shine} strokeWidth="5" strokeLinecap="round" fill="none" />
              </g>
            ) : (
              <g className="t-hair">
                <path d="M143 122c-10-20-10-48 6-62 8-20 34-30 62-26 32 0 50 22 48 50 2 14 0 28-4 38-2-14-4-24-10-32-26 4-58 0-78-12-14 8-20 22-24 44Z" fill={c.hair} />
                <path d="M166 54c16-10 38-12 56-6M160 68c18 8 40 10 58 8" stroke={c.shine} strokeWidth="4.500" strokeLinecap="round" fill="none" />
              </g>
            )}
          </g>
          {/* sách ôm trước ngực */}
          <g className="t-closed">
            <g transform="rotate(-14 172 322)">
              <rect x="128" y="264" width="86" height="112" rx="7" fill="#ffffff" />
              <rect x="122" y="262" width="86" height="112" rx="7" fill="#45aefa" /><rect x="122" y="262" width="14" height="112" rx="6" fill="#2b86d0" />
              <path d="M150 288h42M150 302h28" stroke="#ffffff" strokeWidth="6" strokeLinecap="round" />
            </g>
          </g>
          {/* sách mở khi đọc */}
          <g className="t-open">
            <path d="M200 306c-24-15-60-20-92-12v88c32-8 68-3 92 12 24-15 60-20 92-12v-88c-32-8-68-3-92 12Z" fill="#45aefa" />
            <path d="M200 300c-22-14-54-18-84-11v82c30-7 62-3 84 11Z" fill="#ffffff" /><path d="M200 300c22-14 54-18 84-11v82c-30-7-62-3-84 11Z" fill="#efe9ff" />
            <path d="M130 308q30-4 56 7M130 324q30-4 56 7M130 340q22-3 40 2M270 308q-30-4-56 7M270 324q-30-4-56 7M270 340q-22-3-40 2" stroke="#cabdfb" strokeWidth="4" strokeLinecap="round" fill="none" />
          </g>
          <Arm c={c} side="l" />
          <g transform="translate(400 0) scale(-1 1)"><Arm c={c} side="r" /></g>
        </g>
        <g className="t-stars" fill="#ffd84d">
          <path d="m40 120 7 17 17 7-17 7-7 17-7-17-17-7 17-7Z" /><path d="m360 96 6 14 14 6-14 6-6 14-6-14-14-6 14-6Z" /><path d="m92 52 4 10 10 4-10 4-4 10-4-10-10-4 10-4Z" />
        </g>
        <g className="t-bulb">
          <path d="M350 92c-20 0-34 14-34 33 0 13 7 21 14 28 4 4 5 8 5 12h30c0-4 1-8 5-12 7-7 14-15 14-28 0-19-14-33-34-33Z" fill="#ffd84d" /><path d="M329 122c1-9 8-16 17-17" stroke="#fff4bd" strokeWidth="6" strokeLinecap="round" fill="none" />
          <rect x="336" y="168" width="28" height="6" rx="3" fill="#8b7bb8" /><rect x="339" y="177" width="22" height="6" rx="3" fill="#8b7bb8" />
          <path d="M350 82V68M308 100l-11-9M392 100l11-9M300 132h-14M400 132h14" stroke="#ffd84d" strokeWidth="6" strokeLinecap="round" />
        </g>
      </g>
    </svg>
  );
}

function Face({ c, gender }: { c: Ink; gender: Gender }) {
  const eye = (x: number) => (
    <g key={x}>
      <ellipse cx={x} cy="131" rx="13" ry="12.500" fill="#ffffff" />
      <g className="t-pupil"><circle cx={x} cy="131" r="8.200" fill={c.iris} /><circle cx={x} cy="131" r="4.400" fill="#1a1020" /><circle cx={x + 3} cy="127.500" r="2.600" fill="#ffffff" /></g>
    </g>
  );
  return (
    <g className="t-face">
      <g className="t-eyes">
        {eye(177)}{eye(223)}
        <path d="M163 127q14-13 28 0M209 127q14-13 28 0" stroke={c.hair} strokeWidth={gender === "nu" ? 4 : 3} strokeLinecap="round" fill="none" />
        {gender === "nu" && <path d="M164 126l-6-5M236 126l6-5" stroke={c.hair} strokeWidth="3.500" strokeLinecap="round" />}
      </g>
      <path className="t-joy" d="M164 134q13-15 26 0M210 134q13-15 26 0" stroke={c.hair} strokeWidth="5" strokeLinecap="round" fill="none" />
      <g stroke={c.hair} strokeWidth={gender === "nu" ? 4.5 : 7} strokeLinecap="round" fill="none">
        <path className="t-brow l" d="M163 106q12-8 26-3" /><path className="t-brow r" d="M211 103q14-5 26 3" />
      </g>
      <g fill="#ffffff" fillOpacity=".16" stroke={c.rim} strokeWidth="3.600">
        {gender === "nu"
          ? <><circle cx="177" cy="131" r="20.500" /><circle cx="223" cy="131" r="20.500" /></>
          : <><rect x="156" y="114" width="41" height="34" rx="10" /><rect x="203" y="114" width="41" height="34" rx="10" /></>}
        <path d="M197 128q3-3 6 0M156 127l-9-3M244 127l9-3" fill="none" strokeLinecap="round" />
      </g>
      <path d="M200 142q-5 11 2 12" stroke={c.shade} strokeWidth="3.500" strokeLinecap="round" fill="none" />
      <ellipse cx="160" cy="163" rx="10" ry="6" fill="#ff8f86" opacity=".42" /><ellipse cx="240" cy="163" rx="10" ry="6" fill="#ff8f86" opacity=".42" />
      <path className="t-smile" d="M183 171q17 13 34 0" stroke={c.lip} strokeWidth="4.500" strokeLinecap="round" fill="none" />
      <path className="t-half" d="M187 172q15 6 24-2" stroke={c.lip} strokeWidth="4.500" strokeLinecap="round" fill="none" />
      <g className="t-grin"><path d="M179 167q21 7 42 0c0 18-9 27-21 27s-21-9-21-27Z" fill="#8c2436" /><path d="M183 169.500q17 4.500 34 0v5.500q-17 5-34 0Z" fill="#ffffff" /><path d="M189 187q11-8 22 0-4 6-11 6t-11-6Z" fill="#f0707c" /></g>
      <g className="t-mouth"><path d="M182 169q18 6 36 0c0 17-7 26-18 26s-18-9-18-26Z" fill="#8c2436" /><path d="M186 171q14 4 28 0v4q-14 4-28 0Z" fill="#ffffff" /><path d="M190 187q10-7 20 0-4 7-10 7t-10-7Z" fill="#f0707c" /></g>
    </g>
  );
}

/** Chân: mỗi bên xoay quanh hông khi bước (`.walking`). Cô mặc váy, thầy mặc quần. */
function Legs({ c, gender }: { c: Ink; gender: Gender }) {
  const leg = (x: number, side: string) => (
    <g className={`t-leg ${side}`}>
      <path d={`M${x - 13} 450h26l-3 160h-20Z`} fill={gender === "nu" ? c.skin : "#3d3558"} />
      <path d={`M${x - 16} 606h30q6 0 6 8v14h-42v-12q0-10 6-10Z`} fill={c.rim} />
    </g>
  );
  return (
    <>
      {leg(174, "l")}{leg(226, "r")}
      {gender === "nu" && <><path d="M140 440h120l28 116q-88 26-176 0Z" fill={c.under} /><path d="M176 470l-8 92M224 470l8 92" stroke={c.underShade} strokeWidth="5" strokeLinecap="round" /></>}
    </>
  );
}

function Cardigan({ c }: { c: Ink }) {
  return (
    <>
      <path d="M156 232c12-6 20-10 25-16 5 24 33 24 38 0 5 6 13 10 25 16l16 230H140Z" fill={c.under} />
      <path d="M181 216c4 26 34 26 38 0l4 5c-4 32-42 32-46 0Z" fill={c.underShade} />
      <path d="M180 214c5 26 35 26 40 0-4-4-6-6-6-10h-28c0 4-2 6-6 10Z" fill={c.skin} />
      <path d="M178 216c-20 8-46 12-60 26-10 12-2 60-2 110v110h44c-6-84-4-160 24-222Z" fill={c.top} />
      <path d="M222 216c20 8 46 12 60 26 10 12 2 60 2 110v110h-44c6-84 4-160-24-222Z" fill={c.top} />
      <path d="M178 216l6 24c-28 62-30 138-24 222h-10c-8-88-4-172 28-246ZM222 216l-6 24c28 62 30 138 24 222h10c8-88 4-172-28-246Z" fill={c.topShade} />
      <path d="M172 372h56" stroke={c.underShade} strokeWidth="6" strokeLinecap="round" />
    </>
  );
}

function Vest({ c }: { c: Ink }) {
  return (
    <>
      <path d="M180 212c-22 10-50 14-64 30-9 14 0 60-2 110v110h172V352c-2-50 7-96-2-110-14-16-42-20-64-30l-20 30Z" fill={c.under} />
      <path d="M150 226c-14 4-24 9-32 16-5 14-2 60-3 110l-2 110h174l-2-110c-1-50 2-96-3-110-8-7-18-12-32-16l-50 66Z" fill={c.top} />
      <path d="M150 226l50 66 50-66 10 4-60 80-60-80Z" fill={c.topShade} />
      <path d="M114 402c14 24 12 44 14 60h-14ZM130 330c4 30 2 50 6 74-10-14-14-40-14-74Z" fill={c.topShade} opacity=".75" />
      <path d="M190 236h20l-4 16 8 30-14 16-14-16 8-30Z" fill="#3b2aa0" />
      <path d="M180 210l20 28-24 20-14-34ZM220 210l-20 28 24 20 14-34Z" fill="#ffffff" stroke={c.underShade} strokeWidth="2" strokeLinejoin="round" />
    </>
  );
}

/** Một cánh tay buông thẳng, khớp vai (126, 254) và khuỷu (126, 338). Tay phải là hình lật của tay này. */
function Arm({ c, side }: { c: Ink; side: "l" | "r" }) {
  const nail = <path d="M119 424v12M126 425v13M133 424v12" stroke={c.shade} strokeWidth="2.200" strokeLinecap="round" />;
  return (
    <g className={`t-arm ${side}`}>
      <path d="M106 256a20 20 0 0 1 40 0l-3 82a17 17 0 0 1-34 0Z" fill={c.sleeve} />
      <path d="M106 262a20 20 0 0 1 4-14l6 90h-7Z" fill={c.cuff} opacity=".8" />
      <g className="t-fore">
        <path d="M113 338h26l-3 78h-20Z" fill={c.skin} />
        <g className="t-hand grip"><rect x="110" y="408" width="32" height="33" rx="14" fill={c.skin} />{nail}<rect x="134" y="406" width="11" height="22" rx="5.500" fill={c.skin} transform="rotate(-14 139 417)" /></g>
        <g className="t-hand palm" fill={c.skin}>
          <rect x="111" y="406" width="30" height="28" rx="11" /><rect x="110" y="424" width="8" height="25" rx="4" transform="rotate(9 114 424)" /><rect x="118" y="426" width="8" height="30" rx="4" /><rect x="126.500" y="426" width="8" height="28" rx="4" transform="rotate(-5 130 426)" /><rect x="134" y="423" width="7.500" height="22" rx="3.750" transform="rotate(-13 138 423)" />
          <rect x="137" y="404" width="9" height="25" rx="4.500" transform="rotate(-42 141 406)" />
        </g>
        <g className="t-hand point"><rect x="121" y="424" width="9.500" height="36" rx="4.750" fill={c.skin} /><rect x="110" y="408" width="32" height="28" rx="13" fill={c.skin} />{nail}</g>
        {side === "r" && <path className="t-stick" d="M126 400V552" stroke="#5a2d1c" strokeWidth="6" strokeLinecap="round" />}
        <path d={c === M ? "M109 338a17 17 0 0 1 34 0l-3 34h-28Z" : "M109 338a17 17 0 0 1 34 0l-4 62h-26Z"} fill={c.sleeve} />
        {c === M ? <path d="M111 366h30l-1 9h-28Z" fill={c.cuff} /> : <rect x="110" y="392" width="32" height="15" rx="5" fill="#ffffff" stroke={c.cuff} strokeWidth="2" />}
      </g>
    </g>
  );
}
