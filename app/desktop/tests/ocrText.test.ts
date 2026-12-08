// Scanned-page reader screens (OCR-U1–U7): sizes add up and read as on the page (122.6 MB), "time left" is an honest
// estimate, counts and singulars are right, the done note lists the empty pages, every pack state and failure has a
// plain line, and the store follows Rust's events in any order. Examples first, then a generator of HARD cases:
// 2,500 per run; OCR_N=10000 for the full run, OCR_SEED for a held-out set.
import { describe, expect, it } from "vitest";
import { barLine, chatLine, doneLines, failText, failedCheck, mb, mbWhole, packLine, partsTotal, readButton, readingLine, timeLeft, unreadLine, unreadPages } from "../src/ocrText";
import { apply, type OcrState } from "../src/OcrParts";
import type { OcrEvent, OcrPackView, UnreadBook } from "../src/ocr";

const env = (globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env ?? {};
const N = Number(env.OCR_N ?? 2500);
const SEED = Number(env.OCR_SEED ?? 4242);
function rng(seed: number) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }
const ROWS = [27_275_208, 47_789_463, 16_697_937, 12_573_354, 7_284_777, 2_949_161, 8_005_112];
const pack = (over: Partial<OcrPackView> = {}): OcrPackView => ({ state: "missing", have: 0, total: 122_575_012, error: "", on_disk: 0,
  parts: ROWS.map((size, i) => ({ what: "p" + i, size, licence: "MIT" })), ...over });

describe("examples (the combined page)", () => {
  it("sizes", () => {
    expect(partsTotal(pack())).toBe(122_575_012);
    expect(mb("en", partsTotal(pack()))).toBe("122.6 MB");
    expect(mb("en", 2_949_161)).toBe("2.9 MB");
    expect(mbWhole("en", 290_400_000)).toBe("290 MB");
    expect(packLine("en", pack())).toBe("Not downloaded · 122.6 MB download, once");
    expect(packLine("en", pack({ state: "installed", on_disk: 290_400_000 }))).toBe("Downloaded · 290 MB on disk · versions and fingerprints checked");
  });
  it("lines", () => {
    const b: UnreadBook[] = [{ book: 4, title: "LTM 1100 service manual (scan)", pages: 46 }];
    expect(unreadLine("en", b)).toBe("🖼 46 pages in “⁨LTM 1100 service manual (scan)⁩” are scanned pictures and can't be searched yet.");
    expect(unreadLine("en", [{ ...b[0], pages: 1 }])).toContain("1 page in");
    expect(unreadLine("en", [...b, { book: 5, title: "x", pages: 14 }])).toBe("🖼 60 pages in 2 books are scanned pictures and can't be searched yet.");
    expect(unreadLine("en", [])).toBeNull();
    expect(chatLine("en", b)).toBe("🖼 “⁨LTM 1100 service manual (scan)⁩” has 46 scanned pages I couldn't search; the answer may be there. Read them?");
    expect(readButton("en", 46, false)).toBe("Download and read 46 pages");
    expect(readButton("en", 46, true)).toBe("Read 46 pages");
    expect(readingLine("en", 12, 46, timeLeft("en", 12, 46, 30_000))).toBe("Reading 12 of 46 · about 1 min 25 s left");
    expect(doneLines("en", 46, ["7", "19", "33"])).toEqual({ head: "✓ 46 scanned pages read · now searchable", empty: "3 pages had almost no readable text (photos or drawings): p. 7, 19, 33" });
    expect(doneLines("en", 1, [])).toEqual({ head: "✓ 1 scanned page read · now searchable", empty: null });
    expect(barLine("en", 12, 46)).toBe("🖼 Reading scanned pages 12 of 46");
  });
  it("failures say nothing was installed", () => {
    for (const e of ["checksum", "size", "unpack"]) { expect(failedCheck(e)).toBe(true); expect(failText("en", e)).toContain("Nothing was installed"); }
    expect(failText("en", "no_space")).toContain("enough free space");
    expect(failText("en", "network")).toContain("Try again goes on from there");
    expect(failText("en", "")).toContain("(?)");
  });
});

