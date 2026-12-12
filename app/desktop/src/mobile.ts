// The phone app (Ali's U5, U6, U7, OK 2026-12-08): Chat, Voice notes, saved Chats and Libraries, the waiting list.
// The phone's own side lives in Rust (app/phonelink/src/phone_side.rs, tested with a pretend laptop); this file
// talks to it. Outside the phone (browser previews, screenshots) a clearly labelled example plays instead, with
// the combined page's names and numbers.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export type LineState = "connected" | "wifi" | "tunnel" | "none" | "unpaired";
export interface MobileState { line: LineState; laptop: string; waiting: number; tell: string | null; saved_ms: number }
export interface MChat { id: string; title: string; updated_ms: number; waiting?: boolean }
export interface MTurn { who: "you" | "app"; text: string; waiting?: boolean; error?: string | null }
export interface MVoice { id: string; name: string; bytes: number; made_ms: number; state: "waiting" | "sent" | "reading" | "done" | "failed"; error: string; lines: { start: number; end: number; text: string; sure: boolean; doubt?: number[] }[] }
export interface MLib { id: string; name: string; kept: boolean; have: number; total: number; mb: number }
export interface MQItem { id: string; kind: "Question" | "Voice" | "Photo" | "File"; label: string; state: "Waiting" | "Sent" | "Done"; made_ms: number }
export interface MHit { lib: string; book: string; page: string; text: string }

/** What the status line says (U4): which way the phone reaches the laptop, or that it can't. */
export function lineKey(s: LineState): "mb.lineConnected" | "mb.lineWifi" | "mb.lineTunnel" | "mb.lineNone" | "mb.lineUnpaired" {
  return s === "connected" ? "mb.lineConnected" : s === "wifi" ? "mb.lineWifi" : s === "tunnel" ? "mb.lineTunnel" : s === "none" ? "mb.lineNone" : "mb.lineUnpaired";
}

/** The voice note's state as the list shows it: waiting → sent → done (U7). */
export function voiceStep(v: MVoice): "mb.vWaiting" | "mb.vSent" | "mb.vReading" | "mb.vDone" | "mb.vFailed" {
  return ({ waiting: "mb.vWaiting", sent: "mb.vSent", reading: "mb.vReading", done: "mb.vDone", failed: "mb.vFailed" } as const)[v.state];
}

/** Total MB kept on the phone (U5): chats + the kept libraries; one decimal, adds up exactly. */
export function keptMb(chatsMb: number, libs: MLib[]): number {
  const tenths = Math.round(chatsMb * 10) + libs.filter((l) => l.kept).reduce((a, l) => a + Math.round(l.mb * 10), 0);
  return tenths / 10;
}

/** base64 for a voice note's bytes, in pieces so a long recording doesn't overflow the call stack. */
export function toBase64(b: Uint8Array): string {
  let s = "";
  for (let i = 0; i < b.length; i += 0x8000) s += String.fromCharCode(...b.subarray(i, i + 0x8000));
  return btoa(s);
}

// ---------- the example for previews ----------

