"""Máy đọc và máy nghe của ReadClue: VieNeu-TTS đọc, Whisper chép lời. Chỉ nghe trong mạng riêng, không lưu gì.

    /tmp/vieneu/bin/python giong/may-giong.py            # 127.0.0.1:8099, rồi đặt READCLUE_VOICE_URL=http://127.0.0.1:8099

POST /doc  {"giong": "bac-nu", "loi": "..."} -> audio/mpeg
POST /nghe?bai=<chữ trong bài>  PCM 16 bit, 16 kHz, một kênh     -> {"chu": "..."}

Cài như `web/scripts/dung-giong.py`. Phần nghe dùng mlx-whisper nên chỉ chạy trên máy Mac chip M; lên máy chủ Linux
thì thay bằng faster-whisper ở hàm `hear`.
"""
import io, json, os, sys, threading, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlsplit

import mlx_whisper
import numpy as np
import soundfile as sf
from vieneu import Vieneu

VOICES = {v["id"]: v["vieneu"] for v in json.loads((Path(__file__).resolve().parent.parent / "web/src/giong.json").read_text())}
NGHE = os.environ.get("NGHE", "mlx-community/whisper-large-v3-turbo")
SR = 48_000
tts = Vieneu()
speaking, hearing = threading.Lock(), threading.Lock()


def read(loi, giong):
    with speaking:
        a = np.asarray(tts.infer(loi, voice=VOICES[giong]), dtype=np.float32).ravel()
    voiced = a[np.abs(a) > 0.01]
    a = np.clip(a * (0.11 / (np.sqrt((voiced**2).mean()) if len(voiced) else 1)), -0.98, 0.98)
    out = io.BytesIO()
    sf.write(out, a[::2], SR // 2, format="MP3")
    return out.getvalue()


def hear(pcm, bai):
    x = np.frombuffer(pcm, dtype="<i2").astype(np.float32) / 32768
    if np.sqrt((x**2).mean()) < 0.003:  # im lặng: Whisper hay bịa chữ
        return ""
    with hearing:
        r = mlx_whisper.transcribe(x, path_or_hf_repo=NGHE, language="vi", temperature=0.0, condition_on_previous_text=False,
                                  initial_prompt=f"{bai} Cô ơi, em hỏi về bài này ạ." if bai else None)
    return " ".join(s["text"].strip() for s in r["segments"] if s["no_speech_prob"] < 0.6)


class Handler(BaseHTTPRequestHandler):
    def reply(self, code, kind, body):
        self.send_response(code)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        n = int(self.headers.get("Content-Length") or 0)
        if not 0 < n <= 1_000_000:
            return self.reply(413, "text/plain", b"")
        data = self.rfile.read(n)
        t = time.time()
        url = urlsplit(self.path)
        try:
            if url.path == "/doc":
                d = json.loads(data)
                if d["giong"] not in VOICES or not 0 < len(d["loi"]) <= 700:
                    return self.reply(400, "text/plain", b"")
                self.reply(200, "audio/mpeg", read(d["loi"], d["giong"]))
            elif url.path == "/nghe":
                self.reply(200, "application/json", json.dumps({"chu": hear(data, parse_qs(url.query).get("bai", [""])[0][:500])}).encode())
            else:
                self.reply(404, "text/plain", b"")
        except Exception as e:  # không in lời hay tiếng ra nhật ký
            print("lỗi", type(e).__name__, file=sys.stderr, flush=True)
            self.reply(500, "text/plain", b"")
        print(url.path, round(time.time() - t, 2), "giây", flush=True)

    def log_message(self, *_):
        pass


if __name__ == "__main__":
    read("Xin chào.", next(iter(VOICES)))
    host, port = os.environ.get("GIONG_ADDR", "127.0.0.1:8099").rsplit(":", 1)
    print("máy giọng sẵn sàng", host, port, flush=True)
    ThreadingHTTPServer((host, int(port)), Handler).serve_forever()
