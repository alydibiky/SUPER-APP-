// Ali's own materials (RM1 + "increase this database"): what may join the library is decided by code. 2,500 random
// materials every run (STUDIO_FULL=1: 10,000 + held-out): each is accepted exactly when the oracle here says every
// field is right. HARD: thickness 0/2/51, sheets turned round or too big, names of spaces or 61 letters, Arabic names,
// colours like "#12345" or "red", photos that are not images or too big, ids that try to take a library id.
import { describe, expect, it } from "vitest";
import { allMaterials, isMaterial, material, MATERIALS, materialProblems, ownFrom, PHOTO_MAX, setOwnMaterials, sheetOf, type Material } from "../src/studio/units";

function rnd(seed: number) { let s = seed >>> 0 || 1; return () => { s ^= s << 13; s ^= s >>> 17; s ^= s << 5; return (s >>> 0) / 4294967296; }; }
const pick = <T,>(r: () => number, a: T[]) => a[Math.floor(r() * a.length)];

function gen(r: () => number, hard: boolean): Partial<Material> {
  const m: Partial<Material> = {
    id: hard && r() < 0.1 ? pick(r, ["oak18", "own-", "own-A", "own-a b", "OWN-x", "own-" + "x".repeat(41)]) : `own-${Math.floor(r() * 1e6)}-${pick(r, ["ash", "teak", "x"])}`,
    name: hard && r() < 0.15 ? pick(r, ["", "   ", "x".repeat(61), "خشب زان", " Ash  veneer ", "😀 board"]) : pick(r, ["Ash veneer", "Beech 18", "Teak", "Concrete look"]),
    use: hard && r() < 0.08 ? pick(r, ["back", "door", ""]) as never : pick(r, ["board", "front", "top"] as const),
    t: hard && r() < 0.2 ? pick(r, [0, 2, 51, 18.5, -18, 3, 50]) : 3 + Math.floor(r() * 48),
    color: hard && r() < 0.1 ? pick(r, ["#12345", "red", "#GGGGGG", "#AABBCC"]) : "#" + Math.floor(r() * 0xffffff).toString(16).padStart(6, "0"),
    rough: hard && r() < 0.05 ? pick(r, [-0.1, 1.5, NaN]) : r(),
    grain: r() < 0.5,
  };
  if (r() < 0.8) {
    m.L = 600 + Math.floor(r() * 3601); m.W = 300 + Math.floor(r() * 1801);
    if (hard && r() < 0.2) { const k = pick(r, ["swap", "big", "small", "half"]); if (k === "swap") [m.L, m.W] = [m.W, m.L]; if (k === "big") m.L = 4201; if (k === "small") m.W = 299; if (k === "half") m.L = 1200.5; }
  }
  if (r() < 0.3) m.kind = hard && r() < 0.1 ? ("stone" as never) : pick(r, ["wood", "marble", "flat"] as const);
  if (r() < 0.3) {
    const body = "A".repeat(hard && r() < 0.1 ? PHOTO_MAX : 100 + Math.floor(r() * 4000));
    m.photo = hard && r() < 0.2 ? pick(r, ["data:image/svg+xml;base64,PHN2Zz4=", "https://x/y.jpg", "data:image/png;base64,ab<c"]) : `data:image/${pick(r, ["jpeg", "png", "webp"])};base64,${body}`;
  }
  return m;
}
/** The oracle, written plainly from the rules on the page. */
function ok(m: Partial<Material>): boolean {
  const int = (x: unknown): x is number => typeof x === "number" && Number.isInteger(x);
  if (typeof m.id !== "string" || !m.id.startsWith("own-") || m.id.length < 5 || m.id.length > 44) return false;
  if (![...m.id.slice(4)].every((c) => (c >= "a" && c <= "z") || (c >= "0" && c <= "9") || c === "-")) return false;
  const name = (m.name ?? "").trim(); if (name.length < 1 || name.length > 60) return false;
  if (!["board", "front", "top"].includes(m.use as string)) return false;
  if (!int(m.t) || m.t < 3 || m.t > 50) return false;
  if (m.L !== undefined || m.W !== undefined) { if (!int(m.L) || !int(m.W) || m.L < 600 || m.L > 4200 || m.W < 300 || m.W > 2100 || m.W > m.L) return false; }
  if (typeof m.color !== "string" || m.color.length !== 7 || m.color[0] !== "#" || isNaN(parseInt(m.color.slice(1), 16)) || /[^0-9a-f]/i.test(m.color.slice(1))) return false;
  if (typeof m.rough !== "number" || !(m.rough >= 0 && m.rough <= 1)) return false;
  if (m.kind !== undefined && !["wood", "marble", "flat"].includes(m.kind)) return false;
  if (m.photo !== undefined) {
    const pre = ["data:image/jpeg;base64,", "data:image/png;base64,", "data:image/webp;base64,"].find((p) => m.photo!.startsWith(p));
    if (!pre || m.photo.length > PHOTO_MAX || !/^[A-Za-z0-9+/=]+$/.test(m.photo.slice(pre.length))) return false;
  }
  return true;
}
function run(from: number, count: number) {
  let bad = 0, first = ""; const shapes = new Set<string>();
  for (let s = from; s < from + count; s++) {
    const m = gen(rnd(s), s % 2 === 0), got = materialProblems(m);
    if ((got.length === 0) !== ok(m)) { bad++; first ||= `seed ${s}: engine ${JSON.stringify(got)} oracle ${ok(m)} ${JSON.stringify({ ...m, photo: m.photo?.slice(0, 30) })}`; }
    shapes.add(`${got.join(",")}|${m.use}|${m.kind}|${m.name}|${m.t}|${Math.round((m.L ?? 0) / 600)}x${Math.round((m.W ?? 0) / 300)}|${m.photo?.slice(11, 15)}|${m.grain}`);
  }
  return { bad, first, share: (shapes.size / count) * 100 };
}

