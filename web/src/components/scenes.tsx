/**
 * Tranh theo nội dung bài, dùng cho Scene.tsx. Vẽ trong khung 240×150, hình chính ở giữa (x 60–180) để bìa hẹp trong
 * danh sách cắt hai bên vẫn còn đủ. Vài bài gần nội dung dùng chung một tranh.
 */
const line = { fill: "none", strokeLinecap: "round", strokeLinejoin: "round" } as const;
const Bg = ({ c }: { c: string }) => <path d="M0 0h240v150H0z" fill={c} />;

const sach = (
  <>
    <Bg c="#cbe5ff" />
    <path d="M40 122h160" stroke="#8a5a3c" strokeWidth="9" {...line} />
    <rect x="64" y="50" width="20" height="67" rx="4" fill="#e2588f" /><rect x="87" y="38" width="22" height="79" rx="4" fill="#5b36e0" /><rect x="112" y="56" width="17" height="61" rx="4" fill="#ffc83d" />
    <path d="m134 60 18-5 17 57-18 5Z" fill="#2fa673" />
    <path d="M70 64h8M94 54h8M94 62h8M117 70h7" stroke="#ffffff" strokeWidth="4" {...line} />
  </>
);
const song = (
  <>
    <Bg c="#c8f0e2" />
    <circle cx="172" cy="34" r="17" fill="#ffd978" />
    <path d="M0 96c30-4 50-10 66-28 20-24 58-30 78-4 12 18 2 32-12 30 14 14 60 10 108 0v56H0Z" fill="#2b8fd0" />
    <path d="M78 78c14-18 40-22 54-4 6 10 2 18-6 18M60 112c22 8 44 8 62 0M136 122c18 6 34 6 50 0" stroke="#d8f2ff" strokeWidth="6" {...line} />
    <path d="M0 136c60-12 180-12 240 0v14H0Z" fill="#f3d9a0" />
  </>
);
const do_ = (
  <>
    <Bg c="#ffd9b8" />
    <circle cx="120" cy="62" r="28" fill="#ff8a55" />
    <path d="M0 84h240v66H0z" fill="#4a7fc9" />
    <path d="M102 128h40M30 104h24M186 108h28M152 138h34" stroke="#ffc9a0" strokeWidth="4" {...line} />
    <path d="M62 94c30 12 86 12 116 0-8 22-26 26-58 26s-50-4-58-26Z" fill="#6d432c" />
    <path d="M94 98c0-24 10-32 28-32s28 8 28 32c-18 4-38 4-56 0Z" fill="#c98f56" />
    <path d="M104 96c0-16 4-24 8-28M122 97V67M140 96c0-16-4-24-8-28" stroke="#9b6838" strokeWidth="3" {...line} />
  </>
);
const deo = (
  <>
    <Bg c="#ffd3c4" />
    <circle cx="120" cy="56" r="24" fill="#ff9a62" />
    <path d="m0 116 52-60 34 38 14-14 40 0 16 16 34-46 50 60v40H0Z" fill="#8a62b8" />
    <path d="M0 122c50-22 190-22 240 0v28H0Z" fill="#5c418f" />
    <path d="M98 78h44v36h-12V98a10 10 0 0 0-20 0v16H98z" fill="#f4e3d3" />
    <path d="M90 80c14 0 22-6 30-14 8 8 16 14 30 14Z" fill="#c8483a" />
    <path d="M38 40c4-5 8-5 11 0 3-5 7-5 11 0M172 34c4-5 8-5 11 0 3-5 7-5 11 0" stroke="#6a4a86" strokeWidth="3.5" {...line} />
  </>
);
const ruong = (
  <>
    <Bg c="#cfeeff" />
    <circle cx="160" cy="32" r="16" fill="#ffd978" />
    <path d="M0 76C50 40 150 36 240 70v80H0Z" fill="#8fce6b" />
    <path d="M0 96c60-34 160-32 240-6v60H0Z" fill="#f0c94a" /><path d="M0 114c70-28 170-24 240 0v36H0Z" fill="#6fb84f" /><path d="M0 134c80-20 170-16 240 0v16H0Z" fill="#dcae34" />
    <path d="M0 96c60-34 160-32 240-6M0 114c70-28 170-24 240 0M0 134c80-20 170-16 240 0" stroke="#fff6cf" strokeWidth="4" {...line} />
  </>
);
const tra = (
  <>
    <Bg c="#ffd3e3" />
    <path d="M0 112h240v38H0z" fill="#c96a4a" />
    <path d="M100 38c-8-8 6-12 0-22M118 36c-8-8 6-12 0-22" stroke="#ffffff" strokeWidth="5" {...line} />
    <path d="M142 68c24-6 30 28 0 30M74 76 56 60" stroke="#3f7fd0" strokeWidth="8" {...line} />
    <path d="M70 72c0-18 76-18 76 0 6 34-14 42-38 42S64 106 70 72Z" fill="#ffffff" />
    <path d="M82 60c10-8 42-8 52 0" stroke="#3f7fd0" strokeWidth="6" {...line} /><circle cx="108" cy="50" r="6" fill="#3f7fd0" />
    <path d="M92 90c8-10 24-10 32 0" stroke="#7fb0ea" strokeWidth="5" {...line} />
    <path d="M154 100h32c0 16-6 22-16 22s-16-6-16-22Z" fill="#ffffff" />
  </>
);
const mua = (
  <>
    <Bg c="#b9cbe8" />
    <path d="M36 20l-8 18M66 12l-6 14M186 14l-8 18M214 36l-8 18M200 76l-8 18M40 66l-8 18M28 104l-6 14" stroke="#ffffff" strokeWidth="5" {...line} />
    <path d="M58 72c4-60 120-60 124 0-10-9-22-9-31 0-9-9-22-9-31 0-9-9-22-9-31 0-9-9-21-9-31 0Z" fill="#e2588f" />
    <path d="M89 72c2-26 14-40 31-46 17 6 29 20 31 46-9-9-22-9-31 0-9-9-22-9-31 0Z" fill="#f79abd" />
    <path d="M120 70v52c0 14 18 14 18 2" stroke="#5a3a78" strokeWidth="6" {...line} />
    <path d="M0 136h240v14H0z" fill="#7f97c4" />
  </>
);
const may = (hinh: JSX.Element) => (
  <>
    <Bg c="#ffdfbf" />
    <circle cx="50" cy="120" r="34" fill="#ffcd9b" /><circle cx="196" cy="30" r="36" fill="#ffcd9b" />
    <rect x="84" y="12" width="72" height="126" rx="13" fill="#2a1a4a" /><rect x="91" y="24" width="58" height="100" rx="5" fill="#ffffff" />
    {hinh}
  </>
);

