// 📄 PDF screen helpers: anchors the same as Python's, zoom steps, where a tap lands, the notes lane, Erase, Organise.
import { describe, expect, it } from "vitest";
import {
  layoutToRead, mergeLayout,
  box, coverSize, highlightRects, lane, makeAnchor, markAt, movePage, parseParts, restoredParts, sentenceAt, textRect, turnsByPage, zoomStep, ZOOMS,
  type Mark, type Note, type PageLayout,
} from "../src/pdf";

const T = "الونش 100 طن. With 21 t counterweight the crane lifts 18.6 t at 12 m. ضع الألواح تحت كل رجل قبل الرفع، دائماً.";
const PAGES: PageLayout[] = [{ w: 595, h: 842, text: "x", rtl: false, sentences: [] }, { w: 595, h: 842, text: T, rtl: false, sentences: [] }];

// a tiny random generator with a seed (the same cases every run)
function rng(seed: number) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }

describe("makeAnchor", () => {
  it("matches pdf_notes.make_anchor letter for letter (printed by Python for this page)", async () => {
    expect(await makeAnchor(PAGES, 1, 14, 69)).toEqual({ page: 1, start: 14, end: 69, quote: "With 21 t counterweight the crane lifts 18.6 t at 12 m.",
      prefix: "الونش 100 طن. ", suffix: " ضع الألواح تحت كل رجل قبل الرفع", page_sha: "270b649582af64bd" });
    expect(await makeAnchor(PAGES, 1, 70, 110)).toEqual({ page: 1, start: 70, end: 110, quote: "ضع الألواح تحت كل رجل قبل الرفع، دائماً.",
      prefix: "the crane lifts 18.6 t at 12 m. ", suffix: "", page_sha: "270b649582af64bd" });
  });
  it("counts letters like Python (an emoji is one letter, not two)", async () => {
    const p: PageLayout[] = [{ w: 1, h: 1, text: "👍 ok. Next one.", rtl: false, sentences: [] }];
    expect((await makeAnchor(p, 0, 2, 5)).quote).toBe("ok.");
  });
});

describe("zoom", () => {
  it("steps like Edge and stops at the ends", () => {
    expect(zoomStep(100, 1)).toBe(110);
    expect(zoomStep(100, -1)).toBe(90);
    expect(zoomStep(400, 1)).toBe(400);
    expect(zoomStep(25, -1)).toBe(25);
    expect(zoomStep(105, 1)).toBe(110);
    const r = rng(7);
    for (let i = 0; i < 2500; i++) {
      const z = ZOOMS[Math.floor(r() * ZOOMS.length)];
      expect(zoomStep(zoomStep(z, 1), -1)).toBe(z === 400 ? 300 : z);
    }
  });
});

const L: PageLayout = { w: 595, h: 842, text: "", rtl: false, sentences: [
  { start: 0, end: 20, text: "a", rects: [[72, 100, 400, 112]] },
  { start: 21, end: 60, text: "b", rects: [[72, 130, 520, 142], [72, 147, 300, 159]] },
  { start: 61, end: 90, text: "c", rects: [[72, 300, 450, 312]] },
] };

describe("sentenceAt", () => {
  it("finds the sentence under a tap, on any of its lines, and nothing far from text", () => {
    expect(sentenceAt(L, 200, 105)?.start).toBe(0);
    expect(sentenceAt(L, 250, 152)?.start).toBe(21);
    expect(sentenceAt(L, 540, 136)?.start).toBe(21); // just past the line's end
    expect(sentenceAt(L, 200, 600)).toBeNull();
    expect(sentenceAt(undefined, 1, 1)).toBeNull();
  });
});

const note = (id: string, start: number, end: number, how = "same"): Note =>
  ({ id, text: id, label: "", anchor: { page: 0, start, end, quote: "", prefix: "", suffix: "", page_sha: "" }, where: { page: 0, start, end, how } });

