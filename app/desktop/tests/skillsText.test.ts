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

// ---------- SK-U3 / SK-U5 / SK-U6 (Ali's picks 2026-12-09) ----------
import { checkRows, groupSkills, sizeText, skippedSkills, sourceLine, stepsSummary, usedSkills } from "../src/skillsText";

describe("skills screen (SL3 · SP2 · SA4 · SC3), exact", () => {
  it("SL3: grouped Work · Papers · Learning · Other, by name, empty groups left out, unknown → Other", () => {
    const rows = [
      { name: "turkish-practice", group: "learning" }, { name: "rfq-reply", group: "work" }, { name: "crane-quotation", group: "work" },
      { name: "skill-creator", group: "other" }, { name: "pdf-fill-forms", group: "papers" }, { name: "odd", group: "money" },
    ];
    expect(groupSkills(rows).map((g) => [g.group, g.rows.map((r) => r.name)])).toEqual([
      ["work", ["crane-quotation", "rfq-reply"]], ["papers", ["pdf-fill-forms"]], ["learning", ["turkish-practice"]], ["other", ["odd", "skill-creator"]],
    ]);
    expect(groupSkills([{ name: "a", group: "work" }]).map((g) => g.group)).toEqual(["work"]);
    expect(groupSkills([])).toEqual([]);
  });
  it("SA4: the check card rows (the mock-up's pdf-fill-forms example)", () => {
    const c = { name: "pdf-fill-forms", desc_chars: 87, md_bytes: 3174, total_bytes: 5222, files: ["fill.py"], programs: ["fill.py"], claude_fix: false };
    expect(checkRows("en", c)).toEqual([
      { label: "Name", value: ISO("pdf-fill-forms"), ok: true },
      { label: "Description", value: "87 characters (max 1,024)", ok: true },
      { label: "Size", value: "3.1 KB (max 256 KB) · 5.1 KB with 1 more file(s)", ok: true },
      { label: "Programs inside", value: `${ISO("fill.py")}: the app asks you before it ever runs`, ok: true, ask: true },
      { label: "Works in Claude", value: "Yes, the same file", ok: true },
    ]);
    const plain = checkRows("en", { ...c, files: [], programs: [], md_bytes: 812, total_bytes: 812, claude_fix: true });
    expect(plain[2].value).toBe("812 B (max 256 KB)");
    expect(plain[3]).toEqual({ label: "Programs inside", value: "None", ok: true });
    expect(plain[4].value).toBe("Yes, after the app adds quotes to its header");
    expect(checkRows("en", { ...c, desc_chars: 1025 })[1].ok).toBe(false);
    expect(checkRows("en", { ...c, md_bytes: 256 * 1024 + 1 })[2].ok).toBe(false);
  });
  it("sizes", () => {
    expect(sizeText("en", 0)).toBe("0 B");
    expect(sizeText("en", 1023)).toBe("1023 B");
    expect(sizeText("en", 1024)).toBe("1.0 KB");
    expect(sizeText("en", 256 * 1024)).toBe("256.0 KB");
    expect(sizeText("en", 20 * 1024 * 1024)).toBe("20.0 MB");
  });
  it("SC3: chips are the skills read, each once, in order; skipped ones apart", () => {
    const steps = [{ step: "skipped", name: "rfq-reply", detail: "" }, { step: "read", name: "crane-quotation", detail: "" }, { step: "file", name: "crane-quotation", detail: "Price list.xlsx" },
      { step: "read", name: "load-chart-check", detail: "" }, { step: "read", name: "crane-quotation", detail: "" }, { step: "scripts_wait", name: "x", detail: "" }];
    expect(usedSkills(steps)).toEqual(["crane-quotation", "load-chart-check"]);
    expect(skippedSkills(steps)).toEqual(["rfq-reply"]);
    expect(usedSkills(undefined)).toEqual([]);
    expect(skillStepLine("en", steps[0])).toBe(`↷ Answered without the skill ${ISO("rfq-reply")}`);
    expect(stepsSummary("en", 3, true)).toBe("✓ 3 steps");
    expect(stepsSummary("en", 2, false)).toBe("Working: 2 steps so far");
  });
  it("SP2: where it came from", () => {
    expect(sourceLine("en", "zip")).toBe("From a .zip (e.g. made in Claude)");
    expect(sourceLine("en", "chat")).toBe("Made by the AI from a chat");
    expect(sourceLine("en", "built_in")).toBe("Comes with the app");
    expect(sourceLine("en", "")).toBe("Added before this was kept");
    expect(sourceLine("en", "weird")).toBe("Added before this was kept");
  });
});

