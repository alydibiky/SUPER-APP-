// LIB (Ali's OK 2026-12-07, LIB-U1–U12): the 📖 chips (splitCites / citeFor / openable), "add these to my <library>"
// (libraryOrder / fold / booksIn) and the lines of the Libraries screens (src/libraryText.ts). Ali's examples first,
// then generators: 10,000 HARD cases each + a held-out set (new seeds) + shares of different shapes.
import { describe, expect, it } from "vitest";
import { booksIn, citeFor, fold, libraryOrder, openable, splitCites, type Citations, type CiteView } from "../src/library";
import { addAsk, checkLine, chipText, everythingLines, libCounts, metaText, nameError, notFoundLines, pageLabel, progressLines, addedDate } from "../src/libraryText";
import { STRINGS } from "../src/i18n";
import type { AttachView } from "../src/attach";
import deskRs from "../src-tauri/src/library_desk.rs?raw";
import libRs from "../src-tauri/src/lib.rs?raw";
import chatScreen from "../src/ChatScreen.tsx?raw";

const strip = (s: string) => s.replace(/[⁨⁩]/g, "");
function rng(seed: number) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }
const cv = (o: Partial<CiteView>): CiteView => ({ cite: "[Mobile Crane Operating Manual, p. 42]", book: 1, title: "Mobile Crane Operating Manual", page: "42", mark: "The ground under each pad must be firm", ok: true, problem: "", ...o });
const cits = (cites: CiteView[], o: Partial<Citations> = {}): Citations => ({ library: "p-crane", name: "Crane manuals", cites, tries: 0, books: 0, nothing: 0, error: "", ...o });

