// 🎙 Transcriber (Ali's OK 2026-12-07, TR-U1–U11): talks to the Rust desk (src-tauri/src/transcriber_app.rs).
// The cutting and the speech model's calls are done by app/sidecar/transcribe/transcribe.py; this side draws,
// records, plays ▶, and reads the kinds of sound only Windows can read (m4a, mp3, video) with the window's own
// reader. Outside the app (browser previews, screenshots) a clearly labelled example plays instead.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { inTauri } from "./engine";
import type { Item as ModelItem } from "./models";

/** sure: false → the line rule doubted it (a thin coral edge). doubt: numbers of the words (split on SPACES) the model
 *  gave under a 42 % chance → coloured coral (N-E, Ali's OK 2026-12-08). Old recordings have no doubt. */
export interface Line { start: number; end: number; text: string; sure: boolean; language: string; speaker: string; doubt?: number[] }
export type TrState = "waiting" | "needs_reader" | "needs_model" | "reading" | "naming" | "done" | "failed";
export interface ItemView { id: string; name: string; from: string; added_ms: number; state: TrState | string; error: string; seconds: number; done_s: number; cut_short: boolean; lines: number; unsure: number; speakers: number; /** JS3: which model wrote it and the dialect label */ model?: string; dialect?: string }
export interface Item { id: string; name: string; source: string; from: string; added_ms: number; state: TrState | string; error: string; seconds: number; done_s: number; cut_short: boolean; lines: Line[]; names: Record<string, string>; tabs: Record<string, string>; model: string; dialect?: string; names_error?: string }
export type TrEvent = { id: string; view?: ItemView; line?: Line | null; done_s?: number; total_s?: number };

// ---------- pure helpers (tested in tests/transcriber.test.ts) ----------

