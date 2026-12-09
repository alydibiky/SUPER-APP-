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
export interface MQItem { id: string; kind: "Question" | "Voice" | "Photo"; label: string; state: "Waiting" | "Sent" | "Done"; made_ms: number }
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
/** Previews and screenshots only: show another status line (Wi-Fi, tunnel, no line, not paired). */
export function setPreviewLine(line: LineState) { pv.state = { ...pv.state, line }; }
// Preview only: "?phone&line=unpaired" (or wifi, none…) opens the phone screens on that status line.
if (typeof location !== "undefined") {
  const want = new URLSearchParams(location.search).get("line");
  if (want && ["connected", "wifi", "tunnel", "none", "unpaired"].includes(want)) setPreviewLine(want as LineState);
}