const caiAnh = may(
  <>
    <rect x="97" y="32" width="46" height="42" rx="4" fill="#a9dcff" /><circle cx="131" cy="44" r="5" fill="#ffc83d" /><path d="m97 74 15-22 12 14 6-6 13 14Z" fill="#2fa673" />
    <path d="M120 84v14M120 108h.1" stroke="#d9432f" strokeWidth="8" {...line} />
  </>,
);
const timKiem = may(
  <>
    <circle cx="116" cy="62" r="15" fill="#dfeeff" stroke="#e0701c" strokeWidth="7" /><path d="m128 74 11 12" stroke="#e0701c" strokeWidth="8" {...line} />
    <path d="M100 102h40M100 113h24" stroke="#d8cdf5" strokeWidth="5" {...line} />
  </>,
);
const tinNhan = may(
  <>
    <rect x="97" y="34" width="36" height="20" rx="8" fill="#e6defc" /><rect x="107" y="62" width="36" height="20" rx="8" fill="#e0701c" /><rect x="97" y="90" width="30" height="20" rx="8" fill="#e6defc" />
    <path d="M104 44h20M114 72h22M104 100h14" stroke="#ffffff" strokeWidth="4" {...line} />
  </>,
);
const bong = (
  <>
    <Bg c="#cbeaff" />
    <path d="M0 104h240v46H0z" fill="#5fb56a" />
    <path d="M46 106V30h148v76" stroke="#ffffff" strokeWidth="7" {...line} />
    <path d="M70 32v72M95 32v72M120 32v72M145 32v72M170 32v72M48 54h144M48 80h144" stroke="#ffffff" strokeOpacity=".6" strokeWidth="2.5" />
    <circle cx="120" cy="110" r="25" fill="#ffffff" />
    <path d="m120 98 12 9-5 14h-14l-5-14Z" fill="#2a1a4a" />
    <path d="M120 98V86M132 107l12-4M127 121l7 11M113 121l-7 11M108 107l-12-4" stroke="#2a1a4a" strokeWidth="4" {...line} />
  </>
);

