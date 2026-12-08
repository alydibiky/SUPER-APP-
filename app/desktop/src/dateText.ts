// Every line of the Hijri date card and Settings → Dates (Ali's OK 2026-12-05: U1–U7). The dates themselves
// are worked out in Rust (src-tauri/src/date_turn.rs, tools/src/hijri.rs); this file only writes them out.
import { t, localDigits, type Key, type Lang } from "./i18n";
import type { DateCard, FixChange, HolidayRow } from "./chat";

const iso = (x: string) => `⁨${x}⁩`;
const MONTHS: Record<Lang, string[]> = {
  en: ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
  ar: ["يناير", "فبراير", "مارس", "أبريل", "مايو", "يونيو", "يوليو", "أغسطس", "سبتمبر", "أكتوبر", "نوفمبر", "ديسمبر"],
};

/** "2027-03-09" → [2027, 3, 9]; anything else → null (never a guessed date). */
export function parseIso(s: string | undefined | null): [number, number, number] | null {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(s ?? "");
  if (!m) return null;
  const [y, mo, d] = [Number(m[1]), Number(m[2]), Number(m[3])];
  const dt = new Date(Date.UTC(y, mo - 1, d));
  return dt.getUTCFullYear() === y && dt.getUTCMonth() === mo - 1 && dt.getUTCDate() === d ? [y, mo, d] : null;
}
/** 1 = Monday … 7 = Sunday (like Rust's jiff). */
function weekday(y: number, m: number, d: number): number {
  const w = new Date(Date.UTC(y, m - 1, d)).getUTCDay();
  return w === 0 ? 7 : w;
}
export const hijriMonth = (lang: Lang, m: number) => (m >= 1 && m <= 12 ? t(lang, `hm.${m}` as Key) : "");

/** [1448, 6, 24] → "24 Jumada al-Akhirah 1448 AH" / "٢٤ جمادى الآخرة ١٤٤٨ هـ". */
export function hijriText(lang: Lang, h: [number, number, number] | null | undefined): string {
  if (!h || h[1] < 1 || h[1] > 12) return "";
  return t(lang, "date.hijri", { d: h[2], month: hijriMonth(lang, h[1]), y: h[0] });
}
/** [1448, 6, 25] → "25 Jumada al-Akhirah" (no year: Settings' short line). */
export const dayText = (lang: Lang, h: [number, number, number] | null | undefined) => (h ? localDigits(lang, `${h[2]} `) + hijriMonth(lang, h[1]) : "");
/** "2026-12-05" → "Saturday 5 Dec 2026" / "السبت ٥ ديسمبر ٢٠٢٦". */
export function gregText(lang: Lang, s: string | undefined | null): string {
  const p = parseIso(s);
  if (!p) return "";
  const [y, m, d] = p;
  // the same order in both languages ("Saturday 5 Dec 2026" / "السبت ٥ ديسمبر ٢٠٢٦"): a format, not a sentence
  return `${t(lang, `wd.${weekday(y, m, d)}` as Key)} ${localDigits(lang, String(d))} ${MONTHS[lang][m - 1]} ${localDigits(lang, String(y))}`;
}
/** "2027-03-09" → "9 Mar" (the year is in the title). */
export function shortDay(lang: Lang, s: string): string {
  const p = parseIso(s);
  return p ? localDigits(lang, `${p[2]} ${MONTHS[lang][p[1] - 1]}`) : "";
}
export const dayName = (lang: Lang, s: string) => { const p = parseIso(s); return p ? t(lang, `wd.${weekday(p[0], p[1], p[2])}` as Key) : ""; };
export const holidayName = (lang: Lang, code: string) => (code.startsWith("month:") ? hijriMonth(lang, Number(code.slice(6))) : t(lang, `hol.${code}` as Key));
export const calcShort = (lang: Lang, calc: string) => t(lang, calc === "tab" ? "date.calc.tab" : "date.calc.uq");
export const calcLong = (lang: Lang, calc: string) => t(lang, calc === "tab" ? "date.calc.tabLong" : "date.calc.uqLong");

