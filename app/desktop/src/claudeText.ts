// Q (Ali's OK Q-U1–Q-U5, 2026-12-06; combined Phase 1 page): "Ask Claude" by copying a prompt. Everything is
// decided here so it is tested; the screen only draws it. The app sends nothing and has no connection to
// Claude: Ali copies the prompt, pastes it in Claude himself, and may paste Claude's answer back.
// - suggestClaude (Q-U1): only when the laptop is weak at this kind of question (< 70 % in the strength tests)
//   or code's check of this answer found a problem;
// - claudePrompt (Q-U3): the question, what the laptop found, "answer step by step";
// - mask / unmask (Q-U3): client names (from Ali's Memory), prices, phone numbers and e-mails → Client A, R1,
//   Phone 1, Email 1 (the same thing always gets the same label), and back again;
// - checkSums (Q-U5): code works out every "a × b = c" in Claude's answer again.
import type { Fact } from "./memory";
import type { Turn } from "./chatText";
import { citeWarnings, shownAnswer } from "./chatText";
import { checkWarns } from "./toolsText";
import { t, type Lang } from "./i18n";

// ---------- hiding ----------
export interface Hidden { label: string; real: string }
export interface Masked { text: string; hidden: Hidden[] }

const SUFFIX = /[\s-]+(group|company|co\.?|ltd\.?|llc|inc\.?|est\.?|establishment|contracting|trading)$/i;
const AR_PREFIX = /^(مجموعة|مجموعه|شركة|شركه|مؤسسة|مؤسسه)\s+/;

/** The client, company and people names in Ali's Memory: the words before ":" ("Al-Sayer Group: pays in 30
 *  days" → "Al-Sayer Group", and its core "Al-Sayer"). Facts without a name part give nothing. */
export function clientNames(facts: Pick<Fact, "group" | "text">[]): string[] {
  const out = new Set<string>();
  for (const f of facts) {
    if (!["clients", "companies", "people"].includes(f.group)) continue;
    const head = f.text.split(/[:：·|]| - | – /)[0].trim();
    if (head === f.text.trim() || head.length < 3 || head.length > 60 || /\d{3,}/.test(head)) continue;
    out.add(head);
    const core = head.replace(SUFFIX, "").replace(AR_PREFIX, "").trim();
    if (core.length >= 3 && core !== head) out.add(core);
  }
  return [...out];
}

const MARKS = "\\u200e\\u200f\\u061c\\u2068\\u2069";
const esc = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
/** A name as a pattern: any case, "-" or spaces or direction marks between its parts, whole words only;
 *  an Arabic name may carry و ب ل ف ك in front ("للساير" keeps its "ل"). */
function namePattern(name: string): string {
  const parts = name.normalize("NFC").split(/[-\s‎‏؜]+/).filter(Boolean).map(esc);
  if (parts[0].startsWith("ال") && parts[0].length > 3) parts[0] = "(?:ال|ل)" + parts[0].slice(2); // ل + الساير = للساير
  const body = parts.join(`[-\\s${MARKS}]*`);
  const ar = /[؀-ۿ]/.test(name);
  return `(?<![\\p{L}\\p{N}])(${ar ? "[وبلفك]{0,2}" : ""})(${body})(?![\\p{L}\\p{N}])`;
}

