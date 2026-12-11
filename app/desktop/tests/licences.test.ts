// Settings → About → Open-source licences (Ali's A1 + A3, OK U1–U5) and the Models screen's older-copies line (F1,
// OK U6–U9). The search runs on the REAL list the app ships (public/licences.json): LS_N random searches (default
// 2,500; LS_N=10000 for the full run, LS_SEED for a held-out set), HARD ones with extra spaces, invisible direction
// marks, CAPITALS, cut-off words and several words at once.
import raw from "../public/licences.json?raw";
import { beforeEach, describe, expect, it } from "vitest";
import { clean, groups, KINDS, licenceText, marks, type Licences } from "../src/licences";
import { dayText, gbText, oldFree, oldLine, oldView, resetPreview } from "../src/oldCopies";
import { t } from "../src/i18n";

const env = (globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env ?? {};
function rng(seed: number) { let x = seed | 1; return (k: number) => { x ^= x << 13; x ^= x >>> 17; x ^= x << 5; return (x >>> 0) % k; }; }
const doc: Licences = JSON.parse(raw);

describe("the licence list (U2–U4)", () => {
  it("groups add up to every part, in Ali's order, all safe, every text there", () => {
    const g = groups(doc);
    expect(g.map((x) => x.kind)).toEqual([...KINDS]);
    expect(g.reduce((a, x) => a + x.parts.length, 0)).toBe(doc.parts.length);
    expect(g.map((x) => x.total)).toEqual(KINDS.map((k) => doc.parts.filter((p) => p.kind === k).length));
    // the AI engine: llama.cpp, plus the patched fork and its patch for Jais-ASR (Ali's JS3 + option A, 2026-12-09)
    expect(g[0].total).toBe(3);
    expect(doc.parts.every((p) => p.safe)).toBe(true);
    // every part has a real licence text (not only "MIT OR Apache-2.0": found 2026-12-08 in typenum's LICENSE)
    for (const p of doc.parts) {
      expect(p.texts.every((id) => doc.texts[id])).toBe(true);
      expect(Math.max(...p.texts.map((id) => doc.texts[id].text.trim().length)), p.name).toBeGreaterThanOrEqual(300);
      for (const id of p.texts) expect(doc.texts[id].text.trim().length, `${p.name}: ${doc.texts[id].name}`).toBeGreaterThanOrEqual(100);
    }
  });
  it("examples", () => {
    const names = (q: string) => groups(doc, q).flatMap((g) => g.parts.map((p) => p.name));
    expect(names("shortcut")).toEqual(["tauri-plugin-global-shortcut"]);
    expect(names("  SHORT‏cut  ")).toEqual(["tauri-plugin-global-shortcut"]);
    expect(names("llama")).toEqual(["llama.cpp", "llama.cpp (MBZUAI-IFM fork, for Jais-ASR)", "llama.cpp-jais-asr.patch (IFM/Jais-ASR-GGUF)"]);
    expect(names("jais")).toEqual(["llama.cpp (MBZUAI-IFM fork, for Jais-ASR)", "llama.cpp-jais-asr.patch (IFM/Jais-ASR-GGUF)"]);
    expect(names("pdfium AGG")).toEqual(["pypdfium2"]);
    expect(names("no such part")).toEqual([]);
    expect(groups(doc, "sympy").map((g) => g.parts.length)).toEqual([0, 0, 1, 0, 0]); // engine, screens, python, skills, rust
    expect(names("superpowers")).toEqual(["obra/superpowers"]); // the Claude skill collections are listed too (2026-12-11)
    expect(groups(doc, "").map((g) => g.parts.length)[3]).toBe(13);
    expect(licenceText("Apache-2.0 OR MIT")).toBe("Apache-2.0 or MIT");
    expect(marks("Tauri-Plugin", "plug")).toEqual([{ t: "Tauri-", hit: false }, { t: "Plug", hit: true }, { t: "in", hit: false }]);
    expect(clean(" A‏ B ")).toBe("a b");
  });
  it("random searches find the part, and only parts that match", () => {
    const n = Number(env.LS_N ?? 2500), seed = Number(env.LS_SEED ?? 4343);
    const r = rng(seed);
    const marksInv = ["‏", "‎", "​", "⁦", "؜", "­"];
    let wrong = 0;
    const shapes = new Set<string>();
    for (let i = 0; i < n; i++) {
      const p = doc.parts[r(doc.parts.length)];
      const fields = [p.name, p.version, p.licence];
      const take = 1 + r(3);
      const qs: string[] = [];
      const shape: string[] = [p.kind];
      for (let k = 0; k < take; k++) {
        const f = r(3);
        const ws = fields[f].split(/[\s()]+/).filter(Boolean);
        const wi = r(ws.length);
        let w = ws[wi];
        const cut = r(3) === 0 && w.length > 3;
        if (cut) w = w.slice(0, 2 + r(w.length - 2));
        const caseMode = r(3);
        if (caseMode === 1) w = w.toUpperCase(); else if (caseMode === 2) w = w[0].toUpperCase() + w.slice(1);
        const hard = i % 2 === 1 && r(2) === 0;
        const mk = r(marksInv.length);
        if (hard) { const at = r(w.length + 1); w = w.slice(0, at) + marksInv[mk] + w.slice(at); }
        qs.push(w);
        shape.push(`f${f}${cut ? "cut" : ""}c${caseMode}${hard ? "inv" + mk : ""}L${Math.min(3, Math.floor(w.length / 4))}${wi === 0 ? "a" : wi === ws.length - 1 ? "z" : "m"}`);
      }
      const space = i % 2 === 1 ? ["  ", "\t", "  ", "\n"][r(4)] : " ";
      const q = (r(2) ? " " : "") + qs.join(space) + (r(2) ? "  " : "");
      const g = groups(doc, q);
      const found = g.flatMap((x) => x.parts);
      shapes.add(shape.join("|") + JSON.stringify(space) + (found.length === 1 ? "one" : found.length < 10 ? "few" : "many"));
      // an independent answer, written here and not taken from src/licences.ts
      const qw = [...q].filter((ch) => !"\u200f\u200e\u200b\u2066\u061c\u00ad".includes(ch)).join("").toLowerCase().split(/[\s\u00a0]+/).filter(Boolean);
      const want = doc.parts.filter((x) => qw.every((w) => `${x.name} ${x.version} ${x.licence}`.toLowerCase().includes(w)));
      const ok = found.includes(p) && found.length === want.length && want.every((x) => found.includes(x)) && g.every((x) => x.parts.every((y) => y.kind === x.kind));
      if (!ok) { if (wrong < 3) console.log("wrong:", JSON.stringify(q), p.name); wrong++; }
    }
    console.log(`licence search: ${n} cases, seed ${seed}: ${wrong} wrong, ${shapes.size} shapes (${Math.round((100 * shapes.size) / n)} %)`);
    expect(wrong).toBe(0);
    expect(shapes.size / n).toBeGreaterThanOrEqual(0.6);
  });
});

describe("older copies kept aside (U6–U9)", () => {
  beforeEach(() => resetPreview());
  it("the line, the ask, the Recycle Bin", async () => {
    const v = await oldView();
    expect(gbText(v.bytes)).toBe("66.4");
    expect(oldLine("en", v)).toBe("Older copies kept aside: 66.4 GB (1 model)");
    expect(dayText(v.copies[0].set_aside)).toBe("2026-12-07");
    expect(oldLine("en", { copies: [], bytes: 0 })).toBeNull();
    expect(oldLine("en", { copies: [v.copies[0], { ...v.copies[0], folder: "x" }], bytes: 2 * v.bytes })).toBe("Older copies kept aside: 132.8 GB (2 models)");
    await expect(oldFree(v.copies[0].folder, true)).rejects.toBe("first move it to the Recycle Bin");
    expect(await oldFree(v.copies[0].folder, false)).toEqual({ done: "recycled", bytes: v.bytes });
    expect(oldLine("en", await oldView())).toBeNull();
    expect(t("en", "old.moved", { gb: "66.4" })).toBe("✓ 66.4 GB moved to the Recycle Bin. You can restore it from there until you empty it.");
  });
  it("GB text", () => {
    const G = 1024 ** 3;
    expect([0, -1, NaN, 0.04 * G, G, 1.25 * G, 84.5 * G].map(gbText)).toEqual(["0", "0", "0", "0", "1", "1.3", "84.5"]);
  });
});
