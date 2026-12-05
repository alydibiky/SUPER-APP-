// R4 screens (U1–U11, Ali's OK 2026-12-05): every new line under a web answer, decided by code.
// Exact cases first, then a generator: 10,000 cases + a held-out set (new seeds) + a 2,500 sample on every run.
import { describe, expect, it } from "vitest";
import type { CheckedCite, CheckedNum, Source } from "../src/chat";
import { apply, checkedLines, citeWarnings, copyLines, copyTag, dayText, fromSaved, isReport, levelTag, marksKey, minSec, newTurn, planLines, PLAN_MAX, quote, reportStats, sourceLine, whyLines, type Turn } from "../src/chatText";
import { localDigits, plural, type Lang } from "../src/i18n";

const ISO = (x: string) => `⁨${x}⁩`;

describe("R4 lines, exact", () => {
  it("U3: ✓✓ only from two different sites, ✓ for one, nothing for old chats", () => {
    const nums: CheckedNum[] = [{ shown: "410,000", sources: [1, 2, 3], sites: 2 }, { shown: "60", sources: [4], sites: 1 }, { shown: "48.50", sources: [1] }, { shown: "8", sources: [] }];
    expect(checkedLines("en", nums).ok).toBe(`Found in the sources: ${ISO("410,000")} [1][2][3] ✓✓, ${ISO("60")} [4] ✓, ${ISO("48.50")} [1]`);
    expect(checkedLines("ar", nums).ok).toBe(`موجودة في المصادر: ${ISO("410,000")} [١][٢][٣] ✓✓، ${ISO("60")} [٤] ✓، ${ISO("48.50")} [١]`);
    expect(marksKey("en", nums)).toContain("✓✓ = two different sites");
    expect(marksKey("en", [{ shown: "1", sources: [1] }])).toBe("");
  });
  it("U4: the page's own date, or 'date unknown'; never a guessed one; 'old'", () => {
    const s: Source = { title: "x", url: "https://www.liebherr.com/a.pdf", opened: true, kind: "maker", date: "2024-03-05", level: "high", why: ["kind:maker", "date:2024-03-05"] };
    expect(sourceLine("en", s, "2026-12-05 10:42")).toBe(`liebherr.com · opened 10:42 · maker's own site · dated ${ISO("5 Mar 2024")}`);
    expect(sourceLine("ar", s, "2026-12-05 10:42")).toBe(`liebherr.com · اتفتح ١٠:٤٢ · موقع الشركة المصنعة · بتاريخ ${ISO("٥ مارس ٢٠٢٤")}`);
    expect(sourceLine("en", { ...s, date: undefined }, undefined)).toBe("liebherr.com · opened · maker's own site · date unknown");
    expect(sourceLine("en", { ...s, date: "2024-13-05" }, undefined)).toBe("liebherr.com · opened · maker's own site · date unknown");
    expect(sourceLine("en", { ...s, kind: "forum", date: "2019-06-01", old: true }, undefined)).toBe(`liebherr.com · opened · forum or social media · dated ${ISO("1 Jun 2019")} · old`);
    expect(sourceLine("en", { title: "x", url: "https://nbe.com.eg", opened: false }, undefined)).toBe("nbe.com.eg · summary only");
    expect(dayText("en", "2024-02-30x")).toBe("");
  });
  it("U5: reliability and Why?", () => {
    const s: Source = { title: "x", url: "https://forum.example", opened: true, kind: "forum", date: "2019-06-01", level: "low", old: true, why: ["kind:forum", "date:2019-06-01", "old", "agree:2", "weird:1"] };
    expect(levelTag("en", s)).toBe("Reliability: low");
    expect(whyLines("en", s)).toEqual(["Kind: forum or social media", `Dated ${ISO("1 Jun 2019")}`, "Old for this question (over 6 months): one level lower", "2 other sites agree", "Result: Reliability: low"]);
    expect(whyLines("ar", { ...s, why: ["date:unknown", "agree:3"] })).toEqual(["الصفحة مفيهاش تاريخ", "٣ مواقع تانية متفقة", "النتيجة: الثقة: قليلة"]);
    expect(levelTag("en", { title: "", url: "", opened: true })).toBe("");
  });
  it("U7, U10, U11: one warning per sentence code couldn't back up", () => {
    const c: CheckedCite[] = [
      { sentence: "The 4.2 has a 52 m boom [5].", cited: [5], state: "other_thing", detail: "52|LTM1100-5.2" },
      { sentence: "It lifts 100 t [4].", cited: [4], state: "qualifier_dropped", detail: "100|up_to" },
      { sentence: "Resale drops 8 % a year [5].", cited: [5], state: "number_missing", detail: "8" },
      { sentence: "Fine [1].", cited: [1], state: "ok" },
      { sentence: "Not checked.", cited: [], state: "unchecked" },
      { sentence: "Made up [9].", cited: [9], state: "unknown_source" },
      { sentence: "Says other words [2].", cited: [2], state: "words_missing" },
    ];
    expect(citeWarnings("en", c)).toEqual([
      `“${ISO("The 4.2 has a 52 m boom [5].")}”: in [5], ${ISO("52")} is written next to ${ISO("LTM1100-5.2")}, not the model you asked about. Not used as a fact.`,
      `“${ISO("It lifts 100 t [4].")}”: [4] says “up to ${ISO("100")}”; the answer dropped that word.`,
      `“${ISO("Resale drops 8 % a year [5].")}”: ${ISO("8")} isn't in [5]. Not used as a fact.`,
      `“${ISO("Made up [9].")}”: [9] isn't in the sources list. Not used as a fact.`,
      `“${ISO("Says other words [2].")}”: [2] doesn't say this. Not used as a fact.`,
    ]);
    expect(citeWarnings("ar", [c[1]])[0]).toBe(`«${ISO("It lifts 100 t [4].")}»: [٤] بيقول «لحد ${ISO("100")}»؛ الرد شال الكلمة دي.`);
    expect(citeWarnings("en", [{ sentence: "x", cited: [1], state: "qualifier_dropped", detail: "100|maybe" }]), "an unknown word kind is not shown wrongly").toEqual([]);
  });
  it("U9: copies count once", () => {
    expect(copyLines("en", [[3, 2], [9, 1], [2, 2]], 5)).toEqual(["[3] is a copy of [2], so it counts once."]);
    expect(copyLines("ar", [[3, 2]], 3)).toEqual(["[٣] منقولة من [٢]، فبتتحسب مرة واحدة."]);
    expect(copyTag("en", [[3, 2]], 3)).toBe("copy of [2]");
    expect(copyTag("en", [[3, 2]], 2)).toBe("");
  });
  it("U1: report stats and when a turn is a report", () => {
    let tn: Turn = newTurn("سعر ونش LTM 1100-4.2", "deep");
    tn = apply(tn, { kind: "searching", query: "q", reason: "chosen", depth: "deep", picked: true, rounds: 5 });
    for (const st of ["search", "round", "read", "round"]) tn = apply(tn, { kind: "web_step", step: st, detail: "x" });
    tn = apply(tn, { kind: "sources", query: "q", at: "", sources: [1, 2, 3, 4, 5].map((k) => ({ title: "t", url: `https://s${k}.example`, opened: k !== 5 })) });
    tn = apply(tn, { kind: "token", text: "A [1][2]. B [4] [4]. C [7]." });
    expect(isReport(tn)).toBe(true);
    tn = apply(tn, { kind: "done", model: "m", finish: "stop", first_ms: 100, total_ms: 160_400, load_ms: 0 });
    expect(reportStats("en", tn)).toBe("4 pages read · 3 used · 3 rounds · 2 min 40 s");
    expect(reportStats("ar", tn)).toBe("٤ صفحات اتقرت · ٣ اتستخدموا · ٣ جولات · ٢ د ٤٠ ث");
    expect(minSec("en", 40_400)).toBe("40 s");
    // found by the screenshot check: "1 rounds" / "١ جولات" — proper singular, dual and plural forms
    const one: Turn = { ...tn, answer: "A [1]", web: { ...tn.web!, steps: [], sources: tn.web!.sources!.slice(0, 2) }, done: { ...tn.done!, total_ms: 2_000 } };
    expect(reportStats("en", one)).toBe("2 pages read · 1 used · 1 round · 2 s");
    expect(reportStats("ar", one)).toBe("صفحتين اتقروا · واحدة اتستخدمت · جولة واحدة · ٢ ث");
    expect(plural("ar", "pages", 11)).toBe("١١ صفحة اتقرت");
    expect(isReport({ ...tn, web: { ...tn.web!, depth: "balanced" } })).toBe(false);
    expect(isReport({ ...tn, web: { ...tn.web!, failed: "offline" } })).toBe(false);
  });
  it("U2: Start sends the ticked lines only, tidied, no repeats, at most 6", () => {
    expect(planLines([{ text: "  a   b ", on: true }, { text: "c", on: false }, { text: "a b", on: true }, { text: " ", on: true }, { text: "d\nе", on: true }])).toEqual(["a b", "d е"]);
    expect(planLines(Array.from({ length: 9 }, (_, k) => ({ text: `q${k}`, on: true })))).toHaveLength(PLAN_MAX);
  });
  it("a reopened chat keeps cites, copies and depth (the report stays a report)", () => {
    const t = fromSaved({ user: "u", answer: "A [1]", thinking: "", job: "", model: "m", why: "best", finish: "stop", first_ms: 1, total_ms: 2, load_ms: 0, ask: null,
      web: { query: "q", at: "", sources: [{ title: "t", url: "https://a.example", opened: true }], failed: null, depth: "deep", cites: [{ sentence: "s", cited: [1], state: "ok" }], copies: [[2, 1]] } });
    expect([t.web?.depth, t.web?.cites?.length, t.web?.copies]).toEqual(["deep", 1, [[2, 1]]]);
    expect(isReport(t)).toBe(true);
    const old = fromSaved({ user: "u", answer: "a", thinking: "", job: "", model: "m", why: "", finish: "stop", first_ms: 1, total_ms: 2, load_ms: 0, ask: null, web: { query: "q", at: "", sources: [], failed: null } });
    expect([old.web?.cites, old.web?.copies, isReport(old)]).toEqual([[], [], false]);
  });
  it("a long sentence is cut at a word, with …", () => {
    const long = "word ".repeat(60).trim();
    expect(quote(long).endsWith("…")).toBe(true);
    expect([...quote(long)].length).toBeLessThanOrEqual(141);
    expect(quote("a\n  b")).toBe("a b");
  });
});