describe("lane", () => {
  it("puts each note at its sentence's height and pushes the next one down, never overlapping", () => {
    const r = lane(L, [note("n1", 0, 20), note("n2", 21, 60)], { n1: 40, n2: 30 }, 8);
    const at = Object.fromEntries(r.cards.map((c) => [c.id, c.top]));
    expect(at.n1).toBe(100);
    expect(at.n2).toBe(148); // 130 wanted, but n1 ends at 140 + gap 8
    expect(r.extra).toBe(0);
  });
  it("leaves out notes that lost their sentence (they are listed separately)", () => {
    expect(lane(L, [note("n1", 0, 20, "lost")], {}).cards).toHaveLength(0);
  });
  // tune set (seed 42, 10,000) + held-out set (new seed, 2,500), run only after the fixes
  it.each([[42, 10_000], [5_000_001, 2_500]])("random pages (seed %i, %i cases): cards in sentence order, no overlap, none above the page", (seed, count) => {
    const r = rng(seed);
    for (let k = 0; k < count; k++) {
      const n = 1 + Math.floor(r() * 8);
      const sentences = Array.from({ length: n }, (_, i) => { const y = Math.floor(r() * 800); return { start: i * 10, end: i * 10 + 9, text: "", rects: [[72, y, 300, y + 12]] }; });
      const page: PageLayout = { w: 595, h: 842, text: "", rtl: false, sentences };
      const notes = sentences.map((s, i) => note(`n${i}`, s.start, s.end));
      const hs = Object.fromEntries(notes.map((x) => [x.id, 20 + Math.floor(r() * 200)]));
      const { cards } = lane(page, notes, hs, 8);
      expect(cards).toHaveLength(n);
      for (let i = 1; i < cards.length; i++) {
        expect(cards[i].top).toBeGreaterThanOrEqual(cards[i - 1].top + cards[i - 1].height + 8 - 1e-9);
        expect(cards[i].want).toBeGreaterThanOrEqual(cards[i - 1].want);
      }
      expect(cards[0].top).toBeGreaterThanOrEqual(0);
    }
  });
});

describe("marks", () => {
  const ms: Mark[] = [
    { id: "h", kind: "highlight", page: 0, color: "#ff0", rects: [[72, 100, 200, 112]] },
    { id: "i", kind: "ink", page: 0, color: "#00f", width: 2, strokes: [[[300, 300], [350, 320]]] },
    { id: "t", kind: "text", page: 1, color: "#000", rect: [72, 100, 200, 112], text: "x", size: 11 },
    { id: "c", kind: "cover", page: 0, color: "#000", rect: [90, 95, 150, 115], text: "y", size: 11 },
  ];
  it("Erase takes the top-most mark at the tap, on that page only", () => {
    expect(markAt(ms, 0, 100, 105)?.id).toBe("c"); // drawn last, on top
    expect(markAt(ms, 0, 180, 105)?.id).toBe("h");
    expect(markAt(ms, 0, 351, 321)?.id).toBe("i");
    expect(markAt(ms, 1, 300, 300)).toBeNull();
    expect(markAt(ms, 0, 500, 500)).toBeNull();
  });
  it("a highlight follows the text lines it was dragged over", () => {
    expect(highlightRects(L, [100, 128, 600, 160])).toEqual([[100, 130, 520, 142], [100, 147, 300, 159]]);
    expect(highlightRects(L, [10, 700, 50, 720])).toEqual([[10, 700, 50, 720]]); // no text there: the box itself
  });
  it("box() orders the corners", () => { expect(box([5, 9], [1, 2])).toEqual([1, 2, 5, 9]); });
  it("says what came back when the PDF opened again", () => {
    expect(restoredParts([note("a", 0, 1)], ms)).toEqual([["notes", 1], ["highlights", 1], ["drawings", 1], ["texts", 1], ["covers", 1]]);
    expect(restoredParts([], [])).toEqual([]);
  });
});

describe("typed words fit their box (screen = saved copy)", () => {
  it("a typed box is wide and tall enough for every line, Arabic counted by letters", () => {
    expect(textRect("OK — Ali", 10, 20)).toEqual([10, 20, 10 + 8 * 11 * 0.6 + 6, 20 + 11 * 1.35 + 4]);
    const r = textRect("سطر أول\nRate 950 KWD × 6 days", 0, 0);
    expect(r[3]).toBeCloseTo(2 * 11 * 1.35 + 4);
    expect(r[2]).toBeCloseTo(21 * 11 * 0.6 + 6);
  });
  it.each([[11, 10_000], [6_000_011, 2_500]])("cover words fit the white box in width and height (seed %i, %i boxes)", (seed, count) => {
    const r = rng(seed);
    const words = ["الأرض طرية عند الركن الشمالي", "Use 1.2 m pads", "Rate 950 KWD × 6 days", "OK", "موافق — علي"];
    for (let k = 0; k < count; k++) {
      const w = 20 + r() * 300, h = 6 + r() * 60, text = words[Math.floor(r() * words.length)];
      const size = coverSize(text, [0, 0, w, h]);
      expect(size).toBeLessThanOrEqual(14);
      expect(size).toBeGreaterThanOrEqual(4);
      if (size > 4) {
        expect(size).toBeLessThanOrEqual(h * 0.7 + 1e-9);
        expect([...text].length * size * 0.6).toBeLessThanOrEqual(w - 2 + 1e-9);
      }
    }
  });
});

