// The line at the bottom of the Models screen (Ali's F1, OK U6–U9, 2026-12-08). Rust (src-tauri/src/old_copies.rs)
// lists the older model copies kept aside and frees one: Recycle Bin first; "for good" only after Windows refused.
// Outside the app (preview, tests) it uses the real example: the 2-bit big brain, 66.4 GB, set aside 2026-12-07.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";
import { t, type Lang } from "./i18n";

export interface Copy { folder: string; model: string; set_aside: number; bytes: number }
export interface OldView { copies: Copy[]; bytes: number }
export type Freed = { done: "recycled"; bytes: number } | { done: "too_big"; bytes: number; why: string } | { done: "deleted"; bytes: number };

const GB = 1024 ** 3;
const previewCopy: Copy = { folder: "brain-1796644800", model: "brain", set_aside: 1796644800, bytes: Math.round(66.4 * GB) };
let preview: Copy[] = [previewCopy];
const previewBig = () => typeof location !== "undefined" && new URLSearchParams(location.search).get("old") === "big";
let refused = new Set<string>();

export async function oldView(): Promise<OldView> {
  if (inTauri()) return invoke<OldView>("old_copies_view");
  return { copies: preview.map((c) => ({ ...c })), bytes: preview.reduce((a, c) => a + c.bytes, 0) };
}
export async function oldFree(folder: string, forGood: boolean): Promise<Freed> {
  if (inTauri()) return invoke<Freed>("old_copies_free", { folder, forGood });
  const c = preview.find((x) => x.folder === folder);
  if (!c) throw "not a kept copy";
  if (forGood) {
    if (!refused.has(folder)) throw "first move it to the Recycle Bin";
    preview = preview.filter((x) => x !== c);
    return { done: "deleted", bytes: c.bytes };
  }
  if (previewBig()) { refused.add(folder); return { done: "too_big", bytes: c.bytes, why: "too big for the Recycle Bin" }; }
  preview = preview.filter((x) => x !== c);
  return { done: "recycled", bytes: c.bytes };
}
/** Tests only: back to the example. */
export function resetPreview() { preview = [previewCopy]; refused = new Set(); }

/** Bytes → "66.4" (GB, one decimal, like the Models screen). */
export function gbText(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0";
  const tenths = Math.round((bytes / GB) * 10);
  return tenths % 10 === 0 ? String(tenths / 10) : (tenths / 10).toFixed(1);
}
/** The day a copy was set aside, as 2026-12-07 (the laptop's own day), or "" when the folder name has none. */
export function dayText(secs: number): string {
  if (!secs) return "";
  const d = new Date(secs * 1000);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}
/** "Older copies kept aside: 66.4 GB (1 model)" — null when nothing is kept aside (U6: then no line). */
export function oldLine(lang: Lang, v: OldView): string | null {
  if (!v.copies.length || v.bytes <= 0) return null;
  const gb = gbText(v.bytes);
  return v.copies.length === 1 ? t(lang, "old.line1", { gb }) : t(lang, "old.line", { gb, n: v.copies.length });
}
