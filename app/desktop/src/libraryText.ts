// LIB (Ali's OK 2026-12-07, LIB-U1–U12): the lines of the Libraries screens and the 📖 chips. Pure functions (tested
// in tests/libraryText.test.ts); every number comes from Rust / library.py, never worked out here.
import type { AddOut, AddStep, Citations, CiteView, LibView, PageView } from "./library";
import { localDigits, t, type Key, type Lang } from "./i18n";

const ISO = (s: string) => "⁨" + s + "⁩"; // a name keeps its own direction inside a line
const short = (s: string, n = 140) => (Array.from(s).length > n ? Array.from(s).slice(0, n - 1).join("") + "…" : s);
const d = (lang: Lang, n: number) => localDigits(lang, n.toLocaleString("en-US"));

export const booksText = (lang: Lang, n: number) => (n === 1 ? t(lang, "lib.books1") : t(lang, "lib.books", { n: d(lang, n) }));
export const pagesText = (lang: Lang, n: number) => (n === 1 ? t(lang, "lib.pages1") : t(lang, "lib.pages", { n: d(lang, n) }));

/** "18 books · 4,212 pages" */
export const libCounts = (lang: Lang, l: LibView) => t(lang, "lib.counts", { books: booksText(lang, l.books), pages: pagesText(lang, l.pages) });

/** "📖 Mobile Crane Operating Manual · p. 42" */
export const chipText = (lang: Lang, title: string, page: string) => t(lang, "lib.chip", { title: ISO(short(title, 80)), page: localDigits(lang, page) });

/** LIB-U4/U5: the line under an answer that used a library. kind: ok (green) | warn (coral). */
export function checkLine(lang: Lang, c: Citations): { kind: "ok" | "warn"; text: string } | null {
  if (c.error) return { kind: "warn", text: t(lang, "lib.unchecked", { why: c.error }) };
  const n = c.cites.length;
  if (!n) return null;
  const bad = c.cites.filter((x) => !x.ok).length;
  if (bad) return { kind: "warn", text: t(lang, n === 1 ? "lib.checkedSome1" : "lib.checkedSome", { n: d(lang, n), ok: d(lang, n - bad), bad: d(lang, bad) }) };
  if (c.tries === 1) return { kind: "ok", text: t(lang, "lib.checkedFixed1") };
  if (c.tries > 1) return { kind: "ok", text: t(lang, "lib.checkedFixed", { n: d(lang, c.tries) }) };
  return { kind: "ok", text: t(lang, "lib.checkedAll") };
}

