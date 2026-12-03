import { describe, expect, it } from "vitest";
import { STRINGS, localDigits, plural, t, times, type Key } from "../src/i18n";

const holes = (s: string) => [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();

describe("every line exists in English and Arabic", () => {
  const en = Object.keys(STRINGS.en).sort();
  const ar = Object.keys(STRINGS.ar).sort();
  it("same keys", () => expect(ar).toEqual(en));
  it("same {placeholders}", () => {
    for (const k of en as Key[]) expect(holes(STRINGS.ar[k]), k).toEqual(holes(STRINGS.en[k]));
  });
  it("no empty lines, and Arabic lines really contain Arabic", () => {
    for (const k of en as Key[]) {
      expect(STRINGS.en[k].trim(), k).not.toBe("");
      if (k !== "ui.lang") expect(/[؀-ۿ]/.test(STRINGS.ar[k]), k).toBe(true);
    }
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
