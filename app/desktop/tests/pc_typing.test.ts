// PC control typing (PC2/LC4): how the plan's typing and key steps read for Ali.
import { describe, expect, it } from "vitest";
import { stepLine } from "../src/pc";

describe("PC typing steps", () => {
  it("reads like the plan", () => {
    expect(stepLine({ do: "type", path: "", to: "", app: "Notepad", text: "Sokhna lift:\n  2 × 100 t" })).toBe("Type “Sokhna lift: 2 × 100 t” in Notepad");
    expect(stepLine({ do: "type", path: "", to: "", app: "Word", text: "x".repeat(80) })).toBe(`Type “${"x".repeat(59)}…” in Word`);
    expect(stepLine({ do: "key", path: "", to: "", app: "Notepad", key: "ctrl+s" })).toBe("Press Ctrl+S in Notepad");
    expect(stepLine({ do: "key", path: "", to: "", app: "WhatsApp", key: " Enter " })).toBe("Press Enter in WhatsApp (this can send: it asks you first)");
    expect(stepLine({ do: "key", path: "", to: "", app: "Teams", key: "ctrl+enter" })).toBe("Press Ctrl+Enter in Teams (this can send: it asks you first)");
  });
});