describe("Ali's examples (the approved LIB page)", () => {
  it("the 📖 chips cut out of the answer, nothing lost", () => {
    const a = "Check the ground first [Mobile Crane Operating Manual, p. 42]. Keep 1 m from a trench [Site Safety Rules, p. 7].";
    const p = splitCites(a);
    expect(p.map((x) => ("text" in x ? x.text : x.cite)).join("")).toBe(a);
    expect(p.filter((x) => "cite" in x).map((x) => "cite" in x && [x.title, x.page, x.n])).toEqual([["Mobile Crane Operating Manual", "42", 0], ["Site Safety Rules", "7", 1]]);
    expect(splitCites("الأرض لازم تكون ثابتة [دليل الونش, ص ١٢]")[1]).toMatchObject({ title: "دليل الونش", page: "12" });
    expect(splitCites("See [Notes, pp. 4 – 5]")[1]).toMatchObject({ page: "4–5" });
    expect(strip(chipText("en", "Mobile Crane Operating Manual", "42"))).toBe("📖 Mobile Crane Operating Manual · p. 42");
  });
  it("the lines under an answer (LIB-U4–U6)", () => {
    expect(checkLine("en", cits([cv({})]))?.kind).toBe("ok");
    expect(checkLine("en", cits([cv({})], { tries: 1 }))?.text).toBe("✓ Code checked every 📖 (the AI was sent back once to fix one)");
    expect(checkLine("en", cits([cv({}), cv({ ok: false, problem: "quote_not_on_page" })], { tries: 3 }))?.text).toBe("Code checked 2 citations · 1 ✓ · 1 not found (shown, never hidden)");
    expect(checkLine("en", cits([], { error: "no_answer" }))?.kind).toBe("warn");
    const bad = notFoundLines("en", cits([cv({ ok: false, problem: "quote_not_on_page", mark: "Keep 3 m from the trench ." })], { tries: 3 }));
    expect(strip(bad[0].head)).toBe("⚠ Not found on its page: “Keep 3 m from the trench.”");
    expect(strip(bad[0].why)).toBe("The quoted words are not on p. 42. The AI tried 3 times.");
    expect(strip(metaText("en", cits([cv({}), cv({ book: 2 })])))).toBe("From 📚 Crane manuals · 2 books cited · nothing sent");
    const e = everythingLines("en", cits([], { books: 18, nothing: 15 }))!;
    expect(strip(e.head)).toBe("Each book, then combined · 18 books read · 3 had something");
    expect(e.nothing).toBe("15 other books: nothing about this");
    expect(libCounts("en", { id: "x", name: "Crane manuals", watch: false, books: 18, pages: 4212, picture_pages: 14, folder: "" })).toBe("18 books · 4,212 pages");
  });
  it("LIB-U11: “add these to my crane manuals” → asks first", () => {
    const libs = [{ id: "h", name: "History" }, { id: "c", name: "Crane manuals" }, { id: "f", name: "الفقه" }];
    expect(libraryOrder("add these to my crane manuals", libs)?.id).toBe("c");
    expect(libraryOrder("ضيف دول للفقه", libs)?.id).toBe("f");
    expect(libraryOrder("what do my crane manuals say about outriggers?", libs)).toBe(null);
    const a = addAsk("en", "Crane manuals", 3, 586);
    expect(strip(a.title)).toBe("Add 3 books to 📚 Crane manuals?");
    expect(a.sub).toBe("586 pages in all · nothing leaves the laptop");
  });
  it("the page label and names", () => {
    expect(pageLabel("en", { page: "42", pages: 310 })).toBe("p. 42 of 310");
    expect(nameError("en", "taken")).not.toContain("{");
    expect(addedDate("en", "2026-12-07 09:15:00")).toBe("7 Dec 2026");
  });
  it("every lib.* line is English, placeholders kept, and the Rust commands exist", () => {
    const keys = Object.keys(STRINGS.en).filter((k) => k.startsWith("lib."));
    expect(keys.length).toBeGreaterThan(100);
    for (const k of keys) expect(STRINGS.en[k as keyof typeof STRINGS.en]).not.toMatch(/[؀-ۿ]/);
    for (const c of ["library_list", "library_new", "library_books", "library_pick", "library_add_chips", "library_remove", "library_watch", "library_scan", "library_page", "library_choose", "library_choice"]) expect(libRs).toContain(c);
    expect(deskRs).toContain("fn clean_name");
  });
  it("bug found 2026-12-07: a question from 📚 Libraries never takes the files waiting in the chat box", () => {
    // (the screenshot run asked from Libraries after Cancel on "Add 3 books…?" and got an answer about the files)
    expect(chatScreen).toMatch(/libraryChoose\(library\)\)\.then\(\(\) => \{ setLibPick\(library\); ask\(text, true\); \}, \(\) => ask\(text, true\)\)/);
    expect(chatScreen).toContain("const files = noFiles ? [] : chips;");
    expect(chatScreen).toContain("...(files.length ? { attach: true } : {})");
  });
});

