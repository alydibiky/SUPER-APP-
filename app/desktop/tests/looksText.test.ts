// DS3/DS3b: the "3 looks" card's words and answers (the looks themselves come from design.py; Rust checks
// every answer against what was on the screen, tested in src-tauri/tests/file_chat.rs).
import { describe, expect, it } from "vitest";
import { canMix, colourPart, lookTitle, mixAnswer, mixChoices, mixedLook, partName, stylePart, useAnswer } from "../src/looksText";
import { apply, newTurn } from "../src/chatText";
import { fileLine } from "../src/filesText";
import type { LookView } from "../src/chat";

const lv = (look: string, label = look): LookView => ({ look, label, colors: ["#0B2A2E", "#F3EFE4", "#E9B949", "#3E8F8A"], fonts: ["Segoe UI Semibold", "Segoe UI"], picture: "" });

describe("looks card", () => {
  it("parts of a look: colours first, style last; brand and the AI's colours have the plain style", () => {
    expect([colourPart("nile+steel"), stylePart("nile+steel")]).toEqual(["nile", "steel"]);
    expect([colourPart("steel"), stylePart("steel")]).toEqual(["steel", "steel"]);
    expect([stylePart("brand"), stylePart("custom"), stylePart("brand+desert")]).toEqual(["plain", "plain", "desert"]);
    expect(partName("en", "custom")).toBe("The AI's colours");
    expect(partName("en", "steel")).toBe("Site steel");
  });
  it("mix choices come only from the looks on the screen, never the AI's one-off colours", () => {
    const m = mixChoices("en", [lv("custom"), lv("brand"), lv("nile+steel")]);
    expect(m.colours.map((x) => x[0])).toEqual(["brand", "nile"]);
    expect(m.styles.map((x) => x[0])).toEqual(["plain", "steel"]);
    expect(canMix([lv("custom"), lv("brand"), lv("nile+steel")])).toBe(true);
    expect(canMix([lv("custom")])).toBe(false);
    expect(canMix([lv("nile")])).toBe(false);
    expect(canMix([lv("nile"), lv("steel")])).toBe(true);
  });
  it("answers are the exact words Rust checks", () => {
    expect(useAnswer("nile+steel")).toBe("use:nile+steel");
    expect(mixAnswer("nile", "steel")).toBe("mix:nile+steel");
    expect(mixedLook("nile", "steel")).toBe("nile+steel");
    expect(mixedLook("nile", "nile")).toBe("nile");
  });
  it("titles: the number, then the engine's own label; the AI's colours get their name", () => {
    expect(lookTitle("en", 0, lv("nile", "Nile gold"))).toBe("1 · Nile gold");
    expect(lookTitle("en", 2, lv("custom", "Custom"))).toBe("3 · The AI's colours");
  });
  it("the chat shows the looks until the deck is made, and says why nothing was made after Stop", () => {
    let tn = newTurn("make the fleet deck");
    const ask = { id: 7, looks: [lv("nile"), lv("steel"), lv("blueprint")], more: true, round: 1 };
    tn = apply(tn, { kind: "looks_ask", ask });
    expect(tn.looksAsk?.id).toBe(7);
    tn = apply(tn, { kind: "tool", phase: "call", note: { tool: "make_file", ok: false, input: "Fleet", output: "" } });
    expect(tn.looksAsk?.id).toBe(7);
    const stopped = { tool: "make_file", ok: false, input: "Fleet", output: "looks_stopped" };
    tn = apply(tn, { kind: "tool", phase: "done", note: stopped });
    expect(tn.looksAsk).toBeUndefined();
    expect(fileLine("en", stopped)).toBe("🎨 No look picked, so the deck wasn't made.");
  });
});
