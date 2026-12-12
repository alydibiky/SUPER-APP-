// Test only (scripts/test_video_engine.cjs): a source video where every frame carries its number as 10 black/white
// blocks, and a tone with a silence at 4.0–5.5 s.
import { ArrayBufferTarget, Muxer } from "mp4-muxer";

export async function makeSource(W = 640, H = 360, FPS = 30, SECS = 10): Promise<ArrayBuffer> {
  const target = new ArrayBufferTarget();
  const mux = new Muxer({ target, fastStart: "in-memory", video: { codec: "avc", width: W, height: H, frameRate: FPS }, audio: { codec: "opus", sampleRate: 48000, numberOfChannels: 2 } });
  let err: unknown = null;
  const enc = new VideoEncoder({ output: (c, m) => mux.addVideoChunk(c, m), error: (e) => { err = e; } });
  enc.configure({ codec: "avc1.640028", width: W, height: H, bitrate: 2e6, framerate: FPS, avc: { format: "avc" } });
  const cv = new OffscreenCanvas(W, H), c = cv.getContext("2d")!;
  for (let i = 0; i < FPS * SECS; i++) {
    c.fillStyle = "#406080"; c.fillRect(0, 0, W, H);
    for (let b = 0; b < 10; b++) { c.fillStyle = (i >> b) & 1 ? "#fff" : "#000"; c.fillRect(280, b * 36, 80, 36); }
    const f = new VideoFrame(cv, { timestamp: Math.round((i * 1e6) / FPS), duration: Math.round(1e6 / FPS) });
    enc.encode(f, { keyFrame: i % 60 === 0 }); f.close();
  }
  await enc.flush();
  const aenc = new AudioEncoder({ output: (c2, m) => mux.addAudioChunk(c2, m), error: (e) => { err = e; } });
  aenc.configure({ codec: "opus", sampleRate: 48000, numberOfChannels: 2, bitrate: 96000 });
  const N = 48000 * SECS;
  for (let i = 0; i < N; i += 960) {
    const d = new Float32Array(960 * 2);
    for (let k = 0; k < 960; k++) { const t = (i + k) / 48000; const v = t >= 4.0 && t < 5.5 ? 0 : 0.3 * Math.sin(2 * Math.PI * 440 * t); d[k] = v; d[960 + k] = v; }
    const a = new AudioData({ format: "f32-planar", sampleRate: 48000, numberOfFrames: 960, numberOfChannels: 2, timestamp: Math.round((i / 48000) * 1e6), data: d });
    aenc.encode(a); a.close();
  }
  await aenc.flush();
  if (err) throw err;
  mux.finalize();
  return target.buffer;
}
