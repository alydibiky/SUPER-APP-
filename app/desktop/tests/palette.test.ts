// The command bar's search (palette.ts): 10,000 HARD searches (a word or the start of one, Arabic with or
// without "ال", spelling variants, extra spaces, direction marks, upper case) must find the item they were made
// from; words found nowhere find nothing; held-out seeds.
import { describe, expect, it } from "vitest";
import type { ChatRow } from "../src/chat";
import { t } from "../src/i18n";
import { filter, items } from "../src/paletteItems";

const CHATS: ChatRow[] = ["Crane 25t load chart", "خطة المذاكرة", "Turkish practice", "تقرير الشركة", "Power Automate flow", "مقارنة الموديلات"]
  .map((title, i) => ({ id: "c" + i, title, updated_ms: 10 - i, turns: 1, project: "" }));
const ALL = items(CHATS, (k) => t("en", k));
// ways Ali may type each (the test's own list)
const WAYS: Record<string, string[]> = {
  "s:models": ["models", "mod", "Models", "الموديلات", "موديلات", "النماذج"], "s:settings": ["settings", "sett", "الإعدادات", "اعدادات"],
  "s:memory": ["memory", "mem", "الذاكرة", "ذاكره"], "s:activity": ["what happened", "activity", "السجل", "اللي حصل"],
  "s:strength": ["strength tests", "strength", "اختبارات القوة"], "s:skills": ["skills", "المهارات"], "s:chat": ["chat", "الشات"],
  "p:adrighem": ["adrighem", "adr", "أدريجم", "ادريجم"], "p:study": ["study", "المذاكرة", "الدراسة"], "p:ai": ["AI", "الذكاء الاصطناعي"],
  "c:c0": ["crane", "load chart", "25t", "Crane 25"], "c:c1": ["خطة", "خطه المذاكره", "خطة مذاكرة", "الخطة"], "c:c2": ["turkish", "tur prac"],
  "c:c3": ["تقرير", "تقرير الشركه"], "c:c4": ["power automate", "flow"], "c:c5": ["مقارنة", "مقارنه الموديلات"],
};
function rng(seed: number) { let s = (seed * 2654435761) >>> 0 || 1; return () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s / 2 ** 32; }; }
// what can stand between two words: a space, more spaces, a line break, or a space with an invisible mark
// (a mark alone would glue the words together, which nobody types: fixed in the generator, said openly)
const GAPS = [" \u200f", "\u200e ", " \u200b", "  ", "\n", " \t"];
const MARKS = ["\u200f", "\u200e", "\u200b"];
function run(from: number, n: number) {
  const bad: string[] = []; const shapes = new Set<string>(); const ids = Object.keys(WAYS);
  for (let s = from; s < from + n; s++) {
    const r = rng(s);
    const none = r() < 0.15;
    const id = ids[Math.floor(r() * ids.length)];
    const ways = WAYS[id]; const wi = Math.floor(r() * ways.length);
    let q = none ? ["zzqx", "بيتزا", "opel grandland", "قطر", "crane pizza", "models zzqx", "خطة بيتزا", "settings قطر"][Math.floor(r() * 8)] : ways[wi];
    const used: string[] = [];
    if (!none && r() < 0.4) { // only the start of the last word, as when Ali is still typing
      const w = q.split(" "); const last = w[w.length - 1]; const n = Math.max(2, Math.min(last.length, 2 + Math.floor(r() * last.length)));
      if (/^\p{L}/u.test(last) && !(last.startsWith("ال") && n === 2)) { w[w.length - 1] = last.slice(0, n); q = w.join(" "); used.push("cut" + n); }
    }
    if (r() < 0.3) { const g = Math.floor(r() * GAPS.length); q = q.split(" ").join(GAPS[g]); used.push("gap" + g); }
    if (r() < 0.3) { const m = Math.floor(r() * 3); q = MARKS[m] + " " + q + " "; used.push("pad" + m); }
    const c = r(); if (c < 0.15) { q = q.toUpperCase(); used.push("upper"); } else if (c < 0.3) { q = [...q].map((ch) => (r() < 0.5 ? ch.toUpperCase() : ch)).join(""); used.push("mixed"); }
    if (r() < 0.25) { const e = Math.floor(r() * 4); q += ["?", "!", " 🙂", "…"][e]; used.push("end" + e); }
    if (r() < 0.25) { q = q.replace(/ة/g, "ه").replace(/ى/g, "ي"); used.push("taa"); }
    if (r() < 0.2) { q = q.replace(/ا/g, "أ"); used.push("alef"); }
    if (r() < 0.2) { q = q.replace(/(\p{L})(\p{L})/u, "$1ـ$2"); used.push("tatweel"); }
    shapes.add(`${none}:${id}:${wi}:${used.join("+")}`);
    const got = filter(q, ALL).map((x) => x.id);
    if (none ? got.length !== 0 : !got.includes(id)) bad.push(`seed ${s}: ${JSON.stringify(q)} → ${got.join(",")}, want ${none ? "nothing" : id}`);
  }
  return { bad, shapes: shapes.size };
}
describe("command bar search", () => {
  it("nothing typed shows everything, screens first", () => {
    expect(filter("", ALL).length).toBe(ALL.length);
    expect(ALL[0].id).toBe("s:home");
    expect(filter("mod", ALL).map((x) => x.id)).toEqual(["s:models", "c:c5"].filter((x) => x === "s:models"));
  });
  it("10,000 HARD searches", () => {
    const { bad, shapes } = run(1, 10_000);
    console.log(`palette 10k HARD: ${bad.length} wrong, ${shapes} shapes`);
    expect(bad.slice(0, 8)).toEqual([]);
    expect(shapes).toBeGreaterThanOrEqual(6000);
  });
  it("held-out seeds", () => { expect(run(7_000_001, 10_000).bad.slice(0, 8)).toEqual([]); });
});
