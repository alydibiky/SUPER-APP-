// "Order anything" (orders.ts): exact cases, then 10,000 HARD orders and questions made from random parts
// (English, Egyptian and formal Arabic, spelling variants, extra spaces, line breaks, direction marks,
// tatweel, Eastern digits, emoji, upper case) checked against a separate calculation; held-out seeds;
// and real questions that start like an order but must go to the Chat.
import { describe, expect, it } from "vitest";
import type { ChatRow } from "../src/chat";
import { understand, type Order } from "../src/orders";

const CHATS: ChatRow[] = [
  ["c1", "Crane 25t load chart"], ["c2", "Taxation case study"], ["c3", "الونش الكبير"], ["c4", "خطة المذاكرة"],
  ["c5", "Turkish practice"], ["c6", "Turkish grammar"], ["c7", "مقارنة الموديلات"], ["c8", "Power Automate flow"],
  ["c9", "تقرير الشركة"], ["c10", "Notes for the 500t Liebherr"], ["c11", "Letter to the port"], ["c12", "رسالة لمشروع الساحل"],
].map(([id, title], i) => ({ id, title, updated_ms: 1000 - i, turns: 3, project: "" }));

/** The test's own spelling rule (written separately from orders.ts on purpose). */
function norm(s: string): string {
  let out = "";
  for (const ch of s.toLowerCase()) {
    const k = ch.codePointAt(0)!;
    if (k >= 0x660 && k <= 0x669) out += String(k - 0x660);
    else if ("أإآ".includes(ch)) out += "ا";
    else if (ch === "ة") out += "ه";
    else if (ch === "ى") out += "ي";
    else if (ch === "ـ" || (k >= 0x200b && k <= 0x200f) || (k >= 0x202a && k <= 0x202e)) out += "";
    else if (/[\p{L}\p{N}]/u.test(ch)) out += ch;
    else out += " ";
  }
  return out.split(/\s+/).filter(Boolean).join(" ");
}
const holding = (words: string[]) => CHATS.filter((c) => { const t = norm(c.title).split(" "); return words.every((w) => t.includes(w)); });

function rng(seed: number) { let s = (seed * 2654435761) >>> 0 || 1; return () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s / 2 ** 32; }; }
type R = () => number;
const pick = <T,>(r: R, xs: readonly T[]): [T, number] => { const i = Math.floor(r() * xs.length); return [xs[i], i]; };

