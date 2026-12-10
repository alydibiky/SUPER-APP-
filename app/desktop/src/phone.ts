// Settings → Phone link (Ali's U1, U3, U4, OK 2026-12-08). Talks to Rust (src-tauri/src/phone_app.rs).
// Nothing connects without Allow; Remove asks first (on the screen). Outside the app (browser previews,
// screenshots) a clearly labelled example plays instead, with the combined page's names.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export interface PhoneDevice { id: string; name: string; paired_ms: number; seen_ms: number; way?: string }

/** U4, the laptop's status bar: "Phone: Wi-Fi" / "Phone: tunnel" while a paired phone was heard from in the last
 *  2.5 minutes (the phone checks in every minute); nothing otherwise. The latest-seen phone decides. */
export const PHONE_BAR_MS = 150_000;
export function phoneBarKey(v: Pick<PhoneView, "on" | "devices">, now: number): "phone.barWifi" | "phone.barTunnel" | null {
  if (!v.on) return null;
  const recent = v.devices.filter((d) => (d.way === "wifi" || d.way === "tunnel") && d.seen_ms <= now + 5_000 && now - d.seen_ms <= PHONE_BAR_MS);
  if (!recent.length) return null;
  const last = recent.reduce((a, b) => (b.seen_ms > a.seen_ms ? b : a));
  return last.way === "wifi" ? "phone.barWifi" : "phone.barTunnel";
}
export interface PhoneView {
  on: boolean; starting: boolean; ready: boolean; error: string | null;
  pair: { qr_svg: string; code: string; code_left: number; left: number } | null;
  asking: { name: string; id: string; emojis: { e: string; name: string }[] } | null;
  devices: PhoneDevice[];
}

// ---------- the example for previews ----------

const PREVIEW_PHONE_ID = "5f".repeat(32);
let prev: PhoneView = { on: false, starting: false, ready: false, error: null, pair: null, asking: null, devices: [] };
let pairAt = 0;
let askTimer: ReturnType<typeof setTimeout> | null = null;

/** A QR-looking picture for previews only (three corner squares + a fixed pattern); the app draws the real one. */
export function previewQr(): string {
  const n = 25, cell = 8, q = 4 * cell;
  const on = (x: number, y: number) => {
    const fin = (ox: number, oy: number) => x >= ox && x < ox + 7 && y >= oy && y < oy + 7 &&
      (x === ox || x === ox + 6 || y === oy || y === oy + 6 || (x >= ox + 2 && x <= ox + 4 && y >= oy + 2 && y <= oy + 4));
    if (fin(0, 0) || fin(n - 7, 0) || fin(0, n - 7)) return true;
    if ((x < 8 && y < 8) || (x >= n - 8 && y < 8) || (x < 8 && y >= n - 8)) return false;
    return ((x * 7 + y * 13 + x * y * 3) % 5) < 2;
  };
  let r = "";
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) if (on(x, y)) r += `<rect x="${q + x * cell}" y="${q + y * cell}" width="${cell}" height="${cell}"/>`;
  const size = n * cell + 2 * q;
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${size} ${size}" width="${size}" height="${size}"><rect width="100%" height="100%" fill="#fff"/><g fill="#000">${r}</g></svg>`;
}

function previewPair(): PhoneView["pair"] {
  if (!pairAt) return null;
  const el = Date.now() - pairAt;
  if (el > 600_000) { pairAt = 0; return null; }
  return { qr_svg: previewQr(), code: "482 913", code_left: Math.ceil((60_000 - (el % 60_000)) / 1000), left: Math.ceil((600_000 - el) / 1000) };
}

// Preview only: "?phoneway=tunnel" (or wifi) shows a paired phone heard from just now, for the status bar.
if (typeof location !== "undefined") {
  const w = new URLSearchParams(location.search).get("phoneway");
  if (w === "wifi" || w === "tunnel") prev = { ...prev, on: true, ready: true, devices: [{ id: PREVIEW_PHONE_ID, name: "Ali's Honor", paired_ms: Date.now() - 86_400_000, seen_ms: Date.now(), way: w }] };
}

function view(): PhoneView { return { ...prev, pair: previewPair(), devices: [...prev.devices] }; }

export async function phoneView(): Promise<PhoneView> {
  if (inTauri()) return invoke<PhoneView>("phone_view");
  return view();
}

export async function phoneOn(on: boolean): Promise<PhoneView> {
  if (inTauri()) return invoke<PhoneView>("phone_on", { on });
  prev = { ...prev, on, ready: on, error: null, asking: null };
  if (!on) pairAt = 0;
  return view();
}