// ---------- generator 1: the 📖 chips ----------
const TITLES = ["Mobile Crane Operating Manual", "Site Safety Rules", "LTM 1100-5.2 Load Charts", "دليل الونش", "شرح متن أخصر المختصرات", "Grove GMK 5250L", "Rigging (2nd ed.)", "كتاب الجهاد", "Notes 2024", "Hydraulics: the basics", "المعدات الثقيلة – الجزء ٢", "XCMG QY25K"];
const WORDS = ["The ground", "must be firm", "الأرض", "لازم تكون ثابتة", "Keep 1 m", "from a trench", "📏", "check the pads", "قبل ما تفتح الأرجل", "1,200 KWD", "٣٠ طن", "the radius is 12 m", "  ", "\n", "‏", "(see below)", "[note]", "[ok, fine]", "[Rules, chapter 3]", "p. 4"];
const PAGES = (r: () => number): [string, string] => {
  const ar = r() < 0.3;
  const dig = (n: number) => (ar ? String(n).replace(/\d/g, (c) => "٠١٢٣٤٥٦٧٨٩"[+c]) : String(n));
  const a = 1 + Math.floor(r() * 900);
  if (r() < 0.15) { const b = a + 1 + Math.floor(r() * 5); const dash = r() < 0.5 ? "-" : "–"; const sp = r() < 0.4 ? " " : ""; return [`${dig(a)}${sp}${dash}${sp}${dig(b)}`, `${a}${dash}${b}`]; }
  if (r() < 0.05) return [`§${a}`, `§${a}`];
  return [dig(a), String(a)];
};
const PFX = ["p. ", "p.", "page ", "pp. ", "ص ", "ص. ", "صفحة "];
function answer(seed: number, hard: boolean) {
  const r = rng(seed);
  const pick = <T,>(a: T[]) => a[Math.floor(r() * a.length)];
  const n = Math.floor(r() * 6);
  const want: { title: string; page: string }[] = [];
  let s = "";
  const shape: string[] = [];
  for (let i = 0; i <= n; i++) {
    const k = Math.floor(r() * 4);
    for (let j = 0; j < k; j++) s += (r() < 0.6 ? " " : "") + pick(WORDS);
    if (i === n) break;
    const t0 = pick(TITLES);
    const title = hard && r() < 0.3 ? "  " + t0 + " " : t0;
    const [pg, want_pg] = PAGES(r);
    const pre = pick(PFX);
    const comma = hard && r() < 0.3 ? " ,  " : ", ";
    s += (r() < 0.5 ? " " : "") + `[${title}${comma}${pre}${pg}]`;
    want.push({ title: t0.trim(), page: want_pg });
    shape.push([/[؀-ۿ]/.test(t0) ? "ar" : "en", pre.trim(), /[٠-٩]/.test(pg) ? "east" : pg.includes("§") ? "§" : /[-–]/.test(pg) ? "range" : "n", k].join(""));
  }
  return { s, want, shape: n + ":" + shape.join(",") };
}
function runChips(start: number, n: number, hard = true) {
  const bad: string[] = [];
  const shapes = new Set<string>();
  for (let seed = start; seed < start + n; seed++) {
    const { s, want, shape } = answer(seed, hard);
    shapes.add(shape);
    const p = splitCites(s);
    const got = p.filter((x) => "cite" in x) as { title: string; page: string; n: number; cite: string }[];
    const joined = p.map((x) => ("text" in x ? x.text : x.cite)).join("");
    if (joined !== s) { bad.push(`seed ${seed}: text lost`); continue; }
    if (got.length !== want.length) { bad.push(`seed ${seed}: ${got.length} chips, want ${want.length} in ${JSON.stringify(s)}`); continue; }
    const i = got.findIndex((g, k) => g.title !== want[k].title || g.page !== want[k].page || g.n !== k);
    if (i >= 0) { bad.push(`seed ${seed}: chip ${i} = ${got[i].title}/${got[i].page}, want ${want[i].title}/${want[i].page}`); continue; }
    // the checked list from Rust, in the same order: each chip finds its own citation
    const c = cits(got.map((g, k) => cv({ cite: g.cite, book: k + 1, page: g.page, mark: "m" + k })));
    if (got.some((g) => citeFor(c, g)?.book !== g.n + 1)) bad.push(`seed ${seed}: a chip found another citation`);
    if (openable(c).length !== got.length) bad.push(`seed ${seed}: ‹ › list`);
  }
  return { bad, shapes: shapes.size };
}
describe("📖 chips: 10,000 HARD answers", () => {
  it("10,000 cases: every chip with its exact book and page, the answer kept word for word", () => {
    const r = runChips(1, 10_000);
    console.info(`lib chips 10k: ${r.bad.length} wrong, shapes ${r.shapes} (${(r.shapes / 100).toFixed(1)} %)`);
    expect(r.bad.slice(0, 5)).toEqual([]);
    expect(r.shapes / 10_000).toBeGreaterThanOrEqual(0.6);
  });
  it("held-out 2,500 (new seeds)", () => { expect(runChips(8_800_001, 2_500).bad.slice(0, 5)).toEqual([]); });
  it("citeFor: a list that came back in another order, or a chip still being written", () => {
    const a = cv({ cite: "[A, p. 1]", book: 1 }), b = cv({ cite: "[B, p. 2]", book: 2 });
    expect(citeFor(cits([b, a]), { cite: "[A, p. 1]", n: 0 })?.book).toBe(1);
    expect(citeFor(null, { cite: "[A, p. 1]", n: 0 })).toBe(null);
    expect(openable(cits([a, a, cv({ problem: "no_page" }), cv({ book: null })]))).toHaveLength(1);
  });
});

