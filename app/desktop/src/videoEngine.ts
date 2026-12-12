// VI1/VI2 the video engine (Ali's V1: Windows' own engine through the browser engine, no FFmpeg): read the MP4
// (mp4box.js, BSD-3), decode with WebCodecs (Windows Media Foundation underneath in WebView2), keep the planned parts,
// crop to the platform's frame, draw the logo / subtitles / texts, encode H.264 + AAC (Opus where AAC can't be made),
// write the new MP4 (mp4-muxer, MIT). The plan itself is checked in Rust (video_plan.rs); this file only carries it out.
import { createFile, DataStream, Endianness, MP4BoxBuffer, type Movie, type Sample } from "mp4box";
import { ArrayBufferTarget, Muxer } from "mp4-muxer";

export interface Part { from: number; to: number }
export interface Cue { from: number; to: number; text: string }
export interface Size { w: number; h: number; kbps: number }
export interface Edit {
  parts: Part[]; total: number; size: Size | null; subtitles: Cue[]; logo: string; texts: Cue[]; music: boolean; understood: string[];
  /** the part of the source picture that fills the frame (from video_plan::cover) */
  crop?: [number, number, number, number] | null;
}
export interface Info { duration: number; width: number; height: number; fps: number; hasAudio: boolean; videoCodec: string; audioCodec: string }

interface Track { id: number; codec: string; timescale: number; samples: Sample[]; description?: Uint8Array; width: number; height: number; sampleRate: number; channels: number }
interface Parsed { info: Info; video: Track; audio: Track | null }

/** The codec's set-up bytes (avcC / hvcC / vpcC / av1C) as WebCodecs wants them. */
function description(file: ReturnType<typeof createFile>, id: number): Uint8Array | undefined {
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const entry: any = (file.getTrackById(id) as any).mdia.minf.stbl.stsd.entries[0];
  const box = entry.avcC ?? entry.hvcC ?? entry.vpcC ?? entry.av1C;
  if (!box) return undefined;
  const s = new DataStream(undefined, 0, Endianness.BIG_ENDIAN);
  box.write(s);
  return new Uint8Array(s.buffer as ArrayBuffer, 8);
}

/** Read the MP4: its tracks and every sample (in decode order). */
export async function parse(bytes: ArrayBuffer): Promise<Parsed> {
  const file = createFile();
  const tracks = new Map<number, Track>();
  let movie: Movie | null = null;
  file.onReady = (m) => {
    movie = m;
    for (const t of m.tracks) {
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      const a = t as any;
      tracks.set(t.id, { id: t.id, codec: t.codec, timescale: t.timescale, samples: [], description: description(file, t.id), width: a.video?.width ?? 0, height: a.video?.height ?? 0, sampleRate: a.audio?.sample_rate ?? 0, channels: a.audio?.channel_count ?? 0 });
      file.setExtractionOptions(t.id, undefined, { nbSamples: 100_000 });
    }
    file.start();
  };
  file.onSamples = (id, _u, samples) => { tracks.get(id)?.samples.push(...samples); };
  const buf = MP4BoxBuffer.fromArrayBuffer(bytes.slice(0), 0);
  file.appendBuffer(buf, true);
  file.flush();
  if (!movie) throw new Error("not_a_video");
  const m = movie as Movie;
  const vt = m.videoTracks[0];
  if (!vt) throw new Error("no_picture");
  const video = tracks.get(vt.id)!;
  const at = m.audioTracks[0];
  const audio = at ? tracks.get(at.id) ?? null : null;
  const dur = video.samples.length ? Math.max(...video.samples.map((s) => (s.cts + s.duration) / video.timescale)) : m.duration / m.timescale;
  const fps = video.samples.length / Math.max(dur, 0.001);
  return { info: { duration: dur, width: video.width, height: video.height, fps, hasAudio: !!audio, videoCodec: video.codec, audioCodec: audio?.codec ?? "" }, video, audio };
}

export async function probe(bytes: ArrayBuffer): Promise<Info> { return (await parse(bytes)).info; }

/** The sound, decoded once at 48 kHz stereo (the browser engine's own decoder). */
async function sound(bytes: ArrayBuffer): Promise<AudioBuffer | null> {
  try { return await new OfflineAudioContext(2, 1, 48000).decodeAudioData(bytes.slice(0)); } catch { return null; }
}

/** Loudness every `step` seconds (0..1), for finding silences (video_plan::silences). */
export async function loudness(bytes: ArrayBuffer, step = 0.05): Promise<{ rms: number[]; step: number }> {
  const a = await sound(bytes);
  if (!a) return { rms: [], step };
  const n = Math.floor(a.duration / step);
  const per = Math.max(1, Math.floor(a.sampleRate * step));
  const ch = Array.from({ length: a.numberOfChannels }, (_, i) => a.getChannelData(i));
  const rms: number[] = [];
  for (let k = 0; k < n; k++) {
    let s = 0;
    for (const c of ch) for (let i = k * per; i < (k + 1) * per && i < c.length; i++) s += c[i] * c[i];
    rms.push(Math.sqrt(s / (per * ch.length)));
  }
  return { rms, step };
}