const NOW = Date.UTC(2026, 11, 8, 15, 20);
let pv = {
  state: { line: "tunnel" as LineState, laptop: "PX13", waiting: 2, tell: "3 voice notes written · 1 answer ready" as string | null, saved_ms: NOW },
  chats: [
    { id: "c1", title: "Load at 12 m?", updated_ms: NOW - 60_000 },
    { id: "c2", title: "Quote Al-Sayer", updated_ms: NOW - 3_600_000 },
    { id: "c3", title: "Outrigger pads for soft ground", updated_ms: NOW - 86_400_000 },
  ] as MChat[],
  turns: {
    c1: [{ who: "you", text: "Load at 12 m with the 100 t crane?" }, { who: "app", text: "18.6 t at 12 m radius (Crane manuals, LTM 1100 load chart, p. 187)." }, { who: "you", text: "And at 14 m?", waiting: true }],
    c2: [{ who: "you", text: "Quote for Al-Sayer: 100 t crane, 3 days" }, { who: "app", text: "3 days × 18,000 EGP = 54,000 EGP + mobilisation 6,000 EGP = 60,000 EGP before VAT." }],
    c3: [{ who: "you", text: "الأرض طرية، نحط ألواح قد إيه؟" }, { who: "app", text: "ألواح 1.2 × 1.2 متر تحت كل رجل، وما تبدأش الرفع قبل ما تشوف الصور." }],
  } as Record<string, MTurn[]>,
  voices: [
    { id: "v1", name: "Site call 07-12.m4a", bytes: 412_000, made_ms: NOW - 1_200_000, state: "done", error: "", lines: [
      { start: 0, end: 6.2, text: "يا باشمهندس الونش الـ 100 طن وصل الموقع الساعة 7 الصبح", sure: true },
      { start: 6.2, end: 13.1, text: "الحمل 48 طن والبلوك 2 طن", sure: false, doubt: [1] },
    ] },
    { id: "v2", name: "PTT-20261208-WA0003.opus", bytes: 96_000, made_ms: NOW - 300_000, state: "reading", error: "", lines: [] },
    { id: "v3", name: "Voice note 15-18.m4a", bytes: 158_000, made_ms: NOW - 120_000, state: "waiting", error: "", lines: [] },
  ] as MVoice[],
  libs: [
    { id: "L1", name: "Crane manuals (6 books)", kept: true, have: 1840, total: 1840, mb: 84.2 },
    { id: "L2", name: "Permits (12 files)", kept: true, have: 212, total: 212, mb: 9.6 },
    { id: "L3", name: "Invoices 2026", kept: false, have: 0, total: 530, mb: 21.3 },
  ] as MLib[],
};
export const PREVIEW_CHATS_MB = 3.1; // 3.1 + 84.2 + 9.6 = 96.9 MB, the combined page's numbers

export async function mState(): Promise<MobileState> { return inTauri() ? invoke("mobile_state") : { ...pv.state }; }
export async function mChats(): Promise<MChat[]> { return inTauri() ? invoke("mobile_chats") : [...pv.chats]; }
export async function mChat(id: string): Promise<MTurn[]> { return inTauri() ? invoke("mobile_chat", { id }) : [...(pv.turns[id] ?? [])]; }
export async function mAsk(text: string, chat: string | null): Promise<string | null> {
  if (inTauri()) return invoke("mobile_ask", { text, chat });
  if (!text.trim()) return null;
  const id = chat ?? `n${pv.chats.length + 1}`;
  if (!chat) pv.chats = [{ id, title: text.slice(0, 40), updated_ms: NOW, waiting: true }, ...pv.chats];
  pv.turns[id] = [...(pv.turns[id] ?? []), { who: "you", text, waiting: true }];
  pv.state = { ...pv.state, waiting: pv.state.waiting + 1 };
  return id;
}
export async function mVoices(): Promise<MVoice[]> { return inTauri() ? invoke("mobile_voices") : [...pv.voices]; }
export async function mAddVoice(name: string, bytes: Uint8Array): Promise<string> {
  if (inTauri()) return invoke("mobile_voice", { name, data: toBase64(bytes) });
  const id = `v${pv.voices.length + 1}`;
  pv.voices = [{ id, name, bytes: bytes.length, made_ms: NOW, state: "waiting", error: "", lines: [] }, ...pv.voices];
  return id;
}
export async function mQueue(): Promise<MQItem[]> {
  if (inTauri()) return invoke("mobile_queue");
  return [
    { id: "q1", kind: "Question", label: "And at 14 m?", state: "Waiting", made_ms: NOW - 60_000 },
    { id: "v3", kind: "Voice", label: "Voice note 15-18.m4a", state: "Waiting", made_ms: NOW - 120_000 },
    { id: "v2", kind: "Voice", label: "PTT-20261208-WA0003.opus", state: "Sent", made_ms: NOW - 300_000 },
    { id: "v1", kind: "Voice", label: "Site call 07-12.m4a", state: "Done", made_ms: NOW - 1_200_000 },
  ];
}
/** The waiting list's tag (U7): waiting → sent → done. */
export function queueStep(s: MQItem["state"]): "mb.vWaiting" | "mb.vSent" | "mb.vDone" {
  return s === "Waiting" ? "mb.vWaiting" : s === "Sent" ? "mb.vSent" : "mb.vDone";
}
export async function mLibs(): Promise<MLib[]> { return inTauri() ? invoke("mobile_libs") : pv.libs.map((l) => ({ ...l })); }
export async function mKeep(id: string, keep: boolean): Promise<MLib[]> {
  if (inTauri()) return invoke("mobile_keep", { id, keep });
  pv.libs = pv.libs.map((l) => (l.id === id ? { ...l, kept: keep } : l));
  return mLibs();
}
export async function mSearch(q: string, lib: string | null): Promise<MHit[]> {
  if (inTauri()) return invoke("mobile_search", { q, lib });
  if (!q.trim()) return [];
  return [{ lib: "Crane manuals (6 books)", book: "LTM 1100 manual", page: "187", text: "Load chart, 12 m radius: 18.6 t with full counterweight and outriggers fully extended." }];
}
/** Pair with the laptop: the QR's text, or the 6-digit code (U1). The laptop still asks Allow. */
export async function mPair(qrOrCode: string): Promise<{ ok: boolean; emojis: string; why: string }> {
  if (inTauri()) return invoke("mobile_pair", { proof: qrOrCode });
  // Preview: like the phone the first time — a QR pairs, a 6-digit code needs a QR first, anything else is not a code.
  const v = qrOrCode.trim();
  if (/^superapp1-/i.test(v)) return { ok: true, emojis: "🐪 ⚓ 🌙 🔧", why: "" };
  return { ok: false, emojis: "", why: /^\d{6}$/.test(v.replace(/\s/g, "")) ? "scan_first" : "not_a_code" };
}
/** Pairing by QR (U1): the phone's camera reads the laptop's QR (Tauri barcode-scanner plugin, phone builds only).
 *  "" = cancelled; "camera" = no camera permission. Preview: a sample QR text. */
