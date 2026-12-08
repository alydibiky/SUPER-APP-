// Ali's K1 + Q1 (OK S1–S9): the keys Ali presses in Settings → Shortcuts are written the way Rust reads them, the
// example in the ask box adds up, and every refusal has its own words. KS_N random key presses (default 2,500;
// KS_N=10000 for the full run, KS_SEED for a held-out set).
import { describe, expect, it } from "vitest";
import { exampleAsk, keysFromEvent, shortcutError } from "../src/shortcut";

const env = (globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env ?? {};
function rng(seed: number) { let x = seed | 1; return (k: number) => { x ^= x << 13; x ^= x >>> 17; x ^= x << 5; return (x >>> 0) % k; }; }

describe("keys pressed in Settings", () => {
  it("examples", () => {
    const ev = (code: string, m = "") => ({ ctrlKey: m.includes("c"), altKey: m.includes("a"), shiftKey: m.includes("s"), metaKey: m.includes("w"), code });
    expect(keysFromEvent(ev("Space", "ca"))).toBe("Ctrl+Alt+Space");
    expect(keysFromEvent(ev("KeyK", "ca"))).toBe("Ctrl+Alt+K");
    expect(keysFromEvent(ev("Digit3", "cs"))).toBe("Ctrl+Shift+3");
    expect(keysFromEvent(ev("Numpad7", "ca"))).toBe("Ctrl+Alt+7");
    expect(keysFromEvent(ev("F12", "cw"))).toBe("Ctrl+Win+F12");
    // still holding only Ctrl and Alt: not finished
    expect(keysFromEvent(ev("ControlLeft", "c"))).toBeNull();
    expect(keysFromEvent(ev("AltRight", "ca"))).toBeNull();
    expect(keysFromEvent(ev("MetaLeft", "w"))).toBeNull();
    // a key Rust will refuse is still passed on as it is (Rust says why)
    expect(keysFromEvent(ev("Escape", "c"))).toBe("Ctrl+Escape");
  });

  it("random presses: modifiers in one order, the key last, nothing invented", () => {
    const n = Number(env.KS_N ?? 2500), seed = Number(env.KS_SEED ?? 2468);
    const r = rng(seed);
    const codes = ["Space", "F1", "F24", "Escape", "Enter", "Tab", "Backquote", "ControlLeft", "ShiftRight", "AltLeft", "MetaRight"];
    let wrong = 0;
    const shapes = new Set<string>();
    for (let i = 0; i < n; i++) {
      const pick = r(4);
      const code = pick === 0 ? `Key${String.fromCharCode(65 + r(26))}` : pick === 1 ? `Digit${r(10)}` : pick === 2 ? `Numpad${r(10)}` : codes[r(codes.length)];
      const e = { ctrlKey: r(2) === 0, altKey: r(2) === 0, shiftKey: r(3) === 0, metaKey: r(5) === 0, code };
      const got = keysFromEvent(e);
      const modOnly = /^(Control|Alt|Shift|Meta)(Left|Right)$/.test(code);
      const key = code.replace(/^Key|^Digit|^Numpad/, "");
      const want = modOnly ? null : [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Win", key].filter(Boolean).join("+");
      if (got !== want) { wrong++; if (wrong < 5) console.log(code, e, got, want); }
      shapes.add(`${+e.ctrlKey}${+e.altKey}${+e.shiftKey}${+e.metaKey}|${code.replace(/[A-Z0-9]$/, "x").replace(/\d+$/, "n")}`);
    }
    console.log(`keys pressed: ${n} cases, seed ${seed}: ${wrong} wrong, ${shapes.size} shapes`);
    expect(wrong).toBe(0);
  });

  it("every refusal has its own words, with the keys in them", () => {
    const codes = ["no_key", "unknown", "two_keys", "no_modifier", "windows_uses", "apps_use", "taken"];
    const lines = codes.map((c) => shortcutError("en", c, "Alt+Space"));
    expect(new Set(lines).size).toBe(codes.length);
    for (const c of ["windows_uses", "apps_use", "taken"]) expect(shortcutError("en", c, "Alt+Space")).toContain("Alt+Space");
    for (const l of lines) expect(l).not.toMatch(/\{|\}/);
  });

  it("the ask box's example adds up (the page Ali OK'd: 14 t ÷ 17.5 t = 80 %)", () => {
    const { q, a } = exampleAsk();
    expect(q).toContain("12.5");
    expect(a).toContain("14 طن (12.5 + 0.9 + 0.6)");
    expect(12.5 + 0.9 + 0.6).toBeCloseTo(14, 9);
    expect(a).toContain("14 ÷ 17.5 = 80٪");
    expect(Math.round((14 / 17.5) * 100)).toBe(80);
  });
});
