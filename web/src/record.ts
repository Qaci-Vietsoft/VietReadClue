import type { Beat } from "./giang";

const RATE = 16_000;
const MAX_MS = 20_000;

/** Độ to từng 50 ms (0–9) của một đoạn tiếng, để miệng thầy cô ảo mở theo. Cùng cách tính với `scripts/dung-giong.py`. */
export function beatOf(samples: Float32Array, rate: number): Beat {
  const n = Math.round(rate / 20);
  const rms: number[] = [];
  for (let i = 0; i < samples.length; i += n) {
    let sum = 0;
    const end = Math.min(i + n, samples.length);
    for (let k = i; k < end; k++) sum += samples[k] ** 2;
    rms.push(Math.sqrt(sum / (end - i)));
  }
  const top = [...rms].sort((a, b) => a - b)[Math.floor(rms.length * 0.97)] || 1;
  return { dai: samples.length / rate, mieng: rms.map((v) => Math.min(9, Math.floor(9 * (v / top) ** 0.7))).join("") };
}

export const toPcm16 = (samples: Float32Array) => Int16Array.from(samples, (v) => Math.max(-1, Math.min(1, v)) * 32767);

/** Tải lời vừa trả lời thành tiếng, kèm nhịp miệng. Không có tiếng thì trả `null`, em vẫn đọc được chữ. */
export async function loadVoice(from: string | (() => Promise<Response>)): Promise<{ url: string; beat: Beat } | null> {
  try {
    const r = await (typeof from === "string" ? fetch(from) : from());
    if (!r.ok) return null;
    const bytes = await r.arrayBuffer();
    const blob = URL.createObjectURL(new Blob([bytes], { type: "audio/mpeg" }));
    const buf = await new OfflineAudioContext(1, 1, 24_000).decodeAudioData(bytes.slice(0));
    return { url: blob, beat: beatOf(buf.getChannelData(0), buf.sampleRate) };
  } catch {
    return null;
  }
}

export const canRecord = () => typeof MediaRecorder !== "undefined" && !!navigator.mediaDevices?.getUserMedia;

/** Thu câu hỏi em nói, tối đa 20 giây. Gọi `stop()` để kết thúc; `pcm` là tiếng 16 kHz, micro tắt ngay sau đó. */
export async function startRecording(): Promise<{ stop: () => void; pcm: Promise<Int16Array> }> {
  const stream = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: true, noiseSuppression: true } });
  const rec = new MediaRecorder(stream);
  const parts: Blob[] = [];
  rec.ondataavailable = (e) => parts.push(e.data);
  const ended = new Promise<void>((done) => { rec.onstop = () => done(); });
  const timer = setTimeout(() => rec.state !== "inactive" && rec.stop(), MAX_MS);
  rec.start();
  const pcm = ended.then(async () => {
    clearTimeout(timer);
    stream.getTracks().forEach((t) => t.stop());
    const bytes = await new Blob(parts, { type: rec.mimeType }).arrayBuffer();
    // Ngữ cảnh 16 kHz nên trình duyệt tự đổi tần số khi giải mã.
    const buf = await new OfflineAudioContext(1, 1, RATE).decodeAudioData(bytes);
    return toPcm16(buf.getChannelData(0));
  });
  return { stop: () => rec.state !== "inactive" && rec.stop(), pcm };
}

