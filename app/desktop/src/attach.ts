// DOC-U5 (Ali's OK U1–U8, 2026-12-06): the files and folders Ali gives the chat. Rust (src-tauri/src/attach.rs)
// keeps the real paths; this screen only ever gets names, kinds, sizes and counts. Outside the app (previews,
// screenshots) clearly labelled stand-ins play Ali's examples.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { inTauri } from "./engine";

/** One chip: a file, or a folder with its files. kind: pdf | docx | xlsx | pptx | csv | text | image | other | folder */
export interface AttachView {
  id: number; name: string; kind: string; size: number;
  files?: number; pages?: number; counts?: [string, number][]; more?: boolean;
}
export interface RecentView { name: string; kind: string; size: number; when: number }
export interface AttachOut { added: AttachView[]; skipped: string[]; pending: AttachView[] }

/** U8: the result card (src-tauri/src/own_tool.rs OwnDetail). */
export interface OwnMade { name: string; path: string; kind: string; size: number; pages: number; pictures: string[]; office: string }
export interface OwnDetail {
  op: string; made: OwnMade[]; from: [string, number][]; filled: [string, string][]; left_empty: string[]; changes: [string, string, number][];
}

// ---- preview stand-ins (Ali's examples from the combined page; numbers add up) ----
const DAY = 86_400;
const NOW = 1_796_515_200; // 2026-12-06
const INVOICES: Omit<AttachView, "id"> = { name: "Invoices Nov", kind: "folder", size: 2_861_000, files: 12, pages: 17, counts: [["pdf", 12]] };
export const PREVIEW_RECENT: RecentView[] = [
  { name: "Quote Al-Sayer.pdf", kind: "pdf", size: 32_898, when: NOW },
  { name: "Letter Al-Sayer.docx", kind: "docx", size: 36_922, when: NOW - DAY },
  { name: "KOC permit form.pdf", kind: "pdf", size: 88_310, when: NOW - 2 * DAY },
  { name: "Fleet hours.xlsx", kind: "xlsx", size: 14_204, when: NOW - 3 * DAY },
  { name: "Fleet brochure.pdf", kind: "pdf", size: 1_204_500, when: NOW - 4 * DAY },
  { name: "Terms.pdf", kind: "pdf", size: 41_200, when: NOW - 4 * DAY },
];
const PREVIEW_PAGES: Record<string, number> = { "Quote Al-Sayer.pdf": 1, "KOC permit form.pdf": 1, "Fleet brochure.pdf": 12, "Terms.pdf": 2 };
let previewPending: AttachView[] = [];
let previewNext = 1;
let previewListeners: ((o: AttachOut) => void)[] = [];
function previewAdd(v: Omit<AttachView, "id">): AttachOut {
  if (previewPending.some((x) => x.name === v.name)) return { added: [], skipped: [], pending: [...previewPending] };
  const c = { ...v, id: previewNext++ };
  previewPending = [...previewPending, c];
  return { added: [c], skipped: [], pending: [...previewPending] };
}
/** Preview only: what a drop of these stand-ins does (the screenshots use it). */
export function previewDrop(which: "invoices" | "mixed"): void {
  const out = which === "invoices" ? previewAdd(INVOICES)
    : [previewAdd({ name: "Site photos", kind: "folder", size: 9_400_000, files: 8, counts: [["image", 8]] }), previewAdd({ name: "Fleet hours.xlsx", kind: "xlsx", size: 14_204, files: 1 }), previewAdd({ name: "Terms.pdf", kind: "pdf", size: 41_200, files: 1, pages: 2 })].pop()!;
  previewListeners.forEach((l) => l(out));
}

// screenshots drive the drop stand-ins from the page (never in the app)
if (!inTauri() && typeof window !== "undefined") (window as unknown as { __previewDrop?: typeof previewDrop }).__previewDrop = previewDrop;

/** U1: 📎 → Files… or A folder… (Windows' own picker, opened by Rust). */
export async function attachPick(folder: boolean): Promise<AttachOut> {
  if (inTauri()) return invoke<AttachOut>("attach_pick", { folder });
  return folder ? previewAdd(INVOICES) : previewAdd({ name: "Letter Al-Sayer.docx", kind: "docx", size: 36_922, files: 1 });
}
export async function attachPending(): Promise<AttachView[]> {
  if (inTauri()) return invoke<AttachView[]>("attach_pending");
  return [...previewPending];
}
export async function attachRemove(id: number): Promise<AttachView[]> {
  if (inTauri()) return invoke<AttachView[]>("attach_remove", { id });
  previewPending = previewPending.filter((x) => x.id !== id);
  return [...previewPending];
}
/** U4: recent files (Documents/Super App + files given before), newest first. */
export async function attachRecent(): Promise<RecentView[]> {
  if (inTauri()) return invoke<RecentView[]>("attach_recent");
  return PREVIEW_RECENT;
}
/** A tap on a recent file: by its name only (the screen never sends a path). */
export async function attachAddRecent(name: string): Promise<AttachView[]> {
  if (inTauri()) return invoke<AttachView[]>("attach_add_recent", { name });
  const r = PREVIEW_RECENT.find((x) => x.name === name);
  if (r) previewAdd({ name: r.name, kind: r.kind, size: r.size, files: 1, pages: PREVIEW_PAGES[r.name] ?? 0 });
  return [...previewPending];
}
/** Preview only: Send takes the chips (in the app, Rust takes them on chat_send). */
export function previewTake(): AttachView[] {
  const t = previewPending;
  previewPending = [];
  return t;
}
/** U2: files or folders dropped on the window (Rust adds them and tells the screen). */
export async function onAttach(cb: (o: AttachOut) => void): Promise<() => void> {
  if (inTauri()) return listen<AttachOut>("attach", (e) => cb(e.payload));
  previewListeners.push(cb);
  return () => { previewListeners = previewListeners.filter((x) => x !== cb); };
}
/** U2: the chat lights up while files are dragged over the window (Tauri's own drag events). */
export async function onDragOver(cb: (over: boolean) => void): Promise<() => void> {
  if (!inTauri()) return () => {};
  const offs = await Promise.all([
    listen("tauri://drag-enter", () => cb(true)),
    listen("tauri://drag-leave", () => cb(false)),
    listen("tauri://drag-drop", () => cb(false)),
  ]);
  return () => offs.forEach((f) => f());
}
