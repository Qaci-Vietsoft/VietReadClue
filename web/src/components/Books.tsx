/** Hình trên thẻ tím: chồng sách, trang giấy có câu được tô vàng và kính lúp, đúng việc em làm ở ReadClue. */
export function Books() {
  return (
    <svg className="opener-art" viewBox="0 0 220 196" aria-hidden="true" focusable="false">
      <ellipse cx="112" cy="184" rx="96" ry="9" fill="#2a0f8c" opacity=".28" />
      {/* chồng sách */}
      <rect x="28" y="148" width="164" height="32" rx="9" fill="#ff7d6b" />
      <path d="M46 154h146v20H46a10 10 0 0 1 0-20Z" fill="#fff4ea" />
      <path d="M60 161h122M60 167h122" stroke="#f3cdbd" strokeWidth="2" strokeLinecap="round" />
      <rect x="44" y="116" width="150" height="32" rx="9" fill="#2fcba4" />
      <path d="M44 122h132a10 10 0 0 1 0 20H44Z" fill="#f2fffa" />
      <path d="M54 129h112M54 135h112" stroke="#bfe8da" strokeWidth="2" strokeLinecap="round" />
      <rect x="34" y="88" width="140" height="28" rx="9" fill="#45aefa" />
      <path d="M50 93h124v18H50a9 9 0 0 1 0-18Z" fill="#f1f8ff" />
      <path d="M64 102h98" stroke="#c0dcf4" strokeWidth="2" strokeLinecap="round" />
      {/* trang giấy, một câu tô vàng */}
      <g transform="rotate(-7 96 50)">
        <rect x="50" y="4" width="92" height="88" rx="12" fill="#ffffff" />
        <path d="M65 24h62M65 38h48M65 66h62M65 78h38" stroke="#d6cdfb" strokeWidth="6" strokeLinecap="round" />
        <path d="M65 52h58" stroke="#ffe45c" strokeWidth="10" strokeLinecap="round" />
      </g>
      {/* kính lúp */}
      <path d="m161 77 19 21" stroke="#23136e" strokeWidth="12" strokeLinecap="round" />
      <circle cx="144" cy="58" r="25" fill="#ffffff" fillOpacity=".42" stroke="#23136e" strokeWidth="8" />
      <path d="M131 52a15 15 0 0 1 11-9" stroke="#ffffff" strokeWidth="5" strokeLinecap="round" fill="none" />
    </svg>
  );
}
