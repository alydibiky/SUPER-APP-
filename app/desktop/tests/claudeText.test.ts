// Q (Ali's OK Q-U1–Q-U5): Ask Claude by copying a prompt. Ali's example from the combined page, then two
// 10,000-case generators (with held-out seeds and a HARD mode): nothing private is left in the prompt and
// everything comes back; and code's re-working of the sums in Claude's answer is right.
import { describe, expect, it } from "vitest";
import { checkSums, claudePrompt, clientNames, mask, plainNumber, promptParts, suggestClaude, sumsLine, unmask } from "../src/claudeText";
import { apply, newTurn, type Turn } from "../src/chatText";

const FACTS = [
  { group: "clients", text: "Al-Sayer Group: pays in 30 days, wants Arabic quotes" },
  { group: "clients", text: "مجموعة الساير: بيدفعوا بعد 30 يوم" },
  { group: "people", text: "Eng. Hany Fawzy: KOC site manager" },
  { group: "prices", text: "Day rate LTM 1100 in Kuwait: 1,200 KWD" },
  { group: "preferences", text: "Tea, not coffee" },
];
const done = (t: Turn): Turn => apply(t, { kind: "done", model: "brain", finish: "stop", first_ms: 1, total_ms: 2, load_ms: 0 });
const withAnswer = (q: string, a: string): Turn => done(apply(newTurn(q), { kind: "token", text: a }));

