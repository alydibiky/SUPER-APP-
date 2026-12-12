// VI1: the Video screen ↔ the laptop (video_desk.rs: pick, bytes, Transcriber, the checked plan, save). Outside the
// app the approved example plays: a 3-minute site video → a 45-second Reels post (12 + 15 + 18 = 45 s).
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";
import type { Cue, Edit, Info, Part } from "./videoEngine";

export interface Picked { path: string; name: string; bytes: number }

const PV_INFO: Info = { duration: 180, width: 1920, height: 1080, fps: 30, hasAudio: true, videoCodec: "avc1.640028", audioCodec: "mp4a.40.2" };
const PV_CUES: Cue[] = [{ from: 13, to: 15, text: "الونش وصل الموقع" }, { from: 52, to: 55, text: "بنرفع الحمولة دلوقتي" }, { from: 101, to: 104, text: "تم بأمان" }];
export const previewInfo = () => ({ ...PV_INFO });
export const previewCues = () => PV_CUES.map((c) => ({ ...c }));

/** The same frame rule as video_plan::cover (used only by the preview; the laptop's Rust decides for real). */
function coverPv(sw: number, sh: number, dw: number, dh: number): [number, number, number, number] {
  const even = (x: number) => Math.max(2, Math.floor(x / 2) * 2);
  if (sw / sh > dw / dh) { const w = Math.min(even(sh * dw / dh), sw); return [Math.floor((sw - w) / 2 / 2) * 2, 0, w, sh]; }
  const h = Math.min(even(sw * dh / dw), sh); return [0, Math.floor((sh - h) / 2 / 2) * 2, sw, h];
}
const SIZES: Record<string, { w: number; h: number; kbps: number }> = { reels: { w: 1080, h: 1920, kbps: 6000 }, square: { w: 1080, h: 1080, kbps: 5000 }, youtube: { w: 1920, h: 1080, kbps: 8000 }, whatsapp: { w: 720, h: 1280, kbps: 1800 } };

function retimePv(cues: Cue[], parts: Part[]): Cue[] {
  const out: Cue[] = []; let at = 0;
  for (const p of parts) { for (const c of cues) { const a = Math.max(c.from, p.from), b = Math.min(c.to, p.to); if (b - a >= 0.2) out.push({ from: +(at + a - p.from).toFixed(2), to: +(at + b - p.from).toFixed(2), text: c.text }); } at += p.to - p.from; }
  return out.sort((x, y) => x.from - y.from);
}

export async function videoPick(): Promise<Picked | null> {
  if (inTauri()) return invoke<Picked | null>("video_pick");
  return { path: "D:\\Cranes\\Sokhna\\Sokhna lift.mp4", name: "Sokhna lift.mp4", bytes: 412_000_000 };
}
export async function videoBytes(path: string): Promise<ArrayBuffer> { return invoke<ArrayBuffer>("video_source", { path }); }
export async function videoTranscribe(path: string): Promise<string> { return inTauri() ? invoke<string>("video_transcribe", { path }) : "pv"; }
/** The Transcriber's lines for that item, once done (null while it is still writing). */
export async function videoCues(id: string): Promise<{ done: boolean; cues: Cue[]; state: string }> {
  if (!inTauri()) return { done: true, cues: previewCues(), state: "done" };
  const it = await invoke<{ state: string; lines: { start: number; end: number; text: string }[] }>("transcriber_get", { id });
  return { done: it.state === "done", state: it.state, cues: it.lines.map((l) => ({ from: l.start, to: l.end, text: l.text })) };
}

export async function videoPlan(words: string, info: Info, rms: number[], step: number, cues: Cue[]): Promise<Edit> {
  if (inTauri()) return invoke<Edit>("video_plan", { words, duration: info.duration, width: info.width, height: info.height, rms, step, cues });
  const parts = [{ from: 12, to: 24 }, { from: 51, to: 66 }, { from: 100, to: 118 }];
  return { parts, total: 45, size: SIZES.reels, subtitles: retimePv(cues, parts), logo: "top_right", texts: [], music: false, crop: coverPv(info.width, info.height, 1080, 1920),
    understood: ["The 3 best moments: the crane arriving, the lift, folding up", "Silences removed", "Arabic subtitles from the Transcriber", "Your logo top right · 1080×1920 for Reels"] };
}