// ── parts ──
const VERBS = ["open", "Open", "go to", "take me to", "show me", "switch to", "bring up", "افتح", "افتحلي", "افتح لي", "روح على", "وديني على", "خدني على", "وريني", "اعرض", "انتقل إلى", "اذهب إلى", "عايز اشوف"] as const;
const PLACES: [string, string[]][] = [
  ["home", ["home", "the home page", "الرئيسية", "الصفحة الرئيسية"]],
  ["chat", ["chat", "the chats", "الشات", "المحادثات"]],
  ["assistants", ["assistants", "my assistants", "المساعدين"]],
  ["engine", ["engine", "the engine", "المحرك"]],
  ["models", ["models", "the models screen", "Models page", "الموديلات", "شاشة الموديلات", "النماذج"]],
  ["skills", ["skills", "my skills", "المهارات"]],
  ["memory", ["memory", "my memory", "الذاكرة"]],
  ["corrections", ["corrections", "التصحيحات"]],
  ["strength", ["strength tests", "اختبارات القوة"]],
  ["activity", ["activity", "what happened", "السجل", "اللي حصل"]],
  ["settings", ["settings", "the settings page", "الإعدادات", "صفحة الإعدادات"]],
  ["adrighem", ["adrighem", "Adrighem project", "مشروع ادريجم"]],
  ["attune", ["attune", "مشروع اتيون"]],
  ["study", ["study", "المذاكرة"]],
  ["life", ["life", "my life", "حياتي"]],
  ["ai", ["ai", "AI project", "مشروع الذكاء الاصطناعي"]],
];
const LEAD = ["", "", "please ", "لو سمحت "] as const;
const TAIL = ["", "", " now", " please", " دلوقتي", " لو سمحت"] as const;
// [id, ways to name it]: each way names that chat alone (checked below by the test's own rule)
const NAMES: [string, string[]][] = [
  ["c1", ["Crane 25t load chart", "crane ٢٥t", "load chart", "about the load chart"]],
  ["c2", ["Taxation case study", "taxation", "TAXATION CASE"]],
  ["c3", ["الونش الكبير", "الونش", "بتاع الونش الكبير"]],
  ["c4", ["خطة المذاكرة", "خطه المذاكره", "خطة"]],
  ["c7", ["مقارنة الموديلات", "مقارنه"]],
  ["c8", ["Power Automate flow", "power automate"]],
  ["c9", ["تقرير الشركة", "تقرير"]],
  ["c10", ["Notes for the 500t Liebherr", "liebherr", "500t"]],
  // titles that hold a joining word ("to", "ل…"): only the whole title is used for them in rename / move
  ["c11", ["Letter to the port"]],
  ["c12", ["رسالة لمشروع الساحل"]],
];
const SHARED = [["turkish", ["c5", "c6"]], ["Turkish", ["c5", "c6"]]] as const;
const MISSING = ["pizza recipe", "وصفة البيتزا", "Opel Grandland", "حساب البنك"];
const CHAT_EN = ["chat", "the chat", "conversation"]; const CHAT_AR = ["الشات", "شات", "المحادثة"];
const NEW_NAMES = ["Crane notes", "Letter to port 2", "رسالة لمشروع ٢", "ملاحظات الونش", "Plan for 2027", "خطة ٢٠٢٧", "Notes to self", "Turkish B1 🙂"];
const PROJECTS: [string, string[]][] = [
  ["adrighem", ["adrighem", "the Adrighem project", "مشروع ادريجم", "ادريجم"]],
  ["attune", ["attune", "اتيون"]],
  ["study", ["study", "the study project", "المذاكرة", "مشروع المذاكرة"]],
  ["life", ["life", "حياتي"]],
  ["ai", ["AI", "مشروع الذكاء الاصطناعي"]],
];
const WAITING = ["what's waiting", "What needs me", "anything waiting?", "ايه اللي مستنيني", "في حاجة مستنياني؟", "ما الذي ينتظرني"];
const RISKY: [string, string][] = [
  ["delete my models", "delete"], ["delete all chats", "delete"], ["امسح كل الشاتات", "delete"], ["احذف الموديلات", "delete"], ["امسح الشات", "delete"],
  ["install a model", "install"], ["download models", "install"], ["نزل موديل", "install"], ["uninstall the models", "install"],
  ["send everything", "send"], ["ابعت كل المحادثات", "send"], ["buy models", "pay"],
];
const QUESTIONS = [
  "how do I open a bank account in Egypt?", "open source models for Arabic?", "show me how a hydraulic pump works",
  "remove duplicates from 3, 3, 5, 7", "send me a summary of the taxation case", "install steps for a slewing ring on a Liebherr LTM 1100",
  "rename variables in this code: x to total", "move the decimal point two places to the left", "go home early, is it ok?",
  "ازاي افتح حساب في البنك", "افتح لي موضوع عن الونش الكبير", "وريني ازاي اعمل فلو في باور اوتوميت",
  "امسح التكرار من القائمة دي: ١، ١، ٢", "نزل ملخص للدرس", "what is the engine oil for the XCMG QY25?",
  "Move chat to the left side of the screen?", "show settings for power apps", "open the models' performance comparison",
  "translate: open the door", "ابعتلي ملخص الشات", "pay attention to the boom angle: how?", "اعرض لي مثال على الضرايب",
];

// ── HARD: changes that never change the meaning ──
const MARKS = ["‏", "‎", "​"];
function hard(r: R, s: string, tail: boolean): [string, string] {
  const used: string[] = [];
  let words = s.split(" ");
  if (r() < 0.35) { words = words.map((w) => (/^[؀-ۿ]{3,}$/.test(w) && r() < 0.4 ? w.slice(0, 2) + "ـ" + w.slice(2) : w)); used.push("tatweel"); }
  if (r() < 0.25) { words = words.map((w) => w.replace(/[a-z]/g, (ch) => (r() < 0.5 ? ch.toUpperCase() : ch))); used.push("case"); }
  let out = words[0] ?? "";
  for (const w of words.slice(1)) {
    const x = r();
    out += x < 0.6 ? " " : x < 0.75 ? "  " : x < 0.85 ? "\n" : x < 0.95 ? ` ${MARKS[Math.floor(r() * 3)]}` : " \t";
    out += w;
  }
  if (out !== words.join(" ")) used.push("gaps");
  if (r() < 0.3) { out = MARKS[Math.floor(r() * 3)] + out; used.push("mark0"); }
  if (r() < 0.3) { out = "  " + out + " \n"; used.push("pad"); }
  if (tail && r() < 0.3) { const [e] = pick(r, ["!", "?", " 🙂", ".", " 👍"]); out += e; used.push("end" + e.trim()); }
  return [out, used.join("+")];
}