describe("Ask Claude: Ali's example", () => {
  it("client names come from Memory (clients, companies, people), with their core", () => {
    expect(clientNames(FACTS).sort()).toEqual(["Al-Sayer", "Al-Sayer Group", "Eng. Hany Fawzy", "الساير", "مجموعة الساير"].sort());
  });
  it("Q-U3: names and prices hidden, other numbers kept, and all put back", () => {
    const q = "For Al-Sayer, LTM 1100 for 5 days at 1,200 KWD and Grove GMK for 3 days at KWD 850.5, VAT 15 %. Is a 10 % discount better than 2 free days? Call Eng. Hany Fawzy on +965 2222 3333 or hany@alsayer.com";
    const m = mask(q, clientNames(FACTS));
    expect(m.text).toBe("For Client A, LTM 1100 for 5 days at R1 and Grove GMK for 3 days at R2, VAT 15 %. Is a 10 % discount better than 2 free days? Call Client B on Phone 1 or Email 1");
    expect(unmask(m.text, m.hidden).text).toBe(q);
    // Claude answers with the labels: they come back as Ali's words
    const back = unmask("Client A pays R1 a day; 5 × R1 = 6,000.", m.hidden);
    expect(back).toEqual({ text: "Al-Sayer pays 1,200 KWD a day; 5 × 1,200 KWD = 6,000.", restored: 3 });
    expect(promptParts(m.text, m.hidden).filter((p) => p.label).map((p) => p.text)).toEqual(["Client A", "R1", "R2", "Client B", "Phone 1", "Email 1"]);
  });
  it("Arabic: the same client in Arabic, Eastern digits, دينار, a proclitic kept", () => {
    const m = mask("للساير: سعر اليوم ١٬٢٠٠ دينار، ومجموعة الساير عايزة خصم", clientNames(FACTS));
    expect(m.text).toBe("لClient A: سعر اليوم R1، وClient A عايزة خصم");
    expect(m.hidden.find((h) => h.label === "R1")!.real).toBe("١٬٢٠٠ دينار");
  });
  it("a hidden price written bare elsewhere is hidden too; units and model names stay", () => {
    const m = mask("5 days at 1,200 KWD and 3 at 850.5 KWD.\n(maths tool: 5*1200 + 3*850.5 → 8551.5) Check: 855.15, 2,600 not found. LTM 1200 lifts 1200 t; 2,600 KWD, 855.15 USD", []);
    expect(m.text).toBe("5 days at R1 and 3 at R2.\n(maths tool: 5*R1 + 3*R2 → 8551.5) Check: R4, R3 not found. LTM 1200 lifts 1200 t; R3, R4");
    expect(unmask("5 × R1", m.hidden).text).toBe("5 × 1,200 KWD");
  });
  it("the same price twice gets one label; a rate word without a currency is a price too", () => {
    const m = mask("day rate 1,200 then 1200 KWD again, and 5 days", []);
    expect(m.text).toBe("day rate R1 then R1 again, and 5 days");
  });
  it("Q-U1: suggested only when code's check failed or the laptop is weak (< 70 %)", () => {
    const plain = withAnswer("x", "The total is 9,834.23 KWD.");
    expect(suggestClaude("en", plain)).toBeNull();
    expect(suggestClaude("en", plain, { kind: "business maths", level: 4, pct: 74 })).toBeNull();
    expect(suggestClaude("en", plain, { kind: "business maths", level: 4, pct: 64 })!.line).toBe("Hard for the laptop (business maths, level 4: 64 %). Ask Claude?");
    const bad = apply(plain, { kind: "tool_check", check: { numbers: 3, unknown: ["16"], verdict: "still_unknown" } });
    expect(suggestClaude("en", bad)!.why).toBe("check");
    expect(suggestClaude("en", apply(plain, { kind: "tool_check", check: { numbers: 3, unknown: ["16"], verdict: "fixed" } }))).toBeNull();
    expect(suggestClaude("en", apply(newTurn("x"), { kind: "token", text: "half" }))).toBeNull(); // not finished
  });
  it("Q-U3: the prompt holds the question, what the laptop found, the tool's work and 'step by step'", () => {
    let tn = withAnswer("Al-Sayer: is a 10% discount better than 2 free days on the LTM?", "The total now is 9,834.23 KWD. I'm not sure about comparing the two offers.");
    tn = apply(tn, { kind: "tool", phase: "done", note: { tool: "maths", ok: true, input: "8551.50*1.15", output: "9834.225" } });
    const p = claudePrompt("en", tn, "weak", { kind: "business maths", level: 4, pct: 64 });
    expect(p).toContain("Question: Al-Sayer: is a 10% discount better than 2 free days on the LTM?");
    expect(p).toContain("What the laptop found: The total now is 9,834.23 KWD.");
    expect(p).toContain("(maths tool: 8551.50*1.15 → 9834.225)");
    expect(p.endsWith("Please answer step by step, with the numbers.")).toBe(true);
    const m = mask(p, clientNames(FACTS));
    expect(m.text).not.toMatch(/Al-Sayer|9,834\.23 KWD/);
  });
  it("Q-U5: code works the sums in Claude's answer out again", () => {
    const a = "Subtotal: 5 days × 1,200 KWD + 3 days × 850.5 KWD = 8,551.50 KWD.\nVAT: 15 % of 8,551.50 = 1,282.73\nTotal = 9,834.23\nWith the discount: 8,551.50 × 0.9 = 7,696.35, and 2 free days save 2 × 1,200 = 2,500.";
    const r = checkSums(a);
    expect(r.map((x) => [x.ok, x.code])).toEqual([[true, "8551.5"], [true, "1282.73"], [true, "7696.35"], [false, "2400"]]);
    expect(sumsLine("en", r).text.replace(/[⁨⁩]/g, "")).toBe("✗ 2 × 1,200 = 2,500 is wrong: code gets 2400.");
    expect(sumsLine("en", r.slice(0, 3))).toEqual({ text: "✓ 3 sums checked by code", ok: true });
    expect(checkSums("LTM 1100 for 5 days")).toEqual([]);
    expect(checkSums("the Al-Sayer-2024 quote = 3")).toEqual([]);
    expect(checkSums("٣ × ٨٥٠٫٥ = ٢٬٥٥١٫٥٠")[0].ok).toBe(true);
  });
});

