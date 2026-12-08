// Libraries (Ali's OK 2026-12-07, LIB-U1–U12): talks to the Rust library desk (src-tauri/src/library_desk.rs).
// The reading, finding and checking is done by app/sidecar/library/library.py; this side only draws.
// Outside the app (browser previews, screenshots) a clearly labelled example plays instead.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { inTauri } from "./engine";
import type { AttachView } from "./attach";

export interface LibView { id: string; name: string; watch: boolean; books: number; pages: number; picture_pages: number; unread_pages?: number; folder: string }
export interface LibUse { id: string; name: string; how: "auto" | "chosen" | string }
/** One 📖 of an answer as code checked it. problem: "" | no_book | no_page | quote_not_on_page | number_not_on_page */
export interface CiteView { cite: string; book: number | null; title: string; page: string; mark: string; ok: boolean; problem: string }
export interface Citations { library: string; name: string; cites: CiteView[]; tries: number; books: number; nothing: number; error: string; unread?: { book: number; title: string; pages: number }[] }
export interface PageView { book: number; title: string; page: string; pages: number; picture: string; width: number; height: number; marks: [number, number, number, number][]; text: string; span: number[]; exact: boolean; found: boolean; unsure: boolean }
export interface BookRow { book: number; title: string; kind: string; pages: number; empty_pages: number; added: string; file_ok: boolean; /** OCR-U1: scanned pages not read yet */ unread?: number }
export interface AddOut { added: { book: number; title: string; pages: number; empty_pages: number; kind: string }[]; already: { title: string; file: string }[]; refused: { file: string; why: string }[]; cancelled?: boolean }
/** A step while books are read: { file, book, books } when a book starts, { page, pages } inside a PDF. */
export interface AddStep { file?: string; book?: number; books?: number; page?: number; pages?: number }
export interface Gone { book: number; title: string }

// ---------- the 📖 chips in an answer (LIB-U2) ----------

/** The same citations library.py reads: [Book title, p. 42], [Book, pp. 4–5], [كتاب, ص ١٢], [Notes, p. §3]. */
export const CITE = /\[([^[\]]{1,220}?),\s*(?:p\.|pp\.|page|ص\.?|صفحة)\s*([0-9٠-٩§]+(?:\s*[-–]\s*[0-9٠-٩]+)?)\]/g;
const DIGITS: Record<string, string> = { "٠": "0", "١": "1", "٢": "2", "٣": "3", "٤": "4", "٥": "5", "٦": "6", "٧": "7", "٨": "8", "٩": "9" };
export const westDigits = (s: string) => s.replace(/[٠-٩]/g, (c) => DIGITS[c]);

export type Piece = { text: string } | { cite: string; title: string; page: string; n: number };

/** An answer cut into text and citations, in order; n = which citation of the answer (0, 1, 2…). Joining the pieces
 *  gives the answer back exactly (nothing is lost or changed). */
export function splitCites(answer: string): Piece[] {
  const out: Piece[] = [];
  let at = 0;
  let n = 0;
  for (const m of answer.matchAll(CITE)) {
    if (m.index! > at) out.push({ text: answer.slice(at, m.index) });
    out.push({ cite: m[0], title: m[1].trim(), page: westDigits(m[2]).replace(/\s+/g, ""), n: n++ });
    at = m.index! + m[0].length;
  }
  if (at < answer.length) out.push({ text: answer.slice(at) });
  return out;
}

/** The checked citation for the n-th 📖 of the answer: by place first (code checked them in the same order), else
 *  the first one written exactly the same. None = not checked (the answer is still being written). */
export function citeFor(c: Citations | undefined | null, p: { cite: string; n: number }): CiteView | null {
  if (!c) return null;
  const same = (x: CiteView) => x.cite === p.cite;
  const at = c.cites[p.n];
  if (at && same(at)) return at;
  return c.cites.find(same) ?? null;
}

/** LIB-U3 ‹ ›: the citations of an answer that have a page to open (in order, each page once). */
export function openable(c: Citations | undefined | null): CiteView[] {
  const seen = new Set<string>();
  return (c?.cites ?? []).filter((x) => {
    if (x.book == null || !x.page || x.problem === "no_page") return false;
    const k = x.book + "|" + x.page + "|" + x.mark;
    if (seen.has(k)) return false;
    seen.add(k);
    return true;
  });
}

// ---------- LIB-U11: "add these to my crane manuals" ----------

const AR_MARKS = /[ً-ٰٟـ‌-‏‪-‮⁦-⁩﻿]/g;
/** Folded for matching: lower case, no tashkeel / tatweel / direction marks, أ إ آ → ا, ة → ه, ى → ي, one space. */
export function fold(s: string): string {
  return s.normalize("NFKC").toLowerCase().replace(AR_MARKS, "").replace(/[أإآٱ]/g, "ا").replace(/ة/g, "ه").replace(/ى/g, "ي")
    .replace(/[^\p{L}\p{N}]+/gu, " ").trim();
}

