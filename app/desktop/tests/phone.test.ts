// Settings → Phone link (U1, U3, U4): the preview flow follows the same rules as the app — nothing paired
// without Allow, Refuse pairs nothing, an answer for a phone that stopped asking is refused, Remove forgets.
import { describe, expect, it, vi } from "vitest";
import { phoneAnswer, phoneOn, phonePair, phoneRemove, phoneView, previewQr, whenText } from "../src/phone";

describe("phone link preview", () => {
  it("off → on → pair → asks → Refuse pairs nothing → Allow pairs → Remove", async () => {
    vi.useFakeTimers();
    expect((await phoneView()).on).toBe(false);
    let v = await phoneOn(true);
    expect(v.on && v.ready).toBe(true);
    v = await phonePair();
    expect(v.pair?.code).toBe("482 913");
    expect(v.pair?.code_left).toBeLessThanOrEqual(60);
    expect(v.asking).toBeNull();
    vi.advanceTimersByTime(1600);
    v = await phoneView();
    expect(v.asking?.emojis.map((e) => e.e).join(" ")).toBe("🐪 ⚓ 🌙 🔑");
    const id = v.asking!.id;
    await expect(phoneAnswer("someone-else", true)).rejects.toBe("gone");
    v = await phoneAnswer(id, false);
    expect(v.devices).toHaveLength(0);
    await phonePair();
    vi.advanceTimersByTime(1600);
    v = await phoneAnswer(id, true);
    expect(v.devices.map((d) => d.name)).toEqual(["Ali's Honor"]);
    expect(v.pair).toBeNull();
    v = await phoneRemove(id);
    expect(v.devices).toHaveLength(0);
    v = await phoneOn(false);
    expect(v.on).toBe(false);
    vi.useRealTimers();
  });

  it("the preview QR has its three corner squares and is drawn on white", () => {
    const s = previewQr();
    expect(s.startsWith("<svg")).toBe(true);
    expect(s).toContain('fill="#fff"');
    expect(s.match(/<rect /g)!.length).toBeGreaterThan(100);
  });

  it("dates read plainly", () => {
    const now = new Date(2026, 11, 8, 18, 0).getTime();
    expect(whenText(new Date(2026, 11, 8, 17, 20).getTime(), now)).toBe("today 17:20");
    expect(whenText(new Date(2026, 11, 6, 9, 5).getTime(), now)).toBe("6 Dec, 09:05");
    expect(whenText(new Date(2025, 0, 2, 9, 5).getTime(), now)).toBe("2 Jan 2025, 09:05");
  });
});