export async function mScan(): Promise<string> {
  if (!inTauri()) return "SUPERAPP1-" + "ab".repeat(32) + "-" + "cd".repeat(32);
  try {
    const p = await invoke<{ camera: string }>("plugin:barcode-scanner|request_permissions");  // the plugin answers { camera }
    if (p?.camera !== "granted") return "camera";
    const r = await invoke<{ content: string }>("plugin:barcode-scanner|scan", { windowed: false, formats: ["QR_CODE"] });
    return r?.content ?? "";
  } catch { return ""; }
}
/** Which line to show after a failed pairing: the known reasons have their own; anything else the general one. */
export type PairWhy = "mb.scan_first" | "mb.not_a_code" | "mb.camera" | "mb.pairFail";
export function pairWhyKey(why: string): PairWhy {
  return why === "scan_first" ? "mb.scan_first" : why === "not_a_code" ? "mb.not_a_code" : why === "camera" ? "mb.camera" : "mb.pairFail";
}
// ---------- Photos and Files (Ali's PF1–PF9, OK 2026-12-08) ----------

export type Choice = "ask" | "report" | "library" | "save";
export const CHOICES: Choice[] = ["ask", "report", "library", "save"];
export interface MOut {
  id: string; kind: "photo" | "file"; name: string; bytes: number; small_bytes: number; small_sent: boolean;
  state: "waiting" | "sent" | "done" | "failed"; error: string; note: string; site: string; batch: string; choice: string;
  n: number; i: number; made_ms: number; waits_wifi: boolean;
}
export interface MOuts { way: string; all_now: boolean; wifi_waiting: number; outs: MOut[] }
export interface MBack { ask: string; name: string; bytes: number }

/** Tenths of a MB (1 MB = 1,000,000 bytes), so every total is the sum of the numbers shown. */
export const tenths = (bytes: number): number => Math.round(Math.max(0, bytes) / 100_000);
export const mb = (t: number): string => (t / 10).toFixed(1);

/** One photo's or file's tag in the waiting list (PF8): waiting → sent → done, or waiting for Wi-Fi. */
export type OutKey = "mb.vWaiting" | "mb.vSent" | "mb.vDone" | "mb.oFailed" | "mb.oWifi" | "mb.oSmallSent";
export function outStep(o: MOut): OutKey {
  if (o.state === "failed") return "mb.oFailed";
  if (o.state === "done") return "mb.vDone";
  if (o.waits_wifi) return o.small_sent ? "mb.oSmallSent" : "mb.oWifi";
  return o.state === "sent" ? "mb.vSent" : "mb.vWaiting";
}

