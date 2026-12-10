// Handwriting → typed text (PDF app U7): strokes of one writing join one mark (and only those), the picture holds
// every stroke inside it at a readable size, a margin note goes to the sentence on its line, nothing is read twice,
// and erasing the ink takes its typed copy with it. Examples first, then a generator of HARD cases (random pages,
// margins left/right for Arabic and English, tiny and huge writing, sideways scribbles, strokes far apart or late):
// 2,500 per run; INK_N=10000 for the full run, INK_SEED for a held-out set.
import { describe, expect, it } from "vitest";
import { addStroke, dropInk, INK_TRIES, inkRetryMs, inkSvg, JOIN_MS, JOIN_PT, sentenceNear, waitingInk } from "../src/ink";
import type { Mark, Note, PageLayout } from "../src/pdf";

const env = (globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env ?? {};
const N = Number(env.INK_N ?? 2500);
const SEED = Number(env.INK_SEED ?? 777);
function rng(seed: number) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }
let ids = 0;
const nid = () => "i" + ++ids;
const stroke = (x: number, y: number, n = 5, dx = 3, dy = 1) => Array.from({ length: n }, (_, i) => [x + i * dx, y + (i % 2) * dy]);
const note = (over: Partial<Note>): Note => ({ id: "n1", text: "", label: "", anchor: { page: 0, start: 0, end: 1, quote: "", prefix: "", suffix: "", page_sha: "" }, ...over });

/** A page of `lines` sentences, one per line, 20 pt apart, text from x=60 to x=500. */
function page(lines: number, top = 80): PageLayout {
  return { w: 595, h: 842, text: "", rtl: false, sentences: Array.from({ length: lines }, (_, i) => ({ start: i * 100, end: i * 100 + 90, text: "s" + i, rects: [[60, top + i * 20, 500, top + i * 20 + 12]] })) };
}

describe("examples", () => {
  it("three strokes of one word are one mark; a late or far stroke is a new one", () => {
    let r = addStroke([], 0, "#1d4ed8", stroke(520, 100), 1000, null, nid);
    r = addStroke(r.marks, 0, "#1d4ed8", stroke(540, 101), 1800, { id: r.id, at: 1000 }, nid);
    r = addStroke(r.marks, 0, "#1d4ed8", stroke(560, 99), 2600, { id: r.id, at: 1800 }, nid);
    expect(r.marks).toHaveLength(1);
    expect(r.marks[0].strokes).toHaveLength(3);
    const late = addStroke(r.marks, 0, "#1d4ed8", stroke(580, 100), 2600 + JOIN_MS + 1, { id: r.id, at: 2600 }, nid);
    expect(late.marks).toHaveLength(2);
    const far = addStroke(r.marks, 0, "#1d4ed8", stroke(100, 700), 2700, { id: r.id, at: 2600 }, nid);
    expect(far.marks).toHaveLength(2);
    const box = r.marks[0].strokes!.flat();
    const right = Math.max(...box.map((q) => q[0])) + 1.6; // markBox adds the pen width
    expect(addStroke(r.marks, 0, "#1d4ed8", [[right + JOIN_PT - 0.5, 100]], 2700, { id: r.id, at: 2600 }, nid).marks).toHaveLength(1);
    expect(addStroke(r.marks, 0, "#1d4ed8", [[right + JOIN_PT + 0.5, 100]], 2700, { id: r.id, at: 2600 }, nid).marks).toHaveLength(2);
    const other = addStroke(r.marks, 0, "#dc2626", stroke(580, 100), 2700, { id: r.id, at: 2600 }, nid);
    expect(other.marks).toHaveLength(2);
    const read = addStroke([{ ...r.marks[0], read: "note" }], 0, "#1d4ed8", stroke(580, 100), 2700, { id: r.id, at: 2600 }, nid);
    expect(read.marks).toHaveLength(2); // a writing already read is never changed under its note
  });
  it("the margin note beside line 3 belongs to line 3", () => {
    const p = page(6);
    expect(sentenceNear(p, [515, 122, 590, 132])?.text).toBe("s2");
    expect(sentenceNear(p, [2, 182, 55, 190])?.text).toBe("s5"); // left margin (Arabic page), near the last line
    expect(sentenceNear({ ...p, sentences: [] }, [0, 0, 1, 1])).toBeNull();
  });
  it("waiting, read once, erased with its note", () => {
    const m: Mark = { id: "i9", kind: "ink", page: 0, color: "#000", strokes: [stroke(10, 10)] };
    expect(waitingInk([m], [])).toHaveLength(1);
    expect(waitingInk([{ ...m, read: "not_writing" }], [])).toHaveLength(0);
    expect(waitingInk([m], [note({ ink: "i9" })])).toHaveLength(0);
    const d = dropInk([note({ ink: "i9" }), note({ id: "n2" })], [m], "i9");
    expect(d.notes.map((n) => n.id)).toEqual(["n2"]);
    expect(d.marks).toHaveLength(0);
  });
});