/** "65 days from today" / "today" / "tomorrow" / "3 days ago". */
export function daysText(lang: Lang, n: number | null | undefined): string {
  if (n == null || !Number.isFinite(n)) return "";
  if (n === 0) return t(lang, "date.days.today");
  if (n === 1) return t(lang, "date.days.one");
  if (n === -1) return t(lang, "date.days.minusOne");
  return t(lang, n > 0 ? "date.days.future" : "date.days.past", { n: Math.abs(n) });
}

/** The big line of a card. */
export function dateBig(lang: Lang, c: DateCard): string {
  if (c.kind === "today" || c.kind === "to_hijri") return hijriText(lang, c.hijri);
  if (c.kind === "working") return t(lang, "date.working", { n: c.count ?? 0 });
  if (c.kind === "holidays") return t(lang, "date.holTitle", { y: c.year ?? "" });
  return gregText(lang, c.greg); // to_greg, when
}

/** The line under it. */
export function dateSub(lang: Lang, c: DateCard): string {
  if (c.kind === "today") {
    if (c.source === "web") return t(lang, "date.inEgypt", { greg: gregText(lang, c.greg) });
    return t(lang, "date.byCode", { greg: gregText(lang, c.greg), calc: calcShort(lang, c.calc) });
  }
  if (c.kind === "to_hijri") return [gregText(lang, c.greg), daysText(lang, c.days_from_today), calcShort(lang, c.calc)].filter(Boolean).join(" · ");
  if (c.kind === "to_greg" || c.kind === "when") {
    const parts = [c.event && c.kind === "when" ? holidayName(lang, c.event) : "", hijriText(lang, c.hijri)];
    if (c.last && c.last !== c.greg) parts.push(t(lang, "date.until", { last: gregText(lang, c.last) }));
    parts.push(daysText(lang, c.days_from_today), calcShort(lang, c.calc));
    return parts.filter(Boolean).join(" · ");
  }
  return "";
}

/** ✓✓ the sites that agreed. */
export const sitesLine = (lang: Lang, c: DateCard) => (c.sites.length === 2 ? t(lang, "date.sitesTwo") : t(lang, "date.sites", { n: c.sites.length }));
/** "The Saudi table (Umm al-Qura) says 25 Jumada al-Akhirah 1448 AH." (only when it differs). */
export const differsLine = (lang: Lang, c: DateCard) => (c.laptop ? t(lang, "date.differs", { calc: calcLong(lang, c.calc), date: hijriText(lang, c.laptop) }) : "");
/** The months a fix moves besides the asked one: "Jumada al-Ula 1448, Rabi al-Akhir 1448 and Rajab 1448". */
export function monthsList(lang: Lang, ch: FixChange[]): string {
  const names = ch.map((x) => localDigits(lang, `${hijriMonth(lang, x.month)} ${x.year}`));
  if (names.length <= 1) return names.join("");
  return lang === "ar" ? names.slice(0, -1).join("، ") + " و" + names[names.length - 1] : names.slice(0, -1).join(", ") + " and " + names[names.length - 1];
}
export const alsoMoves = (lang: Lang, ch: FixChange[]) => (ch.length > 1 ? t(lang, "date.alsoMoves", { months: monthsList(lang, ch.slice(1)) }) : "");
export const whyLaptop = (lang: Lang, why: string) => (why === "offline" || why === "not_sure" || why === "no_web" ? t(lang, `date.why.${why}` as Key) : "");

/** Rust error codes ("offset", "month", "length:Y:M:DAYS") in words. */
export function fixError(lang: Lang, code: string): string {
  const m = /^length:(\d+):(\d+):(\d+)$/.exec(code);
  if (m) return t(lang, "set.fixErr.length", { month: localDigits(lang, `${hijriMonth(lang, Number(m[2]))} ${m[1]}`), days: Number(m[3]) });
  return t(lang, code === "offset" ? "set.fixErr.offset" : "set.fixErr.other");
}