export const BY_CONTENT: Record<string, JSX.Element> = {
  "ban-den-choi-nha": tra, "len-lao": tra,
  "doc-sach-moi-ngay": sach, "tu-sach-cuoi-hanh-lang": sach,
  "con-nuoc-len-xuong": song, "dong-chay-xa-bo": song,
  "chuyen-do-cuoi": do_, "con-thuyen-cho-khach": do_,
  "qua-deo-ngang": deo, "thang-long-thanh-hoai-co": deo, "chieu-hom-nho-nha": deo,
  "ruong-bac-thang": ruong, "song-lap": ruong, "cho-dong": ruong,
  "ao-bong-che-ban": mua, "nuoc-lut-ha-nam": mua, "dem-canh-de": mua,
  "that-bai-la-nguoi-thay": bong, "sau-tran-thua": bong,
  "dung-voi-tin-mot-tam-anh": caiAnh, "co-can-nho-nua-khong": timKiem, "tieng-viet-tren-mang": tinNhan,
  "muon-lam-thang-cuoi": (
    <>
      <Bg c="#2b2170" />
      <circle cx="120" cy="72" r="54" fill="#ffeeb0" />
      <circle cx="94" cy="54" r="7" fill="#f5dc8c" /><circle cx="150" cy="96" r="6" fill="#f5dc8c" />
      <path d="M126 116c-4-20 2-34-4-52M122 82 104 66M123 74l16-14" stroke="#7a4f2f" strokeWidth="7" {...line} />
      <path d="M92 66c-10-14 6-26 16-20 4-14 28-14 32 0 14-4 24 12 12 22-8 8-20 4-28 0-10 8-26 8-32-2Z" fill="#4f9b63" />
      <path d="M36 32h.1M204 40h.1M190 112h.1M46 108h.1M60 18h.1M214 84h.1" stroke="#ffffff" strokeWidth="5" {...line} />
      <path d="M0 136c20-14 44-10 56 2 20-10 44-8 60 4 30-14 80-14 124-2v10H0Z" fill="#6f5fc4" />
    </>
  ),
  "choi-rom-cua-ba": (
    <>
      <Bg c="#ffe0c9" />
      <path d="M0 122h240v28H0z" fill="#d79a6a" />
      <path d="M154 14 122 76" stroke="#a8683a" strokeWidth="9" {...line} />
      <path d="m110 68 26 13c4 22-2 40-14 54L66 108c12-10 30-20 44-40Z" fill="#f0c04a" />
      <path d="m114 80-28 30M122 84l-20 34M130 86l-14 42" stroke="#c9922a" strokeWidth="4" {...line} />
      <path d="m106 72 32 16" stroke="#c8483a" strokeWidth="7" {...line} />
      <path d="M166 122l14-6M52 128l-12-4M180 134h14" stroke="#fff0c0" strokeWidth="5" {...line} />
    </>
  ),
  "cuoc-keu-cam-hung": (
    <>
      <Bg c="#3a2f86" />
      <circle cx="158" cy="42" r="22" fill="#ffeeb0" />
      <path d="M0 112c60-8 180-8 240 0v38H0Z" fill="#241a5c" />
      <path d="M50 150c0-40-4-60-12-78M60 150c2-34 8-52 18-66M182 150c0-36 6-54 16-70M194 150c4-26 10-38 20-46" stroke="#5fae86" strokeWidth="6" {...line} />
      <path d="M112 126v-20M128 126v-20" stroke="#f0a25c" strokeWidth="4" {...line} />
      <path d="M84 84c10-16 30-18 44-10 4-14 24-16 28-2l12 5-12 4c-2 20-16 30-34 28-16 0-28-10-38-25Z" fill="#8f7be8" />
      <path d="M98 88c10-6 24-4 30 6-8 8-22 6-30-6Z" fill="#b9abf7" /><circle cx="145" cy="73" r="3" fill="#1c1240" />
    </>
  ),
  "chiec-binh-gom": (
    <>
      <Bg c="#cbe5ff" />
      <path d="M0 122h240v28H0z" fill="#b8764f" />
      <path d="M102 24h36v14c26 14 34 30 30 50-4 22-20 38-48 38s-44-16-48-38c-4-20 4-36 30-50Z" fill="#d9703f" />
      <path d="M98 24h44" stroke="#b25530" strokeWidth="9" {...line} />
      <path d="M74 78c10-10 14 10 23 0s14 10 23 0 14 10 23 0 14 10 23 0" stroke="#ffe0b8" strokeWidth="5" {...line} />
      <path d="M80 100c24 8 56 8 80 0" stroke="#ffe0b8" strokeWidth="4" {...line} />
      <path d="M92 52c-6 5-9 9-10 15" stroke="#f5a478" strokeWidth="6" {...line} />
    </>
  ),
  "nguoi-giu-den": (
    <>
      <Bg c="#2b2f7e" />
      <path d="M120 38 0 6v52ZM120 38 240 6v52Z" fill="#ffe28a" fillOpacity=".55" />
      <path d="M104 52h32l8 74H96Z" fill="#ffffff" /><path d="m102 70 36 0 2 18h-40ZM98 106h44l2 18H96Z" fill="#e0503f" />
      <rect x="106" y="28" width="28" height="22" rx="3" fill="#ffe07a" /><path d="M100 28 120 12l20 16Z" fill="#e0503f" /><path d="M98 52h44" stroke="#1c1240" strokeWidth="6" {...line} />
      <path d="M66 128c16-12 90-12 108 0l10 22H56Z" fill="#4f4a8f" />
      <path d="M0 136h240v14H0z" fill="#3b86d8" /><path d="M20 142h32M190 142h30M108 144h30" stroke="#a9d6ff" strokeWidth="3.5" {...line} />
    </>
  ),
  "su-tich-ho-guom": (
    <>
      <Bg c="#cfe8f3" />
      <path d="M0 88c50-18 190-18 240 0v20H0Z" fill="#6fb98a" />
      <path d="M0 102h240v48H0z" fill="#3f9f8f" />
      <ellipse cx="120" cy="106" rx="52" ry="10" fill="#8fc36a" />
      <path d="M92 70h56v34H92zM100 46h40v24h-40zM108 26h24v20h-24z" fill="#e9dcc3" />
      <path d="M100 104V88a6 6 0 0 1 12 0v16ZM114 104V88a6 6 0 0 1 12 0v16ZM128 104V88a6 6 0 0 1 12 0v16ZM107 70V60a5 5 0 0 1 10 0v10ZM123 70V60a5 5 0 0 1 10 0v10Z" fill="#7d6b58" />
      <path d="M88 70h64M96 46h48M104 26h32" stroke="#a08c70" strokeWidth="5" {...line} />
      <path d="M96 128c8-14 34-14 42 0Z" fill="#2f6b4a" /><path d="M140 126c4-7 13-7 14 0" fill="#79b85c" />
      <path d="M78 134h84M30 122h28M184 126h28" stroke="#bfe9de" strokeWidth="4" {...line} />
    </>
  ),
  "dong-ho-chay-cham": (
    <>
      <Bg c="#d9d3fb" />
      <path d="m84 122-12 16M156 122l12 16" stroke="#3a2a6b" strokeWidth="9" {...line} />
      <path d="M66 46a20 20 0 0 1 32-22ZM174 46a20 20 0 0 0-32-22Z" fill="#e0503f" />
      <circle cx="120" cy="80" r="52" fill="#e0503f" /><circle cx="120" cy="80" r="40" fill="#fffaf0" />
      <path d="M120 48v6M120 106v6M88 80h6M146 80h6" stroke="#b9abdf" strokeWidth="5" {...line} />
      <path d="M120 82V60M120 82l18 10" stroke="#2a1a4a" strokeWidth="7" {...line} />
    </>
  ),
  "khung-cua-co-vach": (
    <>
      <Bg c="#cbe5ff" />
      <path d="M0 128h240v22H0z" fill="#d79a6a" />
      <path d="M66 14h108v116H66z" fill="#8a5a3c" /><path d="M80 28h80v102H80z" fill="#fff1d6" />
      <path d="M69 108h8M69 92h8M69 78h8M69 62h8M69 48h8" stroke="#ffe07a" strokeWidth="4" {...line} />
      <path d="M100 130c0-22 6-32 20-32s20 10 20 32Z" fill="#2f86d8" /><circle cx="120" cy="82" r="17" fill="#f3bf95" /><path d="M103 80c0-24 34-24 34 0-8-8-24-8-34 0Z" fill="#2a1a3a" />
      <path d="M80 61h62" stroke="#e0503f" strokeWidth="5" {...line} />
    </>
  ),
  "ro-khe-tren-bo-tuong": (
    <>
      <Bg c="#cbe5ff" />
      <path d="M0 108h240v42H0z" fill="#e0a27c" /><path d="M0 128h240M50 108v20M120 108v20M190 108v20M84 128v22M156 128v22" stroke="#c07f58" strokeWidth="3.5" />
      <path d="M136 46c10-12 24-16 36-12-6 12-18 18-36 12Z" fill="#3d9150" />
      <path d="M78 74c-4-20 8-34 20-34s22 14 18 34ZM126 74c-4-20 8-34 20-34s22 14 18 34Z" fill="#e9cf3a" /><path d="M100 74c-6-26 6-44 20-44s26 18 20 44Z" fill="#f7dc4a" />
      <path d="M112 72c-4-16-2-30 6-40M128 72c4-16 2-30-6-40M92 72c-2-12 0-22 5-30M150 72c2-12 0-22-5-30" stroke="#b9a21c" strokeWidth="3.5" {...line} />
      <path d="M66 70h108c-4 26-16 38-28 38H94c-12 0-24-12-28-38Z" fill="#b8763c" />
      <path d="M72 84h96M80 97h80M92 74l8 32M120 74v32M148 74l-8 32" stroke="#e5b073" strokeWidth="4" {...line} />
    </>
  ),
  "xe-dap-cua-bo": (
    <>
      <Bg c="#cbe5ff" />
      <circle cx="184" cy="30" r="15" fill="#ffd978" />
      <path d="M0 124h240v26H0z" fill="#7fc0a0" />
      <circle cx="82" cy="102" r="25" fill="#ffffff" fillOpacity=".5" stroke="#2a1a4a" strokeWidth="6" /><circle cx="158" cy="102" r="25" fill="#ffffff" fillOpacity=".5" stroke="#2a1a4a" strokeWidth="6" />
      <path d="M82 102 100 64h46l-28 38ZM100 64l18 38M158 102 142 50h14" stroke="#1f6fc4" strokeWidth="6.5" {...line} />
      <path d="M88 58h24" stroke="#8a4b33" strokeWidth="9" {...line} /><circle cx="118" cy="102" r="6" fill="#ffc83d" />
    </>
  ),
  "loi-cam-on-nho": (
    <>
      <Bg c="#ffdfbf" />
      <path d="M120 52c-10-22-38-12-32 8 4 12 18 20 32 30 14-10 28-18 32-30 6-20-22-30-32-8Z" fill="#e2588f" />
      <path d="M100 48c-4 2-6 5-5 10" stroke="#ffc1d8" strokeWidth="6" {...line} />
      <path d="M60 104h120c-2 24-18 34-60 34s-58-10-60-34Z" fill="#ffffff" /><path d="M72 104c10-14 86-14 96 0Z" fill="#fff3df" stroke="#f0dcc4" strokeWidth="3" />
      <path d="M66 116c26 8 82 8 108 0" stroke="#e0701c" strokeWidth="5" {...line} />
    </>
  ),
  "xep-hang": (
    <>
      <Bg c="#ffdfbf" />
      <path d="M0 126h240v24H0z" fill="#e8b07c" />
      <path d="M18 130c0-28 6-38 20-38s20 10 20 38Z" fill="#8f6fe8" /><circle cx="38" cy="78" r="15" fill="#2a1a3a" />
      <path d="M64 130c0-28 6-40 20-40s20 12 20 40Z" fill="#2f86d8" /><circle cx="84" cy="74" r="16" fill="#4a2c22" />
      <path d="M110 130c0-34 6-46 20-46s20 12 20 46Z" fill="#ffffff" /><circle cx="130" cy="67" r="16" fill="#2a1a3a" />
      <path d="M158 62h82v68h-82z" fill="#c8693a" /><path d="M170 74h70v28h-70z" fill="#fff3df" /><path d="M150 62c0-14 8-26 16-26h74v26Z" fill="#e0503f" /><path d="M176 36h20v26h-20zM216 36h20v26h-20z" fill="#ffffff" />
    </>
  ),
  "lang-nghe": (
    <>
      <Bg c="#ffdfbf" />
      <path d="M72 92V74c0-62 96-62 96 0v18" stroke="#5b36e0" strokeWidth="11" {...line} />
      <rect x="58" y="78" width="28" height="44" rx="13" fill="#e0701c" /><rect x="154" y="78" width="28" height="44" rx="13" fill="#e0701c" />
      <path d="M102 92v12M114 80v36M126 86v24M138 94v8" stroke="#ffffff" strokeWidth="7" {...line} />
    </>
  ),
  "rua-bien": (
    <>
      <Bg c="#bfe9f5" />
      <path d="M0 26c30-10 60 10 90 0s60 10 90 0 40 4 60 0v124H0Z" fill="#4fb3d9" />
      <path d="M0 128c60-14 180-14 240 0v22H0Z" fill="#f3d9a0" />
      <path d="M96 60C84 40 70 38 62 44c4 16 16 26 32 30ZM98 96c-10 6-18 16-16 24 14 0 26-8 30-18ZM146 58c4-16 14-22 24-20 2 14-6 26-18 32Z" fill="#6fb84f" />
      <path d="M156 74c12-12 30-6 30 8s-20 16-32 6Z" fill="#8fce6b" /><circle cx="176" cy="78" r="3" fill="#1c1240" />
      <ellipse cx="122" cy="80" rx="39" ry="28" fill="#2f7a4a" /><path d="m122 62 16 9v18l-16 9-16-9V71ZM106 71l-16-5M138 71l12-6M138 89l12 6M106 89l-15 6M122 62v-9M122 98v9" stroke="#a5d88a" strokeWidth="4" {...line} />
      <circle cx="198" cy="54" r="5" fill="#ffffff" fillOpacity=".7" /><circle cx="208" cy="40" r="3.5" fill="#ffffff" fillOpacity=".7" />
    </>
  ),
  "rung-ngap-man": (
    <>
      <Bg c="#d3f3e6" />
      <path d="M0 98h240v52H0z" fill="#4fa9c4" />
      <path d="M120 88V52M120 80c-22 6-32 24-34 48M120 80c22 6 32 24 34 48M120 86c-10 10-14 24-14 44M120 86c10 10 14 24 14 44M120 88v44" stroke="#8a5a3c" strokeWidth="6.5" {...line} />
      <path d="M74 58c-14-18 6-36 22-28 8-20 42-20 50 0 18-8 34 12 20 28-10 12-26 8-46 8s-36 4-46-8Z" fill="#2f9a68" /><path d="M94 46c6-8 14-10 22-8M132 52c6-6 12-6 18-4" stroke="#7fd0a4" strokeWidth="5" {...line} />
      <path d="M12 98c0-26 40-26 46 0ZM184 98c4-28 48-28 56 0Z" fill="#54b586" />
      <path d="M34 118h26M176 122h34M100 142h40" stroke="#bfe9f5" strokeWidth="4" {...line} />
    </>
  ),
  "ngoi-nha-dung-tren-cot": (
    <>
      <Bg c="#c8f0e2" />
      <path d="M0 78c50-34 90-30 130-8 40-20 80-14 110 4v76H0Z" fill="#7fc79a" /><path d="M0 128h240v22H0z" fill="#5a9f6a" />
      <path d="M78 96v38M106 96v38M134 96v38M162 96v38" stroke="#7a4f2f" strokeWidth="7" {...line} />
      <path d="M72 66h96v32H72z" fill="#d99a5c" /><path d="M56 70 82 28h76l26 42Z" fill="#8a5a3c" /><path d="M68 62h104M76 48h88" stroke="#b57b54" strokeWidth="4" {...line} />
      <path d="M112 74h16v24h-16z" fill="#5c3a24" /><path d="M84 76h14v12H84zM142 76h14v12h-14z" fill="#ffe7a8" />
      <path d="m118 100-22 34M130 100l-22 34M124 106h-10M116 117h-10" stroke="#5c3a24" strokeWidth="4" {...line} />
    </>
  ),
  "cay-tre-trong-gio": (
    <>
      <Bg c="#cdeee6" />
      <path d="M10 40h44c12 0 12-16 0-14M16 60h30M150 116h52c12 0 12 16 0 14" stroke="#ffffff" strokeWidth="6" {...line} />
      <path d="M84 150c0-54 18-96 58-122M108 150c0-44 16-78 54-98M132 150c0-32 14-56 44-72" stroke="#5faa4a" strokeWidth="10" {...line} />
      <path d="m81 116 9 2M89 86l9 4M104 58l8 6M105 118l9 2M116 88l8 5M130 122l8 3" stroke="#2f7a34" strokeWidth="4" {...line} />
      <path d="M142 28c14-8 28-8 40 0-14 6-28 8-40 0ZM162 52c14-6 28-4 38 4-14 6-28 6-38-4ZM176 78c12-6 24-4 34 4-12 6-26 6-34-4ZM106 58c10-10 22-14 36-10-10 10-22 14-36 10ZM120 90c10-8 22-10 32-6-10 8-20 10-32 6Z" fill="#3d9150" />
    </>
  ),
  "dom-dom-phat-sang": (
    <>
      <Bg c="#1f2a5c" />
      <circle cx="104" cy="88" r="38" fill="#e9f77a" fillOpacity=".25" /><circle cx="102" cy="90" r="24" fill="#e9f77a" fillOpacity=".4" />
      <path d="M36 150c0-30 6-44 16-58M200 150c0-34-6-50-18-66M214 150c0-20 4-32 12-42" stroke="#3d8f6a" strokeWidth="7" {...line} />
      <path d="M124 66c-18-20-34-24-46-16 4 16 20 24 42 22ZM136 62c-6-24 2-36 16-40 8 14 4 30-10 44Z" fill="#cfe0ff" fillOpacity=".85" />
      <g transform="rotate(-32 126 76)"><ellipse cx="128" cy="76" rx="21" ry="12" fill="#5a3f2f" /><ellipse cx="100" cy="76" rx="16" ry="11" fill="#f4f06a" /><circle cx="152" cy="76" r="10" fill="#e0503f" /></g>
      <path d="M154 56c4-8 10-10 16-8M156 62c8-2 14 0 16 6" stroke="#cfe0ff" strokeWidth="3" {...line} />
      <path d="M46 34h.1M196 40h.1M176 118h.1M66 124h.1" stroke="#e9f77a" strokeWidth="8" {...line} />
    </>
  ),
  "ga-mai-dao-trung": (
    <>
      <Bg c="#c8f0e2" />
      <path d="M0 128h240v22H0z" fill="#c9a06a" />
      <path d="M72 62C56 50 56 36 62 28c10 4 20 16 24 28 14 10 32 8 44-8 2-22 30-26 36-6l12 7-12 5c0 34-8 56-44 58-34 0-50-20-50-50Z" fill="#e08a3c" />
      <path d="M92 72c8 20 30 22 42 6-12-4-28-8-42-6Z" fill="#b8622a" />
      <path d="M140 32c-2-10 6-12 8-6 2-8 12-6 10 4" fill="#d9432f" /><path d="M166 56c4 6 2 12-4 12s-6-6 4-12Z" fill="#d9432f" /><circle cx="154" cy="42" r="3" fill="#1c1240" />
      <ellipse cx="96" cy="114" rx="13" ry="16" fill="#fff6e6" /><ellipse cx="122" cy="116" rx="13" ry="16" fill="#ffffff" /><ellipse cx="148" cy="114" rx="13" ry="16" fill="#fff6e6" />
      <path d="M60 120c30 14 90 14 120 0l-10 22H70Z" fill="#a8743c" /><path d="m66 128 28 8M88 126l34 12M118 138l34-12M148 136l26-8" stroke="#e0b878" strokeWidth="4" {...line} />
    </>
  ),
  "giac-ngu-va-tri-nho": (
    <>
      <Bg c="#2b2f7e" />
      <path d="M176 18a22 22 0 1 0 18 34 18 18 0 0 1-18-34Z" fill="#ffeeb0" />
      <path d="M52 34h.1M88 20h.1M210 84h.1M40 70h.1" stroke="#ffffff" strokeWidth="5" {...line} />
      <path d="M116 26h18l-18 20h18M144 44h12l-12 14h12" stroke="#b9c4ff" strokeWidth="5" {...line} />
      <path d="M44 72v68M198 104v36" stroke="#a8683a" strokeWidth="9" {...line} />
      <path d="M50 112h146v20H50z" fill="#d9703f" /><rect x="54" y="88" width="54" height="24" rx="11" fill="#ffffff" />
      <circle cx="90" cy="82" r="18" fill="#f3bf95" /><path d="M72 82c-2-24 34-26 36-4-10-6-24-6-36 4Z" fill="#1c1240" /><path d="M84 86c2 2 5 2 7 0M96 86c2 2 5 2 7 0" stroke="#6a3f2a" strokeWidth="2.5" {...line} />
      <path d="M106 116c0-24 20-30 44-30 28 0 46 8 46 30Z" fill="#5fa8e8" /><path d="M128 114c0-12 4-20 8-26M160 114c0-12 2-20 4-26" stroke="#a9d6ff" strokeWidth="4" {...line} />
    </>
  ),
  "vi-sao-muoi-giu-duoc-ca": (
    <>
      <Bg c="#c8f0e2" />
      <path d="M0 122h240v28H0z" fill="#c08a5c" />
      <path d="M98 12h44l6 26H92Z" fill="#ffffff" /><path d="M96 38h48" stroke="#3f7fd0" strokeWidth="7" {...line} />
      <path d="M100 52h.1M116 48h.1M132 54h.1M108 62h.1M124 64h.1M142 62h.1M92 66h.1" stroke="#ffffff" strokeWidth="6" {...line} />
      <path d="M64 98c18-26 66-28 88-4l26-18c-4 14-4 28 0 42l-26-18c-24 24-70 22-88-2Z" fill="#4a90c2" />
      <path d="M94 80c-8 12-8 24 0 36" stroke="#2f6a96" strokeWidth="4" {...line} /><circle cx="80" cy="94" r="4" fill="#1c1240" />
      <path d="M108 92c4 3 8 3 12 0M124 98c4 3 8 3 12 0M108 106c4 3 8 3 12 0" stroke="#a9d6f0" strokeWidth="4" {...line} />
      <path d="M44 126c30-8 122-8 152 0Z" fill="#ffffff" />
    </>
  ),
};