/** After a part was moved on the timeline: the same checks again (no AI). */
export async function videoCheck(edit: Edit, info: Info, cues: Cue[], platform = ""): Promise<Edit> {
  if (inTauri()) return invoke<Edit>("video_check", { edit, duration: info.duration, width: info.width, height: info.height, cues, platform });
  const parts = [...edit.parts].map((p) => ({ from: +p.from.toFixed(2), to: +p.to.toFixed(2) })).sort((a, b) => a.from - b.from);
  parts.forEach((p, i) => {
    if (!(p.from >= 0 && p.to <= info.duration + 0.01)) throw new Error(`part ${i + 1} is outside the video`);
    if (p.to - p.from < 0.5) throw new Error(`part ${i + 1} is shorter than 0.5 s`);
    if (i && p.from < parts[i - 1].to) throw new Error(`parts overlap at ${p.from.toFixed(2)} s`);
  });
  const size = platform ? SIZES[platform] : edit.size;
  const total = +parts.reduce((s, p) => s + p.to - p.from, 0).toFixed(2);
  return { ...edit, parts, total, size, subtitles: edit.subtitles.length ? retimePv(cues, parts) : [], crop: size ? coverPv(info.width, info.height, size.w, size.h) : null };
}

export async function videoLogo(): Promise<ImageBitmap | null> {
  if (!inTauri()) return null;
  try { const b = await invoke<ArrayBuffer>("video_logo"); return await createImageBitmap(new Blob([b])); } catch { return null; }
}

export async function videoSave(bytes: Uint8Array, stem: string, total: number, platform: string): Promise<string> {
  if (!inTauri()) return `Documents\\Super App\\Videos\\${stem} · ${Math.round(total)} s${platform ? " · " + platform : ""}.mp4`;
  return invoke<string>("video_save", bytes, { headers: { "x-stem": encodeURIComponent(stem), "x-total": String(total), "x-platform": encodeURIComponent(platform) } });
}

/** "0:12 → 0:24" */
export const mmss = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, "0")}${s % 1 >= 0.05 ? "." + Math.round((s % 1) * 10) : ""}`;
export const platformOf = (e: Edit) => (!e.size ? "" : Object.entries(SIZES).find(([, v]) => v.w === e.size!.w && v.h === e.size!.h)?.[0] ?? "");

/** The drag timeline (VI1 "fine-tune on a timeline"): one part's edge, or the whole part, moved by `ds` seconds.
 *  The one shared rule: steps of 0.1 s, never shorter than 0.5 s, never over its neighbours, never past 0 or the
 *  end; "move" keeps the part's length. Only part `i` changes; the laptop's check (video_check) runs after. */
export type Grip = "from" | "to" | "move";
export function dragPart(parts: Part[], i: number, grip: Grip, ds: number, dur: number): Part[] {
  const r1 = (x: number) => Math.round(x * 10) / 10;
  const p = parts[i];
  if (!p || !Number.isFinite(ds)) return parts.map((q) => ({ ...q }));
  const lo = i > 0 ? parts[i - 1].to : 0;
  const hi = i < parts.length - 1 ? parts[i + 1].from : dur;
  let { from, to } = p;
  if (grip === "from") from = Math.min(Math.max(r1(p.from + ds), lo), p.to - 0.5);
  else if (grip === "to") to = Math.max(Math.min(r1(p.to + ds), hi), p.from + 0.5);
  else {
    const len = p.to - p.from;
    from = Math.min(Math.max(r1(p.from + ds), lo), hi - len);
    to = from + len;
  }
  // a part that already broke the rule (e.g. typed in) is never made worse: leave it as it was
  if (from < lo - 1e-9 || to > hi + 1e-9 || to - from < 0.5 - 1e-9) return parts.map((q) => ({ ...q }));
  return parts.map((q, k) => (k === i ? { from: +from.toFixed(2), to: +to.toFixed(2) } : { ...q }));
}

export interface PickedSound { path: string; name: string; bytes: number }
/** Music for the video: a sound file Ali picks (only that file is read; mixed in quietly under the voices). */
export async function videoMusicPick(): Promise<PickedSound | null> {
  if (inTauri()) return invoke<PickedSound | null>("video_music_pick");
  return { path: "D:\\Music\\calm.mp3", name: "calm.mp3", bytes: 3_400_000 };
}