// ---------- generator 2: "add these to my <library>" (LIB-U11) ----------
const LIBS = ["Crane manuals", "Crane manuals 2024", "History", "Fiqh", "الفقه", "Architecture", "Design", "مكتبة الونشات", "Turkish", "Adrighem contracts", "كتب التاريخ", "Hydraulics"];
const ADDS = ["add", "Add", "ADD", "put", "save", "import", "load", "please add", "pls put", "kindly add", "ضيف", "ضيفي", "اضيف", "أضف", "حط", "حطي", "احفظ", "دخّل", "من فضلك ضيف", "لو سمحت حط", "ممكن تضيف"];
const MIDS_EN = [" these to my ", " them to ", " the files into ", " this folder to my ", " to ", " these books in my "];
const MIDS_AR = [" دول في ", " دول على ", " الملفات دي في ", " الكتب دي لمكتبة ", " ده في "];
const ENDS = ["", " library", " please", " 🙏", " !", "\n", " ok?", " مكتبة", " لو سمحت"];
const NEG = ["what do my {lib} say about outriggers?", "how many books are in {lib}", "open {lib}", "addition of two numbers in {lib}", "{lib}: add a page number", "summarise these", "add these", "ضيف دول", "ايه اللي في {lib}", "address of the office"];
function hardify(s: string, r: () => number): [string, string] {
  const ops = [
    (x: string) => x.replace(/ /g, () => (r() < 0.2 ? "   " : " ")),
    (x: string) => "‏" + x + "‎",
    (x: string) => x.replace(/ا/g, () => (r() < 0.3 ? "أ" : "ا")),
    (x: string) => x.replace(/([ء-ي])/g, (c) => (r() < 0.1 ? c + "َ" : r() < 0.05 ? c + "ـ" : c)),
    (x: string) => (r() < 0.5 ? x.toUpperCase() : x.toLowerCase()),
    (x: string) => "  " + x + "  ",
  ];
  let out = s;
  let used = "";
  ops.forEach((o, i) => { if (r() < 0.35) { out = o(out); used += i; } });
  return [out, used];
}
function order(seed: number) {
  const r = rng(seed);
  const pick = <T,>(a: T[]) => a[Math.floor(r() * a.length)];
  const libs = LIBS.filter(() => r() < 0.55).map((name, i) => ({ id: "L" + i, name }));
  if (!libs.length) libs.push({ id: "L0", name: pick(LIBS) });
  const target = pick(libs);
  const neg = r() < 0.3;
  let text: string;
  let want: string | null;
  let shape: string;
  if (neg) {
    const n0 = pick(NEG);
    text = n0.replace("{lib}", target.name);
    want = null;
    shape = "neg:" + NEG.indexOf(n0);
  } else {
    const add = pick(ADDS);
    const ar = /[؀-ۿ]/.test(add) || r() < 0.2;
    const mid = ar ? pick(MIDS_AR) : pick(MIDS_EN);
    const arName = /[؀-ۿ]/.test(target.name);
    // Arabic glued forms: "لـ" / "للـ" / "بالـ" (only for an Arabic name that starts with ال, as people write it)
    const glue = arName && target.name.startsWith("ال") && r() < 0.5 ? pick(["ل", "لل", "بال"]) : "";
    const named = glue === "" ? target.name : glue === "ل" ? "ل" + target.name : glue + target.name.replace(/^ال/, "");
    const shown = r() < 0.4 ? named.toLowerCase() : named;
    const end = pick(ENDS);
    text = add + (glue ? pick([" دول ", " الملفات دي "]) : mid) + shown + end;
    // the longest name in the text wins (Crane manuals 2024 over Crane manuals) — what Ali would mean
    const inText = libs.filter((l) => fold(text).includes(fold(l.name)));
    want = inText.sort((a, b) => fold(b.name).length - fold(a.name).length)[0]?.id ?? target.id;
    shape = [ar ? "ar" : "en", ADDS.indexOf(add), mid.trim().slice(0, 6), glue || "-", LIBS.indexOf(target.name), shown === named ? "Aa" : "aa", ENDS.indexOf(end)].join("|");
  }
  const [hard, used] = hardify(text, r);
  return { text: hard, libs, want, shape: shape + "|" + libs.length + "|" + used };
}
function runOrders(start: number, n: number) {
  const bad: string[] = [];
  const shapes = new Set<string>();
  let negs = 0;
  for (let seed = start; seed < start + n; seed++) {
    const { text, libs, want, shape } = order(seed);
    shapes.add(shape);
    if (want === null) negs++;
    const got = libraryOrder(text, libs)?.id ?? null;
    if (got !== want) bad.push(`seed ${seed}: ${JSON.stringify(text)} → ${got}, want ${want} (${libs.map((l) => l.name).join(" / ")})`);
  }
  return { bad, shapes: shapes.size, negs };
}
describe("“add these to my …”: 10,000 HARD messages", () => {
  it("10,000 cases: the right library, or none (then the message goes to the AI)", () => {
    const r = runOrders(1, 10_000);
    console.info(`lib orders 10k: ${r.bad.length} wrong, ${r.negs} not-an-order, shapes ${r.shapes} (${(r.shapes / 100).toFixed(1)} %)`);
    expect(r.bad.slice(0, 5)).toEqual([]);
  });
  it("held-out 2,500 (new seeds)", () => { expect(runOrders(8_900_001, 2_500).bad.slice(0, 5)).toEqual([]); });
  it("booksIn: books among the chips (a folder counts its books)", () => {
    const ch = (o: Partial<AttachView>) => ({ id: 1, name: "x.pdf", kind: "pdf", size: 1, pages: 10, ...o }) as AttachView;
    expect(booksIn([ch({}), ch({ kind: "docx", pages: 4 }), ch({ kind: "image", name: "a.png" }), ch({ kind: "text", name: "notes.md", pages: 1 }), ch({ kind: "text", name: "data.csv" })])).toEqual({ books: 3, pages: 15 });
    expect(booksIn([ch({ kind: "folder", counts: [["pdf", 3], ["image", 4], ["docx", 1]], pages: 586 } as Partial<AttachView>)])).toEqual({ books: 4, pages: 586 });
  });
});

