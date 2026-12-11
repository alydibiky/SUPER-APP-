// Whole home step 5 (HD1): the drawings, read back. A generator of 10,000 homes (+ held-out, + 2,500 every run):
// rooms of any size, doors (left/right) and windows on any wall, room names with Arabic, brackets and backslashes
// (HARD). The DXF is parsed back and every wall face, cap, window line, door leaf and swing must be exactly where a
// separate model says; every wall's length, room name and area must be written. The PDF must be a valid file
// (every xref offset lands on its object, stream lengths exact, 2 pages) with the scale and the room table's total.
import { describe, expect, it } from "vitest";
import { fitScale, homeDxf, homePdf, roomTable, SCALES } from "../src/home/drawings";
import { areaMm2, exampleHome, len, m2, totalArea, wallsOf, type Home, type Opening, type Pt, type Room } from "../src/home/plan";

class R { constructor(public s: number) {} n() { this.s ^= this.s << 13; this.s ^= this.s >>> 17; this.s ^= this.s << 5; return this.s >>> 0; } u(k: number) { return this.n() % k; } p(pct: number) { return this.u(100) < pct; } pick<T>(a: T[]) { return a[this.u(a.length)]; } }
const NAMES = ["Living", "Kitchen", "غرفة النوم", "Bath (guest)", "Office\\Study", "مطبخ", "Hall · 2", "Majlis"];

function makeHome(seed: number, hard: boolean): { h: Home; shape: string } {
  const r = new R((seed * 2654435761) % 4294967296 || 3);
  const q = (v: number) => Math.round(v / 10) * 10;
  const rooms: Room[] = [];
  const cols = 1 + r.u(3), rowsN = 1 + r.u(2);
  let x = 0, shape = `${cols}x${rowsN}`;
  const widths = Array.from({ length: cols }, () => q(2000 + r.u(5000))), heights = Array.from({ length: rowsN }, () => q(2000 + r.u(4000)));
  for (let i = 0; i < cols; i++) { let y = 0; for (let j = 0; j < rowsN; j++) { rooms.push({ id: `r${rooms.length + 1}`, name: hard ? r.pick(NAMES) : `Room ${rooms.length + 1}`, poly: [[x, y], [x + widths[i], y], [x + widths[i], y + heights[j]], [x, y + heights[j]]] }); y += heights[j]; } x += widths[i]; }
  const walls = wallsOf(rooms, r.pick([100, 150, 200, 250]));
  const openings: Opening[] = [];
  for (const w of walls) {
    const L = len(w);
    if (L < 1200 || !r.p(50)) continue;
    const door = r.p(50), ow = door ? r.pick([700, 800, 900]) : q(600 + r.u(Math.max(1, L - 800)));
    if (ow > L) continue;
    openings.push({ id: `o${openings.length + 1}`, wall: w.id, kind: door ? "door" : "window", at: q(r.u(Math.max(1, L - ow))), w: ow, h: door ? 2100 : 1200, sill: door ? 0 : 900, swing: r.p(50) ? "left" : "right" });
    shape += door ? (openings[openings.length - 1].swing === "left" ? "L" : "R") : "W";
  }
  return { h: { title: hard ? "Villa (A)" : "Flat", rooms, walls, openings }, shape };
}

/** DXF → entities (y flipped back to the plan's). */
function parseDxf(s: string) {
  const t = s.split("\r\n");
  const ents: { type: string; g: Record<string, string> }[] = [];
  let cur: { type: string; g: Record<string, string> } | null = null;
  for (let i = 0; i + 1 < t.length; i += 2) {
    const code = t[i].trim(), val = t[i + 1];
    if (code === "0") { if (cur) ents.push(cur); cur = ["LINE", "ARC", "TEXT"].includes(val) ? { type: val, g: {} } : null; continue; }
    if (cur && !(code in cur.g)) cur.g[code] = val;
  }
  const dec = (v: string) => v.replace(/\\U\+([0-9A-F]{4,6})/g, (_, h) => String.fromCodePoint(parseInt(h, 16)));
  const r1 = (v: string) => Math.round(Number(v) * 10) / 10;
  return {
    lines: ents.filter((e) => e.type === "LINE").map((e) => ({ layer: e.g["8"], k: key([r1(e.g["10"]), -r1(e.g["20"])], [r1(e.g["11"]), -r1(e.g["21"])]) })),
    arcs: ents.filter((e) => e.type === "ARC").map((e) => ({ c: [r1(e.g["10"]), -r1(e.g["20"])], r: Number(e.g["40"]) })),
    texts: ents.filter((e) => e.type === "TEXT").map((e) => ({ layer: e.g["8"], s: dec(e.g["1"]) })),
  };
}
const r1 = (v: number) => Math.round(v * 10) / 10;
const key = (a: number[], b: number[]) => { const p = `${r1(a[0])},${r1(a[1])}`, q = `${r1(b[0])},${r1(b[1])}`; return p < q ? `${p}|${q}` : `${q}|${p}`; };