interface Case { text: string; want: (o: Order | null) => string | null; shape: string }
const ok = (b: boolean, why: string) => (b ? null : why);

function one(seed: number): Case {
  const r = rng(seed);
  const kind = Math.floor(r() * 10);
  const [lead, li] = pick(r, LEAD); const [tail, ti] = pick(r, TAIL);
  if (kind <= 2) {
    const [v, vi] = pick(r, VERBS); const [[key, names], pi] = pick(r, PLACES); const [name, ni] = pick(r, names);
    const [t, h] = hard(r, `${lead}${v} ${name}${tail}`, true);
    return { text: t, shape: `go:${vi}:${pi}:${ni}:${li}:${ti}:${h}`, want: (o) => ok(o?.kind === "go" && o.target.key === key, `go ${key}`) };
  }
  if (kind === 3) {
    const [v, vi] = pick(r, VERBS); const ar = r() < 0.5; const [cw, ci] = pick(r, ar ? CHAT_AR : CHAT_EN);
    const [[id, ways], wi] = pick(r, NAMES); const [way, xi] = pick(r, ways);
    const [t, h] = hard(r, `${lead}${v} ${cw} ${way}${tail}`, true);
    return { text: t, shape: `open:${vi}:${ar}${ci}:${wi}:${xi}:${li}:${ti}:${h}`, want: (o) => ok(o?.kind === "openChat" && o.id === id, `open ${id}`) };
  }
  if (kind === 4) {
    const ar = r() < 0.5; const [[id, ways], wi] = pick(r, NAMES); const [way, xi] = pick(r, ways.filter((w) => !/^(about|بتاع) /.test(w)));
    const [to, toi] = pick(r, NEW_NAMES);
    const forms = ar ? [`سمي الشات ${way} باسم ${to}`, `غير اسم المحادثة ${way} إلى ${to}`, `سمى شات ${way} ل ${to}`] : [`rename chat ${way} to ${to}`, `Rename the conversation ${way} as ${to}`, `rename ${way} to ${to}`];
    const [f, fi] = pick(r, forms);
    const [t, h] = hard(r, `${lead}${f}`, false);
    return { text: t, shape: `rename:${ar}${fi}:${wi}:${xi}:${toi}:${li}:${h}`, want: (o) => ok(o?.kind === "rename" && o.id === id && norm(o.to) === norm(to), `rename ${id} → ${to}`) };
  }
  if (kind === 5) {
    const ar = r() < 0.5; const [[id, ways], wi] = pick(r, NAMES); const [way, xi] = pick(r, ways.filter((w) => !/^(about|بتاع) /.test(w)));
    const [[pid, pnames], pi] = pick(r, PROJECTS); const [pn, pni] = pick(r, pnames);
    const forms = ar ? [`انقل الشات ${way} ل${pn}`, `حط المحادثة ${way} في ${pn}`, `أنقل ${way} إلى ${pn}`] : [`move chat ${way} to ${pn}`, `Move the conversation ${way} into ${pn}`, `put ${way} under ${pn}`];
    const [f, fi] = pick(r, forms);
    const [t, h] = hard(r, `${lead}${f}`, true);
    return { text: t, shape: `move:${ar}${fi}:${wi}:${xi}:${pi}:${pni}:${li}:${h}`, want: (o) => ok(o?.kind === "move" && o.id === id && o.project === pid, `move ${id} → ${pid}`) };
  }
  if (kind === 6) {
    const ar = r() < 0.5; const [[id, ways], wi] = pick(r, NAMES); const [way, xi] = pick(r, ways);
    const [f, fi] = pick(r, ar ? [`امسح الشات ${way}`, `احذف المحادثة ${way}`] : [`delete chat ${way}`, `remove the conversation ${way}`, `trash chat ${way}`]);
    const [t, h] = hard(r, `${lead}${f}${tail}`, true);
    return { text: t, shape: `trash:${ar}${fi}:${wi}:${xi}:${li}:${ti}:${h}`, want: (o) => ok(o?.kind === "trash" && o.id === id, `trash ${id}`) };
  }
  if (kind === 7) {
    const sub = Math.floor(r() * 3);
    const [v, vi] = pick(r, VERBS); const [cw, ci] = pick(r, [...CHAT_EN, ...CHAT_AR]);
    if (sub === 0) {
      const [[w, ids], si] = pick(r, SHARED);
      const [t, h] = hard(r, `${v} ${cw} ${w}`, true);
      return { text: t, shape: `which:${vi}:${ci}:${si}:${h}`, want: (o) => ok(o?.kind === "which" && [...o.ids].sort().join() === [...ids].sort().join(), `which ${ids}`) };
    }
    if (sub === 1) {
      const [m, mi] = pick(r, MISSING);
      const [t, h] = hard(r, `${v} ${cw} ${m}`, true);
      return { text: t, shape: `none:${vi}:${ci}:${mi}:${h}`, want: (o) => ok(o?.kind === "noChat" && holding(norm(m).split(" ")).length === 0, "noChat") };
    }
    const [w, wi] = pick(r, WAITING);
    const [t, h] = hard(r, w, false);
    return { text: t, shape: `wait:${wi}:${h}`, want: (o) => ok(o?.kind === "waiting", "waiting") };
  }
  if (kind === 8) {
    const [[s, what], i] = pick(r, RISKY);
    const [t, h] = hard(r, `${lead}${s}${tail}`, true);
    return { text: t, shape: `risky:${i}:${li}:${ti}:${h}`, want: (o) => ok(o?.kind === "risky" && o.what === what, `risky ${what}`) };
  }
  const [q, qi] = pick(r, QUESTIONS);
  const [t, h] = hard(r, q, false);
  return { text: t, shape: `question:${qi}:${h}`, want: (o) => ok(o === null, "a question for the Chat") };
}

