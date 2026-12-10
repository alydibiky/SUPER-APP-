// PQ2 (Ali's OK 2026-12-10): Attune's cards on the phone. The sums are checked by code (a card that doesn't add up
// can't be sent from the phone), the notification never shows an amount, and the preview plays the agreed example
// (4 money items: 3 receipts 1,250 + 2,370 + 480 = 4,100; budget 6,200 + 4,100 = 10,300, left 1,700 of 12,000).
import { describe, expect, it } from "vitest";
import { budgetAddsUp, isMoney, mAttune, mAttuneAnswer, mAttuneTell, resetAttunePreview } from "../src/mobile";
import { plural } from "../src/i18n";

describe("Attune on the phone", () => {
  it("the example adds up; a wrong one is caught", async () => {
    resetAttunePreview();
    const list = await mAttune();
    expect(list.length).toBe(4);
    const b = list.find((a) => a.kind === "budget")!;
    expect(budgetAddsUp(b.body)).toBe(true);
    expect(budgetAddsUp({ ...b.body, left: "1,800" })).toBe(false);
    expect(budgetAddsUp({ ...b.body, spent_now: "10,301" })).toBe(false);
    expect(budgetAddsUp({ ...b.body, total: "x" })).toBe(false);
    expect(budgetAddsUp({ ...b.body, receipts: [] })).toBe(false);
    expect(list.every(isMoney)).toBe(true);
  });
  it("tells once, then nothing until a new card", async () => {
    resetAttunePreview();
    expect(await mAttuneTell()).toBe(4);
    expect(await mAttuneTell()).toBe(0);
    await mAttuneAnswer("r-0002", true);
    expect((await mAttune()).map((a) => a.id)).not.toContain("r-0002");
    expect(await mAttuneTell()).toBe(0);
    await expect(mAttuneAnswer("r-0002", true)).rejects.toBe("no_item");
  });
  it("the notification has no amount", () => {
    for (const n of [1, 2, 4, 11]) {
      const line = plural("en", "moneyItems", n);
      expect(line).toMatch(/money items? waiting$/);
      expect(line.replace(String(n), "")).not.toMatch(/\d/);
    }
    expect(plural("en", "moneyItems", 1)).toBe("1 money item waiting");
  });
});