/** Where a source time lands in the new video (null = cut out). */
export function mapTime(t: number, parts: Part[]): number | null {
  let at = 0;
  for (const p of parts) { if (t >= p.from - 1e-6 && t < p.to - 1e-6) return at + (t - p.from); at += p.to - p.from; }
  return null;
}

const isArabic = (s: string) => /[؀-ۿ]/.test(s);

function wrap(ctx: OffscreenCanvasRenderingContext2D, text: string, max: number): string[] {
  const out: string[] = [];
  let line = "";
  for (const w of text.split(/\s+/)) { const t = line ? line + " " + w : w; if (ctx.measureText(t).width > max && line) { out.push(line); line = w; } else line = t; }
  if (line) out.push(line);
  return out.slice(0, 3);
}

function caption(ctx: OffscreenCanvasRenderingContext2D, W: number, H: number, text: string, top: boolean) {
  const size = Math.round(Math.min(W, H) * (top ? 0.07 : 0.055));
  ctx.font = `600 ${size}px "IBM Plex Sans Arabic", "IBM Plex Sans", sans-serif`;
  ctx.direction = isArabic(text) ? "rtl" : "ltr";
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  const lines = wrap(ctx, text, W * 0.86);
  const lh = size * 1.3;
  const y0 = top ? H * 0.08 : H * 0.86 - (lines.length - 1) * lh;
  const wmax = Math.max(...lines.map((l) => ctx.measureText(l).width));
  ctx.fillStyle = "rgba(0,0,0,0.55)";
  ctx.fillRect(W / 2 - wmax / 2 - size * 0.4, y0 - lh / 2, wmax + size * 0.8, lh * lines.length);
  ctx.fillStyle = "#fff";
  lines.forEach((l, i) => ctx.fillText(l, W / 2, y0 + i * lh));
}

async function videoCodec(W: number, H: number, kbps: number, fps: number): Promise<{ cfg: VideoEncoderConfig; mux: "avc" | "vp9" }> {
  for (const [codec, mux] of [["avc1.640028", "avc"], ["avc1.4d0028", "avc"], ["avc1.640033", "avc"], ["vp09.00.40.08", "vp9"]] as const) {
    const cfg: VideoEncoderConfig = { codec, width: W, height: H, bitrate: kbps * 1000, framerate: fps, latencyMode: "quality", ...(mux === "avc" ? { avc: { format: "avc" } } : {}) };
    if ((await VideoEncoder.isConfigSupported(cfg)).supported) return { cfg, mux };
  }
  throw new Error("no_video_encoder");
}
async function audioCodec(rate: number, ch: number): Promise<{ cfg: AudioEncoderConfig; mux: "aac" | "opus" }> {
  for (const [codec, mux] of [["mp4a.40.2", "aac"], ["opus", "opus"]] as const) {
    const cfg: AudioEncoderConfig = { codec, sampleRate: rate, numberOfChannels: ch, bitrate: 160_000 };
    if ((await AudioEncoder.isConfigSupported(cfg)).supported) return { cfg, mux };
  }
  throw new Error("no_audio_encoder");
}

const tick = () => new Promise((r) => setTimeout(r, 0));