/** "Pair a phone": the preview's phone "Ali's Honor" scans 1.5 s later and asks. */
export async function phonePair(): Promise<PhoneView> {
  if (inTauri()) return invoke<PhoneView>("phone_pair");
  pairAt = Date.now();
  if (askTimer) clearTimeout(askTimer);
  askTimer = setTimeout(() => {
    prev = { ...prev, asking: { name: "Ali's Honor", id: PREVIEW_PHONE_ID, emojis: [
      { e: "🐪", name: "camel" }, { e: "⚓", name: "anchor" }, { e: "🌙", name: "moon" }, { e: "🔑", name: "key" }] } };
  }, 1500);
  return view();
}

export async function phoneCancel(): Promise<PhoneView> {
  if (inTauri()) return invoke<PhoneView>("phone_cancel");
  pairAt = 0;
  return view();
}

export async function phoneAnswer(id: string, allow: boolean): Promise<PhoneView> {
  if (inTauri()) return invoke<PhoneView>("phone_answer", { id, allow });
  if (prev.asking?.id !== id) throw "gone";
  const name = prev.asking.name;
  prev = { ...prev, asking: null };
  if (allow) {
    pairAt = 0;
    const now = Date.now();
    prev.devices = [...prev.devices.filter((d) => d.id !== id), { id, name, paired_ms: now, seen_ms: now }];
  }
  return view();
}

export async function phoneRemove(id: string): Promise<PhoneView> {
  if (inTauri()) return invoke<PhoneView>("phone_remove", { id });
  prev = { ...prev, devices: prev.devices.filter((d) => d.id !== id) };
  return view();
}

/** "8 Dec, 17:20" (today: "17:20"). */
export function whenText(ms: number, now = Date.now()): string {
  const d = new Date(ms), n = new Date(now);
  const time = d.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" });
  if (d.toDateString() === n.toDateString()) return `today ${time}`;
  const day = d.toLocaleDateString("en-GB", { day: "numeric", month: "short", ...(d.getFullYear() !== n.getFullYear() ? { year: "numeric" } : {}) });
  return `${day}, ${time}`;
}

// ---------- U5 kept on the phone, U7 arrived from the phone ----------

export interface KeepLib { name: string; on: boolean; books: number; mb: number | null; failed: boolean }
export interface KeepView { chats: number; chats_mb: number; libs: KeepLib[]; total_mb: number }
/** kind: voice | photos (one row per batch) | file. path: what Open opens (the report, else the first photo, or the
 *  file). note: what the laptop did with a batch (report:…, library:Sites, saved:…, no_picture_model). */
export interface Arrived {
  id: string; name: string; state: string; added_ms: number; seconds: number;
  kind?: "voice" | "photos" | "file"; path?: string; count?: number; n?: number; note?: string; bytes?: number;
}

/** What a row offers (PF6): Open (or only its folder), Add to library (PDF, Word, text), Save a copy. Nothing opens
 *  by itself; a file that could run a program only shows its folder (the laptop checks the same, phone_app.rs). */
const RUNS = new Set(["exe", "com", "bat", "cmd", "msi", "msp", "msix", "appx", "appxbundle", "ps1", "psm1", "vbs", "vbe", "js", "jse", "wsf", "wsh", "scr", "pif", "lnk", "url", "reg", "hta", "cpl", "jar", "msc", "inf", "dll", "sys", "application", "gadget", "scf", "settingcontent-ms", "iso"]);
const extOf = (p: string) => { const n = p.split(/[\\/]/).pop() ?? ""; const k = n.lastIndexOf("."); return k > 0 ? n.slice(k + 1).toLowerCase() : ""; };
export function arrivedActions(a: Arrived): { open: boolean; folder: boolean; library: boolean; save: boolean } {
  if (!a.kind || a.kind === "voice" || !a.path) return { open: false, folder: false, library: false, save: false };
  const ext = extOf(a.path.trim().replace(/[. ]+$/, ""));
  const book = ["pdf", "docx", "txt", "md"].includes(ext);
  if (a.kind === "photos") return { open: ext === "pdf", folder: true, library: book, save: ext === "pdf" };
  return { open: ext !== "" && !RUNS.has(ext), folder: true, library: book, save: true };
}
export async function phoneArrivedOpen(id: string, folder: boolean): Promise<void> { if (inTauri()) await invoke("phone_arrived_open", { id, folder }); }
export async function phoneArrivedLibrary(id: string, lib: string): Promise<void> { if (inTauri()) await invoke("phone_arrived_library", { id, lib }); }
/** SH2: the phone's choice for this file ("pdf" | "ask" | …), read from the laptop's note on it. */
export const arrivedDest = (a: Arrived): string => (a.kind === "file" ? ((a.note ?? "").split(":")[0] ?? "") : "");
export async function phoneArrivedPdf(id: string): Promise<FileViewLike | null> { return inTauri() ? invoke<FileViewLike>("phone_arrived_pdf", { id }) : null; }
export async function phoneArrivedAsk(id: string): Promise<void> { if (inTauri()) await invoke("phone_arrived_ask", { id }); }
export type FileViewLike = { id: string; name: string } & Record<string, unknown>;
export async function phoneArrivedSave(id: string): Promise<boolean> { return inTauri() ? invoke<boolean>("phone_arrived_save", { id }) : true; }