/** "about 1 min 25 s left" → seconds */
function secs(s: string): number {
  s = s.replace(/(\d),(\d)/g, "$1$2");
  const h = /(\d+) h (\d+) min/.exec(s); if (h) return +h[1] * 3600 + +h[2] * 60;
  const ms = /(\d+) min (\d+) s/.exec(s); if (ms) return +ms[1] * 60 + +ms[2];
  const m = /(\d+) min/.exec(s); if (m) return +m[1] * 60;
  const x = /(\d+) s/.exec(s); if (x) return +x[1];
  return NaN;
}

function run(seed: number, n: number) {
  const r = rng(seed);
  const pick = <T,>(a: T[]) => a[Math.floor(r() * a.length)];
  let shapes = new Set<string>();
  for (let i = 0; i < n; i++) {
    // time left: never shown with fewer than 2 pages read; close to the real estimate (rounding only)
    const pages = pick([1, 2, 3, 46, 412, 1000, 1 + Math.floor(r() * 3000)]);
    const page = pick([0, 1, 2, pages - 1, pages, Math.floor(r() * (pages + 2))]);
    const el = pick([0, 1, 999, 30_000, Math.floor(r() * 4e6), Math.floor(r() * 1e8)]);
    const tl = timeLeft("en", page, pages, el);
    if (page < 2 || page >= pages || el <= 0) expect(tl, `${page}/${pages}`).toBeNull();
    else {
      expect(tl).toMatch(/^about \d/);
      const want = (el / page) * (pages - page) / 1000;
      const got = secs(tl!);
      const slack = want >= 3600 ? 31 : want >= 60 ? 3 : 1;
      expect(Math.abs(got - Math.max(1, want)), `${page}/${pages} ${el} → ${tl}`).toBeLessThanOrEqual(slack);
      shapes.add(tl!.replace(/\d+/g, "#"));
    }
    // sizes: the shown total is the rows' sum, one decimal, never more than 0.05 MB off
    const rows = Array.from({ length: 1 + Math.floor(r() * 9) }, () => pick([0, 1, 999_999, 1_000_000, 49_999, Math.floor(r() * 5e8)]));
    const p = pack({ parts: rows.map((size, k) => ({ what: "x" + k, size, licence: "MIT" })) });
    expect(partsTotal(p)).toBe(rows.reduce((a, b) => a + b, 0));
    const shown = mb("en", partsTotal(p));
    expect(shown).toMatch(/^\d+\.\d MB$/);
    expect(Math.abs(parseFloat(shown) - partsTotal(p) / 1e6)).toBeLessThanOrEqual(0.05 + 1e-9);
    // counts: the gold line's number is the sum; one book names it; none → no line
    const books: UnreadBook[] = Array.from({ length: Math.floor(r() * 5) }, (_, k) => ({ book: k, title: pick(["LTM 1100", "كتاب الونش", "A‮B", "x".repeat(300)]), pages: pick([0, 1, 2, 46, Math.floor(r() * 5000)]) }));
    const live = books.filter((b) => b.pages > 0);
    const line = unreadLine("en", books);
    const chat = chatLine("en", books);
    if (!live.length) { expect(line).toBeNull(); expect(chat).toBeNull(); }
    else {
      const total = unreadPages(live);
      expect(line).toContain(total.toLocaleString("en-US") + (total === 1 && live.length === 1 ? " page" : " pages"));
      if (live.length === 1) { expect(line).toContain("⁨" + live[0].title + "⁩"); expect(chat).toContain("⁨" + live[0].title + "⁩"); }
      else { expect(line).toContain(`in ${live.length} books`); expect(chat).toContain(`${live.length} books have`); }
      expect(line!.startsWith("🖼 ")).toBe(true);
    }
    // the done note: the head counts, the empty list is cut at 8 with …
    const empty = Array.from({ length: Math.floor(r() * 14) }, () => String(1 + Math.floor(r() * 900)));
    const read = empty.length + Math.floor(r() * 50);
    const dl = doneLines("en", read, empty);
    expect(dl.head).toContain(read === 1 ? "1 scanned page read" : `${read.toLocaleString("en-US")} scanned pages read`);
    if (!empty.length) expect(dl.empty).toBeNull();
    else {
      expect(dl.empty).toContain(empty.slice(0, 8).join(", "));
      expect(dl.empty!.endsWith("…")).toBe(empty.length > 8);
    }
    // every pack state has a line, and a failed one never says "Downloaded"
    const state = pick(["missing", "downloading", "installing", "installed", "failed", "paused", "weird"]);
    const pl = packLine("en", pack({ state, have: Math.floor(r() * 122_575_012), error: pick(["", "checksum", "network", "no_space", "x"]), on_disk: Math.floor(r() * 4e8) }));
    expect(pl.length).toBeGreaterThan(5);
    expect(pl.includes("Downloaded")).toBe(state === "installed");
    shapes.add("pack:" + state);
  }
  return shapes.size;
}