// check-card generator: random uploads; every row keeps the exact name/numbers, no placeholder left,
// ok/ask exactly as the limits say (1–1,024 characters, ≤ 256 KB, programs → ask)
function runCheck(seed: number, n: number) {
  const r = rng(seed);
  const pick = <T,>(a: T[]) => a[r() % a.length];
  let bad = 0; const shapes = new Set<string>(); const fails: string[] = [];
  for (let i = 0; i < n; i++) {
    const lang = r() % 2 ? "ar" : "en";
    const name = Array.from({ length: 1 + (r() % 3) }, () => pick(PARTS)).join("-") + (r() % 4 ? "" : String(r() % 1000));
    const desc = r() % 10 === 0 ? 1025 + (r() % 50) : 1 + (r() % 1024);
    const md = r() % 12 === 0 ? 256 * 1024 + 1 + (r() % 5000) : r() % 300_000 % (256 * 1024);
    const files = Array.from({ length: r() % 5 }, (_, k) => pick(["fill", "rates", "ملف", "a b"]) + k + pick([".py", ".md", ".PS1", ".xlsx", ".js"]));
    const programs = files.filter((f) => /\.(py|js|ps1)$/i.test(f));
    const c = { name, desc_chars: desc, md_bytes: md, total_bytes: md + (r() % 100_000), files, programs, claude_fix: r() % 3 === 0 };
    const rows = checkRows(lang, c);
    shapes.add(JSON.stringify([lang, desc > 1024, md > 256 * 1024, files.length, programs.length > 0, c.claude_fix, name]));
    const all = rows.map((x) => x.value).join(" | ");
    const why = rows.length !== 5 ? "rows"
      : /\{\w+\}|undefined|null|NaN/.test(all) ? "placeholder"
      : !rows[0].value.includes(ISO(name)) ? "name changed"
      : rows[1].ok !== (desc <= 1024) ? "description limit"
      : rows[2].ok !== (md <= 256 * 1024) ? "size limit"
      : !!rows[3].ask !== (programs.length > 0) ? "programs not asked"
      : programs.some((p) => !rows[3].value.includes(ISO(p))) ? "program name changed"
      : !rows[1].value.includes(desc.toLocaleString("en-US")) && lang === "en" ? "count wrong" : "";
    if (why) { bad++; if (fails.length < 5) fails.push(`${seed}#${i} ${why}: ${all}`); }
  }
  return { bad, shapes: shapes.size, fails };
}

describe("check card generator", () => {
  it("2,500 every run", () => {
    const g = runCheck(31337, 2500);
    console.log(`skills check card: 2500 cases, ${g.bad} wrong, ${g.shapes} shapes (${Math.round(100 * g.shapes / 2500)} %)`);
    expect(g.fails).toEqual([]);
    expect(g.shapes / 2500).toBeGreaterThan(0.6);
  });
  it("10,000 + held-out", () => {
    for (const seed of [4040, 8080808]) {
      const g = runCheck(seed, 10_000);
      console.log(`skills check card seed ${seed}: 10000 cases, ${g.bad} wrong, ${g.shapes} shapes (${Math.round(g.shapes / 100)} %)`);
      expect(g.fails).toEqual([]);
    }
  });
});

describe("skill library source line", () => {
  it("names the collection a library skill came from; old sources unchanged", () => {
    expect(sourceLine("en", "library:superpowers")).toBe("From the skill library: superpowers (switch on to use)");
    expect(sourceLine("en", "library:")).toBe("From the skill library: ? (switch on to use)");
    expect(sourceLine("en", "zip")).toBe("From a .zip (e.g. made in Claude)");
    expect(sourceLine("en", "weird")).toBe("Added before this was kept");
  });
});
