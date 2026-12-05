// M-U1–U5: the Memory screen's lines and the memory asks (src/memText.ts), Ali's examples + a generator.
import { describe, expect, it } from "vitest";
import type { CodeAsk, ToolNote } from "../src/chat";
import type { Fact } from "../src/memory";
import { GROUPS, memoryAdd, memoryDelete, memoryList, memoryRestore, memoryEmptyTrash } from "../src/memory";
import { countLine, grouped, groupName, memAsk, memError, sourceLine } from "../src/memText";
import { canUndo, toolDoneLine } from "../src/toolsText";

const strip = (s: string) => s.replace(/[⁨⁩]/g, "");
const at = (d: string) => Date.parse(d + "T10:00:00");
const f = (id: number, group: string, text: string, source = "chat", c = "2026-12-02", u = c): Fact => ({ id, group, text, source, created_ms: at(c), updated_ms: at(u) });
const NOW = at("2026-12-05");

describe("Ali's examples (the approved M1 list)", () => {
  it("source lines", () => {
    expect(sourceLine("en", f(1, "prices", "Day rate LTM 1100 in Kuwait: 1,200 KWD"), NOW)).toBe("from chat · 2 Dec");
    expect(sourceLine("en", f(2, "clients", "Al-Sayer Group", "ali", "2026-11-28"), NOW)).toBe("you added · 28 Nov");
    expect(sourceLine("en", f(3, "prices", "x", "chat", "2025-11-20"), NOW)).toBe("from chat · 20 Nov 2025");
    expect(sourceLine("en", f(4, "prices", "x", "ali", "2026-11-20", "2026-12-01"), NOW)).toBe("you added · 1 Dec · edited");
  });
  it("groups in the screen's order, prices first", () => {
    const g = grouped([f(1, "preferences", "Tea, not coffee"), f(2, "clients", "Al-Sayer"), f(3, "prices", "LTM 1100: 1,200 KWD"), f(4, "weird", "?")]);
    expect(g.map(([k]) => k)).toEqual(["prices", "clients", "preferences", "other"]);
    expect(groupName("en", "prices")).toBe("Prices");
    expect(groupName("en", "weird")).toBe("Other");
  });
  it("count line", () => {
    expect(countLine("en", 37)).toBe("37 things remembered · stored only on this laptop");
    expect(countLine("en", 1)).toBe("1 thing remembered · stored only on this laptop");
  });
  it("store errors are plain lines; a secret is never kept", () => {
    expect(memError("en", "secret:card")).toBe("Not saved: it looks like a password, a code or a card number, and those are never kept.");
    expect(memError("en", "same")).toBe("The same fact is already saved.");
    expect(memError("en", "Disk(\"denied\")")).toBe("Memory couldn't be read or saved on this laptop.");
  });
  it("M-U2: a price asks first", () => {
    const a: CodeAsk = { id: 1, why: "price", purpose: "LTM 1100 · Kuwait · day rate 1,200 KWD", code: "", files: [], facts: [["prices", "LTM 1100 · Kuwait · day rate 1,200 KWD", ""]] };
    const m = memAsk("en", a);
    expect([m.title, m.lines, m.yes, m.no]).toEqual(["🧠 A price: remember it? (prices are used in quotes, so I ask)", ["LTM 1100 · Kuwait · day rate 1,200 KWD"], "Remember", "No"]);
    const n: ToolNote = { tool: "remember", ok: false, input: "x", output: "price_no" };
    expect(toolDoneLine("en", n)).toBe("🧠 Not remembered: you tapped No.");
  });
  it("M-U4: forget lists the facts and asks", () => {
    const a: CodeAsk = { id: 2, why: "forget", purpose: "Al-Sayer", code: "", files: [], facts: [["clients", "Al-Sayer Group: pays in 30 days", "2"], ["prices", "Al-Sayer day rate 1,200 KWD", "3"]] };
    const m = memAsk("en", a);
    expect(strip(m.title)).toBe("🧠 Forget these 2 facts about Al-Sayer?");
    expect([m.yes, m.no]).toEqual(["Forget them", "Keep"]);
    const done: ToolNote = { tool: "forget", ok: true, input: "Al-Sayer", output: "forgot", forgot: [2, 3] };
    expect(toolDoneLine("en", done)).toBe("🧠 Forgot 2 facts (in the Memory trash).");
    expect(canUndo(done)).toBe(true);
    expect(canUndo({ ...done, output: "kept", forgot: [] })).toBe(false);
    expect(toolDoneLine("en", { ...done, output: "kept", forgot: [] })).toBe("🧠 Kept: you tapped Keep.");
    expect(strip(toolDoneLine("en", { ...done, output: "none", forgot: [] }))).toBe("🧠 Nothing remembered about Al-Sayer.");
  });
  it("preview store: delete → trash → Undo; empty trash", async () => {
    await memoryAdd("people", "Hassan: site manager in Jahra");
    const v = await memoryList("hassan");
    expect(v.facts.map((x) => x.text)).toEqual(["Hassan: site manager in Jahra"]);
    await memoryDelete([v.facts[0].id]);
    expect((await memoryList("hassan")).facts).toEqual([]);
    expect((await memoryList("")).trash.map((x) => x.text)).toContain("Hassan: site manager in Jahra");
    await memoryRestore(v.facts[0].id);
    expect((await memoryList("hassan")).facts.length).toBe(1);
    await memoryDelete([v.facts[0].id]);
    expect(await memoryEmptyTrash()).toBe(1);
    await expect(memoryAdd("other", "my password is 1234")).rejects.toBe("secret:password");
  });
});

