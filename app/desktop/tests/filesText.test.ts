// F-U1–U4: the file card and money check lines (src/filesText.ts), Ali's examples + a generator.
import { describe, expect, it } from "vitest";
import type { FileDetail, ToolNote } from "../src/chat";
import { STRINGS } from "../src/i18n";
import { fileIcon, fileInfo, fileLine, hasCard, moneyAskLines } from "../src/filesText";

const strip = (s: string) => s.replace(/[\u2068\u2069]/g, "");
const quote: FileDetail = { kind: "xlsx", name: "Quote Al-Sayer.xlsx", path: "C:\\Users\\Ali\\Documents\\Super App\\Quote Al-Sayer.xlsx", size: 5126, formulas: 5, formulas_ok: 5, failed: [], money: [["Total", "9,834.23", "D6"]], rtl: false, template: "", tries: 1 };

describe("Ali's examples", () => {
  it("the quote: 5 formulas, all checked", () => {
    expect(fileInfo("en", quote)).toEqual({ text: "5 formulas · ✓ all checked", warn: false });
    expect(fileIcon("xlsx")).toEqual({ text: "XLSX", color: "#1d6f42" });
    expect(hasCard({ tool: "make_file", ok: true, input: "", output: "saved", file: quote })).toBe(true);
  });
  it("the Arabic letter on the letterhead", () => {
    const f = { ...quote, kind: "docx", name: "عرض سعر.docx", formulas: 0, formulas_ok: 0, rtl: true, template: "Adrighem letter.docx" };
    expect(strip(fileInfo("en", f).text)).toBe("Arabic, right-to-left · template: Adrighem letter.docx");
  });
  it("a formula that couldn't be checked is coral and named", () => {
    const f = { ...quote, formulas: 14, formulas_ok: 13, failed: [["Quote!D9", "=XLOOKUP(1,A1,B1)", "#UNCHECKED XLOOKUP"]] as [string, string, string][], tries: 3 };
    expect(fileInfo("en", f)).toEqual({ text: "13 of 14 formulas checked · ⚠ 1 couldn't be checked · try 3", warn: true });
  });
  it("lines without a card", () => {
    const n = (output: string, file?: FileDetail): ToolNote => ({ tool: "make_file", ok: false, input: "x", output, file });
    expect(fileLine("en", n("refused:arabic_pdf"))).toBe("📄 A PDF can't hold Arabic yet, so the file wasn't made.");
    expect(fileLine("en", n("money_no"))).toBe("📄 Not made: you tapped Edit.");
    expect(fileLine("en", n("formulas_failed", { ...quote, failed: [["D2", "=X()", "#UNCHECKED X"]], tries: 1 }))).toBe("📄 1 formulas couldn't be checked: the AI is fixing them (try 1 of 3)…");
    expect(fileLine("en", n("refused:maker"))).toBe("📄 The file couldn't be made (maker).");
    expect(hasCard(n("money_no", { ...quote, path: "" }))).toBe(false);
  });
  it("money lines keep Ali's labels and code's values", () => {
    const l = moneyAskLines({ id: 1, why: "money", purpose: "Quote Al-Sayer.xlsx", code: "", files: [], money: [["LTM 1100", "6,000", "D2"], ["Total", "9,834.23", "D6"]] });
    expect(l.map(([a, b]) => [strip(a), strip(b)])).toEqual([["LTM 1100", "6,000"], ["Total", "9,834.23"]]);
  });
  it("every files line is in English", () => {
    for (const k of Object.keys(STRINGS.en).filter((k) => k.startsWith("files."))) expect(STRINGS.en[k as keyof typeof STRINGS.en].length).toBeGreaterThan(1);
  });
});

function rng(seed: number) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }

describe("generator: the card never says more than code checked", () => {
  it("2,500 random file records", () => {
    const bad: string[] = [];
    const shapes = new Set<string>();
    for (let i = 0; i < 2500; i++) {
      const r = rng(i + 1);
      const kind = ["xlsx", "docx", "pptx", "pdf"][Math.floor(r() * 4)];
      const n = r() < 0.2 ? 0 : r() < 0.2 ? 1 : Math.floor(r() * 200);
      const nb = n && r() < 0.3 ? 1 + Math.floor(r() * Math.min(n, 9)) : 0;
      const f: FileDetail = { kind, name: "x", path: "p", size: 1, formulas: n, formulas_ok: n - nb, failed: Array.from({ length: nb }, (_, j) => [`D${j}`, "=X()", "#UNCHECKED X"]), money: [], rtl: r() < 0.3, template: r() < 0.2 ? "T.docx" : "", tries: 1 + Math.floor(r() * 3) };
      const info = fileInfo(r() < 0.5 ? "en" : "ar", f);
      const txt = strip(info.text).replace(/[٠-٩]/g, (d) => String("٠١٢٣٤٥٦٧٨٩".indexOf(d))); // Arabic mode writes ١٣٦
      shapes.add(`${kind}${n === 0 ? 0 : n === 1 ? 1 : "n"}${nb ? "b" : ""}${f.rtl ? "r" : ""}${f.template ? "t" : ""}${f.tries}`);
      if (info.warn !== nb > 0) bad.push(`warn ${i}`);
      if (nb && !txt.includes(`${n - nb} of ${n} formulas checked`)) bad.push(`count ${i}: ${txt}`);
      if (nb && txt.includes("all checked")) bad.push(`all checked with failures ${i}`);
      if (!nb && n > 1 && !txt.includes(`${n} formulas · ✓ all checked`)) bad.push(`ok ${i}: ${txt}`);
      if (f.rtl !== txt.includes("right-to-left")) bad.push(`rtl ${i}`);
      if ((f.tries > 1) !== txt.includes(`try ${f.tries}`)) bad.push(`try ${i}`);
    }
    console.log(`files generator: 2,500 records, ${bad.length} wrong, ${shapes.size} shapes`);
    expect(bad.slice(0, 3)).toEqual([]);
    expect(shapes.size).toBeGreaterThan(150);
  });
});
