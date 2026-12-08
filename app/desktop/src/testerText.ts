// T1 tester section: the words, in one shared place (tested in tests/testerText.test.ts).
import { t, type Lang, type Key } from "./i18n";
import { hhmm } from "./chatText";

/** Where Ali makes the read-only key (once). Not a sentence, so it isn't translated. */
export const KEY_ADDRESS = "github.com/settings/personal-access-tokens/new";

/** "a91f0c2" stays in Latin letters, isolated so it reads right inside Arabic. */
export const commitText = (c: string) => `⁨${c.slice(0, 7)}⁩`;

/** "2026-12-05T14:05:00Z" → "14:05" in the laptop's own time zone, or the date when not today. */
export function builtText(lang: Lang, iso: string, now = new Date()): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "";
  const loc = lang === "ar" ? "ar-EG" : "en-GB";
  const same = d.toDateString() === now.toDateString();
  return same ? hhmm(lang, d) : d.toLocaleDateString(loc, { day: "numeric", month: "short" });
}

export function screensNow(lang: Lang, active: string | null): string {
  return active ? t(lang, "tester.now.downloaded", { commit: commitText(active) }) : t(lang, "tester.now.installer");
}

const ERRORS = ["no_key", "key_refused", "nothing_yet", "offline", "needs_new_installer", "bad_signature", "not_set_up", "busy", "bad_key", "no_safe_store", "not_tester"] as const;

/** A refusal or problem in plain words; anything unexpected says what to send Ali's helper. */
export function testerError(lang: Lang, code: string): string {
  const c = String(code ?? "");
  if ((ERRORS as readonly string[]).includes(c)) return t(lang, `tester.err.${c}` as Key);
  if (["not_zip", "too_big", "no_manifest", "bad_manifest", "bad_path", "file_missing", "file_changed", "extra_file"].includes(c)) return t(lang, "tester.err.damaged", { code: c });
  return t(lang, "tester.err.other", { code: c || "?" });
}
