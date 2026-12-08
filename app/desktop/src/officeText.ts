// DOC-U4: every line of the LibreOffice card, decided here so it is tested; the screen only draws them.
import type { Offer, OfficeEvent } from "./office";
import { localDigits, t, type Key, type Lang } from "./i18n";

/** 357,000,000 bytes → "357 MB" (MB = 1,000,000 bytes, as Windows' download pages say). */
export function sizeMb(lang: Lang, bytes: number): string {
  return localDigits(lang, String(Math.max(1, Math.round(bytes / 1_000_000)))) + " MB";
}

export type OfficeStep = "offer" | "reading" | "ask" | "downloading" | "ready" | "failed" | "hidden";

/** Why a Word file has no page pictures → the card's first line (null = nothing to say). */
export function officeLine(lang: Lang, why: string | undefined): string | null {
  if (why === "office_missing") return t(lang, "office.missing");
  if (why === "office_slow" || why === "office_failed") return t(lang, "office.couldnt");
  return null;
}

/** The yes/no question: version, size, licence, where it goes. */
export function askLine(lang: Lang, o: Offer): string {
  return t(lang, "office.ask", { v: o.version, size: sizeMb(lang, o.size), lic: o.licence });
}

export function progressLine(lang: Lang, e: OfficeEvent): string {
  const pct = e.total ? Math.floor((100 * e.have) / e.total) : 0;
  return t(lang, "office.downloading", { have: sizeMb(lang, e.have), total: sizeMb(lang, e.total), p: localDigits(lang, String(pct)) });
}

const KNOWN = ["cancelled", "checksum", "size", "no_space", "signature", "unpack_incomplete", "no_checksum", "odd_size", "busy", "not_asked", "not_windows", "no_size"];
/** A failure code from Rust → plain words (an unknown one is shown as itself, never hidden). */
export function failLine(lang: Lang, code: string): string {
  const k = code.startsWith("network") ? "network" : code.startsWith("unpack") ? "unpack_incomplete" : code.startsWith("disk") ? "disk" : code;
  if (KNOWN.includes(k) || k === "network" || k === "disk") return t(lang, `office.fail.${k}` as Key);
  return t(lang, "office.fail.other", { code: code.slice(0, 80) });
}