/** "2027-03-09" → "2027-03-10". */
function nextDay(s: string): string {
  const p = parseIso(s);
  return p ? new Date(Date.UTC(p[0], p[1] - 1, p[2] + 1)).toISOString().slice(0, 10) : "";
}

/** "2026-11-11" + 1 → "2026-11-12" (Settings shows the month's first day after Ali's fix). */
export function shiftDay(s: string, n: number): string {
  const p = parseIso(s);
  return p ? new Date(Date.UTC(p[0], p[1] - 1, p[2] + n)).toISOString().slice(0, 10) : "";
}

/** One row per holiday: days in a row with the same holiday are one row ("9–11 Mar", "Tue–Thu"). */
export interface HolidayLine { day: string; weekday: string; name: string; kind: string; dates: string[] }
export function holidayLines(lang: Lang, rows: HolidayRow[]): HolidayLine[] {
  const out: HolidayLine[] = [];
  for (const r of rows) {
    const last = out[out.length - 1];
    const prev = last?.dates[last.dates.length - 1];
    const next = prev ? nextDay(prev) : "";
    if (last && last.kind === r.kind && last.name === holidayName(lang, r.code) && next === r.date) last.dates.push(r.date);
    else out.push({ day: "", weekday: "", name: holidayName(lang, r.code), kind: r.kind, dates: [r.date] });
  }
  for (const l of out) {
    const a = l.dates[0], b = l.dates[l.dates.length - 1];
    const pa = parseIso(a)!, pb = parseIso(b)!;
    l.day = a === b ? shortDay(lang, a) : pa[1] === pb[1] ? localDigits(lang, `${pa[2]}–${pb[2]} ${MONTHS[lang][pa[1] - 1]}`) : `${shortDay(lang, a)} – ${shortDay(lang, b)}`;
    l.weekday = a === b ? dayName(lang, a) : `${dayName(lang, a)}–${dayName(lang, b)}`;
  }
  return out;
}
export const kindTag = (lang: Lang, kind: string) => t(lang, (["fixed", "moon", "easter", "announced"].includes(kind) ? `date.kind.${kind}` : "date.kind.fixed") as Key);
export const holFoot = (lang: Lang, c: DateCard) => t(lang, "date.holFoot", { n: c.holidays.length, calc: calcShort(lang, c.calc) });

/** H5 lines: the range, and what was taken away ("minus Eid al-Fitr 9, 10, 11 Mar · 23 − 3 = 20"). */
export function workingRange(lang: Lang, c: DateCard): string {
  const a = parseIso(c.from), b = parseIso(c.to);
  if (!a || !b) return "";
  let we = 0;
  for (let d = Date.UTC(a[0], a[1] - 1, a[2]); d <= Date.UTC(b[0], b[1] - 1, b[2]); d += 86400000) { const w = new Date(d).getUTCDay(); if (w === 5 || w === 6) we++; }
  return t(lang, "date.workingRange", { from: shortDay(lang, c.from!), to: `${shortDay(lang, c.to!)} ${localDigits(lang, String(b[0]))}`, w: we });
}
export function workingMinus(lang: Lang, c: DateCard): string {
  if (!c.holidays.length) return t(lang, "date.workingNone");
  const list = holidayLines(lang, c.holidays).map((l) => `${l.name} ${l.dates.map((d) => localDigits(lang, String(parseIso(d)![2]))).join(lang === "ar" ? " و" : ", ")} ${MONTHS[lang][parseIso(l.dates[0])![1] - 1]}`).join(lang === "ar" ? "، " : "; ");
  return t(lang, "date.workingMinus", { list, without: c.without ?? 0, k: c.holidays.length, n: c.count ?? 0 });
}

/** What Copy puts on the clipboard: the date line as shown. */
export const dateCopy = (lang: Lang, c: DateCard) => [dateBig(lang, c), dateSub(lang, c)].filter(Boolean).join(" · ").replace(/[⁨⁩]/g, "");
export { iso };
