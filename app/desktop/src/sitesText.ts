// Plain words for Settings → Sites (LC1). English only for new lines (Ali, 2026-12-05).
import { hhmm } from "./duetText";
import { t, type Lang } from "./i18n";
import type { Site } from "./sites";

const day = (ms: number) => new Date(ms).toLocaleDateString("en-GB", { day: "numeric", month: "short", timeZone: "Africa/Cairo" });

/** "password saved · you asked, 9 Dec" / "signed in by you · 30 Nov" / "not signed in yet". */
export function siteLine(lang: Lang, s: Site): string {
  if (s.password_ms) return t(lang, "sites.pw", { d: day(s.password_ms) });
  if (s.signed_in_ms) return t(lang, "sites.signed", { d: day(s.signed_in_ms) });
  return t(lang, "sites.notYet");
}

/** "Checked every day at 09:00 (Egypt time)" / "Not checked by the assistant". */
export function watchLine(lang: Lang, s: Site): string {
  return s.watch == null ? t(lang, "sites.noWatch") : t(lang, "sites.watch", { t: hhmm(s.watch) });
}

/** The engine's reasons in plain words. */
export function siteError(lang: Lang, e: string): string {
  const k = e.replace(/^Error:\s*/, "");
  const m: Record<string, string> = {
    not_encrypted: t(lang, "sites.err.http"), not_a_safe_https_address: t(lang, "sites.err.addr"), empty: t(lang, "sites.err.addr"),
    too_many: t(lang, "sites.err.many"), bad_time: t(lang, "sites.err.time"), bad_password: t(lang, "sites.err.pw"),
    open_the_site_first: t(lang, "sites.err.open"), no_saved_password_for_this_site: t(lang, "sites.err.other"),
  };
  return m[k] ?? k;
}
