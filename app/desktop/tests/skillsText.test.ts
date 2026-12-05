// Skills lines (K-U1–U5): every step and every refusal code in both languages, names and paths kept
// exactly (inside ⁨…⁩ so Arabic text can't flip them), never a leftover {placeholder}. Then a generator:
// random skill names/paths/codes, 10,000 + held-out seeds, plus a 2,500 sample every run.
import { describe, expect, it } from "vitest";
import { apply, fromSaved, newTurn } from "../src/chatText";
import { existsName, skillError, skillMeta, skillStepLine, withoutSkillBlock } from "../src/skillsText";
import type { SavedTurn } from "../src/chat";

const ISO = (x: string) => `⁨${x}⁩`;

describe("skills lines, exact", () => {
  it("steps", () => {
    expect(skillStepLine("en", { step: "read", name: "crane-quotation", detail: "" })).toBe(`📖 Reading skill: ${ISO("crane-quotation")}`);
    expect(skillStepLine("ar", { step: "read", name: "crane-quotation", detail: "" })).toBe(`📖 بقرا مهارة: ${ISO("crane-quotation")}`);
    expect(skillStepLine("en", { step: "file", name: "crane-quotation", detail: "reference/rates.md" })).toBe(`📄 Reading ${ISO("reference/rates.md")} from ${ISO("crane-quotation")}`);
    expect(skillStepLine("ar", { step: "scripts_wait", name: "fleet-costs", detail: "" })).toBe(`⏳ ${ISO("fleet-costs")} فيها سكريبتات؛ مستنية صندوق الكود المقفول (ماتشغّلتش).`);
  });
  it("refusals and the replace question", () => {
    expect(skillError("en", "bad:bad_name")).toBe("This skill file can't be used: the name may hold only small English letters, digits and hyphens (up to 64).");
    expect(skillError("en", "exists:crane-quotation")).toBe(`A skill named ${ISO("crane-quotation")} already exists. Replace it? The old one moves to the skills trash.`);
    expect(skillError("ar", "built_in:skill-creator")).toContain(ISO("skill-creator"));
    expect(skillError("en", "unsafe_path")).toBe("Refused: a file in the .zip points outside the skill's folder.");
    expect(skillError("en", "something new")).toBe("Couldn't save on this laptop. Nothing was changed.");
    expect(existsName("exists:a-b")).toBe("a-b");
    expect(existsName("bad:no_name")).toBeNull();
  });
  it("the answer hides only the last ```skill block, every other word kept", () => {
    const a = "I wrote it.\n\n```skill\n---\nname: a-b\ndescription: d\n---\n1. x\n```\n\nPress Save.";
    expect(withoutSkillBlock(a)).toBe("I wrote it.\n\nPress Save.");
    expect(withoutSkillBlock(a.replace(/\n/g, "\r\n"))).toBe("I wrote it.\r\n\r\nPress Save.");
    expect(withoutSkillBlock("```python\nprint(1)\n```")).toBe("```python\nprint(1)\n```");
    expect(withoutSkillBlock("no block")).toBe("no block");
    const two = "```skill\nfirst\n```\nmid\n```skill\nsecond\n```";
    expect(withoutSkillBlock(two)).toBe("```skill\nfirst\n```\nmid");
  });
  it("meta line", () => {
    expect(skillMeta("ar", ["a.md", "b.md"], true)).toEqual(["ملفات زيادة: ٢", "فيها سكريبتات: بتشتغل بس في صندوق الكود المقفول، ولسه متبناش."]);
    expect(skillMeta("en", [], false)).toEqual([]);
  });
  it("turn keeps steps and the made skill, and a saved chat brings them back", () => {
    let tn = apply(newTurn("اعمل مهارة جديدة"), { kind: "skill", step: "read", name: "skill-creator", detail: "" });
    tn = apply(tn, { kind: "skill_made", name: "crane-daily-check", description: "Daily check", text: "---\nname: crane-daily-check\n---\n" });
    expect(tn.skills).toEqual([{ step: "read", name: "skill-creator", detail: "" }]);
    expect(tn.made?.name).toBe("crane-daily-check");
    const saved: SavedTurn = { user: "x", answer: "y", thinking: "", job: "", model: "", why: "", finish: "stop", first_ms: 1, total_ms: 2, load_ms: 0, ask: null,
      skills: [{ step: "file", name: "a", detail: "r.md" }], skill_made: ["n", "d", "t"] };
    const back = fromSaved(saved);
    expect(back.skills).toEqual([{ step: "file", name: "a", detail: "r.md" }]);
    expect(back.made).toEqual({ name: "n", description: "d", text: "t" });
    expect(fromSaved({ ...saved, skills: undefined, skill_made: undefined }).skills).toBeUndefined();
  });
});

function rng(s: number) { let x = s * 2654435761 >>> 0 || 1; return () => { x ^= x << 13; x >>>= 0; x ^= x >>> 17; x ^= x << 5; x >>>= 0; return x; }; }
const PARTS = ["crane", "quote", "invoice", "check", "fleet", "ar", "v2", "safety", "rope"];
const CODES = ["no_header", "no_name", "bad_name", "no_description", "description_long", "too_big", "repeated"];
const PLAIN = ["not_zip", "no_skill_file", "two_skills", "too_big", "too_many_files", "unsafe_path", "not_found", "disk"];

function run(seed: number, n: number) {
  const r = rng(seed);
  const pick = <T,>(a: T[]) => a[r() % a.length];
  let bad = 0; const shapes = new Set<string>(); const fails: string[] = [];
  for (let i = 0; i < n; i++) {
    const lang = r() % 2 ? "ar" : "en";
    const name = Array.from({ length: 1 + (r() % 3) }, () => pick(PARTS)).join("-") + (r() % 3 ? "" : String(r() % 100));
    const path = pick(["reference/", "assets/", "", "a b/"]) + pick(["rates", "template", "ملف"]) + pick([".md", ".txt", ".csv"]);
    const kind = r() % 6;
    let line: string; let want: string[];
    if (kind === 0) { line = skillStepLine(lang, { step: "read", name, detail: "" }); want = [ISO(name)]; }
    else if (kind === 1) { line = skillStepLine(lang, { step: "file", name, detail: path }); want = [ISO(name), ISO(path)]; }
    else if (kind === 2) { line = skillStepLine(lang, { step: "scripts_wait", name, detail: "" }); want = [ISO(name)]; }
    else if (kind === 3) { line = skillError(lang, "exists:" + name); want = [ISO(name)]; }
    else if (kind === 4) { line = skillError(lang, "bad:" + pick(CODES)); want = []; }
    else { line = skillError(lang, pick(PLAIN)); want = []; }
    shapes.add(`${lang}${kind}`);
    const why = /\{\w+\}|undefined|null|NaN/.test(line) ? "placeholder" : want.find((w) => !line.includes(w)) ? "name changed" : lang === "ar" && !/[؀-ۿ]/.test(line) ? "not Arabic" : "";
    if (why) { bad++; if (fails.length < 5) fails.push(`${seed}#${i} ${why}: ${line}`); }
  }
  return { bad, shapes: shapes.size, fails };
}

describe("skills lines, generator", () => {
  it("2,500 sample every run", () => { const x = run(41, 2500); expect(x.fails).toEqual([]); expect(x.shapes).toBe(12); });
  it("10,000 + held-out", () => { for (const s of [7, 90031]) expect(run(s, 10000).fails).toEqual([]); });
});