const DIG = "[0-9\\u0660-\\u0669\\u06f0-\\u06f9]";
const NUM = `${DIG}(?:[,.\\u066b\\u066c]?${DIG})*`;
const CUR = "KWD|KD|EGP|LE|L\\.E\\.?|USD|US\\$|EUR|SAR|AED|QAR|BHD|OMR|GBP|[$€£]|دينار|د\\.ك|جنيه|ج\\.م|ريال|درهم|دولار|يورو";
const PRICE = new RegExp(
  `(?:(?<![\\p{L}])(?:${CUR})[ \\u00a0]?(${NUM})(?![0-9])|(?<![0-9.,])(${NUM})[ \\u00a0]?(?:${CUR})(?![\\p{L}])|(?<=(?:rate|price|cost|سعر|بسعر|تمن|ثمن)[ \\u00a0]*(?:of|is|=|:|at)?[ \\u00a0]*)(${NUM})(?![0-9]))`,
  "giu",
);
/** Units after a number that make it a quantity, not a price ("1200 t", "5 days"). */
const UNITS = "t|m|mm|cm|km|kg|h|hrs?|hours?|days?|weeks?|months?|tons?|tonnes?|m2|m3|يوم|ايام|أيام|طن|متر|ساعة|ساعات|شهر|أسبوع";
const PHONE = /(?<![\p{L}\p{N}])\+?[0-9٠-٩](?:[\s-]?[0-9٠-٩]){7,14}(?![\p{N}])/gu;
const EMAIL = /[\w.+-]+@[\w-]+(?:\.[\w-]+)+/g;

/** Digits as plain ASCII, thousands separators out ("١٬٢٠٠" → "1200", "1,200.50" → "1200.5"). */
export function plainNumber(s: string): string {
  let c = s.replace(/[٠-٩]/g, (d) => String(d.charCodeAt(0) - 0x660)).replace(/[۰-۹]/g, (d) => String(d.charCodeAt(0) - 0x6f0))
    .replace(/٬/g, ",").replace(/٫/g, ".");
  if (c.includes(",")) {
    const p = c.split(",");
    c = p.slice(1).every((x) => /^\d{3}/.test(x)) ? c.replace(/,/g, "") : c.replace(",", ".").replace(/,/g, "");
  }
  if (c.includes(".")) c = c.replace(/0+$/, "").replace(/\.$/, "");
  c = c.replace(/^0+(?=\d)/, "");
  return c || "0";
}

const letter = (i: number) => (i < 26 ? String.fromCharCode(65 + i) : String(i + 1));

/** Q-U3: hide client names, prices, phone numbers and e-mails. The same name (or its core: "Al-Sayer
 *  Group" and "Al-Sayer") and the same price always get the same label. */
export function mask(text: string, names: string[]): Masked {
  const hidden: Hidden[] = [];
  const add = (label: string, real: string) => { if (!hidden.some((h) => h.label === label && h.real === real)) hidden.push({ label, real }); return label; };
  let out = text.replace(EMAIL, (m) => add(`Email ${hidden.filter((h) => h.label.startsWith("Email")).length + 1}`, m));
  // names: the longest name wins at one place; letters in reading order (the first client named is Client A);
  // a name and its core ("Al-Sayer Group", "Al-Sayer") share one letter
  const list = [...new Set(names.map((n) => n.trim()).filter((n) => n.length >= 3))].sort((a, b) => b.length - a.length);
  const spans: { at: number; end: number; pre: string; body: string; key: string }[] = [];
  for (const n of list) {
    const key = list.find((g) => g.toLowerCase().includes(n.toLowerCase()) || n.toLowerCase().includes(g.toLowerCase())) ?? n;
    for (const m of out.matchAll(new RegExp(namePattern(n), "giu"))) {
      const at = m.index!, end = at + m[0].length;
      if (!spans.some((x) => at < x.end && end > x.at)) spans.push({ at, end, pre: m[1], body: m[2], key });
    }
  }
  spans.sort((a, b) => a.at - b.at);
  const letters = new Map<string, string>();
  let built = "", from = 0;
  for (const x of spans) {
    if (!letters.has(x.key)) letters.set(x.key, `Client ${letter(letters.size)}`);
    built += out.slice(from, x.at) + x.pre + add(letters.get(x.key)!, x.body);
    from = x.end;
  }
  out = built + out.slice(from);
  // prices before phones (a long amount is not a phone number)
  const prices = new Map<string, string>();
  out = out.replace(PRICE, (m: string, a?: string, b?: string, c?: string) => {
    const n = a ?? b ?? c ?? m;
    const p = plainNumber(n);
    if (!prices.has(p)) prices.set(p, `R${prices.size + 1}`);
    return add(prices.get(p)!, m);
  });
  // the same price written bare elsewhere ("5*1200" in the maths tool, "2,600" in code's check) gets the
  // same label; a number with a unit after it or a model name before it ("1200 t", "LTM 1100") stays
  if (prices.size) {
    out = out.replace(new RegExp(`(?<![\\p{L}][ \\u00a0]?|[\\p{L}\\p{N}.,])${NUM}(?![\\p{N}]|[ \\u00a0]?(?:%|(?:${UNITS})(?![\\p{L}])))`, "gu"), (m: string) => {
      const label = prices.get(plainNumber(m));
      return label ? add(label, m) : m;
    });
  }
  let phones = 0;
  out = out.replace(PHONE, (m) => (/R\d|Client/.test(m) ? m : add(`Phone ${++phones}`, m)));
  return { text: out, hidden };
}

