// OCR-U1–U7: the lines of the scanned-page reader's screens. Pure functions (tested in tests/ocrText.test.ts with
// generated cases); every number comes from Rust / library.py, only rounded and joined here.
import type { OcrPackView, UnreadBook } from "./ocr";
import { localDigits, t, type Lang } from "./i18n";

const ISO = (s: string) => "⁨" + s + "⁩"; // a name keeps its own direction inside a line
const d = (lang: Lang, n: number) => localDigits(lang, n.toLocaleString("en-US"));

/** Bytes as the page shows them: "122.6 MB" (one decimal, 1 MB = 1,000,000 bytes, as Windows' downloads say). */
export function mb(lang: Lang, bytes: number): string {
  const v = Math.max(0, bytes) / 1e6;
  return localDigits(lang, v.toFixed(1)) + " MB";
}
/** Whole megabytes for "on disk": "290 MB". */
export const mbWhole = (lang: Lang, bytes: number) => d(lang, Math.round(Math.max(0, bytes) / 1e6)) + " MB";

/** The ask sheet's total, worked out from the rows so it always equals what they add up to. */
export const partsTotal = (v: OcrPackView) => v.parts.reduce((a, p) => a + p.size, 0);

const pagesN = (lang: Lang, n: number) => (n === 1 ? t(lang, "ocr.page1") : t(lang, "ocr.pages", { n: d(lang, n) }));

/** OCR-U1: the gold line. One book: "🖼 46 pages in “LTM 1100…” are scanned pictures and can't be searched yet."
 *  More books: "🖼 60 pages in 3 books are scanned pictures…". null = nothing waiting. */
export function unreadLine(lang: Lang, books: UnreadBook[]): string | null {
  const live = books.filter((b) => b.pages > 0);
  if (!live.length) return null;
  const pages = live.reduce((a, b) => a + b.pages, 0);
  if (live.length === 1) return t(lang, pages === 1 ? "ocr.unreadOne1" : "ocr.unreadOne", { n: d(lang, pages), title: ISO(live[0].title) });
  return t(lang, "ocr.unreadMany", { n: d(lang, pages), books: d(lang, live.length) });
}
export const unreadPages = (books: UnreadBook[]) => books.reduce((a, b) => a + Math.max(0, b.pages), 0);

/** OCR-U2: under a library answer: "🖼 “LTM…” has 46 scanned pages I couldn't search; the answer may be there." */
export function chatLine(lang: Lang, books: UnreadBook[]): string | null {
  const live = books.filter((b) => b.pages > 0);
  if (!live.length) return null;
  const pages = unreadPages(live);
  if (live.length === 1) return t(lang, "ocr.chatOne", { title: ISO(live[0].title), pages: pagesN(lang, pages) });
  return t(lang, "ocr.chatMany", { books: d(lang, live.length), pages: pagesN(lang, pages) });
}

/** OCR-U5/U6: the gold button. Pack there → "Read them" / "Read 46 pages"; not there → "Download and read 46 pages". */
export const readButton = (lang: Lang, pages: number, installed: boolean) =>
  installed ? t(lang, pages === 1 ? "ocr.readOne" : "ocr.readN", { n: d(lang, pages) }) : t(lang, pages === 1 ? "ocr.dlReadOne" : "ocr.dlReadN", { n: d(lang, pages) });

/** OCR-U7: "about 1 min 25 s left", from the pages read so far and the time they took. null until 2 pages are read
 *  (one page is too few to guess from). */
export function timeLeft(lang: Lang, page: number, pages: number, elapsedMs: number): string | null {
  if (page < 2 || pages <= page || elapsedMs <= 0) return null;
  const per = elapsedMs / page;
  let s = Math.max(1, Math.round((per * (pages - page)) / 1000));
  if (s >= 3600) { const h = Math.floor(s / 3600); const m = Math.round((s % 3600) / 60); return t(lang, "ocr.leftH", { h: d(lang, h), m: d(lang, m) }); }
  if (s >= 60) { s = Math.round(s / 5) * 5; const m = Math.floor(s / 60); const r = s % 60; return r ? t(lang, "ocr.leftMS", { m: d(lang, m), s: d(lang, r) }) : t(lang, "ocr.leftM", { m: d(lang, m) }); }
  return t(lang, "ocr.leftS", { s: d(lang, s) });
}

/** OCR-U7: "Reading 12 of 46 · about 1 min 25 s left" */
export function readingLine(lang: Lang, page: number, pages: number, left: string | null): string {
  const base = pages > 0 ? t(lang, "ocr.reading", { page: d(lang, Math.min(page, pages)), pages: d(lang, pages) }) : t(lang, "ocr.starting");
  return left ? base + " · " + left : base;
}

/** OCR-U7: the done note: "✓ 46 scanned pages read · now searchable", and the pages with almost no text. */
export function doneLines(lang: Lang, read: number, empty: string[]): { head: string; empty: string | null } {
  const head = read === 1 ? t(lang, "ocr.done1") : t(lang, "ocr.done", { n: d(lang, read) });
  if (!empty.length) return { head, empty: null };
  const list = empty.slice(0, 8).map((p) => localDigits(lang, p)).join(", ") + (empty.length > 8 ? "…" : "");
  return { head, empty: t(lang, empty.length === 1 ? "ocr.empty1" : "ocr.empty", { n: d(lang, empty.length), list }) };
}

/** OCR-U4: Settings · Add-ons, the reader's line. */
export function packLine(lang: Lang, v: OcrPackView): string {
  switch (v.state) {
    case "installed": return t(lang, "ocr.addon.ready", { disk: mbWhole(lang, v.on_disk) });
    case "downloading": return t(lang, "ocr.addon.downloading", { have: mb(lang, v.have), total: mb(lang, v.total) });
    case "installing": return t(lang, "ocr.addon.installing");
    case "paused": return t(lang, "ocr.addon.paused", { have: mb(lang, v.have), total: mb(lang, v.total) });
    case "failed": return failText(lang, v.error);
    default: return t(lang, "ocr.addon.missing", { total: mb(lang, v.total) });
  }
}

/** OCR-U5: why a download stopped, in plain words. A failed check always says nothing was installed. */
export function failText(lang: Lang, error: string): string {
  switch (error) {
    case "checksum": case "size": case "unpack": return t(lang, "ocr.fail.check");
    case "no_space": return t(lang, "ocr.fail.space");
    case "network": return t(lang, "ocr.fail.network");
    default: return t(lang, "ocr.fail.other", { why: error || "?" });
  }
}
export const failedCheck = (error: string) => ["checksum", "size", "unpack"].includes(error);

/** Bottom bar (OCR-U7): "🖼 Reading scanned pages 12 of 46". */
export const barLine = (lang: Lang, page: number, pages: number) =>
  pages > 0 ? t(lang, "ocr.bar", { page: d(lang, Math.min(page, pages)), pages: d(lang, pages) }) : t(lang, "ocr.barStart");
