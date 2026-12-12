// Plain words for the assistant's screens (DU-U1, DU-U5, DU-U6). English only for new lines (Ali, 2026-12-05).
import { t, type Key, type Lang } from "./i18n";
import type { Notice, Quiet } from "./duet";

/** The first button: what Do it will do for this kind of notice. */
export function doLabel(lang: Lang, x: Pick<Notice, "kind" | "prepared">): string {
  if (x.prepared) return t(lang, "du.do.prepared");
  const k = ["late_invoice", "rfq", "paper_ending", "support"].includes(x.kind) ? x.kind : "other";
  return t(lang, ("du.do." + k) as Key);
}

/** Minutes since midnight → "07:00". */
export function hhmm(m: number): string {
  const x = ((Math.round(m) % 1440) + 1440) % 1440;
  return `${String(Math.floor(x / 60)).padStart(2, "0")}:${String(x % 60).padStart(2, "0")}`;
}
/** "07:30" / "7:30" / "٠٧:٣٠" → minutes, or null. */
export function minutes(s: string): number | null {
  const d = s.trim().replace(/[٠-٩]/g, (c) => String(c.charCodeAt(0) - 0x660)).replace(/[۰-۹]/g, (c) => String(c.charCodeAt(0) - 0x6f0));
  const m = /^(\d{1,2})[:.](\d{2})$/.exec(d);
  if (!m) return null;
  const h = +m[1], mi = +m[2];
  return h < 24 && mi < 60 ? h * 60 + mi : null;
}
export function quietLines(lang: Lang, q: Quiet): [string, string] {
  return [t(lang, "du.set.night", { a: hhmm(q.night_from), b: hhmm(q.night_to) }), t(lang, "du.set.friday", { a: hhmm(q.friday_from), b: hhmm(q.friday_to) })];
}
