import { describe, expect, it } from "vitest";
import { STRINGS, arabicLater, localDigits, plural, t, times, type Key } from "../src/i18n";

/** How many Arabic lines existed when Ali said "the Arabic later" (2026-12-05): none may be lost. */
const ARABIC_KEPT = 607;
const holes = (s: string) => [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();

// Ali, 2026-12-05: English interface first, the Arabic later; the Arabic already made is kept.
describe("English for every line; the Arabic already made is kept and stays right", () => {
  const en = Object.keys(STRINGS.en) as Key[];
  const ar = Object.keys(STRINGS.ar) as Key[];
  it("no Arabic line without its English line", () => { for (const k of ar) expect(k in STRINGS.en, k).toBe(true); });
  it("the Arabic made before this change is all still here", () => expect(ar.length).toBeGreaterThanOrEqual(ARABIC_KEPT));
  it("same {placeholders} where the Arabic exists", () => {
    for (const k of ar) expect(holes(STRINGS.ar[k]!), k).toEqual(holes(STRINGS.en[k]));
  });
  it("no empty lines, and Arabic lines really contain Arabic", () => {
    for (const k of en) expect(STRINGS.en[k].trim(), k).not.toBe("");
    for (const k of ar) if (k !== "ui.lang") expect(/[؀-ۿ]/.test(STRINGS.ar[k]!), k).toBe(true);
  });
  it("a line with no Arabic yet shows its English, and is listed for later", () => {
    for (const k of arabicLater()) expect(t("ar", k)).toBe(t("en", k));
    expect(arabicLater().every((k) => !(k in STRINGS.ar))).toBe(true);
  });
});

describe("numbers inside sentences", () => {
  it("Arabic gets Eastern digits, English keeps 0-9", () => {
    expect(t("ar", "mem.used", { used: "12.5", budget: 96 })).toBe("١٢٫٥ جيجا من ٩٦ جيجا");
    expect(t("en", "mem.used", { used: "12.5", budget: 96 })).toBe("12.5 GB of 96 GB");
  });
  it("words around the number are never changed", () => {
    expect(localDigits("ar", "llama-server")).toBe("llama-server");
  });
  it("an unknown placeholder stays visible instead of vanishing", () => {
    expect(t("en", "mem.used", { used: 1 })).toBe("1 GB of {budget} GB");
  });
});

describe("counting words (Ali found \"Restarted 1 times\")", () => {
  it("English", () => {
    expect([0, 1, 2, 3, 11, 100].map((n) => times("en", n))).toEqual(["0 times", "once", "twice", "3 times", "11 times", "100 times"]);
  });
  it("Arabic", () => {
    expect([0, 1, 2, 3, 10, 11, 99, 100, 103].map((n) => times("ar", n))).toEqual(
      ["ولا مرة", "مرة واحدة", "مرتين", "٣ مرات", "١٠ مرات", "١١ مرة", "٩٩ مرة", "١٠٠ مرة", "١٠٣ مرات"]);
  });
  it("odd numbers never break the sentence", () => {
    for (const n of [-1, NaN, Infinity, 2.7]) expect(times("en", n)).toMatch(/^(0 times|twice)$/);
    expect(t("en", "engine.detail.running", { times: times("en", 1) })).toBe("Runs quietly in the background. Restarted once since the app opened.");
  });
});

describe("project initials (Ali-visible bug: three Arabic projects all showed \"ا\")", () => {
  for (const lang of ["en", "ar"] as const) it(lang, () => {
    const ini = ["adrighem", "attune", "study", "life", "ai"].map((p) => t(lang, `ini.${p}` as Key));
    expect(new Set(ini).size).toBe(ini.length);
    for (const i of ini) expect(i.length).toBeLessThanOrEqual(2);
  });
});

describe("model counts (Ali-visible bug: \"1 models loaded\")", () => {
  it("English and Arabic", () => {
    expect([0, 1, 2, 3].map((n) => plural("en", "models", n))).toEqual(["No models loaded", "1 model loaded", "2 models loaded", "3 models loaded"]);
    expect([0, 1, 2, 3, 11].map((n) => plural("ar", "models", n))).toEqual(["مفيش موديلات متحمّلة", "موديل واحد متحمّل", "موديلين متحمّلين", "٣ موديلات متحمّلة", "١١ موديل متحمّل"]);
  });
});

describe("names keep their own digits (generator found \"Qwen٣٫٨\")", () => {
  it("a name inside a sentence is never changed", () => {
    expect(t("ar", "log.picked", { model: "Qwen3.8-27B" })).toBe("اخترت Qwen3.8-27B.");
    expect(t("ar", "mdl.size", { size: "62.7" })).toBe("٦٢٫٧ جيجا");
    expect(t("ar", "mdl.size", { size: 7 })).toBe("٧ جيجا");
  });
  it("a sentence's full stop stays a full stop", () => {
    expect(localDigits("ar", "خلص.")).toBe("خلص.");
    expect(localDigits("ar", "3.5")).toBe("٣٫٥");
  });
});