const ADD_WORDS = /^(?:(?:please|pls|plz|kindly|من فضلك|لو سمحت|ممكن|يا ريت) )*(?:add|put|save|import|load|ضيف|ضيفي|اضيف|اضف|حط|حطي|احفظ|دخل|ادخل|ضم|تضيف|تضيفي|تضيفهم|تحط|تحطي|تحطهم|تحفظ|تدخل|تضم)(?: |$)/;

/** LIB-U11: the library an "add these to my <library>" message names (only asked when files or a folder are in the
 *  box). null = not this order: the message goes to the AI as usual. The message must start with an "add" word and
 *  name one of Ali's libraries (any spelling; Egyptian or formal Arabic; "لـ" / "للـ" / "بالـ" glued on). The
 *  longest name found wins ("Crane manuals 2024" over "Crane manuals"). */
export function libraryOrder(text: string, libs: { id: string; name: string }[]): { id: string; name: string } | null {
  const s = fold(text);
  if (!ADD_WORDS.test(s)) return null;
  const padded = " " + s + " ";
  let best: { id: string; name: string; len: number } | null = null;
  for (const l of libs) {
    const n = fold(l.name);
    if (n.length < 2) continue;
    const bare = n.replace(/^ال/, "");
    const forms = [n, " ل" + n, " لل" + bare, " بال" + bare].map((f) => (f.startsWith(" ") ? f : " " + f) + " ");
    if (forms.some((f) => padded.includes(f)) && (!best || n.length > best.len)) best = { id: l.id, name: l.name, len: n.length };
  }
  return best ? { id: best.id, name: best.name } : null;
}

/** "Add 3 books to Crane manuals?": the book files among the chips (a folder counts its PDFs, Word and text files). */
export function booksIn(chips: AttachView[]): { books: number; pages: number } {
  let books = 0;
  let pages = 0;
  for (const c of chips) {
    if (c.kind === "folder") {
      books += (c.counts ?? []).filter(([k]) => k === "pdf" || k === "docx" || k === "text").reduce((a, [, n]) => a + n, 0);
      pages += c.pages ?? 0;
    } else if (c.kind === "pdf" || c.kind === "docx" || (c.kind === "text" && /\.(txt|md)$/i.test(c.name))) {
      books += 1;
      pages += c.pages ?? 0;
    }
  }
  return { books, pages };
}

// ---------- talking to Rust ----------

let previewLibs: LibView[] = [
  { id: "p-history", name: "History", watch: false, books: 12, pages: 3_120, picture_pages: 0, folder: "Documents › Super App › Libraries › History" },
  { id: "p-fiqh", name: "Fiqh", watch: false, books: 31, pages: 9_870, picture_pages: 120, folder: "Documents › Super App › Libraries › Fiqh" },
  { id: "p-crane", name: "Crane manuals", watch: false, books: 18, pages: 4_212, picture_pages: 14, folder: "Documents › Super App › Libraries › Crane manuals" },
  { id: "p-arch", name: "Architecture", watch: false, books: 6, pages: 1_404, picture_pages: 0, folder: "Documents › Super App › Libraries › Architecture" },
  { id: "p-design", name: "Design", watch: false, books: 9, pages: 2_016, picture_pages: 0, folder: "Documents › Super App › Libraries › Design" },
];
export const PREVIEW_BOOKS: BookRow[] = [
  { book: 1, title: "Mobile Crane Operating Manual", kind: "pdf", pages: 236, empty_pages: 0, added: "2026-12-07 09:12:00", file_ok: true },
  { book: 2, title: "Rigging and Lifting Handbook", kind: "pdf", pages: 310, empty_pages: 0, added: "2026-12-07 09:13:00", file_ok: true },
  { book: 4, title: "LTM 1100 service manual (scan)", kind: "pdf", pages: 46, empty_pages: 46, added: "2026-12-08 08:40:00", file_ok: true, unread: 46 },
  { book: 3, title: "Site Safety Rules 2024", kind: "pdf", pages: 40, empty_pages: 0, added: "2026-12-07 09:14:00", file_ok: true },
];
let previewChoice: string | null = null;
let previewListeners: ((e: { id: string; step?: AddStep; watched?: { added: AddOut["added"]; gone: Gone[] } }) => void)[] = [];