/** 0:27, 12:05, 1:02:05 (what the screen shows next to a line). */
export function clock(s: number): string {
  const ms = Math.round(Math.max(0, Number.isFinite(s) ? s : 0) * 1000);
  const h = Math.floor(ms / 3_600_000), m = Math.floor(ms / 60_000) % 60, sec = Math.floor(ms / 1000) % 60;
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${String(sec).padStart(2, "0")}` : `${m}:${String(sec).padStart(2, "0")}`;
}

/** What counts as a space between words: Unicode's White_Space list, written out the same in the helper
 *  (transcribe.py SPACES) and in Rust (split_whitespace). JavaScript's own \s would also split on U+FEFF and miss
 *  U+0085, so a word number could point at the wrong word. */
const SPACES = "\t\n\v\f\r \u0085\u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000";
const SPLIT = new RegExp(`([${SPACES}]+)`);
export type Part = { text: string; doubt: boolean };

/** A line's text in pieces for the screen: words (doubt = coloured coral) and the spaces between them, exactly as
 *  written: joining the pieces gives the text back, letter for letter (the words are never changed, U1). */
export function splitLine(text: string, doubt?: number[]): Part[] {
  const set = new Set(doubt ?? []);
  const out: Part[] = [];
  let w = 0;
  text.split(SPLIT).forEach((bit, i) => {  // the split keeps the spaces: odd places are spaces, even are words
    if (bit === "") return;  // nothing before the first space / after the last
    out.push(i % 2 === 1 ? { text: bit, doubt: false } : { text: bit, doubt: set.has(w++) });
  });
  return out;
}

/** A line to check (U5): a thin edge (the line rule) or at least one coloured word. */
export const toCheck = (l: Line): boolean => !l.sure || (l.doubt?.length ?? 0) > 0;

/** The share written so far, 0…1 (never past 1, never NaN). */
export function share(done: number, total: number): number {
  if (!(total > 0) || !Number.isFinite(done)) return 0;
  return Math.min(1, Math.max(0, done / total));
}

/** The speaker as shown: Ali's name for it, else its label ("Speaker 1"); "" when there are no speakers. */
export const who = (names: Record<string, string>, l: Line) => names[l.speaker] || l.speaker;

/** Lines in time order with the live ones added (a line can arrive twice after a restart: kept once). */
export function mergeLines(have: Line[], add: Line): Line[] {
  if (have.some((l) => l.start === add.start && l.end === add.end && l.text === add.text)) return have;
  return [...have, add].sort((a, b) => a.start - b.start || a.end - b.end);
}

/** Mostly Arabic letters → right to left. Mixed lines keep their own direction (dir="auto") on the screen. */
export function isArabic(text: string): boolean {
  const ar = (text.match(/[\u0600-\u06FF\u0750-\u077F]/g) ?? []).length;
  const la = (text.match(/[A-Za-z]/g) ?? []).length;
  return ar > la;
}

/** 16 kHz mono 16-bit WAV bytes from samples (−1…1): what the Rust side reads. */
export function wav16(x: Float32Array, rate = 16000): Uint8Array {
  const b = new ArrayBuffer(44 + x.length * 2);
  const v = new DataView(b);
  const s = (o: number, t: string) => { for (let i = 0; i < t.length; i++) v.setUint8(o + i, t.charCodeAt(i)); };
  s(0, "RIFF"); v.setUint32(4, 36 + x.length * 2, true); s(8, "WAVEfmt "); v.setUint32(16, 16, true);
  v.setUint16(20, 1, true); v.setUint16(22, 1, true); v.setUint32(24, rate, true); v.setUint32(28, rate * 2, true);
  v.setUint16(32, 2, true); v.setUint16(34, 16, true); s(36, "data"); v.setUint32(40, x.length * 2, true);
  for (let i = 0; i < x.length; i++) {
    const c = Math.max(-1, Math.min(1, Number.isFinite(x[i]) ? x[i] : 0));
    v.setInt16(44 + i * 2, Math.round(c * 32767), true);
  }
  return new Uint8Array(b);
}

/** Channels → one (their average). */
export function mono(chs: Float32Array[]): Float32Array {
  if (chs.length === 1) return chs[0];
  const n = Math.min(...chs.map((c) => c.length));
  const out = new Float32Array(n);
  for (const c of chs) for (let i = 0; i < n; i++) out[i] += c[i] / chs.length;
  return out;
}

/** The tag a recording gets in the list. */
export type Tag = { key: "done" | "waiting" | "reading" | "naming" | "needs_model" | "needs_reader" | "failed" | "cut"; pct?: number };
export function tagOf(v: Pick<ItemView, "state" | "done_s" | "seconds" | "cut_short">): Tag {
  if (v.state === "reading") return { key: "reading", pct: Math.round(share(v.done_s, v.seconds) * 100) };
  if (v.state === "naming") return { key: "naming" };
  if (v.state === "done") return { key: v.cut_short ? "cut" : "done" };
  if (v.state === "needs_model" || v.state === "needs_reader" || v.state === "failed" || v.state === "waiting") return { key: v.state };
  return { key: "waiting" };
}

// ---------- the window's own reader (m4a, mp3, video: Windows reads them) ----------

/** Any sound the window can play → 16 kHz mono WAV, or null when it can't read it. */
export async function decodeHere(bytes: ArrayBuffer): Promise<Uint8Array | null> {
  try {
    const ctx = new OfflineAudioContext(1, 1, 16000); // decodeAudioData gives the sound at the context's rate
    const buf = await ctx.decodeAudioData(bytes);
    const chs = Array.from({ length: buf.numberOfChannels }, (_, i) => buf.getChannelData(i));
    return wav16(mono(chs), buf.sampleRate);
  } catch {
    return null;
  }
}

/** A recording waiting for the window's reader: read it here, hand the sound back (or say it couldn't). */
export async function readHere(id: string): Promise<void> {
  if (!inTauri()) return;
  const raw = await invoke<ArrayBuffer>("transcriber_source", { id });
  const wav = await decodeHere(raw);
  await invoke("transcriber_put_sound", wav ?? new Uint8Array(), { headers: { "x-id": id } });
}

// ---------- ● Record (the window's microphone; asks Windows for permission the first time) ----------

export interface Recorder { stop: () => Promise<Uint8Array | null>; level: () => number }

export async function startRecording(): Promise<Recorder> {
  const stream = await navigator.mediaDevices.getUserMedia({ audio: { channelCount: 1, echoCancellation: true, noiseSuppression: true } });
  const rec = new MediaRecorder(stream);
  const parts: Blob[] = [];
  rec.ondataavailable = (e) => { if (e.data.size) parts.push(e.data); };
  const ac = new AudioContext();
  const an = ac.createAnalyser();
  ac.createMediaStreamSource(stream).connect(an);
  const buf = new Float32Array(an.fftSize);
  rec.start(1000);
  return {
    level: () => { an.getFloatTimeDomainData(buf); let m = 0; for (const v of buf) m = Math.max(m, Math.abs(v)); return m; },
    stop: () => new Promise((done) => {
      rec.onstop = async () => {
        stream.getTracks().forEach((t) => t.stop());
        void ac.close();
        done(await decodeHere(await new Blob(parts).arrayBuffer()));
      };
      rec.stop();
    }),
  };
}

// ---------- the Rust desk ----------

export async function trList(): Promise<ItemView[]> {
  if (inTauri()) return invoke<ItemView[]>("transcriber_list");
  return preview.map((p) => view(p));
}
export async function trGet(id: string): Promise<Item> {
  if (inTauri()) return invoke<Item>("transcriber_get", { id });
  const p = preview.find((x) => x.id === id);
  if (!p) throw "unknown";
  return structuredClone(p);
}
export async function trPick(folder: boolean): Promise<ItemView[]> {
  if (inTauri()) return invoke<ItemView[]>("transcriber_pick", { folder });
  return [];
}
export async function trAddChips(): Promise<ItemView[]> {
  if (inTauri()) return invoke<ItemView[]>("transcriber_add_chips");
  return [];
}
export async function trRecord(wav: Uint8Array): Promise<ItemView[]> {
  if (inTauri()) return invoke<ItemView[]>("transcriber_record", wav);
  return [];
}
export async function trRemove(id: string): Promise<void> {
  if (inTauri()) { await invoke("transcriber_remove", { id }); return; }
  preview = preview.filter((p) => p.id !== id);
}
export async function trRetry(id: string): Promise<void> {
  if (inTauri()) { await invoke("transcriber_retry", { id }); }
}
export async function trStop(): Promise<void> {
  if (inTauri()) await invoke("transcriber_stop");
}
export async function trRename(id: string, label: string, name: string): Promise<Item> {
  if (inTauri()) return invoke<Item>("transcriber_rename", { id, label, name });
  const p = preview.find((x) => x.id === id)!;
  if (name.trim()) p.names[label] = name.trim(); else delete p.names[label];
  return structuredClone(p);
}
/** TR-U7: docx | pdf | srt | txt → the saved file's path. */
export async function trSave(id: string, kind: "docx" | "pdf" | "srt" | "txt"): Promise<string> {
  if (inTauri()) return invoke<string>("transcriber_save", { id, kind });
  const p = preview.find((x) => x.id === id);
  return `Documents\\Super App\\Transcripts\\${p?.name ?? "Transcript"}.${kind}`;
}
export async function trToLibrary(id: string, library: string): Promise<void> {
  if (inTauri()) await invoke("transcriber_to_library", { id, library });
}
/** ▶: the sound as the model heard it (WAV bytes), for the window to play. */
export async function trSound(id: string): Promise<Blob | null> {
  if (inTauri()) return new Blob([await invoke<ArrayBuffer>("transcriber_sound", { id })], { type: "audio/wav" });
  return null;
}
export async function speechView(): Promise<ModelItem | null> {
  if (inTauri()) return invoke<ModelItem | null>("speech_view");
  return previewSpeech;
}
export async function speechDownload(): Promise<void> {
  if (inTauri()) { await invoke("speech_download"); return; }
  previewSpeech = { ...previewSpeech, state: "installed", have_mb: previewSpeech.size_mb };
}
export async function onTranscriber(cb: (e: TrEvent) => void): Promise<() => void> {
  if (inTauri()) return listen<TrEvent>("transcriber", (e) => cb(e.payload));
  return () => {};
}

// ---------- TR-U6: the speaker pack (asked first) ----------
export interface PackPart { what: string; size: number; licence: string }
export interface PackView { state: "missing" | "downloading" | "installing" | "installed" | "failed" | "paused" | string; have: number; total: number; error: string; parts: PackPart[] }
let previewPack: PackView = {
  state: "missing", have: 0, total: 53966322, error: "",
  parts: [{ what: "Speaker finder (sherpa-onnx)", size: 19691183, licence: "Apache-2.0" }, { what: "Finds where a voice starts and stops", size: 5993974, licence: "MIT" }, { what: "Voice fingerprint: tells voices apart", size: 28281165, licence: "Apache-2.0" }],
};
export async function speakersView(): Promise<PackView | null> {
  if (inTauri()) return invoke<PackView>("speakers_view").catch(() => null);
  return { ...previewPack };
}
export async function speakersDownload(): Promise<void> {
  if (inTauri()) { await invoke("speakers_download"); return; }
  previewPack = { ...previewPack, state: "downloading", have: 21_000_000 };
}
export async function speakersPause(): Promise<void> { if (inTauri()) await invoke("speakers_pause"); }
export async function trName(id: string): Promise<Item> { return invoke<Item>("transcriber_name", { id }); }
/** "Not now" on the speaker ask is remembered on this laptop (the ask comes back from the 👤 link). */
const SPK_KEY = "sa_spk_notnow";
export function spkNotNow(): boolean { try { return localStorage.getItem(SPK_KEY) === "1"; } catch { return false; } }
export function setSpkNotNow(): void { try { localStorage.setItem(SPK_KEY, "1"); } catch { /* storage off: it asks again next time */ } }
/** 53966322 → "54 MB" (MB = 1,000,000 bytes, as the download sizes are written). */
export const mb = (b: number) => (b >= 10_000_000 ? `${Math.round(b / 1_000_000)} MB` : `${(Math.round(b / 100_000) / 10).toFixed(1)} MB`);

// ---------- preview (browser only): Ali's example from the mock-up ----------

const view = (p: Item): ItemView => ({
  id: p.id, name: p.name, from: p.from, added_ms: p.added_ms, state: p.state, error: p.error, seconds: p.seconds, done_s: p.done_s,
  cut_short: p.cut_short, lines: p.lines.length, unsure: p.lines.filter(toCheck).length,
  speakers: new Set(p.lines.map((l) => l.speaker).filter(Boolean)).size,
  model: p.model, dialect: p.dialect ?? "",
});

export const PREVIEW_LINES: Line[] = [
  { start: 0, end: 6.2, text: "يا باشمهندس الونش الـ 100 طن وصل الموقع الساعة 7 الصبح", sure: true, language: "Arabic", speaker: "Speaker 1" },
  { start: 6.2, end: 13.1, text: "الأرض طرية عند الركن الشمالي، محتاجين ألواح خشب تحت الرجول", sure: true, language: "Arabic", speaker: "Speaker 1" },
  { start: 13.1, end: 21.4, text: "تمام، استخدم الألواح 1.2 × 1.2 متر ومتبدأش الرفع غير لما أشوف الصور", sure: true, language: "Arabic", speaker: "Speaker 2", doubt: [7] },
  { start: 21.4, end: 27.0, text: "OK, I'll send the photos in 10 minutes", sure: false, language: "English", speaker: "Speaker 1" },
];

let preview: Item[] = [
  { id: "p1", name: "Site call 07-12", source: "C:\\Users\\Ali\\Downloads\\Site call 07-12.m4a", from: "screen", added_ms: Date.UTC(2026, 11, 7, 7, 41), state: "done", error: "", seconds: 27, done_s: 27, cut_short: false, lines: PREVIEW_LINES, names: { "Speaker 1": "Hany" }, tabs: {}, model: "Jais-ASR Q8_0 (Arabic)", dialect: "egyptian" },
  { id: "p2", name: "Weekly meeting", source: "C:\\Users\\Ali\\Documents\\Weekly meeting.m4a", from: "chat", added_ms: Date.UTC(2026, 11, 7, 9, 0), state: "reading", error: "", seconds: 2890, done_s: 1850, cut_short: false, lines: [], names: {}, tabs: {}, model: "Qwen3-ASR 1.7B Q8_0" },
  { id: "p3", name: "PTT-20261207-WA0003", source: "C:\\Users\\Ali\\Downloads\\PTT-20261207-WA0003.opus", from: "screen", added_ms: Date.UTC(2026, 11, 7, 9, 5), state: "waiting", error: "", seconds: 0, done_s: 0, cut_short: false, lines: [], names: {}, tabs: {}, model: "" },
];
let previewSpeech: ModelItem = { id: "speech", name: "Qwen3-ASR 1.7B Q8_0", jobs: [], helper_of: null, size_mb: 2404, licence: "Apache-2.0", note_en: "Free, also for business use.", note_ar: "مجاني، وكمان للشغل التجاري.", pinned: false, state: "installed", have_mb: 2404, eta_s: null, error: "" };
// ---------- JS3 (Ali's OK U1–U7): Jais-ASR for Arabic notes ----------
export interface JaisView { engine: boolean; installed: boolean; always_qwen: boolean; running: boolean }
let previewJais: JaisView = { engine: true, installed: typeof location !== "undefined" && new URLSearchParams(location.search).get("jais") === "installed", always_qwen: false, running: false };
let previewJaisModel: ModelItem = { id: "speech-jais", name: "Jais-ASR Q8_0 (Arabic)", jobs: [], helper_of: null, size_mb: 6404, licence: "Apache-2.0", note_en: "Free, also for business use.", note_ar: "مجاني، وكمان للشغل التجاري.", pinned: false, state: "missing", have_mb: 0, eta_s: null, error: "" };
export async function jaisView(): Promise<JaisView> {
  if (inTauri()) return invoke<JaisView>("jais_view");
  return { ...previewJais };
}
export async function jaisModelView(): Promise<ModelItem | null> {
  if (inTauri()) return invoke<ModelItem | null>("jais_model_view");
  return previewJaisModel;
}
/** U4: only after Ali pressed Download (6.7 GB, free space shown first). */
export async function jaisDownload(): Promise<void> {
  if (inTauri()) { await invoke("jais_download"); return; }
  previewJaisModel = { ...previewJaisModel, state: "downloading", have_mb: 1830 };
}
/** U6: "Always use Qwen3-ASR". */
export async function jaisAlwaysQwen(on: boolean): Promise<JaisView> {
  if (inTauri()) return invoke<JaisView>("jais_always_qwen", { on });
  previewJais = { ...previewJais, always_qwen: on };
  return { ...previewJais };
}
/** U3: the label shown on a note ("" when there is none). */
export const dialectKey = (d: string | undefined): "tr.dialect.egyptian" | "tr.dialect.formal" | "" =>
  d === "egyptian" ? "tr.dialect.egyptian" : d === "formal" ? "tr.dialect.formal" : "";

/** Browser previews only: show the "download the speech model" ask. */
export function previewNoModel() { previewSpeech = { ...previewSpeech, state: "missing", have_mb: 0 }; }

/** Copy: the same text the .txt file gets (src-tauri transcriber_desk::text). */
export function plainText(it: Pick<Item, "name" | "lines" | "names">): string {
  let s = `${it.name}\n\n`;
  for (const l of it.lines) { const w = who(it.names, l); s += `[${clock(l.start)}] ${w ? `${w}: ` : ""}${l.text}\n`; }
  return s;
}

/** The short error code an item carries → its message key (unknown ones: the general message). */
const ERRS = ["broken", "wav_kind_not_read", "no_sound", "not_sound", "slow", "stopped", "helper"] as const;
export type ErrKey = `tr.err.${(typeof ERRS)[number] | "engine" | "other"}`;
export function errKey(code: string): ErrKey {
  if ((ERRS as readonly string[]).includes(code)) return `tr.err.${code}` as ErrKey;
  if (code.startsWith("engine")) return "tr.err.engine";
  return "tr.err.other";
}

/** m4a, mp3 and video wait for the window's reader: it runs here whether or not the 🎙 screen is open
 * (a recording sent from the chat is read too). One at a time; each id once. */
let readerOn = false;
export function startWindowReader(): void {
  if (readerOn || !inTauri()) return;
  readerOn = true;
  const doing = new Set<string>();
  let chain = Promise.resolve();
  const read = (id: string) => {
    if (doing.has(id)) return;
    doing.add(id);
    chain = chain.then(() => readHere(id)).catch(() => {}).finally(() => doing.delete(id));
  };
  void onTranscriber((e) => { if (e.view?.state === "needs_reader") read(e.id); });
  void trList().then((l) => l.filter((v) => v.state === "needs_reader").forEach((v) => read(v.id))).catch(() => {});
}

/** "Today 07:41", "Yesterday 21:40", "6 Dec 07:41" (local time). */
export function whenText(ms: number, now = Date.now()): { day: "today" | "yesterday" | "date"; date: string; time: string } {
  const d = new Date(ms), n = new Date(now);
  const time = `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
  const start = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const days = Math.round((start(n) - start(d)) / 86_400_000);
  const months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
  const date = `${d.getDate()} ${months[d.getMonth()]}` + (d.getFullYear() !== n.getFullYear() ? ` ${d.getFullYear()}` : "");
  return { day: days === 0 ? "today" : days === 1 ? "yesterday" : "date", date, time };
}