/** Put the real names and prices back into Claude's answer (Q-U5), longest label first ("R12" before "R1"). */
export function unmask(text: string, hidden: Hidden[]): { text: string; restored: number } {
  let restored = 0;
  const labels = [...new Set(hidden.map((h) => h.label))].sort((a, b) => b.length - a.length);
  let out = text;
  for (const l of labels) {
    const real = hidden.find((h) => h.label === l)!.real;
    out = out.replace(new RegExp(`(?<![\\p{L}\\p{N}])${esc(l)}(?![\\p{L}\\p{N}])`, "gu"), () => { restored++; return real; });
  }
  return { text: out, restored };
}

/** The prompt split into plain parts and hidden labels (the screen marks the labels). */
export function promptParts(text: string, hidden: Hidden[]): { text: string; label: boolean }[] {
  const labels = [...new Set(hidden.map((h) => h.label))].sort((a, b) => b.length - a.length);
  if (!labels.length) return [{ text, label: false }];
  const re = new RegExp(`(?<![\\p{L}\\p{N}])(${labels.map(esc).join("|")})(?![\\p{L}\\p{N}])`, "gu");
  const out: { text: string; label: boolean }[] = [];
  let at = 0;
  for (const m of text.matchAll(re)) {
    if (m.index! > at) out.push({ text: text.slice(at, m.index), label: false });
    out.push({ text: m[0], label: true });
    at = m.index! + m[0].length;
  }
  if (at < text.length) out.push({ text: text.slice(at), label: false });
  return out;
}

// ---------- when, and the prompt ----------
/** From the strength tests (S): this kind of question, its level, the laptop's share right. */
export interface Strength { kind: string; level: number; pct: number }
export const WEAK_BELOW = 70;

/** Q-U1: suggest Ask Claude only when the laptop is weak at this kind (< 70 %) or code's check failed. */
export function suggestClaude(lang: Lang, turn: Turn, strength?: Strength | null): { why: "weak" | "check"; line: string } | null {
  if (!turn.done || turn.error || !turn.answer.trim()) return null;
  const failed = (turn.toolCheck && checkWarns(turn.toolCheck))
    || (turn.web?.checked ?? []).some((n) => n.sources.length === 0)
    || citeWarnings(lang, turn.web?.cites).length > 0;
  if (failed) return { why: "check", line: t(lang, "claude.suggest.check") };
  if (strength && strength.pct < WEAK_BELOW) return { why: "weak", line: t(lang, "claude.suggest.weak", { kind: strength.kind, level: strength.level, pct: strength.pct }) };
  return null;
}

const oneLine = (s: string, n: number) => { const c = s.replace(/[ \t]+/g, " ").replace(/\n{3,}/g, "\n\n").trim(); return c.length > n ? c.slice(0, n - 1) + "…" : c; };