function gen(seed: number, n: number) {
  const r = rng(seed);
  const shapes = new Set<string>();
  let bad = 0;
  const fails: string[] = [];
  for (let c = 0; c < n; c++) {
    const lines = 3 + Math.floor(r() * 30), top = 40 + r() * 100;
    const p = page(lines, top);
    const want = Math.floor(r() * lines);
    const side = r() < 0.5 ? "right" : "left";
    const size = [3, 8, 14, 40][Math.floor(r() * 4)]; // tiny to huge writing
    const y = top + want * 20 + 6 + (r() - 0.5) * 6;
    const x0 = side === "right" ? 505 + r() * 20 : 2 + r() * 10;
    const strokesN = 1 + Math.floor(r() * 8);
    let marks: Mark[] = [], last: { id: string; at: number } | null = null, t = 0;
    const late = r() < 0.2 ? Math.floor(r() * strokesN) : -1;
    for (let s = 0; s < strokesN; s++) {
      t += s === late && s > 0 ? JOIN_MS + 1 + r() * 4000 : 100 + r() * (JOIN_MS - 200);
      const pts = stroke(x0 + s * size * 0.8, y - size / 2 + r() * size * 0.2, 2 + Math.floor(r() * 12), size / 4, size);
      const res = addStroke(marks, 0, "#1d4ed8", pts, t, last, nid);
      marks = res.marks; last = { id: res.id, at: t };
    }
    shapes.add(`${side}|${size}|${strokesN > 1}|${late >= 0}`);
    const expectMarks = late > 0 ? 2 : 1;
    if (marks.length !== expectMarks) { bad++; fails.push(`marks ${marks.length} want ${expectMarks}`); continue; }
    if (marks.reduce((a, m) => a + (m.strokes?.length ?? 0), 0) !== strokesN) { bad++; fails.push("lost a stroke"); continue; }
    for (const m of marks) {
      const pic = inkSvg(m);
      const nums = [...pic.svg.matchAll(/points="([^"]+)"/g)].flatMap((g) => g[1].split(" ").map((q) => q.split(",").map(Number)));
      const inside = nums.every(([a, b]) => a >= 0 && b >= 0 && a <= pic.w && b <= pic.h);
      if (!inside || pic.w > 2000 || pic.h > 1200 || pic.h < 20) { bad++; fails.push(`picture ${pic.w}x${pic.h}`); break; }
      const s = sentenceNear(p, [Math.min(...m.strokes!.flat().map((q) => q[0])), y - 2, x0 + 10, y + 2]);
      if (s?.text !== "s" + want) { bad++; fails.push(`line ${s?.text} want s${want}`); break; }
    }
  }
  return { bad, shapes: shapes.size, fails: fails.slice(0, 5) };
}

describe("generator", () => {
  it(`${N} hard cases (seed ${SEED})`, () => {
    const g = gen(SEED, N);
    console.log(`ink: ${N - g.bad}/${N} right, ${g.shapes} shapes`, g.fails);
    expect(g.bad).toBe(0);
    expect(g.shapes).toBeGreaterThanOrEqual(30);
  });
});

// A reading that did not happen is tried again by itself (bug 2026-12-09: with the AI busy at that moment, one note
// written alone was never read until Ali drew something else). Answers and "no Photos model" are never retried.
describe("trying a reading again", () => {
  it("examples", () => {
    expect(inkRetryMs("busy", 0)).toBe(5000);
    expect(inkRetryMs("busy", 1)).toBe(10000);
    expect(inkRetryMs("not_ready", 0)).toBe(15000);
    expect(inkRetryMs("engine_Timeout", 5)).toBe(120000);
    expect(inkRetryMs("busy", INK_TRIES)).toBeNull();
    for (const e of ["not_writing", "cant_read", "no_model", "Error: no_model"]) expect(inkRetryMs(e, 0)).toBeNull();
  });
  it(`${N} error sequences (seed ${SEED})`, () => {
    const r = rng(SEED + 1);
    const wrap = [(c: string) => c, (c: string) => `Error: ${c}`, (c: string) => ` ${c}\n`, (c: string) => `"${c}"`, (c: string) => `invoke failed: ${c}`];
    const again = ["busy", "not_ready", "engine_Timeout", "engine_Http(500)", "disk"], final = ["not_writing", "cant_read", "no_model"];
    let bad = 0;
    for (let c = 0; c < N; c++) {
      const fails = Math.floor(r() * (INK_TRIES + 3));
      let prev = 0, waited = 0;
      for (let k = 0; k < fails; k++) {
        const code = r() < 0.15 ? final[Math.floor(r() * final.length)] : again[Math.floor(r() * again.length)];
        const ms = inkRetryMs(wrap[Math.floor(r() * wrap.length)](code), k);
        const want = final.includes(code) || k >= INK_TRIES ? null : "ms";
        if ((ms === null) !== (want === null)) { bad++; break; }
        if (ms === null) break;
        if (ms < 5000 || ms > 120000 || (k > 0 && ms < prev && code !== "busy")) { bad++; break; }
        prev = ms; waited += ms;
      }
      if (waited > 6 * 120000) bad++;
    }
    expect(bad).toBe(0);
  });
});