/** What the laptop did with a batch (its note) as a line on the phone. */
export type NoteKey = "mb.nReport" | "mb.nLibrary" | "mb.nLibraryFailed" | "mb.nSaved" | "mb.nNoModel" | "mb.nReportFailed" | "mb.nPdf" | "mb.nAsk" | "mb.nTranscriber" | "mb.nSavedFailed";
export function noteLine(note: string): { key: NoteKey; f: string } | null {
  const n = (note ?? "").trim();
  if (!n) return null;
  if (n === "no_picture_model") return { key: "mb.nNoModel", f: "" };
  const [kind, ...rest] = n.split(":");
  const f = rest.join(":");
  if (kind === "report" && f.endsWith("|library_failed")) return { key: "mb.nLibraryFailed", f: f.slice(0, -"|library_failed".length) };
  if (kind === "report") return { key: "mb.nReport", f };
  if (kind === "library") return { key: "mb.nLibrary", f };
  if (kind === "saved" && /\|(library|transcriber)_failed$/.test(f)) return { key: "mb.nSavedFailed", f: f.replace(/\|(library|transcriber)_failed$/, "") };
  if (kind === "saved") return { key: "mb.nSaved", f };
  if (kind === "pdf") return { key: "mb.nPdf", f };
  if (kind === "ask") return { key: "mb.nAsk", f };
  if (kind === "transcriber") return { key: "mb.nTranscriber", f };
  return { key: "mb.nReportFailed", f: "" };
}

/** One row per batch of photos (PF8): how many, what went (smaller or original), what waits for Wi-Fi. */
export interface BatchRow { batch: string; site: string; n: number; done: number; failed: number; sentT: number; fullT: number; wifiT: number; note: string; made_ms: number }
export function batches(outs: MOut[]): BatchRow[] {
  const by = new Map<string, BatchRow>();
  for (const o of outs) {
    if (o.kind !== "photo") continue;
    const b = by.get(o.batch) ?? { batch: o.batch, site: o.site, n: o.n, done: 0, failed: 0, sentT: 0, fullT: 0, wifiT: 0, note: "", made_ms: o.made_ms };
    b.fullT += tenths(o.bytes);
    if (o.state === "done") { b.done += 1; b.sentT += tenths(o.bytes); }
    else if (o.small_sent) b.sentT += tenths(o.small_bytes);
    if (o.state === "failed") b.failed += 1;
    if (o.waits_wifi) b.wifiT += tenths(o.bytes);
    if (o.note) b.note = o.note;
    by.set(o.batch, b);
  }
  return [...by.values()].sort((a, b) => b.made_ms - a.made_ms);
}
/** "Send all now on 4G" (PF8): what it would send, in tenths of a MB. */
export function wifiTenths(outs: MOut[]): number { return outs.filter((o) => o.waits_wifi).reduce((a, o) => a + tenths(o.bytes), 0); }

// the combined page's example: 6 site photos 14.4 MB, smaller 3.1 MB; a permit 1.1 MB, a load chart 8.4 MB (over 5 MB)
const PH = [2.3, 2.6, 2.4, 2.2, 2.5, 2.4], SM = [0.5, 0.6, 0.5, 0.4, 0.6, 0.5];
let pvOuts: MOuts = { way: "tunnel", all_now: false, wifi_waiting: 7, outs: [
  { id: "f2", kind: "file", name: "Load chart 100t.pdf", bytes: 8_400_000, small_bytes: 0, small_sent: false, state: "waiting", error: "", note: "", site: "", batch: "", choice: "", n: 0, i: 0, made_ms: NOW - 30_000, waits_wifi: true },
  { id: "f1", kind: "file", name: "KOC lifting permit.pdf", bytes: 1_100_000, small_bytes: 0, small_sent: false, state: "done", error: "", note: "saved:KOC lifting permit.pdf", site: "", batch: "", choice: "", n: 0, i: 0, made_ms: NOW - 40_000, waits_wifi: false },
  ...PH.map((m, k) => ({ id: `ph${k + 1}`, kind: "photo" as const, name: `IMG_2026120${k + 1}.jpg`, bytes: m * 1_000_000, small_bytes: SM[k] * 1_000_000, small_sent: true,
    state: "sent" as const, error: "", note: k === 5 ? "report:2026-12-08 Ahmadi GC-15 report.pdf" : "", site: "Ahmadi GC-15", batch: "b1", choice: "report", n: 6, i: k + 1, made_ms: NOW - 60_000, waits_wifi: true })).reverse(),
] };
let pvChoices: Record<string, Choice> = { "Ahmadi GC-15": "report" };
const pvBacks: Record<string, MBack[]> = { c2: [{ ask: "q2", name: "Quote Q-2026-114.docx", bytes: 200_000 }, { ask: "q2", name: "Quote Q-2026-114.pdf", bytes: 300_000 }] };

