"""Dựng tiếng cô Mây, thầy Phong từ kịch bản bằng VieNeu-TTS (Apache-2.0, chạy trên máy, không gửi gì ra ngoài).

    uv venv --python 3.12 /tmp/vieneu && VIRTUAL_ENV=/tmp/vieneu uv pip install vieneu mlx-whisper
    /tmp/vieneu/bin/python web/scripts/dung-giong.py                      # câu nào thiếu hoặc vừa sửa chữ thì dựng
    /tmp/vieneu/bin/python web/scripts/dung-giong.py dong-hanh --giong bac-nu --lai chao,kq-tot

Đọc `web/public/giang/<bài>/bai.json` và `web/src/giong.json`, ghi `<bài>/<giọng>/<câu>.m4a` cùng `nhip.json`
(số giây, độ mở miệng mỗi 50 ms, giờ bắt đầu từng dòng thơ). Mỗi câu được máy chép lại rồi so với kịch bản, lệch
nhiều thì dựng lại, tối đa ba lần. Máy chỉ kiểm được đúng lời: hay hay dở phải có người nghe. Cần macOS (afconvert).
"""
import argparse, difflib, hashlib, json, os, re, subprocess, tempfile, unicodedata, wave
from pathlib import Path

import mlx_whisper
import numpy as np
from scipy.signal import butter, sosfiltfilt
from vieneu import Vieneu

WEB = Path(__file__).resolve().parent.parent
GIANG = WEB / "public/giang"
SR = 48_000
XUNG = {"nu": {"cô": "cô", "Cô": "Cô", "Tên": "Mây"}, "nam": {"cô": "thầy", "Cô": "Thầy", "Tên": "Phong"}}
NGHE = os.environ.get("NGHE", "mlx-community/whisper-large-v3-turbo")


def clips(x):
    """Mọi câu nói trong kịch bản: chỗ nào có cả `id` và `loi` là một câu, nằm sâu tới đâu cũng tính."""
    if isinstance(x, dict):
        if isinstance(x.get("loi"), str) and "id" in x:
            yield x
        x = list(x.values())
    if isinstance(x, list):
        for v in x:
            yield from clips(v)


def spoken(s):
    return re.sub('[“”"]', "", s)


def stamp(s):
    """Dấu của lời đã đọc: sửa chữ trong kịch bản thì dấu lệch, câu đó tự được dựng lại."""
    return hashlib.sha1(spoken(s).encode()).hexdigest()[:8]


def norm(s):
    return re.sub(r"[^\w ]+", " ", unicodedata.normalize("NFC", s).lower()).split()


def trim(a):
    n = SR // 100
    loud = [i for i in range(0, len(a) - n, n) if np.sqrt((a[i : i + n] ** 2).mean()) > 0.008]
    return a[max(0, loud[0] - 3 * n) : loud[-1] + 8 * n] if loud else a


def soft(a):
    """Kiểu xuất đã chọn bằng tai trên điện thoại (2027-01-01): bỏ tiếng ù dưới 90 Hz, âm gió s, x, ch vọt lên thì hạ riêng dải đó."""
    a = sosfiltfilt(butter(2, 90, "highpass", fs=SR, output="sos"), a)
    hi = sosfiltfilt(butter(4, [5000, 10000], "bandpass", fs=SR, output="sos"), a)
    env = np.sqrt(sosfiltfilt(butter(2, 40, fs=SR, output="sos"), hi**2).clip(1e-12))
    return (a - hi + hi * np.minimum(1, (0.035 / env) ** 0.6)).astype(np.float32)


def speak(tts, loi, voice, rest):
    """Bài đọc dựng từng câu rồi ghép, nên biết chính xác giây bắt đầu mỗi câu."""
    parts, starts, at = [], [], 0
    lines = loi.split("\n")
    for i, line in enumerate(lines):
        a = soft(trim(np.asarray(tts.infer(line, voice=voice), dtype=np.float32).ravel()))
        starts.append(round(at / SR, 2))
        parts.append(a)
        at += len(a)
        if i < len(lines) - 1:
            parts.append(np.zeros(int(rest * SR), np.float32))
            at += len(parts[-1])
    a = np.concatenate(parts)
    voiced = a[np.abs(a) > 0.01]
    a = a * (0.11 / (np.sqrt((voiced**2).mean()) or 1))  # sáu giọng to như nhau
    return np.clip(a, -0.98, 0.98), starts if len(lines) > 1 else None


def match(a, loi):
    x = np.interp(np.arange(0, len(a), 3), np.arange(len(a)), a).astype(np.float32)
    heard = mlx_whisper.transcribe(x, path_or_hf_repo=NGHE, language="vi", temperature=0.0)["text"]
    return difflib.SequenceMatcher(None, norm(loi), norm(heard)).ratio(), heard.strip()


def mouth(a):
    n = SR // 20
    rms = [float(np.sqrt((a[i : i + n] ** 2).mean())) for i in range(0, len(a), n)]
    top = sorted(rms)[int(len(rms) * 0.97)] or 1
    return "".join(str(min(9, int(9 * (v / top) ** 0.7))) for v in rms)


def save(a, path):
    with tempfile.NamedTemporaryFile(suffix=".wav") as f:
        with wave.open(f.name, "wb") as w:
            w.setnchannels(1); w.setsampwidth(2); w.setframerate(SR)
            w.writeframes((a * 32767).astype("<i2").tobytes())
        subprocess.run(["afconvert", "-f", "m4af", "-d", "aac@48000", "-b", "96000", f.name, str(path)], check=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("bai", nargs="*", default=sorted(p.parent.name for p in GIANG.glob("*/bai.json")))
    ap.add_argument("--giong", default="")
    ap.add_argument("--lai", default="", help="các câu dựng lại dù đã có")
    o = ap.parse_args()
    voices = [v for v in json.loads((WEB / "src/giong.json").read_text()) if not o.giong or v["id"] in o.giong.split(",")]
    tts = Vieneu()
    low = []
    for slug in o.bai:
        bai = json.loads((GIANG / slug / "bai.json").read_text())
        for v in voices:
            out = GIANG / slug / v["id"]
            out.mkdir(exist_ok=True)
            f = out / "nhip.json"
            nhip = json.loads(f.read_text()) if f.exists() else {}
            for c in clips(bai):
                if nhip.get(c["id"], {}).get("chu") == stamp(c["loi"]) and c["id"] not in o.lai.split(","):
                    continue
                loi = re.sub(r"\{(.+?)\}", lambda m: XUNG[v["gioi"]][m[1]], spoken(c["loi"]))
                best = None
                for _ in range(3):
                    a, starts = speak(tts, loi, v["vieneu"], c.get("nghi", 0.5))
                    r, heard = match(a, loi)
                    if best is None or r > best[0]:
                        best = (r, a, starts, heard)
                    if r >= 0.95:
                        break
                r, a, starts, heard = best
                save(a, out / f"{c['id']}.m4a")
                nhip[c["id"]] = {"dai": round(len(a) / SR, 2), "mieng": mouth(a), "chu": stamp(c["loi"]), **({"dong": starts} if starts else {})}
                f.write_text(json.dumps(nhip, ensure_ascii=False, separators=(",", ":")))
                if r < 0.95:
                    low.append((slug, v["id"], c["id"], round(r, 2), heard))
            print(slug, v["id"], len(nhip), "câu", round(sum(x["dai"] for x in nhip.values())), "giây", flush=True)
    print("Cần người nghe lại (máy chép lệch):")
    for x in low:
        print("  ", *x)


if __name__ == "__main__":
    main()