// ---------------- generator ----------------
function rng(seed: number) {
  let a = seed >>> 0;
  const next = () => { a = (a + 0x6d2b79f5) >>> 0; let x = a; x = Math.imul(x ^ (x >>> 15), x | 1); x ^= x + Math.imul(x ^ (x >>> 7), x | 61); return ((x ^ (x >>> 14)) >>> 0) / 4294967296; };
  return { next, int: (lo: number, hi: number) => lo + Math.floor(next() * (hi - lo + 1)), pick: <T,>(xs: readonly T[]) => xs[Math.floor(next() * xs.length)], chance: (p: number) => next() * 100 < p };
}
const KINDS = ["official", "maker", "market", "news", "reference", "forum", "unknown"] as const;
const KIND_EN: Record<string, string> = { official: "official site", maker: "maker's own site", market: "marketplace or dealer", news: "news site", reference: "encyclopedia", forum: "forum or social media", unknown: "other site" };
const KIND_AR: Record<string, string> = { official: "موقع رسمي", maker: "موقع الشركة المصنعة", market: "سوق أو تاجر", news: "موقع أخبار", reference: "موسوعة", forum: "منتدى أو سوشيال ميديا", unknown: "موقع تاني" };
const MON_EN = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const MON_AR = ["يناير", "فبراير", "مارس", "أبريل", "مايو", "يونيو", "يوليو", "أغسطس", "سبتمبر", "أكتوبر", "نوفمبر", "ديسمبر"];
const HOSTS = ["mascus.com", "liebherr.com", "nbe.com.eg", "truck1.eu", "cranenews.net", "ar.wikipedia.org", "reddit.com", "masrawy.com", "youm7.com", "machineryline.info"];
const SENT_EN = ["The {m} lifts {n} t [{k}].", "A used {m} costs €{n} [{k}].", "Its boom is {n} m [{k}].", "Prices start near {n} [{k}][{j}].", "It weighs about {n} t [{k}]."];
const SENT_AR = ["الـ {m} بيرفع {n} طن [{k}].", "الـ {m} المستعمل بـ {n} يورو [{k}].", "ذراعه {n} م [{k}].", "الأسعار بتبدأ من {n} [{k}][{j}].", "وزنه حوالي {n} طن [{k}]."];
const MODELS = ["LTM1100-4.2", "LTM1100-5.2", "GMK5250L", "QY50K", "AC100-4L", "ATF100G-4"];