// ---------- generator 3: the lines (every number shown exactly) ----------
const PROBS = ["", "no_book", "no_page", "quote_not_on_page", "number_not_on_page", "weird_new"];
function runLines(start: number, n: number) {
  const bad: string[] = [];
  const shapes = new Set<string>();
  for (let seed = start; seed < start + n; seed++) {
    const r = rng(seed);
    const pick = <T,>(a: T[]) => a[Math.floor(r() * a.length)];
    const k = Math.floor(r() * 7);
    const cites = Array.from({ length: k }, (_, i) => {
      const ok = r() < 0.7;
      return cv({ cite: `[${pick(TITLES)}, p. ${i + 1}]`, title: pick(TITLES), book: r() < 0.9 ? 1 + Math.floor(r() * 4) : null, page: String(1 + Math.floor(r() * 400)), ok, problem: ok ? "" : pick(PROBS.slice(1)), mark: pick(WORDS) + " " + pick(WORDS) });
    });
    const tries = Math.floor(r() * 4);
    const books = r() < 0.4 ? Math.floor(r() * 40) : 0;
    const nothing = books ? Math.floor(r() * (books + 1)) : 0;
    const error = r() < 0.05 ? "no_answer" : "";
    const c = cits(cites, { tries, books, nothing, error });
    const nb = cites.filter((x) => !x.ok).length;
    // a shape: how many citations, which were wrong and why, the books cited, tries, how many books read / had nothing
    shapes.add([k, cites.map((x) => (x.ok ? "✓" : x.problem.slice(0, 3)) + (x.book ?? "-") + String(x.page).length).join(","), tries, books, nothing, error].join("|"));
    const all = [checkLine("en", c)?.text ?? "", ...notFoundLines("en", c).flatMap((x) => [x.head, x.why]), metaText("en", c), everythingLines("en", c)?.head ?? "", everythingLines("en", c)?.nothing ?? ""].map(strip).join("\n");
    const want: string[] = [];
    if (error) want.push("could not be checked");
    else if (nb) want.push(`Code checked ${k} ${k === 1 ? "citation" : "citations"} · ${k - nb} ✓ · ${nb} not found`);
    else if (k && tries === 1) want.push("sent back once");
    else if (k && tries > 1) want.push(`sent back ${tries} times`);
    if (nb) want.push(...cites.filter((x) => !x.ok && x.problem !== "no_book").map((x) => (x.problem === "no_page" ? `no page ${x.page}` : `p. ${x.page}`)));
    // the quoted sentence: one space between words, none at its ends
    for (const x of cites.filter((y) => !y.ok)) { const m = notFoundLines("en", c).find((l) => l.cite === x)!.head; if (/“\s|\s”|\s\s/.test(strip(m))) want.push("a clean quote, not " + m); }
    if (nb && tries > 0) want.push(`The AI tried ${tries} times.`);
    const cited = new Set(cites.filter((x) => x.ok && x.book != null).map((x) => x.book)).size;
    want.push(cited === 1 ? "1 book cited" : `${cited} books cited`);
    if (books) want.push(`${books === 1 ? "1 book" : books + " books"} read · ${books - nothing} had something`);
    if (nothing > 1) want.push(`${nothing} other books: nothing about this`);
    const miss = want.filter((w) => !all.includes(w));
    if (miss.length || /\{\w+\}|undefined|NaN|null/.test(all)) bad.push(`seed ${seed}: ${miss[0] ?? "placeholder"} in ${JSON.stringify(all.slice(0, 200))}`);
    // the progress card: k of n, and the share never above 100 %
    const nSteps = 1 + Math.floor(r() * 5);
    const steps = Array.from({ length: nSteps }, (_, i) => ({ file: `book${i}.pdf`, book: i + 1, books: nSteps }));
    const p = progressLines("en", "Crane manuals", [...steps, { page: 3, pages: 10 }], null);
    if (!p.count.endsWith(`of ${steps.length}`) || p.share < 0 || p.share > 1 || !p.lines[0]?.includes("page 3 of 10")) bad.push(`seed ${seed}: progress ${p.count} ${p.share}`);
  }
  return { bad, shapes: shapes.size };
}
describe("the lines under an answer: 10,000 cases", () => {
  it("10,000 cases: every count, page and try shown exactly", () => {
    const r = runLines(1, 10_000);
    console.info(`lib lines 10k: ${r.bad.length} wrong, shapes ${r.shapes} (${(r.shapes / 100).toFixed(1)} %)`);
    expect(r.bad.slice(0, 5)).toEqual([]);
  });
  it("held-out 2,500 (new seeds)", () => { expect(runLines(9_000_001, 2_500).bad.slice(0, 5)).toEqual([]); });
});
