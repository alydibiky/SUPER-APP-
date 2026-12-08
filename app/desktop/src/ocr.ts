// OCR-U1–U7 (Ali's OK 2026-12-08, combined page S5 + D2 + P3): the scanned-page reader. Talks to Rust
// (src-tauri/src/ocr_app.rs); the reading itself is library.py's. Nothing is downloaded or read by itself: every start
// is a button Ali pressed. Outside the app (browser previews, screenshots) a clearly labelled example plays instead.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { inTauri } from "./engine";

export interface OcrPart { what: string; size: number; licence: string }
export interface OcrPackView {
  /** missing | downloading | installing | installed | failed | paused */
  state: string; have: number; total: number; error: string; parts: OcrPart[]; on_disk: number;
}
export interface ReadNow { id: string; book: number; title: string; page: number; pages: number; left: number[] }
/** One "ocr" event from Rust. */
export interface OcrEvent {
  id: string; book?: number; title?: string; page?: number; pages?: number;
  done?: { read: number; empty: string[] }; paused?: boolean; left?: number[]; error?: string;
  finished?: boolean; read?: number; empty?: number;
}
export interface UnreadBook { book: number; title: string; pages: number }

// ---------- the example for previews (numbers from the combined page) ----------

const MB = 1_000_000;
const PREVIEW_PARTS: OcrPart[] = [
  { what: "RapidOCR (the reader)", size: 27_275_208, licence: "Apache-2.0" },
  { what: "OpenCV (picture tools)", size: 47_789_463, licence: "Apache-2.0" },
  { what: "ONNX Runtime (runs the models)", size: 16_697_937, licence: "MIT" },
  { what: "NumPy (number arrays)", size: 12_573_354, licence: "BSD-3-Clause" },
  { what: "Pillow (pictures)", size: 7_284_777, licence: "MIT-CMU" },
  { what: "9 small helpers", size: 2_949_161, licence: "MIT / BSD / Apache-2.0" },
  { what: "Arabic + English model (PP-OCRv5)", size: 8_005_112, licence: "Apache-2.0" },
];
let preview: OcrPackView = { state: "missing", have: 0, total: PREVIEW_PARTS.reduce((a, p) => a + p.size, 0), error: "", parts: PREVIEW_PARTS, on_disk: 0 };
let previewNow: ReadNow | null = null;
let listeners: ((e: OcrEvent) => void)[] = [];
let packListeners: ((v: OcrPackView) => void)[] = [];
const tellPack = () => packListeners.forEach((f) => f({ ...preview }));
const tell = (e: OcrEvent) => listeners.forEach((f) => f(e));

/** For screenshots and tests: put the example in a given state. */
export function previewSet(v: Partial<OcrPackView>, now?: ReadNow | null) {
  preview = { ...preview, ...v };
  if (now !== undefined) previewNow = now;
  tellPack();
}

// ---------- talking to Rust ----------

export async function ocrView(): Promise<OcrPackView> {
  if (inTauri()) return invoke<OcrPackView>("ocr_view");
  return { ...preview };
}
/** "Download and read N pages" (id + books) or Settings' Download… (no books): reading starts by itself after the
 *  download passed its checks only when books were given (OCR-U6: no second ask). */
export async function ocrDownload(id?: string, books?: number[]): Promise<void> {
  if (inTauri()) { await invoke("ocr_download", { id: id ?? null, books: books ?? null }); return; }
  preview = { ...preview, state: "downloading", have: Math.round(preview.total * 0.37) };
  tellPack();
}
export async function ocrPauseDownload(): Promise<void> {
  if (inTauri()) { await invoke("ocr_pause_download"); return; }
  preview = { ...preview, state: "paused" };
  tellPack();
}
/** Settings · Add-ons → Remove… (asked first). Pages already read stay searchable. */
export async function ocrRemove(): Promise<OcrPackView> {
  if (inTauri()) return invoke<OcrPackView>("ocr_remove");
  preview = { ...preview, state: "missing", have: 0, on_disk: 0 };
  tellPack();
  return { ...preview };
}
/** "Read them" / "Resume" (the pack is there). */
export async function ocrRead(id: string, books: number[]): Promise<void> {
  if (inTauri()) { await invoke("ocr_read", { id, books }); return; }
  previewNow = { id, book: books[0], title: "LTM 1100 service manual (scan)", page: 12, pages: 46, left: books.slice(1) };
  tell({ id, book: books[0], title: previewNow.title, page: 12, pages: 46 });
}
export async function ocrPause(): Promise<void> {
  if (inTauri()) { await invoke("ocr_pause"); return; }
  if (previewNow) tell({ id: previewNow.id, book: previewNow.book, paused: true, left: [previewNow.book, ...previewNow.left] });
  previewNow = null;
}
export async function ocrNow(): Promise<ReadNow | null> {
  if (inTauri()) return invoke<ReadNow | null>("ocr_now");
  return previewNow ? { ...previewNow } : null;
}
export async function onOcr(cb: (e: OcrEvent) => void): Promise<() => void> {
  if (inTauri()) return listen<OcrEvent>("ocr", (e) => cb(e.payload));
  listeners.push(cb);
  return () => { listeners = listeners.filter((x) => x !== cb); };
}
/** The pack's state after a download ended (passed, failed or paused). While it downloads, the screen polls ocrView. */
export async function onOcrPack(cb: (v: OcrPackView) => void): Promise<() => void> {
  if (inTauri()) return listen<OcrPackView>("ocr_pack", (e) => cb(e.payload));
  packListeners.push(cb);
  return () => { packListeners = packListeners.filter((x) => x !== cb); };
}

export const PREVIEW_MB = MB;

// screenshots only (the browser preview, never the app): put the example in a state, or play a Rust event
if (!inTauri() && typeof window !== "undefined") {
  (window as unknown as { __ocr: unknown }).__ocr = { set: previewSet, tell: (e: OcrEvent) => tell(e) };
}