function oneCase(seed: number, hard: boolean): { err: string | null; shape: string } {
  const r = rng(seed);
  const lang: Lang = r.chance(50) ? "ar" : "en";
  const bad = (m: string) => ({ err: `seed ${seed} (${lang}): ${m}`, shape: "" });
  const shape: string[] = [lang];
  // --- sources (U4, U5, U9) ---
  const n = r.int(1, 8);
  const srcs: Source[] = [];
  const want: { day: string; known: number; agree: number }[] = [];
  for (let k = 0; k < n; k++) {
    const kind = r.pick(KINDS);
    const opened = r.chance(80);
    const y = r.int(2009, 2026), mo = r.int(1, 12), d = r.int(1, 28);
    const dateShape = r.int(0, 3); // 0 none, 1 good, 2 broken, 3 good
    const date = dateShape === 0 ? undefined : dateShape === 2 ? r.pick([`${y}-13-01`, `${y}/${mo}/${d}`, "unknown", "", `${y}-${String(mo).padStart(2, "0")}-00`]) : `${y}-${String(mo).padStart(2, "0")}-${String(d).padStart(2, "0")}`;
    const level = r.pick(["high", "medium", "low", "", "weird"]);
    const agree = r.chance(30) ? r.int(1, 5) : 0;
    const why: string[] = [`kind:${kind}`, date && dateShape !== 2 ? `date:${date}` : "date:unknown"];
    if (r.chance(25)) why.push("old");
    if (agree) why.push(`agree:${agree}`);
    if (r.chance(10)) why.push("future:thing");
    const host = r.pick(HOSTS);
    srcs.push({ title: hard && r.chance(30) ? `  ${host}\n😀 ` : host, url: `https://${r.chance(50) ? "www." : ""}${host}/p${k}`, opened, kind, date, level, old: why.includes("old"), why });
    const good = dateShape === 1 || dateShape === 3;
    want.push({ day: good ? (lang === "en" ? `${d} ${MON_EN[mo - 1]} ${y}` : localDigits("ar", `${d} ${MON_AR[mo - 1]} ${y}`)) : "", known: why.filter((w) => /^(kind|date|old|agree)/.test(w)).length, agree });
    shape.push(`${kind[0]}${dateShape}${level[0] ?? "-"}${opened ? "o" : "s"}`);
  }
  for (let k = 0; k < n; k++) {
    const line = sourceLine(lang, srcs[k], "2026-12-05 09:07");
    const kindName = (lang === "en" ? KIND_EN : KIND_AR)[srcs[k].kind!];
    if (!line.includes(kindName)) return bad(`kind missing: ${line}`);
    if (want[k].day && !line.includes(`⁨${want[k].day}⁩`)) return bad(`date wrong: ${line} want ${want[k].day}`);
    const unknown = lang === "en" ? "date unknown" : "التاريخ مش معروف";
    if (!want[k].day && srcs[k].opened !== line.includes(unknown)) return bad(`'date unknown' wrong: ${line}`);
    if (!want[k].day && /\d{4}|[٠-٩]{4}/.test(line.replace(/[0-9٠-٩]{1,2}:[0-9٠-٩]{2}/, ""))) return bad(`a year shown with no good date: ${line}`);
    if (srcs[k].old !== line.endsWith(lang === "en" ? "· old" : "· قديم")) return bad(`old tag wrong: ${line}`);
    const w = whyLines(lang, srcs[k]);
    const lv = ["high", "medium", "low"].includes(srcs[k].level!);
    if (w.length !== want[k].known + (lv ? 1 : 0)) return bad(`why lines ${w.length} want ${want[k].known + (lv ? 1 : 0)}: ${JSON.stringify(w)}`);
    if (want[k].agree && !w.some((x) => x.includes(localDigits(lang, String(want[k].agree))))) return bad(`agree count missing`);
    if (lv !== (levelTag(lang, srcs[k]) !== "")) return bad(`level tag wrong for ${srcs[k].level}`);
  }
  // --- copies (U9) ---
  const copies: [number, number][] = Array.from({ length: r.int(0, 3) }, () => [r.int(0, n + 2), r.int(0, n + 2)] as [number, number]);
  const cl = copyLines(lang, copies, n);
  const okPairs = copies.filter(([c, o]) => c >= 1 && o >= 1 && c <= n && o <= n && c !== o);
  if (cl.length !== okPairs.length) return bad(`copy lines ${cl.length} want ${okPairs.length}`);
  okPairs.forEach(([c, o], i) => { if (!cl[i].includes(`[${localDigits(lang, String(c))}]`) || !cl[i].includes(`[${localDigits(lang, String(o))}]`)) cl[i] = "BAD"; });
  if (cl.includes("BAD")) return bad("copy line names the wrong pages");
  shape.push(`cp${okPairs.length}`);
  // --- numbers (U3) ---
  const nums: CheckedNum[] = Array.from({ length: r.int(0, 5) }, () => {
    const srcN = r.chance(25) ? [] : Array.from({ length: r.int(1, 3) }, () => r.int(1, n));
    return { shown: r.pick(["410,000", "48.50", "60", "١٢٫٥", "1.250.000"]), sources: srcN, sites: r.chance(15) ? undefined : r.int(0, 3) };
  });
  const ok = checkedLines(lang, nums).ok;
  const doubles = nums.filter((x) => x.sources.length && (x.sites ?? 0) >= 2).length;
  const singles = nums.filter((x) => x.sources.length && x.sites === 1).length;
  if ((ok.match(/✓✓/g) ?? []).length !== doubles) return bad(`✓✓ count wrong: ${ok}`);
  if ((ok.replace(/✓✓/g, "").match(/✓/g) ?? []).length !== singles) return bad(`✓ count wrong: ${ok}`);
  shape.push(`d${doubles}s${singles}`);
  // --- cites (U7, U10, U11) ---
  const states = ["ok", "unchecked", "number_missing", "words_missing", "unknown_source", "other_thing", "qualifier_dropped"];
  const cites: CheckedCite[] = [];
  let warn = 0;
  for (let i = r.int(0, 5); i > 0; i--) {
    const state = r.pick(states);
    const num = r.pick(["100", "52", "410,000", "8", "1.5"]);
    const model = r.pick(MODELS);
    const k = r.int(1, n);
    let s = r.pick(lang === "en" ? SENT_EN : SENT_AR).replace("{m}", model).replace("{n}", num).replace("{k}", String(k)).replace("{j}", String(r.int(1, n)));
    if (hard) {
      if (r.chance(25)) s = `  ${s.replace(/ /g, "  ")}\n`;
      if (r.chance(20)) s = `‏${s}`;
      if (r.chance(15)) s = s + " " + "word ".repeat(r.int(20, 40));
      if (r.chance(15)) s = s.replace(/\d/g, (x) => "٠١٢٣٤٥٦٧٨٩"[Number(x)]);
      if (r.chance(10)) s += " 🏗️";
    }
    const detail = state === "other_thing" ? (r.chance(85) ? `${num}|${model}` : "") : state === "qualifier_dropped" ? `${num}|${r.pick(["up_to", "about", "from", "from", "nope"])}` : state === "number_missing" ? num : "";
    cites.push({ sentence: s, cited: [k], state, detail });
    const shown = !["ok", "unchecked"].includes(state) && !(state === "other_thing" && !detail) && !(state === "qualifier_dropped" && detail.endsWith("nope"));
    if (shown) warn++;
    shape.push(state.slice(0, 3) + (hard ? "h" : ""));
  }
  const ws = citeWarnings(lang, cites);
  if (ws.length !== warn) return bad(`warnings ${ws.length} want ${warn}`);
  for (const w of ws) {
    if (/[{}]|undefined|NaN/.test(w)) return bad(`leftover placeholder: ${w}`);
    if ([...w].length > 400) return bad(`warning too long (${[...w].length})`);
  }
  const shownWarn = cites.filter((c) => !["ok", "unchecked"].includes(c.state) && !(c.state === "other_thing" && !c.detail) && !(c.state === "qualifier_dropped" && c.detail!.endsWith("nope")));
  for (let i = 0; i < ws.length; i++) {
    const c = shownWarn[i];
    if (!ws[i].includes(`[${localDigits(lang, String(c.cited[0]))}]`)) return bad(`warning names the wrong source: ${ws[i]}`);
    if (c.state === "other_thing" && !ws[i].includes(`⁨${c.detail!.split("|")[1]}⁩`)) return bad(`model missing: ${ws[i]}`);
    if (["other_thing", "qualifier_dropped", "number_missing"].includes(c.state) && !ws[i].includes(`⁨${c.detail!.split("|")[0]}⁩`)) return bad(`number missing or changed: ${ws[i]}`);
  }
  // --- plan (U2) ---
  const rows = Array.from({ length: r.int(0, 9) }, () => ({ text: (hard && r.chance(30) ? "  " : "") + r.pick(["سعر ونش LTM 1100", "LTM 1100 data sheet", "shipping to Egypt", "", "  ", "مشاكل الونش"]) + (hard && r.chance(20) ? "\n" : ""), on: r.chance(75) }));
  const pl = planLines(rows);
  const wantPl = [...new Set(rows.filter((x) => x.on).map((x) => x.text.replace(/\s+/g, " ").trim()).filter(Boolean))].slice(0, PLAN_MAX);
  if (JSON.stringify(pl) !== JSON.stringify(wantPl)) return bad(`plan lines ${JSON.stringify(pl)} want ${JSON.stringify(wantPl)}`);
  shape.push(`p${pl.length}`);
  // --- report stats (U1) ---
  const cited = Array.from({ length: r.int(0, 6) }, () => r.int(1, n + 3));
  let tn: Turn = { ...newTurn("q"), answer: cited.map((k) => `x [${k}]`).join(" "), web: { query: "q", sources: srcs, depth: "deep", steps: Array.from({ length: r.int(0, 4) }, () => ["round", "x"] as [string, string]) }, done: { finish: "stop", first_ms: 1, total_ms: r.int(0, 600_000), load_ms: 0 } };
  const st = reportStats(lang, tn);
  const used = new Set(cited.filter((k) => k <= n)).size;
  const read = srcs.filter((s) => s.opened).length;
  const parts = st.split(" · ");
  if (parts.length !== 4 || parts[0] !== plural(lang, "pages", read) || parts[1] !== plural(lang, "used", used)) return bad(`stats wrong: ${st} (read ${read}, used ${used})`);
  if (lang === "en" && (read === 1) !== parts[0].startsWith("1 page read")) return bad(`English singular wrong: ${st}`);
  if (!isReport(tn)) return bad("deep with sources is a report");
  tn = { ...tn, web: { ...tn.web!, depth: r.pick(["speed", "balanced", undefined]) } };
  if (isReport(tn)) return bad("only Deep is a report");
  return { err: null, shape: shape.join("|") };
}

