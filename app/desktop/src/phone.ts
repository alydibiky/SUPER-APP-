// Settings → Phone link (Ali's U1, U3, U4, OK 2026-12-08). Talks to Rust (src-tauri/src/phone_app.rs).
// Nothing connects without Allow; Remove asks first (on the screen). Outside the app (browser previews,
// screenshots) a clearly labelled example plays instead, with the combined page's names.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export interface PhoneDevice { id: string; name: string; paired_ms: number; seen_ms: number }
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
