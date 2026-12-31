"""Thu sẵn tiếng cô cho phần chữa bài (danh sách do `thu-tieng --thieu` của máy chủ ghi ra). Chạy trên máy, không gửi gì ra ngoài.

    nice /tmp/vieneu/bin/python giong/thu-san.py /tmp/tieng.json /tmp/tieng [--toi-da 20]

Mỗi lời thành một tệp `<khoá>.mp3`; đã có tệp thì bỏ qua, nên dừng giữa chừng rồi chạy lại được. Máy chép lại từng lời rồi
so với chữ, lệch thì thu lại, tối đa ba lần. Lời vẫn còn lệch ghi vào `nghe-lai.json` để người nghe lại.
"""
import argparse, importlib.util, json, re, time
from pathlib import Path

import numpy as np
import soundfile as sf

spec = importlib.util.spec_from_file_location("dung", Path(__file__).resolve().parent.parent / "web/scripts/dung-giong.py")
dung = importlib.util.module_from_spec(spec)
spec.loader.exec_module(dung)


def plain(loi):
    """Bỏ dấu chỉ để nhìn: ngoặc kép, dấu ba chấm giữa câu."""
    s = re.sub(r"\s*…\s*([,.])", r"\1", dung.spoken(loi))
    return re.sub(r"\s+", " ", re.sub(r"…", ",", s)).strip()


ap = argparse.ArgumentParser()
ap.add_argument("danh_sach", type=Path)
ap.add_argument("ra", type=Path)
ap.add_argument("--toi-da", type=int, default=0)
o = ap.parse_args()
ds = json.loads(o.danh_sach.read_text())
voice = next(v["vieneu"] for v in json.loads((dung.WEB / "src/giong.json").read_text()) if v["id"] == ds["giong"])
o.ra.mkdir(parents=True, exist_ok=True)
lai = o.ra / "nghe-lai.json"
low = json.loads(lai.read_text()) if lai.exists() else {}
todo = [x for x in ds["loi"] if not (o.ra / f"{x['khoa']}.mp3").exists()]
if o.toi_da:
    todo = todo[: o.toi_da]
tts = dung.Vieneu()
t0, giay = time.time(), 0.0
for n, x in enumerate(todo, 1):
    loi, best = plain(x["loi"]), None
    for _ in range(3):
        a, _starts = dung.speak(tts, loi, voice, 0)
        r, heard = dung.match(a, loi)
        if best is None or r > best[0]:
            best = (r, a, heard)
        if r >= 0.95:
            break
    r, a, heard = best
    tmp = o.ra / f"{x['khoa']}.tmp"
    sf.write(tmp, a[::2], dung.SR // 2, format="MP3")
    tmp.rename(tmp.with_suffix(".mp3"))
    giay += len(a) / dung.SR
    if r < 0.95:
        low[x["khoa"]] = {"loi": x["loi"], "may_nghe": heard, "khop": round(r, 2)}
        lai.write_text(json.dumps(low, ensure_ascii=False, indent=1))
    if n % 50 == 0 or n == len(todo):
        print(f"{n}/{len(todo)} lời, {giay:.0f} giây tiếng, chạy {time.time() - t0:.0f} giây, {len(low)} lời cần nghe lại", flush=True)