/** Q-U3: the prompt the app writes (always in English: it is for Claude; Ali's question stays as typed). */
export function claudePrompt(lang: Lang, turn: Turn, why: "weak" | "check" | null, strength?: Strength | null): string {
  const intro = why === "weak" && strength ? `My laptop's AI is not strong at this kind of question (${strength.kind}, level ${strength.level}), so I'd like your answer.`
    : why === "check" ? "My laptop's AI answered, but a code check found a problem in its answer."
    : "I'd like a second opinion on an answer from my laptop's AI.";
  const found: string[] = [oneLine(shownAnswer(lang, turn), 1500)];
  for (const x of turn.tools ?? []) {
    if (!x.done || !x.note.ok || !["maths", "run_code"].includes(x.note.tool)) continue;
    found.push(`(${x.note.tool === "maths" ? "maths tool" : "code"}: ${oneLine(x.note.input, 200)} → ${oneLine(x.note.output, 200)})`);
  }
  const problem = turn.toolCheck && checkWarns(turn.toolCheck) ? `\nCode's check: these numbers were not in the tools' results: ${turn.toolCheck.unknown.join(", ")}.`
    : (turn.web?.checked ?? []).some((n) => n.sources.length === 0) ? `\nCode's check: these numbers were not found in the web sources: ${(turn.web?.checked ?? []).filter((n) => !n.sources.length).map((n) => n.shown).join(", ")}.`
    : "";
  return `${intro}\n\nQuestion: ${oneLine(turn.user, 2000)}\n\nWhat the laptop found: ${found.join("\n")}${problem}\n\nPlease answer step by step, with the numbers.`;
}

// ---------- Q-U5: code checks the sums in Claude's answer ----------
export interface SumCheck { shown: string; said: string; code: string; ok: boolean }

const OPS: Record<string, string> = { "×": "*", "x": "*", "X": "*", "*": "*", "·": "*", "+": "+", "-": "-", "−": "-", "–": "-", "÷": "/", "/": "/" };
const NUM_RE = new RegExp(`${NUM}(?:\\s?%)?`, "gu");

/** An exact number as a fraction [top, bottom] (bottom > 0). */
type Frac = [bigint, bigint];
function frac(plain: string): Frac {
  const neg = plain.startsWith("-");
  const [w, f = ""] = plain.replace("-", "").split(".");
  const v: Frac = [BigInt((w || "0") + f), 10n ** BigInt(f.length)];
  return neg ? [-v[0], v[1]] : v;
}
function div(a: Frac, b: Frac): Frac { const t = a[0] * b[1], u = a[1] * b[0]; return u < 0n ? [-t, -u] : [t, u]; }
/** Rounded to `d` decimals, half away from zero, trailing zeros dropped ("2400", "1282.73"). */
function decimal(r: Frac, d: number): string {
  if (r[1] === 0n) return "?";
  const neg = r[0] < 0n;
  const top = (neg ? -r[0] : r[0]) * 10n ** BigInt(d);
  const n = (top * 2n + r[1]) / (2n * r[1]);
  const s = n.toString().padStart(d + 1, "0");
  const out = (s.slice(0, s.length - d) + (d ? "." + s.slice(s.length - d) : "")).replace(/\.?0+$/, "");
  return (neg && out !== "0" ? "-" : "") + out;
}

/** Every "a op b … = c" line: the numbers and signs before "=" (words and currencies between them are
 *  allowed: "3 days × 850.5 KWD = 2,551.50 KWD"), worked out again, × and ÷ before + and −; "15 % of" and
 *  "× 15 %" count as /100. A result is right when it rounds the same at the decimals Claude showed. */