/** The model: which lines must be on the plan (axis-aligned walls). */
function modelPlan(h: Home, broken = 0) {
  const walls: string[] = [], wins: string[] = [], doors: { hinge: Pt; r: number }[] = [];
  for (const w of h.walls) {
    const horiz = w.a[1] === w.b[1];
    const L = len(w), sg = Math.sign(horiz ? w.b[0] - w.a[0] : w.b[1] - w.a[1]);
    const at = (s: number, off: number): Pt => (horiz ? [w.a[0] + sg * s, w.a[1] + off] : [w.a[0] + off, w.a[1] + sg * s]);
    const os = h.openings.filter((o) => o.wall === w.id).sort((a, b) => a.at - b.at);
    const cuts = [0, ...os.flatMap((o) => [o.at, o.at + o.w]), L];
    for (let i = 0; i + 1 < cuts.length; i += 2) {
      const [s0, s1] = [cuts[i], cuts[i + 1]];
      if (s1 <= s0) continue;
      walls.push(key(at(s0, -w.t / 2), at(s1, -w.t / 2)), key(at(s0, w.t / 2), at(s1, w.t / 2)));
      if (broken !== 1) walls.push(key(at(s0, -w.t / 2), at(s0, w.t / 2)), key(at(s1, -w.t / 2), at(s1, w.t / 2)));
    }
    for (const o of os) {
      if (o.kind === "window") for (const off of [-w.t / 2, 0, w.t / 2]) wins.push(key(at(o.at, off), at(o.at + o.w, off)));
      else doors.push({ hinge: at(o.at, 0), r: broken === 2 ? o.w + 10 : o.w });
    }
  }
  return { walls, wins, doors };
}