export async function mPhotos(files: { name: string; bytes: Uint8Array }[], site: string, choice: Choice): Promise<string[]> {
  if (inTauri()) return invoke("mobile_photos", { names: files.map((f) => f.name), datas: files.map((f) => toBase64(f.bytes)), site, choice });
  const s = site.trim();
  if (!files.length || !s) throw new Error(!files.length ? "empty" : "no_site");
  const batch = `b${Date.now()}`;
  const outs: MOut[] = files.map((f, k) => ({ id: `${batch}-${k}`, kind: "photo", name: f.name, bytes: f.bytes.length, small_bytes: 0, small_sent: false, state: "waiting",
    error: "", note: "", site: s, batch, choice, n: files.length, i: k + 1, made_ms: Date.now(), waits_wifi: false }));
  pvOuts = { ...pvOuts, outs: [...outs.reverse(), ...pvOuts.outs] };
  pvChoices = { ...pvChoices, [s]: choice };
  return outs.map((o) => o.id);
}
export async function mLastChoice(site: string): Promise<Choice | null> {
  if (inTauri()) return invoke("mobile_last_choice", { site });
  return pvChoices[site.trim()] ?? null;
}
export async function mFile(name: string, bytes: Uint8Array): Promise<string> {
  if (inTauri()) return invoke("mobile_file", { name, data: toBase64(bytes) });
  const id = `f${pvOuts.outs.length + 1}`;
  pvOuts = { ...pvOuts, outs: [{ id, kind: "file", name, bytes: bytes.length, small_bytes: 0, small_sent: false, state: "waiting", error: "", note: "", site: "", batch: "", choice: "", n: 0, i: 0, made_ms: Date.now(), waits_wifi: bytes.length > 5 * 1024 * 1024 }, ...pvOuts.outs] };
  return id;
}
export async function mOuts(): Promise<MOuts> { return inTauri() ? invoke("mobile_outs") : { ...pvOuts, outs: [...pvOuts.outs] }; }
export async function mSendAll(): Promise<MOuts> {
  if (inTauri()) return invoke("mobile_send_all");
  pvOuts = { ...pvOuts, all_now: true, wifi_waiting: 0, outs: pvOuts.outs.map((o) => ({ ...o, waits_wifi: false })) };
  return mOuts();
}
export async function mBacks(chat: string): Promise<MBack[]> { return inTauri() ? invoke("mobile_backs", { chat }) : [...(pvBacks[chat] ?? [])]; }
/** Open a file the laptop made (PF7): kept on the phone, so it opens with no signal. */
export async function mOpenBack(chat: string, b: MBack): Promise<void> {
  const data: string = inTauri() ? await invoke("mobile_back", { chat, ask: b.ask, name: b.name }) : btoa("example");
  const bin = Uint8Array.from(atob(data), (c) => c.charCodeAt(0));
  const url = URL.createObjectURL(new Blob([bin]));
  const a = document.createElement("a");
  a.href = url; a.download = b.name; a.click();
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}
/** Previews and screenshots only: show another status line (Wi-Fi, tunnel, no line, not paired). */
export function setPreviewLine(line: LineState) { pv.state = { ...pv.state, line }; }
// Preview only: "?phone&line=unpaired" (or wifi, none…) opens the phone screens on that status line.
if (typeof location !== "undefined") {
  const want = new URLSearchParams(location.search).get("line");
  if (want && ["connected", "wifi", "tunnel", "none", "unpaired"].includes(want)) setPreviewLine(want as LineState);
}


// Task 26 phone screen (Ali 2026-12-10 "do what's best": the S5 photo sheet he picked, plus one Add for files):
// what other apps shared with Super App (WhatsApp, Gallery, Files → Share › Super App).
export interface MShared { id: string; name: string; kind: string; bytes: number; problem: string | null }
export interface MSharedList { skipped: number; items: MShared[] }

/** One plan for the sheet, so the screen never decides it twice: items with a problem are never sent to "take"
 * (that would refuse the whole batch); photos need the site + choice; the rest are added one by one. */