export function checkSums(text: string): SumCheck[] {
  const out: SumCheck[] = [];
  for (const line of text.split(/\n|(?<=[.!?؟])\s+(?=[A-Z؀-ۿ])/)) {
    const parts = line.split(/(?<![<>!])=(?!=)/);
    for (let i = 0; i + 1 < parts.length; i++) {
      const left = parts[i].split(/[:;،؛]/).pop() ?? "";
      const said = (parts[i + 1].match(new RegExp(`^\\s*(?:\\p{L}+\\s)?([-−]?${NUM})`, "u")) ?? [])[1];
      if (!said) continue;
      const nums = [...left.matchAll(NUM_RE)];
      if (nums.length < 2) continue;
      // walk back from the end while every gap holds exactly one sign (and only words/units otherwise)
      const terms: { v: Frac; op: string }[] = [];
      let k = nums.length - 1;
      const val = (m: RegExpMatchArray): Frac => { const f = frac(plainNumber(m[0].replace("%", "").trim())); return m[0].includes("%") ? div(f, [100n, 1n]) : f; };
      terms.unshift({ v: val(nums[k]), op: "" });
      while (k > 0) {
        const gap = left.slice(nums[k - 1].index! + nums[k - 1][0].length, nums[k].index!);
        const signs = [...gap].filter((ch) => OPS[ch] && (ch !== "x" && ch !== "X" || /\s[xX]\s/.test(gap)) && !(ch === "-" && /\p{L}-\p{L}/u.test(gap)));
        const ofPct = /^\s*(of|من)\s*$/i.test(gap) && nums[k - 1][0].includes("%");
        if (!ofPct && (signs.length !== 1 || /[()\d]/.test(gap) || gap.replace(/[\p{L}\s×xX*·+\-−–÷/$€£.]/gu, "").length)) break;
        terms.unshift({ v: val(nums[k - 1]), op: ofPct ? "*" : OPS[signs[0]] }); // op = the sign after this number
        k--;
      }
      if (terms.length < 2) continue;
      // exact fractions (no rounding on the way): × ÷ first, then + −
      const mul: (Frac | string)[] = [terms[0].v];
      for (let j = 1; j < terms.length; j++) {
        const op = terms[j - 1].op, v = terms[j].v;
        if (op === "*" || op === "/") { const x = mul.pop() as Frac; mul.push(op === "*" ? [x[0] * v[0], x[1] * v[1]] : div(x, v)); } else mul.push(op, v);
      }
      let r: Frac | null = mul[0] as Frac;
      for (let j = 1; j < mul.length && r; j += 2) { const v = mul[j + 1] as Frac; r = [mul[j] === "+" ? r[0] * v[1] + v[0] * r[1] : r[0] * v[1] - v[0] * r[1], r[1] * v[1]]; }
      if (r && r[1] === 0n) r = null;
      const s = (/^[-−]/.test(said) ? "-" : "") + plainNumber(said.replace(/^[-−]/, ""));
      const dec = (s.split(".")[1] ?? "").length;
      // right when |code − said| ≤ half a unit of the last decimal Claude showed
      const ok = !!r && (() => { const d = frac(s); const diff = r[0] * d[1] - d[0] * r[1]; const den = r[1] * d[1]; const abs = (x: bigint) => (x < 0n ? -x : x); return abs(diff) * 2n * 10n ** BigInt(dec) <= abs(den); })();
      const shown = left.slice(nums[k].index!).trim() + " = " + said;
      out.push({ shown, said, code: r ? decimal(r, Math.max(dec, 2)) : "?", ok });
    }
  }
  return out;
}

/** The line under the paste box. */
export function sumsLine(lang: Lang, list: SumCheck[]): { text: string; ok: boolean } {
  if (!list.length) return { text: t(lang, "claude.sums.none"), ok: true };
  const bad = list.filter((x) => !x.ok);
  if (!bad.length) return { text: list.length === 1 ? t(lang, "claude.sums.ok1") : t(lang, "claude.sums.ok", { n: list.length }), ok: true };
  return { text: bad.map((x) => t(lang, "claude.sums.bad", { shown: "⁨" + x.shown + "⁩", code: "⁨" + x.code + "⁩" })).join(" "), ok: false };
}
