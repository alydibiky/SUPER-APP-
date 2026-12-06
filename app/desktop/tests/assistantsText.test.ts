// DS2 / DS2a–c: the Assistants screen's words, the Save card's rows, the "Using:" chip events, and the
// swatches kept the same as the design engine's colours.
import { describe, expect, it } from "vitest";
import DESIGN_PY from "../../sidecar/files/design.py?raw";
import { asstError, cardDraft, cardRows, initials, lookLine, splitWords, themeName, usedLine } from "../src/assistantsText";
import { THEME_COLORS, THEMES } from "../src/assistants";
import { apply, fromSaved, newTurn } from "../src/chatText";
import { actAction, actLine } from "../src/actText";
import { canUndo, toolDoneLine } from "../src/toolsText";
import type { CodeAsk } from "../src/chat";

const ASK: CodeAsk = { id: 7, why: "assistant", purpose: "Crane quotes · Gulf clients", code: "", files: [], facts: [["name", "Crane quotes · Gulf clients", ""], ["theme", "nile", ""], ["answers", "Formal Arabic, KWD with 3 decimals", ""], ["used_when", "quote · عرض سعر · Gulf clients", ""]] };

describe("assistants words", () => {
  it("names the looks as the design engine does", () => {
    expect(themeName("en", "steel")).toBe("Site steel");
    expect(themeName("en", "neon")).toBe("Nile gold");
    expect(lookLine("en", "nile")).toBe("Nile gold + your brand kit");
    expect(lookLine("en", "brand")).toBe("Your brand colours");
    expect([usedLine("en", 0), usedLine("en", 1), usedLine("en", 4)]).toEqual(["Not used yet", "Used in 1 chat", "Used in 4 chats"]);
  });
  it("splits Ali's words at English and Arabic commas, new lines and dots, keeping his spelling", () => {
    expect(splitWords("quote, عرض سعر،  Kuwait\n Al-Sayer · QUOTE ;; ")).toEqual(["quote", "عرض سعر", "Kuwait", "Al-Sayer"]);
    expect(splitWords("  ,  ")).toEqual([]);
  });
  it("words every error code from Rust, and never shows a raw code", () => {
    for (const c of ["name_empty", "name_long", "theme", "answers_long", "words_empty", "words_many", "word_long", "secret:password", "full", "not_found", "color", "font", "logo_type", "logo_big", "disk", "Error: weird"]) {
      const line = asstError("en", c);
      expect(line).not.toMatch(/asst\.err|_/);
    }
    expect(asstError("en", "secret:card")).toContain("password or a key");
  });
  it("the Save card shows what was understood, and Change starts from it", () => {
    expect(cardRows("en", ASK)).toEqual([["Name", "Crane quotes · Gulf clients"], ["Look", "Nile gold + your brand kit"], ["Answers", "Formal Arabic, KWD with 3 decimals"], ["Used when", "quote, عرض سعر, Gulf clients"]]);
    expect(cardDraft(ASK).used_when).toEqual(["quote", "عرض سعر", "Gulf clients"]);
  });
  it("badges from the brand's initials", () => {
    expect(initials("Adrighem and Aldibiki", "x")).toBe("A&A");
    expect(initials("", "Fleet decks")).toBe("FD");
    expect(initials("", "")).toBe("★");
  });
  it("the swatches are the design engine's own colours (design.py THEMES)", () => {
    const py: string = DESIGN_PY;
    for (const th of THEMES.filter((x) => x !== "brand")) {
      const line = py.split("\n").find((l: string) => l.trim().startsWith(`"${th}":`))!;
      const get = (k: string) => "#" + line.match(new RegExp(`"${k}": "([0-9A-F]{6})"`))![1];
      expect(THEME_COLORS[th]).toEqual([get("bg"), get("accent"), get("ink")]);
    }
  });
});

describe("assistants in the chat", () => {
  it("Using chip and the which-one question change the turn, and a saved chat shows the chip again", () => {
    let tn = apply(newTurn("a PowerPoint quote"), { kind: "assistant_ask", id: 3, options: [["a1", "Crane quotes"], ["a2", "Fleet decks"]] });
    expect(tn.asstAsk?.options.length).toBe(2);
    tn = apply(tn, { kind: "using", chip: { id: "a2", name: "Fleet decks", theme: "steel", how: "asked" } });
    expect(tn.asstAsk).toBeUndefined();
    expect(tn.using?.name).toBe("Fleet decks");
    const back = fromSaved({ user: "x", answer: "y", thinking: "", job: "", model: "", why: "", finish: "stop", first_ms: 1, total_ms: 2, load_ms: 0, ask: null, using: { id: "a2", name: "Fleet decks", theme: "steel", how: "asked" } });
    expect(back.using?.id).toBe("a2");
  });
  it("the tool line and What happened both offer Undo for a saved assistant", () => {
    const note = { tool: "save_assistant", ok: true, input: "Crane quotes · Gulf clients", output: "saved", group: "a3" };
    expect(toolDoneLine("en", note)).toContain("Saved the assistant");
    expect(canUndo(note)).toBe(true);
    expect(canUndo({ ...note, output: "not_now" })).toBe(false);
    expect(toolDoneLine("en", { ...note, output: "not_now" })).toContain("Not now");
    const ev = { ms: 1, kind: "memory", what: "assistant_saved", text: "Crane quotes", detail: "you tapped Save", money: false, assistant: "a3" };
    expect(actAction(ev)).toBe("undo");
    expect(actLine("en", ev).main).toContain("Saved the assistant");
  });
});