export function sharedPlan(l: MSharedList) {
  const ok = l.items.filter((x) => !x.problem);
  const photos = ok.filter((x) => x.kind === "photo");
  const files = ok.filter((x) => x.kind !== "photo");
  const bad = l.items.filter((x) => !!x.problem);
  return { take: ok.map((x) => x.id), photos: photos.length, files: files.length, bad: bad.map((x) => x.id),
    needsSite: photos.length > 0, all: l.items.map((x) => x.id), more: Math.max(0, l.skipped) };
}

let pvShared: MSharedList = (() => {
  try { const v = localStorage.getItem("sa_pv_shared"); if (v) return JSON.parse(v) as MSharedList; } catch { /* preview only */ }
  return { skipped: 0, items: [] };
})();
export async function mShared(): Promise<MSharedList> { return inTauri() ? invoke("mobile_shared") : { ...pvShared, items: [...pvShared.items] }; }
/** SH2 (Ali's OK 2026-12-10): the kind of a file by its name's ending — the same rule as phone_inbox.rs `file_kind`. */
export type FileDest = "pdf" | "library" | "transcriber" | "ask" | "save";
export function fileKind(name: string): "pdf" | "audio" | "doc" | "other" {
  const e = (name.includes(".") ? name.slice(name.lastIndexOf(".") + 1) : "").toLowerCase();
  if (e === "pdf") return "pdf";
  if (["opus", "ogg", "m4a", "mp3", "wav", "aac", "amr", "flac", "3gp"].includes(e)) return "audio";
  if (["doc", "docx", "txt", "md", "rtf", "odt", "xls", "xlsx", "csv", "ppt", "pptx"].includes(e)) return "doc";
  return "other";
}
/** Where a file of this kind may go (first = offered first) — the same lists as phone_inbox.rs `file_dests`. */
export function fileDests(name: string): FileDest[] {
  switch (fileKind(name)) {
    case "pdf": return ["pdf", "library", "ask", "save"];
    case "audio": return ["transcriber", "ask", "save"];
    case "doc": return ["library", "ask", "save"];
    default: return ["ask", "save"];
  }
}
/** The places every one of these files may go (in the first file's order); "save" always. */
export function sharedDests(names: string[]): FileDest[] {
  if (!names.length) return [];
  return fileDests(names[0]).filter((d) => names.every((n) => fileDests(n).includes(d)));
}
const DEST_KEY = (names: string[]) => "sa_file_dest_" + [...new Set(names.map(fileKind))].sort().join("+");
/** The last place used for files of these kinds (SH-U2: offered first next time). */
export function lastDest(names: string[]): FileDest | null {
  try { const d = localStorage.getItem(DEST_KEY(names)) as FileDest | null; return d && sharedDests(names).includes(d) ? d : null; } catch { return null; }
}
export function keepDest(names: string[], d: FileDest) { try { localStorage.setItem(DEST_KEY(names), d); } catch { /* private mode */ } }

export async function mSharedTake(ids: string[], site: string, choice: string, dest = ""): Promise<string[]> {
  if (inTauri()) return invoke("mobile_shared_take", { ids, site, choice, dest });
  const got = pvShared.items.filter((x) => ids.includes(x.id));
  if (!got.length || got.some((x) => x.problem)) throw new Error("bad_id");
  const ph = got.filter((x) => x.kind === "photo");
  if (ph.length && !site.trim()) throw new Error("no_site");
  const out: string[] = ph.length ? await mPhotos(ph.map((x) => ({ name: x.name, bytes: new Uint8Array(x.bytes) })), site, choice as Choice) : [];
  for (const f of got.filter((x) => x.kind !== "photo")) out.push(await mFile(f.name, new Uint8Array(f.bytes)));
  pvShared = { ...pvShared, items: pvShared.items.filter((x) => !ids.includes(x.id)) };
  return out;
}
export async function mSharedDrop(ids: string[]): Promise<void> {
  if (inTauri()) return invoke("mobile_shared_drop", { ids });
  pvShared = { skipped: 0, items: pvShared.items.filter((x) => !ids.includes(x.id)) };
}

