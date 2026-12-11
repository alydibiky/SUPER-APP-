// LC6: the AI fills Project / Crane / Tags from file names; code keeps only real files and never a crane that isn't in
// the name. 10,000 random answers (+ held-out) with unknown names, invented cranes, junk tags, broken JSON.
import { describe, expect, it } from "vitest";
import { parseFill } from "../src/fileRows";

class R { constructor(public s: number) {} n() { this.s ^= this.s << 13; this.s ^= this.s >>> 17; this.s ^= this.s << 5; return this.s >>> 0; } u(k: number) { return this.n() % k; } pick<T>(a: T[]) { return a[this.u(a.length)]; } }
const CRANES = ["Terex AC 100", "LTM 1100", "Grove GMK 5250", "Tadano ATF 220"];

function one(seed: number): string {
  const r = new R(seed * 2654435761 % 4294967296 || 1);
  const names = Array.from({ length: 1 + r.u(8) }, (_, i) => r.pick([`Invoice ${i}.pdf`, `${r.pick(CRANES)} manual ${i}.pdf`, `IMG_${i}.jpg`, `Sokhna plan ${i}.dwg`]));
  const files = [...names, "not-here.pdf"].map((n) => ({ name: n, project: r.pick(["Sokhna", "", 5, "x".repeat(90)]), crane: r.pick(["", ...CRANES]), tags: r.pick([["a", "", "b", "c", "d", "e"], "nope", [1, "ok"]]) }));
  let text = JSON.stringify({ files });
  if (r.u(10) === 0) text = "Here you go:\n```json\n" + text + "\n```";
  if (r.u(20) === 0) text = text.slice(0, -5);
  const got = parseFill(text, names);
  for (const [n, p] of Object.entries(got)) {
    if (!names.includes(n)) return `seed ${seed}: unknown ${n}`;
    if (p.crane && !n.toLowerCase().includes(p.crane.split(" ")[0].toLowerCase())) return `seed ${seed}: invented crane ${p.crane} for ${n}`;
    if (p.project.length > 60 || p.tags.length > 4 || p.tags.some((t) => !t || typeof t !== "string")) return `seed ${seed}: limits`;
    if (p.by !== "ai") return `seed ${seed}: by`;
  }
  return "";
}

describe("files like Notion: the AI's fill", () => {
  it("the example", () => {
    const got = parseFill('{"files":[{"name":"Terex AC 100 manual.pdf","project":"","crane":"Terex AC 100","tags":["manual"]},{"name":"IMG_1.jpg","crane":"LTM 1100","tags":[]}]}', ["Terex AC 100 manual.pdf", "IMG_1.jpg"]);
    expect(got["Terex AC 100 manual.pdf"].crane).toBe("Terex AC 100");
    expect(got["IMG_1.jpg"].crane).toBe(""); // not in the name: not kept
  });
  it("10,000 + held-out", () => {
    for (const base of [1, 9_000_001]) { for (let s = base; s < base + 10_000; s++) expect(one(s)).toBe(""); }
  }, 120_000);
});