function run(from: number, count: number, hard: boolean) {
  const bad: string[] = [];
  const shapes = new Set<string>();
  for (let s = from; s < from + count; s++) { const o = oneCase(s, hard); if (o.err) bad.push(o.err); else shapes.add(o.shape); }
  return { bad, share: shapes.size / count };
}

describe("R4 lines, generator", () => {
  it("10,000 normal + 10,000 HARD", () => {
    for (const hard of [false, true]) {
      const { bad, share } = run(1, 10_000, hard);
      console.log(`R4 lines 10k ${hard ? "HARD" : "normal"}: ${10_000 - bad.length}/10000, shapes ${(share * 100).toFixed(1)} %`);
      expect(bad.slice(0, 5)).toEqual([]);
      expect(share).toBeGreaterThanOrEqual(0.6);
    }
  });
  it("held-out 10,000 HARD (new seeds)", () => {
    const { bad, share } = run(7_000_001, 10_000, true);
    console.log(`R4 lines held-out HARD: ${10_000 - bad.length}/10000, shapes ${(share * 100).toFixed(1)} %`);
    expect(bad.slice(0, 5)).toEqual([]);
  });
  it("2,500 sample", () => { expect(run(90_001, 2_500, true).bad.slice(0, 5)).toEqual([]); });
});