// ---------- PA3 (Ali's OK 2026-12-09): steps waiting for Ali's Yes / No (the laptop runs each once) ----------
export interface MAction { id: string; title: string; detail: string; kind: string; made_ms: number }
let pvActions: MAction[] = [{ id: "a1", kind: "mcp", made_ms: 1765440000000, title: "Notion · API-post-page", detail: '{\n  "parent": { "database_id": "Site visits" },\n  "properties": { "Name": "Ahmadi GC-15 · 12 Dec", "Crane": "LTM 1100" }\n}' }];
export function resetActionsPreview(list?: MAction[]) { pvActions = list ?? []; }
export async function mActions(): Promise<MAction[]> { return inTauri() ? invoke<MAction[]>("mobile_actions") : [...pvActions]; }

// ---------- DU-U1 (Ali's OK 2026-12-12): the assistant's messages on the phone ----------
export interface MDuet { id: string; source: string; kind: string; who: string; title: string; detail: string; open: string; urgent: boolean; prepared?: unknown }
// the preview shows Ali's sample only when asked (sa_pv_duet = 1), so other phone pictures stay the same
const pvDuetOn = () => { try { return localStorage.getItem("sa_pv_duet") === "1"; } catch { return false; } };
let pvDuet: MDuet[] = [
  { id: "d1", source: "gmail", kind: "rfq", who: "Nile Build", title: "Nile Build asked for a price", detail: "100 t crawler, 4 days, Sokhna, from 14 Dec", open: "gmail:1", urgent: true },
  { id: "d2", source: "excel", kind: "late_invoice", who: "Delta Steel Co.", title: "Delta Steel Co. hasn't paid", detail: "Invoice INV-2026-0212 · 48,450 EGP (42,500 + VAT 5,950) · 9 days late (due 2 Dec)", open: "Invoices 2026.xlsx · Dec · G4", urgent: false },
];
export async function mDuet(): Promise<MDuet[]> { return inTauri() ? invoke<MDuet[]>("mobile_duet") : pvDuetOn() ? [...pvDuet] : []; }
export async function mDuetAnswer(id: string, act: "do" | "later" | "stop"): Promise<void> {
  if (inTauri()) return invoke("mobile_duet_answer", { id, act });
  if (!pvDuet.some((a) => a.id === id)) throw "no_item";
  pvDuet = pvDuet.filter((a) => a.id !== id);
}
export async function mActionAnswer(id: string, yes: boolean): Promise<void> {
  if (inTauri()) return invoke("mobile_action_answer", { id, yes });
  if (!pvActions.some((a) => a.id === id)) throw "no_item";
  pvActions = pvActions.filter((a) => a.id !== id);
}

// ---------- LP1 (Ali's OK 2026-12-11): Learn on the phone (the laptop's cards through the phone link) ----------
/** One card due now, with what each button would do (seconds, from the laptop's FSRS). */
export interface MLearnCard { id: number; front: string; back: string; example: string; new: boolean; after: Record<"again" | "hard" | "good" | "easy", number> }
export interface MLearn { deck?: string; new?: number; review?: number; total?: number; streak?: number; cards?: MLearnCard[] }
const pvAfter = { again: 60, hard: 330, good: 600, easy: 691200 };
let pvLearn: MLearn = { deck: "Turkish", new: 5, review: 12, total: 17, streak: 4, cards: [
  { id: 11, front: "vinç", back: "crane", example: "Vinç sahada.", new: true, after: pvAfter },
  { id: 12, front: "kaç ton?", back: "how many tons?", example: "Bu yük kaç ton?", new: false, after: { again: 600, hard: 86400, good: 259200, easy: 691200 } },
  { id: 13, front: "yarın", back: "tomorrow", example: "Yarın geliyorum.", new: true, after: pvAfter },
] };
export function resetLearnPreview(v?: MLearn) { if (v) pvLearn = v; }
export async function mLearn(): Promise<MLearn> { return inTauri() ? invoke<MLearn>("mobile_learn") : { ...pvLearn, cards: [...(pvLearn.cards ?? [])] }; }
/** Ali's answer: kept on the phone and sent with the time he gave it; FSRS runs on the laptop (the one place for dates). */
export async function mLearnAnswer(id: number, rating: "again" | "hard" | "good" | "easy"): Promise<void> {
  if (inTauri()) return invoke("mobile_learn_answer", { id, rating });
  if (!(pvLearn.cards ?? []).some((c) => c.id === id)) throw "no_item";
  pvLearn = { ...pvLearn, cards: (pvLearn.cards ?? []).filter((c) => c.id !== id) };
}

