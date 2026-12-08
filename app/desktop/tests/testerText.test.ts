// T1 tester section words: every refusal has its own plain sentence in both languages, the commit
// stays readable inside Arabic, times are shown in the laptop's own zone, nothing is left blank.
import { describe, expect, it } from "vitest";
import { builtText, commitText, screensNow, testerError } from "../src/testerText";
import { t } from "../src/i18n";

const CODES = ["no_key", "key_refused", "nothing_yet", "offline", "needs_new_installer", "bad_signature", "not_set_up", "busy", "bad_key", "no_safe_store", "not_tester"];
const DAMAGED = ["not_zip", "too_big", "no_manifest", "bad_manifest", "bad_path", "file_missing", "file_changed", "extra_file"];

describe("tester words", () => {
  it("each refusal has its own sentence, in both languages", () => {
    for (const lang of ["en", "ar"] as const) {
      const seen = new Set<string>();
      for (const c of CODES) {
        const s = testerError(lang, c);
        expect(s, c).not.toMatch(/[{}]|undefined|null/);
        expect(seen.has(s), `${lang} ${c} repeats another sentence`).toBe(false);
        seen.add(s);
      }
      for (const c of DAMAGED) expect(testerError(lang, c)).toContain(`(${c})`);
      expect(testerError(lang, "weird_new_code")).toContain("weird_new_code");
      expect(testerError(lang, "")).toContain("?");
      expect(testerError(lang, undefined as unknown as string)).not.toMatch(/undefined/);
    }
  });
  it("the dangerous ones say nothing was used", () => {
    expect(testerError("en", "bad_signature")).toMatch(/Nothing was used/);
    expect(testerError("ar", "bad_signature")).toMatch(/مفيش حاجة اتستخدمت/);
    expect(testerError("en", "file_changed")).toMatch(/Nothing was used/);
  });
  it("commit and screens line", () => {
    expect(commitText("a91f0c2deadbeef")).toBe("⁨a91f0c2⁩");
    expect(screensNow("ar", "a91f0c2")).toContain("⁨a91f0c2⁩");
    expect(screensNow("en", null)).toBe(t("en", "tester.now.installer"));
  });
  it("built time: today → clock time, other days → date, broken → empty", () => {
    const now = new Date("2026-12-05T18:00:00");
    const today = new Date("2026-12-05T14:05:00");
    expect(builtText("en", today.toISOString(), now)).toBe("\u206814:05\u2069");
    expect(builtText("ar", today.toISOString(), now)).toBe("\u2068١٤:٠٥\u2069");
    expect(builtText("en", new Date("2026-12-01T10:00:00").toISOString(), now)).toMatch(/1 Dec/);
    expect(builtText("en", "not a date", now)).toBe("");
  });
  it("the found line keeps all its parts", () => {
    for (const lang of ["en", "ar"] as const) {
      const s = t(lang, "tester.found", { commit: commitText("a91f0c2"), time: "14:05", files: 39 });
      expect(s).toContain("a91f0c2");
      expect(s).toContain("14:05");
      expect(s).toMatch(lang === "ar" ? /٣٩/ : /39/);
      expect(s).not.toMatch(/[{}]/);
    }
  });
});