describe("generated (HARD)", () => {
  it(`${N} cases, seed ${SEED}`, () => { expect(run(SEED, N)).toBeGreaterThan(8); });
  it("held-out seed 9_090_909", () => { expect(run(9_090_909, Math.max(500, Math.floor(N / 4)))).toBeGreaterThan(8); });
});

// ---------- the store follows Rust's events ----------

const empty: OcrState = { pack: null, now: null, started: 0, from: 0, done: null, paused: null, errors: [], waiting: null };

describe("store", () => {
  it("a run: pages, a book done, finished", () => {
    let s = apply(empty, { id: "L", book: 4, title: "LTM", page: 1, pages: 2 }, 1000);
    expect(s.now).toMatchObject({ book: 4, page: 1, pages: 2 });
    expect(s.started).toBe(1000);
    s = apply(s, { id: "L", book: 4, page: 2, pages: 2 }, 5000);
    expect(s.started).toBe(1000);
    s = apply(s, { id: "L", book: 4, done: { read: 2, empty: ["2"] } });
    s = apply(s, { id: "L", finished: true, read: 2, empty: 1 });
    expect(s.now).toBeNull();
    expect(s.done).toEqual({ id: "L", read: 2, empty: ["2"] });
  });
  it("pause keeps the books left; resume starts again", () => {
    let s = apply(empty, { id: "L", book: 4, page: 3, pages: 9 });
    s = apply(s, { id: "L", book: 4, paused: true, left: [4, 5] });
    expect(s.now).toBeNull();
    expect(s.paused).toEqual({ id: "L", left: [4, 5] });
    s = apply(s, { id: "L", book: 4, page: 4, pages: 9 });
    expect(s.paused).toBeNull();
    expect(s.now?.page).toBe(4);
  });
  it(`${N} random event orders never leave a reading line after the end`, () => {
    const r = rng(SEED + 1);
    for (let i = 0; i < N; i++) {
      let s = empty;
      const evs: OcrEvent[] = [];
      const books = 1 + Math.floor(r() * 3);
      for (let b = 0; b < books; b++) {
        const pages = 1 + Math.floor(r() * 5);
        for (let p = 1; p <= pages; p++) evs.push({ id: "L", book: b, page: p, pages });
        if (r() < 0.15) evs.push({ id: "L", book: b, title: "t", error: "book_changed" });
        else evs.push({ id: "L", book: b, done: { read: pages, empty: r() < 0.3 ? ["1"] : [] } });
      }
      const stop = r() < 0.3;
      if (stop) evs.splice(Math.floor(r() * evs.length), evs.length, { id: "L", book: 0, paused: true, left: [0] });
      else evs.push({ id: "L", finished: true, read: 1, empty: 0 });
      for (const e of evs) s = apply(s, e, i);
      expect(s.now, JSON.stringify(evs)).toBeNull();
      expect(stop ? s.paused != null : s.done != null).toBe(true);
    }
  });
});