/** The languages heard, in order of how much was said ("Arabic + English"). */
export function languages(lines: Line[]): string[] {
  const m = new Map<string, number>();
  for (const l of lines) if (l.language) m.set(l.language, (m.get(l.language) ?? 0) + (l.end - l.start));
  return [...m.entries()].sort((a, b) => b[1] - a[1]).map(([k]) => k);
}
// Browser previews only: "?tr=nomodel" shows a recording waiting for the speech model and the download ask.
// "?tr=nospk": the first recording written before the speaker pack (no names) → the speaker ask shows.
if (!inTauri() && typeof location !== "undefined" && location.search.includes("tr=nospk")) {
  preview[0] = { ...preview[0], names: {}, lines: preview[0].lines.map((l) => ({ ...l, speaker: "" })) };
}
if (!inTauri() && typeof location !== "undefined" && location.search.includes("tr=nomodel")) {
  previewNoModel();
  preview[2] = { ...preview[2], state: "needs_model" };
}

// ---------- TR-U3: questions waiting for a long recording (kept on this laptop, in the window's storage) ----------
export interface Later { ids: string[]; text: string }
const LATER_KEY = "sa_hear_later";
export function laterList(): Later[] {
  try { const v = JSON.parse(localStorage.getItem(LATER_KEY) ?? "[]"); return Array.isArray(v) ? v.filter((x) => Array.isArray(x?.ids) && typeof x?.text === "string") : []; } catch { return []; }
}
function laterSave(v: Later[]) { try { localStorage.setItem(LATER_KEY, JSON.stringify(v)); } catch { /* storage off: the question just isn't asked again */ } }
export function laterAdd(ids: string[], text: string): void {
  if (!ids.length) return;
  laterSave([...laterList().filter((l) => l.ids.join() !== ids.join()), { ids, text }]);
}
/** The questions whose recordings are all finished (done or failed), taken out of the list. Pure on `states`. */
export function laterReady(states: Record<string, string>): Later[] {
  const all = laterList();
  const fin = (id: string) => states[id] === "done" || states[id] === "failed" || states[id] === undefined;
  const ready = all.filter((l) => l.ids.every(fin));
  if (ready.length) laterSave(all.filter((l) => !ready.includes(l)));
  return ready;
}