/** Make the new video. `logo`: the brand kit's logo picture; `music`: a sound file mixed in quietly. */
export async function render(bytes: ArrayBuffer, edit: Edit, opts: { logo?: ImageBitmap | null; music?: ArrayBuffer | null; onProgress?: (done: number) => void; stop?: () => boolean } = {}): Promise<Uint8Array> {
  const { info, video } = await parse(bytes);
  const parts = [...edit.parts].sort((a, b) => a.from - b.from);
  const total = parts.reduce((s, p) => s + p.to - p.from, 0);
  const [cx, cy, cw, ch] = edit.crop ?? [0, 0, info.width, info.height];
  const W = edit.size && edit.size.w ? edit.size.w : info.width - (info.width % 2);
  const H = edit.size && edit.size.h ? edit.size.h : info.height - (info.height % 2);
  const fps = Math.min(60, Math.max(1, Math.round(info.fps)));
  const vc = await videoCodec(W, H, edit.size?.kbps ?? 8000, fps);

  // sound first (so the muxer knows both tracks)
  const src = info.hasAudio ? await sound(bytes) : null;
  const music = opts.music ? await sound(opts.music) : null;
  const ac = src || music ? await audioCodec(48000, 2) : null;

  const target = new ArrayBufferTarget();
  const muxer = new Muxer({ target, fastStart: "in-memory", firstTimestampBehavior: "offset",
    video: { codec: vc.mux, width: W, height: H, frameRate: fps },
    ...(ac ? { audio: { codec: ac.mux, sampleRate: 48000, numberOfChannels: 2 } } : {}) });

  // ---- pictures
  const canvas = new OffscreenCanvas(W, H);
  const ctx = canvas.getContext("2d")!;
  let failed: unknown = null;
  const enc = new VideoEncoder({ output: (c, m) => muxer.addVideoChunk(c, m), error: (e) => { failed = e; } });
  enc.configure(vc.cfg);
  let lastKey = -10;
  let made = 0;
  const dec = new VideoDecoder({
    output: (frame) => {
      const t = frame.timestamp / 1e6;
      const nt = mapTime(t, parts);
      if (nt !== null && nt < total - 1e-6) {
        ctx.fillStyle = "#000";
        ctx.fillRect(0, 0, W, H);
        ctx.drawImage(frame, cx, cy, cw, ch, 0, 0, W, H);
        if (opts.logo && edit.logo) {
          const lw = W * 0.16, lh = lw * (opts.logo.height / opts.logo.width), m = W * 0.03;
          const x = edit.logo.endsWith("right") ? W - lw - m : m, y = edit.logo.startsWith("top") ? m : H - lh - m;
          ctx.drawImage(opts.logo, x, y, lw, lh);
        }
        for (const c of edit.texts) if (nt >= c.from && nt < c.to) caption(ctx, W, H, c.text, true);
        for (const c of edit.subtitles) if (nt >= c.from && nt < c.to) caption(ctx, W, H, c.text, false);
        const out = new VideoFrame(canvas, { timestamp: Math.round(nt * 1e6), duration: Math.round(1e6 / fps) });
        const key = nt - lastKey >= 2;
        if (key) lastKey = nt;
        enc.encode(out, { keyFrame: key });
        out.close();
        made++;
      }
      frame.close();
    },
    error: (e) => { failed = e; },
  });
  dec.configure({ codec: video.codec, codedWidth: info.width, codedHeight: info.height, description: video.description });
  const end = parts.length ? parts[parts.length - 1].to + 1 : 0;
  for (let i = 0; i < video.samples.length; i++) {
    const s = video.samples[i];
    if (failed) throw failed;
    if (opts.stop?.()) throw new Error("stopped");
    if (s.dts / video.timescale > end) break;
    dec.decode(new EncodedVideoChunk({ type: s.is_sync ? "key" : "delta", timestamp: Math.round((s.cts * 1e6) / video.timescale), duration: Math.round((s.duration * 1e6) / video.timescale), data: s.data! }));
    while (dec.decodeQueueSize > 16 || enc.encodeQueueSize > 16) await tick();
    if (i % 30 === 0) opts.onProgress?.(Math.min(0.95, s.dts / video.timescale / Math.max(end, 0.001)));
  }
  await dec.flush();
  await enc.flush();
  if (failed) throw failed;

  // ---- sound: the kept stretches, one after another; music under it quietly
  if (ac) {
    const rate = 48000;
    const n = Math.round(total * rate);
    const L = new Float32Array(n), R = new Float32Array(n);
    let at = 0;
    for (const p of parts) {
      const a = Math.round(p.from * rate), b = Math.round(p.to * rate);
      if (src) {
        const sl = src.getChannelData(0), sr = src.numberOfChannels > 1 ? src.getChannelData(1) : sl;
        for (let i = a; i < b && at + i - a < n; i++) { L[at + i - a] = sl[i] ?? 0; R[at + i - a] = sr[i] ?? 0; }
      }
      at += b - a;
    }
    if (music) {
      const ml = music.getChannelData(0), mr = music.numberOfChannels > 1 ? music.getChannelData(1) : ml;
      const gain = src ? 0.25 : 0.8;
      for (let i = 0; i < n; i++) { const j = i % ml.length; L[i] += ml[j] * gain; R[i] += mr[j] * gain; }
    }
    const aenc = new AudioEncoder({ output: (c, m) => muxer.addAudioChunk(c, m), error: (e) => { failed = e; } });
    aenc.configure(ac.cfg);
    const step = 1024;
    for (let i = 0; i < n; i += step) {
      const k = Math.min(step, n - i);
      const data = new Float32Array(k * 2);
      data.set(L.subarray(i, i + k), 0);
      data.set(R.subarray(i, i + k), k);
      const ad = new AudioData({ format: "f32-planar", sampleRate: rate, numberOfFrames: k, numberOfChannels: 2, timestamp: Math.round((i / rate) * 1e6), data });
      aenc.encode(ad);
      ad.close();
      while (aenc.encodeQueueSize > 32) await tick();
    }
    await aenc.flush();
  }
  if (failed) throw failed;
  if (made === 0) throw new Error("no_frames");
  muxer.finalize();
  opts.onProgress?.(1);
  return new Uint8Array(target.buffer);
}