describe("Organise", () => {
  it.each([[3, 10_000], [5_000_003, 2_500]])("moving a page keeps every page exactly once (seed %i, %i random moves)", (seed, count) => {
    const r = rng(seed);
    for (let k = 0; k < count; k++) {
      const n = 1 + Math.floor(r() * 30);
      const order = Array.from({ length: n }, (_, i) => i).sort(() => r() - 0.5);
      const from = Math.floor(r() * n), to = Math.floor(r() * n);
      const out = movePage(order, from, to);
      expect(out[to]).toBe(order[from]);
      expect([...out].sort((a, b) => a - b)).toEqual([...order].sort((a, b) => a - b));
    }
  });
  it("reads split parts and refuses unclear ones", () => {
    expect(parseParts("1-3, 4, 6–9", 9)).toEqual([[[1, 3]], [4], [[6, 9]]]);
    expect(parseParts("1-3، 4-5", 5)).toEqual([[[1, 3]], [[4, 5]]]);
    expect(parseParts("1-10", 9)).toBeNull();
    expect(parseParts("3-1", 9)).toBeNull();
    expect(parseParts("one", 9)).toBeNull();
    expect(parseParts("", 9)).toBeNull();
  });
  it("turns go by the page's original number, only 90 / 180 / 270", () => {
    expect(turnsByPage({ 0: 90, 2: 360, 4: 450, 5: -90 })).toEqual({ "1": 90, "5": 90, "6": 270 });
  });
});

describe("large PDFs: pages read later (Task 12)", () => {
  const page = (i: number): PageLayout => ({ w: 595, h: 842, text: `page ${i}`, rtl: false, sentences: [] });
  // the pages near the screen first; nothing read twice, nothing skipped; every page read in the end, in few calls
  it.each([[21, 10_000], [6_000_021, 2_500]])("seed %i × %i", (seed, n) => {
    const r = rng(seed);
    for (let c = 0; c < n; c++) {
      const len = 1 + Math.floor(r() * (r() < 0.2 ? 900 : 60));
      let lay: (PageLayout | null)[] = Array.from({ length: len }, (_, i) => (i < 4 || r() < 0.1 ? page(i) : null));
      const near = [...new Set(Array.from({ length: 1 + Math.floor(r() * 3) }, () => Math.floor(r() * len)))];
      const skip = new Set<number>(r() < 0.1 ? [Math.floor(r() * len)] : []);
      const next = layoutToRead(lay, near, skip);
      for (const p of next) { expect(lay[p]).toBeNull(); expect(skip.has(p)).toBe(false); }
      expect(new Set(next).size).toBe(next.length);
      const close = near.flatMap((p) => [p - 1, p, p + 1, p + 2, p + 3]).filter((p) => p >= 0 && p < len && !lay[p] && !skip.has(p));
      if (close.length) expect(next).toEqual([...new Set(close)].sort((a, b) => a - b));
      else expect(next.length).toBe(Math.min(40, lay.filter((L, i) => !L && !skip.has(i)).length));
      // keep reading as the screen does: every page that can be read is read, a page already read is never replaced
      let calls = 0, ps = next, replaced = 0;
      while (ps.length) {
        const before = lay;
        lay = mergeLayout(lay, Object.fromEntries(ps.map((p) => [p, page(p)])));
        before.forEach((L, i) => { if (L && lay[i] !== L) replaced++; });
        ps = layoutToRead(lay, near, skip);
        calls++;
      }
      expect(replaced).toBe(0);
      expect(lay.filter((L, i) => !L && !skip.has(i)).length).toBe(0); // every page that can be read is read
      expect(calls).toBeLessThanOrEqual(Math.ceil(len / 40) + 2);
    }
  }, 180_000);
});