// ---------- generator 1: hiding (10,000 + held-out) ----------
function rng(seed: number) { let s = seed >>> 0 || 1; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }
const CLIENTS = [["Al-Sayer Group", "Al-Sayer"], ["Kharafi National", ""], ["Orascom Construction", ""], ["مجموعة الساير", "الساير"], ["حسن علام", ""], ["Bechtel", ""], ["Eng. Hany Fawzy", ""]];
const CURS = ["KWD", "KD", "EGP", "USD", "$", "€", "SAR", "دينار", "جنيه", "ريال"];
const EAST = (s: string) => s.replace(/\d/g, (d) => String.fromCharCode(0x660 + Number(d))).replace(/,/g, "٬").replace(/\./g, "٫");

function hideCase(seed: number, hard: boolean) {
  const r = rng(seed);
  const pick = <T,>(a: T[]) => a[Math.floor(r() * a.length)];
  const facts = CLIENTS.map(([n]) => ({ group: pick(["clients", "companies", "people"]), text: `${n}: note ${Math.floor(r() * 100)}` }));
  const names = clientNames(facts);
  const parts: string[] = [];
  const privateBits: string[] = [];
  const kept: string[] = [];
  const shape: string[] = [];
  for (let i = 0; i < 2 + Math.floor(r() * 6); i++) {
    const k = Math.floor(r() * 6);
    if (k === 0) { // a client, maybe spelled differently
      const [full, core] = pick(CLIENTS);
      let n = core && r() < 0.5 ? core : full;
      if (hard && r() < 0.3) n = n.toUpperCase();
      if (hard && r() < 0.3) n = n.replace("-", " ");
      if (hard && r() < 0.2) n = n.replace(" ", " ‏");
      parts.push(pick(["for", "client", "عند", "with"]) + " " + n);
      privateBits.push(n);
      shape.push("n" + CLIENTS.findIndex((x) => x[0] === full) + (n === full ? "f" : "c") + (n !== full && n !== core ? "v" : ""));
    } else if (k === 1) { // a price
      const whole = 100 + Math.floor(r() * 20000);
      let num = r() < 0.5 ? whole.toLocaleString("en-US") : String(whole);
      if (r() < 0.4) num += "." + (1 + Math.floor(r() * 99));
      if (hard && r() < 0.3) num = EAST(num);
      const cur = pick(CURS);
      const p = r() < 0.5 ? `${num} ${cur}` : `${cur}${r() < 0.5 ? " " : ""}${num}`;
      parts.push(pick(["at", "price", "بسعر", "cost"]) + " " + p);
      privateBits.push(p); // the price as written (the same number may also stand for days or tonnes)
      if (r() < 0.4) { // the maths tool repeats it bare: it must be hidden there too
        const bare = num.replace(/[,٬]/g, "");
        parts.push(`(maths tool: ${bare}*2)`);
        privateBits.push(`(maths tool: ${bare}*`);
        shape.push("b");
      }
      shape.push("p" + CURS.indexOf(cur) + (num.includes(",") ? "," : "") + (num.includes(".") ? "." : "") + (/[٠-٩]/.test(num) ? "e" : "") + (p.startsWith(cur) ? "<" : ">"));
    } else if (k === 2) { // numbers that are not private
      const x = pick([`${2 + Math.floor(r() * 30)} days`, `VAT 15 %`, `LTM ${1000 + Math.floor(r() * 300)}`, `${10 + Math.floor(r() * 40)} m radius`, `${20 + Math.floor(r() * 480)} t`]);
      parts.push(x);
      kept.push(x);
      shape.push("k");
    } else if (k === 3) { // a phone or an e-mail
      const ph = r() < 0.5 ? `+965 ${2000 + Math.floor(r() * 7000)} ${1000 + Math.floor(r() * 8999)}` : `0${100 + Math.floor(r() * 899)}${1000000 + Math.floor(r() * 8999999)}`;
      const em = `user${Math.floor(r() * 99)}@site${Math.floor(r() * 9)}.com`;
      const x = r() < 0.5 ? ph : em;
      parts.push(x); privateBits.push(x); shape.push(x.includes("@") ? "e" : "ph");
    } else { parts.push(pick(["Is a 10 % discount better?", "كام الإجمالي؟", "and the transport 🚚", "  please\ncheck "])); shape.push("w"); }
  }
  const text = parts.join(hard && r() < 0.3 ? " ,  " : ", ");
  return { text, names, privateBits, kept, shape: shape.join("") };
}