export async function libraryList(): Promise<LibView[]> {
  if (inTauri()) return invoke<LibView[]>("library_list");
  return previewLibs.map((l) => ({ ...l }));
}
export async function libraryNew(name: string): Promise<LibView> {
  if (inTauri()) return invoke<LibView>("library_new", { name });
  const n = name.trim().replace(/\s+/g, " ");
  if (!n) throw "empty";
  if (previewLibs.some((l) => l.name.toLowerCase() === n.toLowerCase())) throw "taken";
  const l = { id: "p-" + previewLibs.length, name: n, watch: false, books: 0, pages: 0, picture_pages: 0, folder: "Documents › Super App › Libraries › " + n };
  previewLibs = [...previewLibs, l];
  return { ...l };
}
export async function libraryBooks(id: string): Promise<BookRow[]> {
  if (inTauri()) return (await invoke<{ books: BookRow[] }>("library_books", { id })).books;
  return id === "p-crane" ? PREVIEW_BOOKS.map((b) => ({ ...b })) : [];
}
/** LIB-U8: + Add books… (folder = false) or + A folder… — Windows' own picker, from Rust. */
export async function libraryPick(id: string, folder: boolean): Promise<AddOut> {
  if (inTauri()) return invoke<AddOut>("library_pick", { id, folder });
  return { added: [], already: [], refused: [], cancelled: true };
}
/** LIB-U8 (dropped files) and LIB-U11 (Add): the chips waiting in the type box go into the library. */
export async function libraryAddChips(id: string): Promise<AddOut> {
  if (inTauri()) return invoke<AddOut>("library_add_chips", { id });
  return { added: [], already: [], refused: [] };
}
/** LIB-U10: the screen asked first; the book leaves this library only. */
export async function libraryRemove(id: string, book: number): Promise<void> {
  if (inTauri()) { await invoke("library_remove", { id, book }); return; }
}
export async function libraryWatch(id: string, on: boolean): Promise<LibView> {
  if (inTauri()) return invoke<LibView>("library_watch", { id, on });
  previewLibs = previewLibs.map((l) => (l.id === id ? { ...l, watch: on } : l));
  return { ...previewLibs.find((l) => l.id === id)! };
}
export async function libraryScan(id: string): Promise<{ added: AddOut["added"]; gone: Gone[] }> {
  if (inTauri()) return invoke("library_scan", { id });
  return { added: [], gone: [] };
}
export async function libraryPage(id: string, book: number, page: string, mark: string): Promise<PageView> {
  if (inTauri()) return invoke<PageView>("library_page", { id, book, page, mark });
  return previewPage(book, page, mark);
}
/** LIB-U1: Ali's 📚 pick for this chat (null = the AI picks the library that fits). */
export async function libraryChoose(id: string | null): Promise<void> {
  if (inTauri()) { await invoke("library_choose", { id }); return; }
  previewChoice = id;
}
export async function libraryChoice(): Promise<string | null> {
  if (inTauri()) return invoke<string | null>("library_choice");
  return previewChoice;
}
export async function onLibrary(cb: (e: { id: string; step?: AddStep; watched?: { added: AddOut["added"]; gone: Gone[] } }) => void): Promise<() => void> {
  if (inTauri()) return listen<{ id: string; step?: AddStep; watched?: { added: AddOut["added"]; gone: Gone[] } }>("library", (e) => cb(e.payload));
  previewListeners.push(cb);
  return () => { previewListeners = previewListeners.filter((x) => x !== cb); };
}

// ---------- preview (browser only): Ali's own example from the mock-up ----------

export const PREVIEW_Q = "What must I check before setting the outriggers?";
export const PREVIEW_PAGE_TEXT = "4.3 Setting up on site\nBefore the outriggers are extended, the operator walks the area. The ground under each outrigger pad must be firm and level; soft ground, fresh fill and covered trenches are not accepted. Use the pads supplied with the crane. Keep at least 1 m between a pad and the edge of any excavation. Check that no overhead power line is inside the working radius.";

function previewPage(book: number, page: string, mark: string): PageView {
  const title = PREVIEW_BOOKS.find((b) => b.book === book)?.title ?? "Book";
  const pages = PREVIEW_BOOKS.find((b) => b.book === book)?.pages ?? 1;
  const text = book === 3 ? "Section 2 · Power lines\nNo overhead power line may be inside the working radius of a crane. Keep 6 m from lines up to 33 kV." : PREVIEW_PAGE_TEXT;
  const words = mark.replace(/[.,;:]+/g, " ").trim().split(/\s+/).filter((w) => w.length > 3);
  // the sentence of the page holding most of the mark's words (the real app asks library.py)
  const sents = Array.from(text.matchAll(/[^.;\n]+[.;]?/g)).map((m) => [m.index!, m.index! + m[0].length] as [number, number]);
  let best: [number, number] | null = null;
  let most = 0;
  for (const [a, b] of sents) {
    const s = text.slice(a, b).toLowerCase();
    const n = words.filter((w) => s.includes(w.toLowerCase())).length;
    if (n > most) { most = n; best = [a, b]; }
  }
  const span = best && most >= Math.max(2, Math.ceil(words.length / 2)) ? [best[0] + (text[best[0]] === " " ? 1 : 0), best[1]] : [];
  return { book, title, page, pages, picture: "", width: 0, height: 0, marks: [], text, span, exact: false, found: span.length > 0, unsure: false };
}
