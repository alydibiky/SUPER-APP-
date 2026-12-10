// Task 26 phone sheet: what is sent to "take", what is dropped, and the counts on the card always add up.
import { describe, expect, it } from "vitest";
import { sharedPlan, type MShared } from "../src/mobile";

function rng(seed: number) { let s = (seed * 2654435761) >>> 0 || 1; return () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s / 2 ** 32; }; }
const KINDS = ["photo", "pdf", "file"], PROBLEMS = [null, null, null, "too_big", "unreadable"];

function check(seed: number): string[] {
  const r = rng(seed), bad: string[] = [];
  const items: MShared[] = Array.from({ length: Math.floor(r() * 65) }, (_, k) => ({
    id: `${1700000000000 + seed}-${k}`, name: r() < 0.1 ? "" : `IMG-${k}.jpg`, kind: KINDS[Math.floor(r() * 3)],
    bytes: Math.floor(r() * 23e6), problem: PROBLEMS[Math.floor(r() * PROBLEMS.length)] }));
  const skipped = r() < 0.1 ? Math.floor(r() * 40) - 3 : 0;
  const p = sharedPlan({ skipped, items });
  const good = items.filter((x) => !x.problem);
  if (p.take.some((id) => items.find((x) => x.id === id)?.problem)) bad.push("a broken item sent to take (refuses the batch)");
  if (p.take.length !== good.length) bad.push("a good item not added");
  if (p.bad.length + p.take.length !== items.length) bad.push("counts don't add up");
  if (p.photos + p.files !== p.take.length) bad.push("photos + files != added");
  if (p.photos !== good.filter((x) => x.kind === "photo").length) bad.push("photo count wrong");
  if (p.needsSite !== p.photos > 0) bad.push("site asked wrongly");
  if (p.all.length !== items.length) bad.push("Don't add misses some");
  if (p.more !== Math.max(0, skipped)) bad.push("more-than-60 line wrong");
  return bad;
}

describe("Share › Super App sheet plan", () => {
  it("2,500 + 10,000 + held-out 10,000 inboxes: 0 wrong", () => {
    for (const [a, n] of [[1, 2500], [9001, 10000], [4242001, 10000]]) {
      let wrong = 0; const ex: unknown[] = [];
      for (let s = a; s < a + n; s++) { const b = check(s); if (b.length) { wrong++; if (ex.length < 3) ex.push([s, b]); } }
      expect(wrong, JSON.stringify(ex)).toBe(0);
    }
  });
  it("only PDFs: no site question", () => {
    const p = sharedPlan({ skipped: 0, items: [{ id: "1-0", name: "Quote.pdf", kind: "pdf", bytes: 10, problem: null }] });
    expect(p).toMatchObject({ take: ["1-0"], needsSite: false, photos: 0, files: 1 });
  });
});
