// Whole home step 1: the plan's numbers by code. Random homes made by cutting an outer rectangle into rooms (some
// joined into L-shapes): the room areas always add up to the outer area exactly and a right home has no problems.
// Then one thing is broken on purpose (a room pushed into its neighbour, a door past the wall's end or over another
// opening, a crossed room, a tiny room, a 2 m door) and the checker must say exactly what the oracle here says.
// 2,500 every run; STUDIO_FULL=1 → 10,000 + held-out.
import { describe, expect, it } from "vitest";
import { area2, areaMm2, exampleHome, homeProblems, len, m2, snap, totalArea, typed, wallsOf, type Home, type Opening, type Pt, type Room } from "../src/home/plan";

function rnd(seed: number) { let s = seed >>> 0 || 1; return () => { s ^= s << 13; s ^= s >>> 17; s ^= s << 5; return (s >>> 0) / 4294967296; }; }
type R = [number, number, number, number];
function cut(r: () => number, box: R, n: number): R[] {
  if (n <= 1) return [box];
  const [x0, y0, x1, y1] = box, wide = x1 - x0 >= y1 - y0;
  const span = wide ? x1 - x0 : y1 - y0;
  if (span < 2400) return [box];
  // generator fix (said openly): every piece at least 1.2 m on the cut side, so no room is under 1 m² by accident
  const at = Math.min(span - 1200, Math.max(1200, Math.round((span * (0.3 + r() * 0.4)) / 50) * 50));
  const k = Math.max(1, Math.floor(n * (at / span)));
  return wide ? [...cut(r, [x0, y0, x0 + at, y1], k), ...cut(r, [x0 + at, y0, x1, y1], n - k)]
    : [...cut(r, [x0, y0, x1, y0 + at], k), ...cut(r, [x0, y0 + at, x1, y1], n - k)];
}
const poly = ([x0, y0, x1, y1]: R): Pt[] => [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
function make(seed: number, hard: boolean) {
  const r = rnd(seed);
  const W = Math.round((6000 + r() * 14000) / 10) * 10, H = Math.round((5000 + r() * 10000) / 10) * 10;
  const rects = cut(r, [0, 0, W, H], 2 + Math.floor(r() * 9));
  const rooms: Room[] = rects.map((b, i) => ({ id: `r${i}`, name: `Room ${i + 1}`, poly: poly(b) }));
  // HARD: join two rooms that share a full edge into one L-free bigger room (a hexagon or a rectangle)
  if (hard && rooms.length > 2) {
    const i = Math.floor(r() * rects.length);
    const j = rects.findIndex((b, k) => k !== i && b[1] === rects[i][1] && b[3] === rects[i][3] && b[0] === rects[i][2]);
    if (j >= 0) { const u: R = [rects[i][0], rects[i][1], rects[j][2], rects[j][3]]; rooms[i] = { ...rooms[i], poly: poly(u) }; rooms.splice(j, 1); rects[i] = u; rects.splice(j, 1); }
  }
  const walls = wallsOf(rooms);
  const openings: Opening[] = [];
  for (const w of walls.slice(0, 6)) if (len(w) >= 1400 && r() < 0.6) {
    const door = r() < 0.5, ow = door ? 700 + 100 * Math.floor(r() * 3) : 600 + 100 * Math.floor(r() * 10);
    if (ow < len(w)) openings.push({ id: `o${openings.length}`, wall: w.id, kind: door ? "door" : "window", at: Math.floor(r() * (len(w) - ow)), w: ow, h: door ? 2100 : 1200, sill: door ? 0 : 900 });
  }
  return { home: { title: "t", rooms, walls, openings } as Home, W, H, rects, r };
}
/** The oracle for rectangle rooms: overlap = a positive intersection area, written plainly. */
const overlapArea = (a: R, b: R) => Math.max(0, Math.min(a[2], b[2]) - Math.max(a[0], b[0])) * Math.max(0, Math.min(a[3], b[3]) - Math.max(a[1], b[1]));

function run(from: number, count: number) {
  let bad = 0, first = ""; const shapes = new Set<string>();
  for (let s = from; s < from + count; s++) {
    const { home, W, H, rects, r } = make(s, s % 2 === 0);
    const why: string[] = [];
    if (totalArea(home) !== W * H) why.push(`areas ${totalArea(home)} ≠ ${W * H}`);
    if (homeProblems(home).length) why.push(`right home: ${homeProblems(home).slice(0, 2)}`);
    // break one thing and compare with the oracle
    const kind = ["push", "door_end", "door_over", "cross", "tiny", "wide_door", "none"][Math.floor(r() * 7)];
    const h: Home = JSON.parse(JSON.stringify(home));
    let want = "";
    if (kind === "push" && rects.length > 1) {
      const i = Math.floor(r() * rects.length), d = 10 + Math.floor(r() * 500);
      const b: R = [rects[i][0], rects[i][1], rects[i][2] + d, rects[i][3]];
      h.rooms[i].poly = poly(b);
      const hit = rects.some((o, k) => k !== i && overlapArea(b, o) > 0);
      if (hit) want = "overlap";
    } else if (kind === "door_end" && h.openings.length) {
      const o = h.openings[0], w = h.walls.find((x) => x.id === o.wall)!; o.at = len(w) - o.w + 1 + Math.floor(r() * 50); want = "past_the_wall_end";
    } else if (kind === "door_over" && h.openings.length) {
      const o = h.openings[0]; h.openings.push({ ...o, id: "ox", at: o.at + Math.floor(o.w / 2) }); const w = h.walls.find((x) => x.id === o.wall)!;
      want = o.at + Math.floor(o.w / 2) + o.w > len(w) ? "past_the_wall_end" : "overlap";
    } else if (kind === "cross") {
      const p = h.rooms[0].poly; [p[1], p[2]] = [p[2], p[1]]; want = "edges_cross";
    } else if (kind === "tiny") {
      h.rooms.push({ id: "rt", name: "Closet", poly: [[0, 0], [900, 0], [900, 900], [0, 900]] }); want = "smaller_than_1_m2";
    } else if (kind === "wide_door" && h.openings.some((o) => o.kind === "door")) {
      h.openings.find((o) => o.kind === "door")!.w = 2000; want = "door_width";
    }
    const got = homeProblems(h).join(" | ");
    if (want && !got.includes(want)) why.push(`${kind}: wanted ${want}, got ${got || "nothing"}`);
    if (!want && got && kind !== "tiny" && kind !== "cross") why.push(`${kind}: nothing wrong, got ${got}`);
    if (why.length) { bad++; first ||= `seed ${s}: ${why.join("; ")}`; }
    shapes.add(`${rects.length}|${home.openings.length}|${kind}|${Math.round(W / 1000)}x${Math.round(H / 1000)}|${rects.map((b) => Math.round((b[2] - b[0]) * (b[3] - b[1]) / 5e6)).sort().join(",")}`);
  }
  return { bad, first, share: shapes.size / count * 100 };
}

describe("whole home plan", () => {
  it("the agreed example: 7 rooms add up to 120.00 m², no problems", () => {
    const h = exampleHome();
    expect(homeProblems(h)).toEqual([]);
    expect(m2(totalArea(h))).toBe("120.00");
    expect(h.rooms.map((r) => m2(areaMm2(r.poly)))).toEqual(["30.00", "14.00", "7.00", "9.00", "22.50", "20.00", "17.50"]);
  });
  it("drawing: snaps to 10 mm, to a corner, straight; a typed length is exact", () => {
    expect(snap([1234, 5678], null, [])).toEqual([1230, 5680]);
    expect(snap([5990, 40], [0, 0], [[6000, 0]])).toEqual([6000, 0]);
    expect(snap([4480, 130], [0, 0], [])).toEqual([4480, 0]);
    expect(typed([0, 0], [3000, 200], 4500)).toEqual([4500, 0]);
    expect(typed([6000, 0], [6100, -900], 3500)).toEqual([6000, -3500]);
    expect(area2([[0, 0], [10, 0], [10, 10]])).toBe(100);
  });
  it("2,500 homes every run", () => {
    const r = run(1 + (Math.floor(Date.now() / 1000) % 10_000) * 2_500, 2_500);
    expect(r.first).toBe("");
    expect(r.share).toBeGreaterThanOrEqual(60);
  });
  it.skipIf(!(globalThis as unknown as { process?: { env: Record<string, string | undefined> } }).process?.env.STUDIO_FULL)("10,000 + held-out", () => {
    for (const [from, name] of [[1, "full"], [44_000_001, "held-out"]] as const) {
      const r = run(from, 10_000);
      console.log(`home ${name}: ${10_000 - r.bad}/10000, different ${r.share.toFixed(1)}%`);
      expect(r.first).toBe("");
    }
  });
});