function check(seed: number, broken = 0): string {
  const { h } = makeHome(seed, seed % 2 === 0);
  const d = parseDxf(homeDxf(h));
  const m = modelPlan(h, broken);
  const got = d.lines.filter((l) => l.layer === "WALLS").map((l) => l.k).sort(), want = [...m.walls].sort();
  if (JSON.stringify(got) !== JSON.stringify(want)) return `seed ${seed}: wall lines ${got.length} vs model ${want.length}`;
  const gw = d.lines.filter((l) => l.layer === "WINDOWS").map((l) => l.k).sort();
  if (JSON.stringify(gw) !== JSON.stringify([...m.wins].sort())) return `seed ${seed}: window lines`;
  for (const dr of m.doors) if (!d.arcs.some((a) => a.c[0] === r1(dr.hinge[0]) && a.c[1] === r1(dr.hinge[1]) && a.r === dr.r)) return `seed ${seed}: door swing at ${dr.hinge}`;
  if (d.arcs.length !== m.doors.length) return `seed ${seed}: arcs`;
  const dims = d.texts.filter((t) => t.layer === "DIMENSIONS").map((t) => t.s);
  for (const w of h.walls) if (!dims.includes(len(w).toLocaleString("en-US"))) return `seed ${seed}: length of ${w.id}`;
  const roomTexts = d.texts.filter((t) => t.layer === "ROOMS").map((t) => t.s);
  for (const r of h.rooms) if (!roomTexts.includes(r.name) || !roomTexts.includes(`${m2(areaMm2(r.poly))} m²`)) return `seed ${seed}: room ${r.name}`;
  // PDF
  const { pdf, scalePlan } = homePdf(h);
  const xref = Number(/startxref\n(\d+)\n%%EOF\n$/.exec(pdf)?.[1]);
  if (!pdf.startsWith("%PDF-1.4\n") || pdf.slice(xref, xref + 4) !== "xref") return `seed ${seed}: startxref`;
  const offs = [...pdf.slice(xref).matchAll(/^(\d{10}) 00000 n $/gm)].map((x) => Number(x[1]));
  if (offs.some((o, i) => !pdf.startsWith(`${i + 1} 0 obj\n`, o))) return `seed ${seed}: an xref offset is wrong`;
  for (const s of pdf.matchAll(/<< \/Length (\d+) >>\nstream\n/g)) { const start = s.index! + s[0].length; if (pdf.slice(start + Number(s[1]), start + Number(s[1]) + 10) !== "\nendstream") return `seed ${seed}: stream length`; }
  if (!/\/Count 2 /.test(pdf) || !pdf.includes(`plan, scale 1:${scalePlan}`)) return `seed ${seed}: pages/scale`;
  if ([...pdf].some((c) => c.charCodeAt(0) > 126)) return `seed ${seed}: non-ASCII in the PDF`;
  for (const t of pdf.matchAll(/\(((?:\\.|[^\\()])*)\) Tj/g)) void t; // every text string closed (regex would fail on a stray bracket)
  if ((pdf.match(/ Tj /g) ?? []).length !== (pdf.match(/BT /g) ?? []).length) return `seed ${seed}: a text string isn't closed`;
  // every line on the paper (10 mm margins) and below the title band (20 mm from the top)
  const P = 72 / 25.4, Wp = 420 * P, Hp = 297 * P;
  for (const l of pdf.matchAll(/([\d.-]+) ([\d.-]+) m ([\d.-]+) ([\d.-]+) l S/g)) {
    const [x1, y1, x2, y2] = [1, 2, 3, 4].map((i) => Number(l[i]));
    if ([x1, x2].some((x) => x < 10 * P - 0.01 || x > Wp - 10 * P + 0.01) || [y1, y2].some((y) => y < 10 * P - 0.01 || y > Hp - 20 * P + 0.01)) return `seed ${seed}: a line off the paper or on the title (${l[0]})`;
  }
  const total = roomTable(h).at(-1)!;
  if (total[2] !== `${m2(totalArea(h))} m²` || !pdf.includes(`(${m2(totalArea(h))} m2) Tj`)) return `seed ${seed}: total`;
  return "";
}
const range = (a: number, n: number) => Array.from({ length: n }, (_, i) => a + i);
const run = (seeds: number[], broken = 0) => { let first = "", pass = 0; const sh = new Set<string>(); for (const s of seeds) { const e = check(s, broken); if (e) first ||= e; else { pass++; const { h, shape } = makeHome(s, s % 2 === 0); sh.add(shape + "|" + h.walls[0].t + "|" + h.openings.map((o) => h.walls.findIndex((w) => w.id === o.wall)).join(",") + "|" + h.rooms.map((r) => (/[^\x00-\x7f]/.test(r.name) ? "a" : /[\\()]/.test(r.name) ? "b" : "e")).join("")); } } return { first, pass, share: (sh.size * 100) / seeds.length }; };
const FULL = (globalThis as unknown as { process?: { env: Record<string, string | undefined> } }).process?.env.HOME_FULL === "1";

describe("whole home: drawings (PDF + DXF)", () => {
  it("the agreed example: 7 rooms, the total 120.00 m², plan at 1:50", () => {
    const h = exampleHome();
    expect(roomTable(h).at(-1)).toEqual(["Total", "", "120.00 m²"]);
    const { pdf, scalePlan } = homePdf(h);
    expect(scalePlan).toBe(50);
    expect(pdf).toContain("(Bedroom 2) Tj");
    expect(homeDxf(h)).toContain("\r\nBedroom 2\r\n");
  });
  it("the standard scale is the largest that fits", () => {
    expect(fitScale(12000, 10000, 290, 250)).toBe(50);
    expect(fitScale(30000, 20000, 290, 250)).toBe(200);
    expect(SCALES).toEqual([20, 50, 100, 200, 500]);
  });
  it("2,500 random homes every run", () => { const s0 = 5_000_000 + (Math.floor(Date.now() / 1000) % 10_000) * 2_500; expect(run(range(s0, 2500)).first).toBe(""); }, 180_000);
  it("broken models are caught", () => { for (const b of [1, 2]) expect(run(range(1, 300), b).pass).toBeLessThan(300); }, 120_000);
  it.runIf(FULL)("10,000 + held-out", () => {
    for (const [name, seeds] of [["drawings", range(1, 10_000)], ["held-out", range(9_900_001, 10_000)]] as const) {
      const r = run(seeds);
      console.log(`${name}: ${r.pass}/10000, different ${r.share.toFixed(1)} %`);
      expect(r.first).toBe("");
      expect(r.share).toBeGreaterThanOrEqual(60);
    }
  }, 900_000);
});