function rng(seed: number) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }

describe("generator: the screen shows every fact once, in its group, with the right source", () => {
  it("2,500 random memories", () => {
    const bad: string[] = [];
    const shapes = new Set<string>();
    const words = ["LTM 1100", "Grove GMK", "الساير", "Al-Sayer", "شاي", "Tea", "١٬٢٠٠ دينار", "1,200 KWD", "Hassan", "حسن", "  ", "‏", "🏗️"];
    for (let i = 0; i < 2500; i++) {
      const r = rng(i + 7);
      const n = Math.floor(r() * 12);
      const facts: Fact[] = Array.from({ length: n }, (_, j) => {
        const g = r() < 0.1 ? "zzz" : GROUPS[Math.floor(r() * GROUPS.length)];
        const text = Array.from({ length: 1 + Math.floor(r() * 4) }, () => words[Math.floor(r() * words.length)]).join(" ");
        const c = at("2026-01-01") + Math.floor(r() * 400) * 86400000;
        return { id: j + 1, group: g, text, source: r() < 0.5 ? "ali" : "chat", created_ms: c, updated_ms: r() < 0.3 ? c + 86400000 : c };
      });
      const lang = r() < 0.5 ? "en" : "ar";
      const g = grouped(facts);
      const flat = g.flatMap(([, x]) => x);
      shapes.add(`${Math.min(n, 5)}-${g.length}-${facts.some((x) => x.group === "zzz") ? "z" : ""}-${lang}-${facts.some((x) => x.source === "ali") ? "a" : ""}${facts.some((x) => x.updated_ms > x.created_ms) ? "e" : ""}${facts.some((x) => /[\u0600-\u06ff]/.test(x.text)) ? "ar" : ""}`);
      if (flat.length !== n || new Set(flat.map((x) => x.id)).size !== n) bad.push(`count ${i}`);
      g.forEach(([k, x]) => x.forEach((y) => { if (k !== ((GROUPS as readonly string[]).includes(y.group) ? y.group : "other")) bad.push(`group ${i}`); }));
      g.forEach(([, x]) => x.forEach((y, j) => { if (j && (x[j - 1].updated_ms < y.updated_ms)) bad.push(`order ${i}`); }));
      const order = g.map(([k]) => GROUPS.indexOf(k as (typeof GROUPS)[number]));
      if (order.some((v, j) => j && v < order[j - 1])) bad.push(`group order ${i}`);
      for (const y of facts) {
        const s = sourceLine(lang, y, NOW);
        if (lang === "en" && !s.startsWith(y.source === "ali" ? "you added" : "from chat")) bad.push(`source ${i}`);
        if (lang === "en" && (y.updated_ms > y.created_ms) !== s.endsWith(" · edited")) bad.push(`edited ${i}`);
      }
      const a = memAsk(lang, { id: i, why: r() < 0.5 ? "price" : "forget", purpose: "x", code: "", files: [], facts: facts.map((x) => [x.group, x.text, String(x.id)]) });
      if (a.lines.join("|") !== facts.map((x) => x.text).join("|")) bad.push(`ask keeps words ${i}`);
    }
    console.log(`memory generator: 2,500 cases, ${bad.length} wrong, ${shapes.size} shapes`);
    expect(bad.slice(0, 3)).toEqual([]);
    expect(shapes.size).toBeGreaterThan(150);
  });
});
