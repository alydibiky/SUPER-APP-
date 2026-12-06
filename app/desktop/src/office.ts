// DOC-U4: LibreOffice for Word page pictures (src-tauri/src/office.rs). Nothing is downloaded until Ali
// taps "Download" on the card that shows the size and licence. Outside the app (browser previews and
// screenshots) a clearly labelled stand-in plays the same steps without fetching anything.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { inTauri } from "./engine";

export interface Offer { version: string; url: string; size: number; sha256: string; licence: string }
export interface OfficeEvent { phase: "downloading" | "ready" | "failed"; have: number; total: number; error: string }
export interface OfficeStatus { found: "" | "app" | "system"; busy: boolean }

/** The stand-in's offer: the real version and licence; the size is an example (the real one is read from LibreOffice's server). */
export const PREVIEW_OFFER: Offer = { version: "26.8.3", url: "https://download.documentfoundation.org/libreoffice/stable/26.8.3/win/x86_64/LibreOffice_26.8.3_Win_x86-64.msi", size: 357_000_000, sha256: "", licence: "MPL-2.0" };
let previewFound: OfficeStatus["found"] = "";
let previewListeners: ((e: OfficeEvent) => void)[] = [];
let previewTimer: ReturnType<typeof setInterval> | null = null;

export async function officeStatus(): Promise<OfficeStatus> {
  if (inTauri()) return invoke<OfficeStatus>("office_status");
  return { found: previewFound, busy: previewTimer !== null };
}
export async function officeOffer(): Promise<Offer> {
  if (inTauri()) return invoke<Offer>("office_offer");
  return { ...PREVIEW_OFFER };
}
export async function officeGet(seen: Offer): Promise<void> {
  if (inTauri()) return invoke("office_get", { seen });
  let have = 0;
  const fail = (globalThis as { __SA_OFFICE_FAIL?: string }).__SA_OFFICE_FAIL;
  previewTimer = setInterval(() => {
    have = Math.min(seen.size, have + seen.size / 4);
    const done = have >= seen.size;
    const ev: OfficeEvent = done ? (fail ? { phase: "failed", have: 0, total: seen.size, error: fail } : { phase: "ready", have, total: seen.size, error: "" }) : { phase: "downloading", have, total: seen.size, error: "" };
    if (done) { if (previewTimer) clearInterval(previewTimer); previewTimer = null; if (!fail) previewFound = "app"; }
    previewListeners.forEach((f) => f(ev));
  }, 250);
}
export async function officeCancel(): Promise<void> {
  if (inTauri()) return invoke("office_cancel");
  if (previewTimer) clearInterval(previewTimer);
  previewTimer = null;
  previewListeners.forEach((f) => f({ phase: "failed", have: 0, total: 0, error: "cancelled" }));
}
export async function onOffice(cb: (e: OfficeEvent) => void): Promise<() => void> {
  if (inTauri()) return listen<OfficeEvent>("office", (e) => cb(e.payload));
  previewListeners = [...previewListeners, cb];
  return () => { previewListeners = previewListeners.filter((f) => f !== cb); };
}