const PROBLEMS = ["no_book", "no_page", "quote_not_on_page", "number_not_on_page"];
/** LIB-U5: one coral line per citation still wrong after the tries: what, why, and how many tries. */
export function notFoundLines(lang: Lang, c: Citations): { head: string; why: string; cite: CiteView }[] {
  return c.cites.filter((x) => !x.ok).map((x) => {
    const title = x.title || (x.cite.match(/^\[([^,]+),/)?.[1] ?? "").trim();
    const why = t(lang, ("lib.prob." + (PROBLEMS.includes(x.problem) ? x.problem : "other")) as Key, { title: ISO(title), lib: ISO(c.name), page: localDigits(lang, x.page || "?") });
    const tried = c.tries > 0 ? " " + t(lang, "lib.tried", { n: d(lang, c.tries) }) : "";
    return { head: t(lang, "lib.notFound", { mark: short(x.mark.replace(/\s+/g, " ").replace(/\s+([.,;:!?؟،])/g, "$1").trim(), 160) }), why: why + tried, cite: x };
  });
}

/** "From 📚 Crane manuals · 2 books cited · nothing sent" */
export function metaText(lang: Lang, c: Citations): string {
  const books = new Set(c.cites.filter((x) => x.ok && x.book != null).map((x) => x.book)).size;
  return books === 1 ? t(lang, "lib.meta1", { lib: ISO(c.name) }) : t(lang, "lib.meta", { lib: ISO(c.name), n: d(lang, books) });
}

/** LIB-U6: "Each book, then combined · 18 books read · 3 had something" and "15 other books: nothing about this". */
export function everythingLines(lang: Lang, c: Citations): { head: string; nothing: string } | null {
  if (!c.books) return null;
  const had = c.books - c.nothing;
  return {
    head: t(lang, "lib.eachBook", { books: booksText(lang, c.books), had: d(lang, had) }),
    nothing: c.nothing === 0 ? "" : c.nothing === 1 ? t(lang, "lib.nothingBooks1") : t(lang, "lib.nothingBooks", { n: d(lang, c.nothing) }),
  };
}

/** LIB-U3: what the gold mark means on this page. */
export function markLine(lang: Lang, p: PageView): string {
  if (p.unsure) return t(lang, "lib.markUnsure");
  if (!p.found) return t(lang, "lib.markNone");
  return p.exact ? t(lang, "lib.markExact") : t(lang, "lib.markNear");
}
export const pageLabel = (lang: Lang, p: { page: string; pages: number }) =>
  p.pages > 0 && /^\d+$/.test(p.page) ? t(lang, "lib.pageOf", { page: localDigits(lang, p.page), pages: d(lang, p.pages) }) : t(lang, "lib.pageOnly", { page: localDigits(lang, p.page) });

/** LIB-U8: the progress card while books are read. `steps` = the helper's lines so far, in order. */
export function progressLines(lang: Lang, lib: string, steps: AddStep[], out: AddOut | null): { head: string; count: string; share: number; lines: string[] } {
  const starts = steps.filter((s) => s.file !== undefined);
  const n = starts.length ? starts[starts.length - 1].books ?? starts.length : 0;
  const k = starts.length ? starts[starts.length - 1].book ?? starts.length : 0;
  const lastPage = steps.length && steps[steps.length - 1].pages ? steps[steps.length - 1] : null;
  const lines: string[] = [];
  for (const a of out?.added ?? []) {
    lines.push(t(lang, "lib.read", { title: ISO(a.title), pages: pagesText(lang, a.pages) }) + (a.empty_pages ? " · " + t(lang, "lib.readPics", { n: d(lang, a.empty_pages) }) : ""));
  }
  for (const a of out?.already ?? []) lines.push(t(lang, "lib.already", { title: ISO(a.title) }));
  for (const r of out?.refused ?? []) lines.push(t(lang, "lib.refused", { file: ISO(r.file), why: refusedWhy(lang, r.why) }));
  if (!out && starts.length) {
    const f = starts[starts.length - 1].file ?? "";
    lines.push(lastPage ? t(lang, "lib.readingPage", { file: ISO(f), a: d(lang, lastPage.page ?? 0), b: d(lang, lastPage.pages ?? 0) }) : t(lang, "lib.reading", { file: ISO(f) }));
  }
  const total = out ? (out.added.length + out.already.length + out.refused.length) : n;
  const done = out ? total : Math.max(0, k - 1) + (lastPage && lastPage.pages ? (lastPage.page ?? 0) / lastPage.pages : 0);
  return {
    head: total === 1 ? t(lang, "lib.adding1", { lib: ISO(lib) }) : t(lang, "lib.adding", { n: d(lang, total), lib: ISO(lib) }),
    count: t(lang, "lib.kOf", { k: d(lang, out ? total : k), n: d(lang, total) }),
    share: total ? Math.min(1, done / total) : 0,
    lines,
  };
}

const WHY = ["not_a_book", "too_big", "too_many_pages", "library_full", "no_file", "changed_while_reading"];
export const refusedWhy = (lang: Lang, why: string) => (WHY.includes(why) ? t(lang, ("lib.why." + why) as Key) : why);

/** + New library: the refusal in words. */
export const nameError = (lang: Lang, why: string) =>
  ["empty", "taken", "bad_char", "too_long", "reserved"].includes(why) ? t(lang, ("lib.err." + why) as Key) : t(lang, "lib.err.other", { why });

/** LIB-U11: "Add 3 books to 📚 Crane manuals?" and "586 pages in all · nothing leaves the laptop". */
export function addAsk(lang: Lang, lib: string, books: number, pages: number): { title: string; sub: string } {
  return {
    title: books === 1 ? t(lang, "lib.addAsk1", { lib: ISO(lib) }) : t(lang, "lib.addAsk", { n: d(lang, books), lib: ISO(lib) }),
    sub: pages > 0 ? t(lang, "lib.addSub", { pages: pagesText(lang, pages) }) : t(lang, "lib.addSubNoPages"),
  };
}

/** "Added 7 Dec": the date a book was added (library.py writes "YYYY-MM-DD HH:MM:SS" in UTC). */
export function addedDate(lang: Lang, added: string): string {
  const m = added.match(/^(\d{4})-(\d{2})-(\d{2})/);
  if (!m) return added;
  const months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
  return localDigits(lang, String(Number(m[3]))) + " " + months[Number(m[2]) - 1] + " " + localDigits(lang, m[1]);
}