function run(from: number, n: number) {
  const bad: string[] = []; const shapes = new Set<string>();
  for (let s = from; s < from + n; s++) {
    const c = one(s);
    shapes.add(c.shape);
    const got = understand(c.text, CHATS);
    const why = c.want(got);
    if (why) bad.push(`seed ${s}: ${JSON.stringify(c.text)} → ${JSON.stringify(got)}, want ${why}`);
  }
  return { bad, shapes: shapes.size };
}

describe("orders", () => {
  it("every way of naming a chat names that chat alone (the test's own rule)", () => {
    for (const [id, ways] of NAMES) for (const w of ways) {
      const words = norm(w).split(" ").filter((x) => !["about", "the", "بتاع"].includes(x));
      expect(holding(words).map((c) => c.id), w).toEqual([id]);
    }
  });

  it("exact cases", () => {
    expect(understand("open models", CHATS)).toEqual({ kind: "go", target: { key: "models", place: "all", feature: "models" } });
    expect(understand("افتح الإعدادات", CHATS)).toMatchObject({ kind: "go", target: { key: "settings" } });
    expect(understand("rename chat taxation to Tax 2025", CHATS)).toEqual({ kind: "rename", id: "c2", title: "Taxation case study", to: "Tax 2025" });
    expect(understand("انقل الشات الونش لمشروع ادريجم", CHATS)).toEqual({ kind: "move", id: "c3", title: "الونش الكبير", project: "adrighem" });
    expect(understand("open chat turkish", CHATS)).toMatchObject({ kind: "which", ids: ["c5", "c6"], asked: "turkish", then: { kind: "openChat" } });
    expect(understand("move chat turkish to study", CHATS)).toMatchObject({ kind: "which", then: { kind: "move", project: "study" } });
    expect(understand("delete chat pizza", CHATS)).toEqual({ kind: "noChat", asked: "pizza" });
    expect(understand("install a model", CHATS)).toEqual({ kind: "risky", what: "install" });
    expect(understand("what is 2+2", CHATS)).toBeNull();
    expect(understand("", CHATS)).toBeNull();
  });

  it("10,000 HARD orders and questions", () => {
    const { bad, shapes } = run(1, 10_000);
    console.log(`orders 10k HARD: ${bad.length} wrong, ${shapes} shapes (${(shapes / 100).toFixed(1)} %)`);
    expect(bad.slice(0, 8)).toEqual([]);
    expect(shapes).toBeGreaterThanOrEqual(6000);
  });

  it("held-out seeds", () => {
    expect(run(5_000_001, 10_000).bad.slice(0, 8)).toEqual([]);
  });
});
