// Every line of "What happened" and the Backups card (A-U1–U5, Ali's OK 2026-12-06), decided here so it
// is tested; the screen only draws them. Names, facts and file names are kept as written (isolated).
import type { ActEvent, BackupInfo } from "./activity";
import { localDigits, t, type Key, type Lang } from "./i18n";

const ISO = (s: string) => "⁨" + s + "⁩";
const MON = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const DAY = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const ICON: Record<string, string> = { file_made: "📄", code_saved: "📄", remembered: "🧠", price_no: "🧠", forgot: "🧠", corrected: "📘", strength: "💪", assistant_saved: "⭐", web: "🌐", model: "🤖", backup: "🛟", restore: "🛟" };
const KNOWN = Object.keys(ICON);

export const actIcon = (e: ActEvent) => ICON[e.what] ?? "•";

/** The line itself and its second part. */
export function actLine(lang: Lang, e: ActEvent): { main: string; sub: string } {
  const what = KNOWN.includes(e.what) ? e.what : "other";
  return { main: t(lang, ("happened." + what) as Key, { text: ISO(e.text) }), sub: e.detail ? ISO(e.detail) : "" };
}

/** Open (a saved file), Undo (a fact just remembered → trash), Put back (forgotten facts), or nothing. */
export function actAction(e: ActEvent): "open" | "undo" | "putback" | null {
  if (e.path) return "open";
  if (e.what === "remembered" && e.ids?.length) return "undo";
  if (e.what === "assistant_saved" && e.assistant) return "undo";
  if (e.what === "forgot" && e.ids?.length) return "putback";
  return null;
}

/** "10:42" in the laptop's own time. */
export function actTime(lang: Lang, ms: number): string {
  const d = new Date(ms);
  return localDigits(lang, `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`);
}

const dayKey = (ms: number) => { const d = new Date(ms); return `${d.getFullYear()}-${d.getMonth()}-${d.getDate()}`; };

/** "Today · 5 Dec", "Yesterday · 4 Dec", "Wed · 3 Dec", with the year when it isn't this year. */
export function dayHeading(lang: Lang, ms: number, now = Date.now()): string {
  const d = new Date(ms);
  const y = d.getFullYear() !== new Date(now).getFullYear() ? ` ${d.getFullYear()}` : "";
  const date = localDigits(lang, `${d.getDate()} ${MON[d.getMonth()]}${y}`);
  const yest = new Date(now); yest.setDate(yest.getDate() - 1);
  const name = dayKey(ms) === dayKey(now) ? t(lang, "happened.today") : dayKey(ms) === dayKey(yest.getTime()) ? t(lang, "happened.yesterday") : DAY[d.getDay()];
  return `${name} · ${date}`;
}

/** Events grouped by the laptop's day, newest day first, newest first inside a day. */
export function byDay(list: ActEvent[]): ActEvent[][] {
  const out: ActEvent[][] = [];
  for (const e of [...list].sort((a, b) => b.ms - a.ms)) {
    const last = out[out.length - 1];
    if (last && dayKey(last[0].ms) === dayKey(e.ms)) last.push(e); else out.push([e]);
  }
  return out;
}

const mb = (lang: Lang, bytes: number) => localDigits(lang, (bytes / 1_048_576).toFixed(1)) + " MB";
const when = (lang: Lang, ms: number, now: number) => {
  const h = dayHeading(lang, ms, now).split(" · ");
  const day = h[0] === t(lang, "happened.today") || h[0] === t(lang, "happened.yesterday") ? h[0].toLowerCase() : h[1];
  return `${day} ${actTime(lang, ms)}`;
};

/** The Backups card's first line: the newest backup, or "none yet". */
export function backupLast(lang: Lang, list: BackupInfo[], now = Date.now()): string {
  const b = list[0];
  if (!b) return t(lang, "backup.none");
  const m = b.manifest;
  return t(lang, "backup.last", { when: when(lang, m.made_ms, now), chats: localDigits(lang, String(m.chats)), facts: localDigits(lang, String(m.facts)), skills: localDigits(lang, String(m.skills)), size: mb(lang, b.bytes) });
}

/** One row of the restore list: "4 Dec 09:15 · daily · 3.1 MB". */
export function backupRow(lang: Lang, b: BackupInfo, now = Date.now()): string {
  const why = ["daily", "now", "before_update", "before_restore"].includes(b.manifest.why) ? b.manifest.why : "daily";
  return `${when(lang, b.manifest.made_ms, now)} · ${t(lang, ("backup.why." + why) as Key)} · ${mb(lang, b.bytes)}`;
}

/** The restore question (the screen asks; Rust backs up today first). */
export const restoreAsk = (lang: Lang, b: BackupInfo, now = Date.now()) => t(lang, "backup.restoreAsk", { when: when(lang, b.manifest.made_ms, now) });

export function backupError(lang: Lang, code: string): string {
  const c = String(code);
  return t(lang, (["damaged", "not_found", "unsafe"].includes(c) ? "backup.err." + c : "backup.err.disk") as Key);
}