function runHide(start: number, n: number, hard: boolean) {
  const bad: string[] = [];
  const shapes = new Set<string>();
  for (let seed = start; seed < start + n; seed++) {
    const c = hideCase(seed, hard);
    shapes.add(c.shape);
    const m = mask(c.text, c.names);
    const leak = c.privateBits.find((p) => m.text.includes(p));
    const lost = c.kept.find((k) => !m.text.includes(k));
    // one client written two ways ("AL-SAYER", "Al-Sayer Group") is one label and comes back in one
    // spelling; everything else must come back exactly
    const back = unmask(m.text, m.hidden).text;
    // (a price written bare elsewhere shares its label too, and comes back as the price)
    const multi = new Set(m.hidden.map((h) => h.label).filter((l, i, a) => a.indexOf(l) !== i));
    const reals = m.hidden.filter((h) => h.label.startsWith("Client") || multi.has(h.label)).map((h) => h.real).sort((a, b) => b.length - a.length);
    const strip = (s: string) => reals.reduce((x, r) => x.split(r).join("<C>"), s);
    if (leak || lost || /Client [A-Z]|\bR\d|Phone \d|Email \d/.test(back) || strip(back) !== strip(c.text)) bad.push(`seed ${seed}: ${leak ? "leak " + leak : lost ? "lost " + lost : "not back"} in ${JSON.stringify(c.text)} → ${JSON.stringify(m.text)}`);
  }
  return { bad, shapes: shapes.size };
}