// the combined page's example: chats 3.1 MB + Crane manuals 84.2 MB + Permits 9.6 MB = 96.9 MB
const PREVIEW_LIBS: KeepLib[] = [
  { name: "Crane manuals", on: true, books: 6, mb: 84.2, failed: false },
  { name: "Permits", on: true, books: 12, mb: 9.6, failed: false },
  { name: "Study", on: false, books: 0, mb: null, failed: false },
];
let prevKeep: KeepView = keepTotals({ chats: 42, chats_mb: 3.1, libs: PREVIEW_LIBS, total_mb: 0 });

/** The total is the chats plus the ticked libraries, worked out (never typed). */
export function keepTotals(v: KeepView): KeepView {
  const sum = v.chats_mb + v.libs.filter((l) => l.on).reduce((s, l) => s + (l.mb ?? 0), 0);
  return { ...v, total_mb: Math.round(sum * 10) / 10 };
}

export async function phoneKeepView(): Promise<KeepView> {
  if (inTauri()) return invoke<KeepView>("phone_keep_view");
  return prevKeep;
}

export async function phoneKeepSet(libs: string[]): Promise<KeepView> {
  if (inTauri()) return invoke<KeepView>("phone_keep_set", { libs });
  const sizes: Record<string, [number, number]> = { "Crane manuals": [6, 84.2], Permits: [12, 9.6], Study: [3, 21.5] };
  prevKeep = keepTotals({ ...prevKeep, libs: prevKeep.libs.map((l) => {
    const on = libs.includes(l.name);
    return { ...l, on, books: on ? sizes[l.name][0] : 0, mb: on ? sizes[l.name][1] : null };
  }) });
  return prevKeep;
}

export async function phoneArrived(): Promise<Arrived[]> {
  if (inTauri()) return invoke<Arrived[]>("phone_arrived");
  const t0 = Date.UTC(2026, 11, 8, 15, 20);
  const docs = "C:\\Users\\Ali\\Documents\\Super App\\Phone\\";
  return [
    { id: "b1", name: "Ahmadi GC-15", state: "copies", added_ms: t0 - 30_000, seconds: 0, kind: "photos", path: docs + "2026-12-08 Ahmadi GC-15\\2026-12-08 Ahmadi GC-15 report.pdf", count: 6, n: 6, note: "report:2026-12-08 Ahmadi GC-15 report.pdf", bytes: 3_100_000 },
    { id: "f1", name: "KOC lifting permit.pdf", state: "done", added_ms: t0 - 40_000, seconds: 0, kind: "file", path: docs + "Files\\KOC lifting permit.pdf", count: 1, n: 1, note: "", bytes: 1_100_000 },
    { id: "f0", name: "Site sketch.jpg", state: "done", added_ms: t0 - 50_000, seconds: 0, kind: "file", path: docs + "Files\\Site sketch.jpg", count: 1, n: 1, note: "", bytes: 900_000 },
    { id: "t3", name: "Voice note · rigging plan", state: "reading", added_ms: t0 - 60_000, seconds: 125 },
    { id: "t2", name: "Voice note · Al-Sayer call back", state: "done", added_ms: t0 - 120_000, seconds: 48 },
    { id: "t1", name: "Voice note · GC-15 ground check", state: "done", added_ms: t0 - 180_000, seconds: 72 },
  ];
}

/** A voice note's length as "m:ss". Rounded once, then split (59.6 s is "1:00", never "0:00"). */
export const mmss = (s: number): string => {
  const r = Math.round(Math.max(0, Number.isFinite(s) ? s : 0));
  return `${Math.floor(r / 60)}:${String(r % 60).padStart(2, "0")}`;
};