describe("own materials", () => {
  it("Add material makes a safe id, keeps the words, and never takes a used id", () => {
    const a = ownFrom({ name: "  Ash   veneer ", use: "front", t: 18, L: 2800, W: 2070, kind: "wood", gloss: false, color: "#C8B08A" }, []);
    expect(a).toMatchObject({ id: "own-ash-veneer", name: "Ash veneer", grain: true, rough: 0.6, color: "#c8b08a", L: 2800, W: 2070 });
    expect(materialProblems(a)).toEqual([]);
    expect(ownFrom({ name: "Ash veneer", use: "front", t: 18, L: 2800, W: 2070, kind: "wood", gloss: true, color: "#ffffff" }, [a.id]).id).toBe("own-ash-veneer-2");
    expect(ownFrom({ name: "خشب زان", use: "board", t: 18, L: 2440, W: 1220, kind: "flat", gloss: false, color: "#ffffff" }, []).id).toBe("own-material");
    setOwnMaterials([a, { ...a, id: "oak18" }, { ...a, id: "own-bad", t: 99 }]);
    expect(allMaterials().length).toBe(MATERIALS.length + 1); // the two wrong ones are left out
    expect(isMaterial("own-ash-veneer") && material("own-ash-veneer").name === "Ash veneer").toBe(true);
    expect(sheetOf("own-ash-veneer")).toEqual({ L: 2800, W: 2070 });
    expect(sheetOf("oak18")).toEqual({ L: 2440, W: 1220 });
    setOwnMaterials([]);
  });
  it("2,500 random materials every run agree with the oracle", () => {
    const r = run(1 + (Math.floor(Date.now() / 1000) % 10_000) * 2_500, 2_500);
    expect(r.first).toBe("");
    expect(r.share).toBeGreaterThanOrEqual(60);
  });
  it.skipIf(!(globalThis as unknown as { process?: { env: Record<string, string | undefined> } }).process?.env.STUDIO_FULL)("10,000 + held-out", () => {
    for (const [from, name] of [[1, "full"], [55_000_001, "held-out"]] as const) {
      const r = run(from, 10_000);
      console.log(`materials ${name}: ${10_000 - r.bad}/10000, different ${r.share.toFixed(1)}%`);
      expect(r.first).toBe("");
      expect(r.share).toBeGreaterThanOrEqual(60);
    }
  });
});
