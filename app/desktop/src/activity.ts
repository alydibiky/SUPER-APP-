// Talks to the Rust "What happened" log and backups (activity_store.rs, backup_desk.rs; A-U1–U5).
// Outside the app (browser previews and screenshots) a clearly labelled preview history is used:
// Ali's real examples from the approved A4 page (the Al-Sayer quote, LTM 1100 rate, a backup).
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export interface ActEvent { ms: number; kind: string; what: string; text: string; detail: string; money: boolean; path?: string; ids?: number[]; /** DS2b: the assistant saved (Undo deletes it) */ assistant?: string }
export interface Manifest { made_ms: number; why: string; chats: number; facts: number; skills: number; templates: number }
export interface BackupInfo { name: string; bytes: number; manifest: Manifest }
export const FILTERS = ["all", "files", "memory", "money", "internet", "models", "backups"] as const;

const t = (d: string, hm: string) => Date.parse(`${d}T${hm}:00`);
const PREVIEW: ActEvent[] = [
  { ms: t("2026-12-05", "10:42"), kind: "files", what: "file_made", text: "Quote Al-Sayer.xlsx", detail: "5 formulas ✓ · Total 9,834.23 · you tapped Looks right", money: true, path: "C:\\Users\\Ali\\Documents\\Super App\\Quote Al-Sayer.xlsx" },
  { ms: t("2026-12-05", "10:40"), kind: "memory", what: "remembered", text: "LTM 1100 · Kuwait · day rate 1,200 KWD", detail: "you tapped Remember", money: true, ids: [3] },
  { ms: t("2026-12-05", "10:39"), kind: "memory", what: "remembered", text: "Al-Sayer Group pays after 30 days", detail: "", money: false, ids: [2] },
  { ms: t("2026-12-05", "10:12"), kind: "internet", what: "web", text: "KWD to EGP rate today", detail: "2 sources, numbers checked", money: false },
  { ms: t("2026-12-05", "09:15"), kind: "backups", what: "backup", text: "12 chats, 37 facts, 4 skills", detail: "3.2 MB · daily", money: false },
  { ms: t("2026-12-04", "17:05"), kind: "models", what: "model", text: "jais-3", detail: "loaded in 6.1 s", money: false },
  { ms: t("2026-12-04", "09:15"), kind: "backups", what: "backup", text: "12 chats, 35 facts, 4 skills", detail: "3.1 MB · daily", money: false },
];
const MB = 1_048_576;
let previewBackups: BackupInfo[] = [
  { name: "Super App backup 2026-12-05 0915.zip", bytes: Math.round(3.2 * MB), manifest: { made_ms: t("2026-12-05", "09:15"), why: "daily", chats: 12, facts: 37, skills: 4, templates: 2 } },
  { name: "Super App backup 2026-12-04 0915.zip", bytes: Math.round(3.1 * MB), manifest: { made_ms: t("2026-12-04", "09:15"), why: "daily", chats: 12, facts: 35, skills: 4, templates: 2 } },
];

/** The same filter and search Rust makes (lower case; every word), only for the preview. */
const match = (e: ActEvent, filter: string, q: string) =>
  (filter === "all" || (filter === "money" ? e.money : e.kind === filter)) &&
  q.toLowerCase().split(/\s+/).filter(Boolean).every((w) => `${e.text} ${e.detail}`.toLowerCase().includes(w));

export async function activityList(filter: string, query: string): Promise<ActEvent[]> {
  if (inTauri()) return invoke<ActEvent[]>("activity_list", { filter, query });
  return PREVIEW.filter((e) => match(e, filter, query));
}
export async function backupsList(): Promise<BackupInfo[]> {
  if (inTauri()) return invoke<BackupInfo[]>("backups_list");
  return [...previewBackups];
}
/** Errors come back as short codes: disk, not_found, damaged, unsafe. */
export async function backupNow(): Promise<BackupInfo> {
  if (inTauri()) return invoke<BackupInfo>("backup_now");
  const b: BackupInfo = { name: "Super App backup 2026-12-05 1050.zip", bytes: Math.round(3.2 * MB), manifest: { made_ms: t("2026-12-05", "10:50"), why: "now", chats: 12, facts: 37, skills: 4, templates: 2 } };
  previewBackups = [b, ...previewBackups];
  return b;
}
/** Returns the name of the backup of "now" that was made first. */
export async function backupRestore(name: string): Promise<string> {
  if (inTauri()) return invoke<string>("backup_restore", { name });
  if (!previewBackups.some((b) => b.name === name)) throw "not_found";
  return "Super App backup 2026-12-05 1051.zip";
}