// ---------- PQ2 (Ali's OK 2026-12-10): Attune's money cards on the phone ----------
/** One card waiting for Ali (the laptop's Attune link decides; the phone only shows and answers). */
export interface MAttune { id: string; kind: "budget" | "receipt" | "task" | string; made: number; body: Record<string, unknown> }
let pvAttune: MAttune[] = [
  { id: "r-0001", kind: "receipt", made: 1765360000000, body: { label: "Diesel, Sokhna site", amount: "1,250", currency: "EGP", budget: "Site materials (Dec)" } },
  { id: "r-0002", kind: "receipt", made: 1765360060000, body: { label: "Safety shoes ×4", amount: "2,370", currency: "EGP", budget: "Site materials (Dec)" } },
  { id: "r-0003", kind: "receipt", made: 1765360120000, body: { label: "Lunch for the crew", amount: "480", currency: "EGP", budget: "Site materials (Dec)" } },
  { id: "b-0001", kind: "budget", made: 1765360180000, body: { name: "Site materials (Dec)", currency: "EGP", total: "12,000", spent_before: "6,200",
    receipts: [{ label: "Diesel, Sokhna site", amount: "1,250" }, { label: "Safety shoes ×4", amount: "2,370" }, { label: "Lunch for the crew", amount: "480" }], spent_now: "10,300", left: "1,700" } },
];
let pvTold: string[] = [];
export function resetAttunePreview(list?: MAttune[]) { if (list) pvAttune = list; pvTold = []; }
export async function mAttune(): Promise<MAttune[]> { return inTauri() ? invoke<MAttune[]>("mobile_attune") : [...pvAttune]; }
export async function mAttuneAnswer(id: string, yes: boolean): Promise<void> {
  if (inTauri()) return invoke("mobile_attune_answer", { id, yes });
  if (!pvAttune.some((a) => a.id === id)) throw "no_item";
  pvAttune = pvAttune.filter((a) => a.id !== id);
}
/** How many cards are new since the last notification (0 = tell nothing). The same rule as phone_side `attune_tell`. */
export async function mAttuneTell(): Promise<number> {
  if (inTauri()) return invoke<number>("mobile_attune_tell");
  const fresh = pvAttune.filter((a) => !pvTold.includes(a.id));
  if (!fresh.length) return 0;
  pvTold = [...pvTold, ...fresh.map((a) => a.id)].filter((id) => pvAttune.some((a) => a.id === id));
  return pvAttune.length;
}
/** A money card? (budgets and receipts: Send asks the phone's unlock) */
export const isMoney = (a: MAttune) => a.kind === "budget" || a.kind === "receipt";
/** The amounts on a budget card add up (code checks; a card that doesn't is shown "Check on the laptop", never sent). */
export function budgetAddsUp(b: Record<string, unknown>): boolean {
  const n = (v: unknown) => Number(String(v ?? "").replace(/,/g, ""));
  const rs = Array.isArray(b.receipts) ? (b.receipts as { amount: unknown }[]).map((r) => n(r.amount)) : [];
  const before = n(b.spent_before), now = n(b.spent_now), total = n(b.total), left = n(b.left);
  if (![before, now, total, left, ...rs].every(Number.isFinite)) return false;
  const cents = (x: number) => Math.round(x * 100);
  return cents(before) + rs.reduce((a, x) => a + cents(x), 0) === cents(now) && cents(total) - cents(now) === cents(left);
}
/** The phone's own unlock (fingerprint, face or PIN) before money goes. Outside the phone (preview) it passes. */
export async function phoneUnlock(reason: string): Promise<boolean> {
  if (!inTauri()) return true;
  try {
    const b = await import("@tauri-apps/plugin-biometric");
    await b.authenticate(reason, { allowDeviceCredential: true, cancelTitle: "Cancel" });
    return true;
  } catch { return false; }
}
/** "Attune: 4 money items waiting" — never an amount on the lock screen (PQ-U1). */
export async function notifyAttune(title: string, body: string): Promise<boolean> {
  if (!inTauri()) return false;
  try {
    const nt = await import("@tauri-apps/plugin-notification");
    let ok = await nt.isPermissionGranted();
    if (!ok) ok = (await nt.requestPermission()) === "granted";
    if (ok) nt.sendNotification({ title, body });
    return ok;
  } catch { return false; }
}