// ---------- generator 2: sums (10,000 + held-out) ----------
function sumCase(seed: number, hard: boolean) {
  const r = rng(seed);
  const n = 2 + Math.floor(r() * 3);
  const vals = Array.from({ length: n }, () => (r() < 0.5 ? 1 + Math.floor(r() * 40) : Math.round((10 + r() * 5000) * 100) / 100));
  const ops = Array.from({ length: n - 1 }, () => ["×", "+", "-", "*"][Math.floor(r() * 4)]);
  // the true value, exactly (values have at most 2 decimals: whole hundredths as big integers), × first
  const H = (v: number) => BigInt(Math.round(v * 100));
  type F = [bigint, bigint];
  const mul: (F | string)[] = [[H(vals[0]), 100n]];
  ops.forEach((o, i) => { const v: F = [H(vals[i + 1]), 100n]; if (o === "×" || o === "*") { const a = mul.pop() as F; mul.push([a[0] * v[0], a[1] * v[1]]); } else mul.push(o, v); });
  let res = mul[0] as F;
  for (let j = 1; j < mul.length; j += 2) { const v = mul[j + 1] as F; res = [mul[j] === "+" ? res[0] * v[1] + v[0] * res[1] : res[0] * v[1] - v[0] * res[1], res[1] * v[1]]; }
  // shown to 2 decimals (half away from zero), then maybe made wrong by 1–50
  const neg = res[0] < 0n;
  const absTop = (neg ? -res[0] : res[0]) * 100n;
  let cents = (absTop * 2n + res[1]) / (2n * res[1]) * (neg ? -1n : 1n);
  const wrong = r() < 0.4;
  if (wrong) cents += BigInt((r() < 0.5 ? 1 : -1) * (1 + Math.floor(r() * 50)) * 100);
  const centsStr = (cents < 0n ? "-" : "") + (cents < 0n ? -cents : cents).toString().padStart(3, "0");
  const saidPlain = centsStr.slice(0, -2) + "." + centsStr.slice(-2);
  const grp = (p: string) => { const [w, f] = p.split("."); const sg = w.startsWith("-") ? "-" : ""; return sg + w.replace("-", "").replace(/\B(?=(\d{3})+(?!\d))/g, ",") + (f ? "." + f : ""); };
  const fmtP = (p: string) => { let s = r() < 0.5 ? grp(p) : p; if (hard && r() < 0.25) s = EAST(s); return s; };
  const fmt = (v: number) => fmtP(String(v));
  const unit = () => (r() < 0.3 ? " " + ["KWD", "days", "t", "دينار"][Math.floor(r() * 4)] : "");
  let expr = fmt(vals[0]) + unit();
  ops.forEach((o, i) => { expr += (hard && r() < 0.3 ? "  " : " ") + o + " " + fmt(vals[i + 1]) + unit(); });
  const lead = ["", "Subtotal: ", "So ", "الإجمالي: "][Math.floor(r() * 4)];
  const line = `${lead}${expr} = ${fmtP(saidPlain)}${unit()}${r() < 0.5 ? "." : ""}`;
  // a shape: the signs, which numbers have decimals / commas / Eastern digits / a unit, the lead, the result's size
  const marks = line.split(/\s+[×*+\-=]\s+/).map((x) => (x.includes(".") || x.includes("٫") ? "d" : "") + (x.includes(",") || x.includes("٬") ? "c" : "") + (/[٠-٩]/.test(x) ? "e" : "") + (/[a-zA-Zء-ي]/.test(x) ? "u" : "")).join("|");
  return { line, wrong, shape: `${ops.join("")}|${wrong}|${lead.length}|${saidPlain.split(".")[0].length}|${marks}|${line.includes("  ")}` };
}
function runSums(start: number, n: number, hard: boolean) {
  const bad: string[] = [];
  const shapes = new Set<string>();
  for (let seed = start; seed < start + n; seed++) {
    const c = sumCase(seed, hard);
    shapes.add(c.shape);
    const r = checkSums(c.line);
    if (r.length !== 1 || r[0].ok === c.wrong) bad.push(`seed ${seed}: ${JSON.stringify(c.line)} → ${JSON.stringify(r)}`);
  }
  return { bad, shapes: shapes.size };
}

describe("Ask Claude: 10,000 cases each", () => {
  it("hiding: nothing private left, other numbers kept, everything back (HARD)", () => {
    const r = runHide(1, 10_000, true);
    console.info(`claude hide 10k: ${r.bad.length} wrong, shapes ${r.shapes} (${(r.shapes / 100).toFixed(1)} %)`);
    expect(r.bad.slice(0, 5)).toEqual([]);
    expect(r.shapes / 10_000).toBeGreaterThanOrEqual(0.6);
  });
  it("hiding: held-out 2,500 HARD + 2,500 plain", () => {
    expect(runHide(8_800_001, 2_500, true).bad.slice(0, 5)).toEqual([]);
    expect(runHide(8_900_001, 2_500, false).bad.slice(0, 5)).toEqual([]);
  });
  it("sums: right ones pass, wrong ones are caught (HARD)", () => {
    const r = runSums(1, 10_000, true);
    console.info(`claude sums 10k: ${r.bad.length} wrong, shapes ${r.shapes} (${(r.shapes / 100).toFixed(1)} %)`);
    expect(r.bad.slice(0, 5)).toEqual([]);
    expect(r.shapes / 10_000).toBeGreaterThanOrEqual(0.6);
  });
  it("sums: held-out 2,500 HARD + 2,500 plain", () => {
    expect(runSums(7_300_001, 2_500, true).bad.slice(0, 5)).toEqual([]);
    expect(runSums(7_400_001, 2_500, false).bad.slice(0, 5)).toEqual([]);
  });
  it("numbers read the same in every writing", () => {
    expect(["1,200", "1200", "١٬٢٠٠", "1200.00", "01200"].map(plainNumber)).toEqual(["1200", "1200", "1200", "1200", "1200"]);
    expect(plainNumber("850,5")).toBe("850.5");
  });
});
