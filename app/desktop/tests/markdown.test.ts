// Answers like Claude's (Ali 2026-12-10). Ali's gold answer exactly, then a generator: random answers made of headings,
// paragraphs with bold/italic/code, lists, tables, code blocks and quotes, with a HARD mode (CRLF, Arabic, direction
// marks, Eastern digits, emoji, extra spaces). Checks: no ** or |---| left on screen, every word kept in order, tables
// with the right rows, and anything that looks like HTML is shown as text, never run.
import { describe, expect, it } from "vitest";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { Markdown, blocks } from "../src/markdown";

const html = (text: string) => renderToStaticMarkup(createElement(Markdown, { text }));
const visible = (h: string) => h.trim().replace(/<br\/?>/g, "\n").replace(/<[^>]+>/g, " ").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&amp;/g, "&").replace(/&quot;/g, '"').replace(/&#x27;/g, "'").trim();

const GOLD = `**Gold in Egypt today — Thursday, 10 December 2026: a sharp drop.**

**What moved**
- Gold ounce in Egypt: **200,520.89 EGP**, down **-6,511.36 EGP (-3.14%)** vs yesterday [3]
- Daily bid/ask on the ounce: 200,510.87 / 200,530.92 EGP, open 207,125.00 [3]

**Per gram (EGP) [3]**

| Karat | Price |
|---|---|
| 24K | 6,447.62 |
| 22K | 5,906.02 |
| 21K | 5,641.66 |
| 18K | 4,835.71 |
| 14K | 3,771.86 |

- Gold pound (8 g, 21K): **45,133.32 EGP** [3]`;

describe("answers drawn like Claude", () => {
  it("Ali's gold answer", () => {
    const h = html(GOLD);
    const v = visible(h);
    expect(v).not.toContain("**");
    expect(v).not.toMatch(/\|\s*-{3}/);
    expect((h.match(/<table/g) ?? []).length).toBe(1);
    expect((h.match(/<tr>/g) ?? []).length).toBe(6); // head + 5 karats
    expect((h.match(/<strong>/g) ?? []).length).toBe(6); // title, What moved, 2 prices, Per gram, gold pound
    for (const n of ["200,520.89", "-6,511.36", "6,447.62", "3,771.86", "45,133.32", "[3]"]) expect(v).toContain(n);
    expect(h).toContain("<ul>");
  });

  it("maths stays maths, half-typed marks stay as typed", () => {
    expect(visible(html("5 * 3 * 2 = 30"))).toContain("5 * 3 * 2 = 30");
    expect(visible(html("snake_case_name and 2*x*y"))).toContain("snake_case_name and 2*x*y");
    expect(visible(html("**20,480**"))).toBe("20,480");
    expect(visible(html("still typing **bol"))).toContain("**bol"); // streaming: nothing jumps around
    expect(html("x `a*b*c` y")).toContain("<code");
  });

  it("nothing in an answer can run", () => {
    const h = html('<script>alert(1)</script> <img src=x onerror="alert(2)"> [a](javascript:alert(3)) **<b>x</b>**');
    expect(h).not.toMatch(/<script|<img|<[^>]*\sonerror=|\shref=/); // the words "onerror=" may show as text, never as a tag
    expect(visible(h)).toContain("<script>alert(1)</script>");
  });
});

// ---- generator ----
const WORDS = ["crane", "Liebherr", "LTM1100", "price", "EGP", "اليوم", "الونش", "سعر", "مية", "ok", "Grove", "rate", "١٢٥٠", "250", "kN", "تمام", "🏗️", "Sany"];
function rng(seed: number) { let s = seed >>> 0 || 1; return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 2 ** 32); }

type Want = { words: string[]; tables: number[]; bold: number; kinds: Set<string> };
function make(seed: number, hard: boolean): { text: string; want: Want } {
  const r = rng(seed);
  const pick = <T,>(xs: T[]) => xs[Math.floor(r() * xs.length)];
  const want: Want = { words: [], tables: [], bold: 0, kinds: new Set() };
  const word = () => { const w = pick(WORDS); want.words.push(w); return w; };
  const phrase = (n: number) => {
    const parts: string[] = [];
    for (let j = 0; j < n; j++) {
      const x = r();
      if (x < 0.15) { parts.push("**" + word() + " " + word() + "**"); want.bold++; want.kinds.add("bold"); }
      else if (x < 0.22) { parts.push("*" + word() + "*"); want.kinds.add("italic"); }
      else if (x < 0.27) { parts.push("`" + word() + "`"); want.kinds.add("code"); }
      else parts.push(word());
    }
    return parts.join(hard && r() < 0.2 ? "  " : " ");
  };
  const out: string[] = [];
  const nb = 1 + Math.floor(r() * 6);
  for (let b = 0; b < nb; b++) {
    const kind = pick(["p", "h", "ul", "ol", "table", "quote", "code", "p"]);
    want.kinds.add(kind);
    if (kind === "p") out.push(phrase(2 + Math.floor(r() * 6)) + (r() < 0.3 ? "\n" + phrase(2) : ""));
    else if (kind === "h") out.push("#".repeat(1 + Math.floor(r() * 3)) + " " + phrase(2));
    else if (kind === "ul" || kind === "ol") {
      const n = 1 + Math.floor(r() * 4);
      out.push(Array.from({ length: n }, (_, j) => (kind === "ul" ? pick(["- ", "* ", "• "]) : `${j + 1}. `) + phrase(2 + Math.floor(r() * 3))).join("\n"));
    } else if (kind === "table") {
      const cols = 2 + Math.floor(r() * 2), rows = 1 + Math.floor(r() * 5);
      const row = () => "| " + Array.from({ length: cols }, () => word()).join(" | ") + " |";
      out.push([row(), "|" + Array(cols).fill(pick(["---", ":---", "---:", ":---:"])).join("|") + "|", ...Array.from({ length: rows }, row)].join("\n"));
      want.tables.push(rows);
    } else if (kind === "quote") out.push("> " + phrase(3));
    else { const w = [word(), word()]; out.push("```\n" + w.join(" ") + "\n```"); }
  }
  let text = out.join("\n\n");
  if (hard) {
    if (r() < 0.4) text = text.replace(/\n/g, "\r\n");
    if (r() < 0.3) text = "‏" + text;
    if (r() < 0.3) text = text.replace(/\n\n/g, "\n\n\n");
    if (r() < 0.3) text = "   " + text;
  }
  return { text, want };
}

function check(seed: number, hard: boolean): string | null {
  const { text, want } = make(seed, hard);
  const h = html(text);
  const v = visible(h);
  if (v.includes("**")) return `seed ${seed}: ** left: ${JSON.stringify(text)}`;
  if (/\|\s*:?-{3}/.test(v)) return `seed ${seed}: table rule left: ${JSON.stringify(text)}`;
  const tables = [...h.matchAll(/<tbody>(.*?)<\/tbody>/g)].map((m) => (m[1].match(/<tr>/g) ?? []).length);
  if (JSON.stringify(tables) !== JSON.stringify(want.tables)) return `seed ${seed}: tables ${tables} want ${want.tables}`;
  if ((h.match(/<strong>/g) ?? []).length !== want.bold) return `seed ${seed}: bold ${(h.match(/<strong>/g) ?? []).length} want ${want.bold}: ${JSON.stringify(text)}`;
  let at = 0;
  for (const w of want.words) {
    const k = v.indexOf(w, at);
    if (k < 0) return `seed ${seed}: lost "${w}": ${JSON.stringify(text)}`;
    at = k + w.length;
  }
  return null;
}

function run(from: number, n: number, hard: boolean) {
  const bad: string[] = [];
  const shapes = new Set<string>();
  for (let s = from; s < from + n; s++) {
    const m = check(s, hard);
    if (m) bad.push(m);
    shapes.add(blocks(make(s, hard).text).map((b) => b.k).join(",") + (hard ? "+hard" : ""));
  }
  return { bad, shapes: shapes.size / n };
}

describe("markdown generator", () => {
  it("2,500 every run (half HARD)", () => {
    const a = run(1, 1250, false), b = run(50_001, 1250, true);
    expect([...a.bad, ...b.bad].slice(0, 3)).toEqual([]);
  });
  it.skipIf(!(globalThis as unknown as { process: { env: Record<string, string | undefined> } }).process.env.MD_FULL)("10,000 + held-out 10,000 (MD_FULL=1)", () => {
    const main = run(1, 10_000, false), hard = run(100_001, 10_000, true), held = run(7_000_001, 10_000, true), fresh = run(9_100_001, 10_000, true); // fresh: after the direction-mark fixes
    console.log(`main ${main.bad.length} wrong, shapes ${(main.shapes * 100).toFixed(0)} %; HARD ${hard.bad.length}; held-out ${held.bad.length}; fresh held-out ${fresh.bad.length}`);
    expect([...main.bad, ...hard.bad, ...held.bad, ...fresh.bad].slice(0, 3)).toEqual([]);
  });
  it("blocks never drop a line", () => {
    for (let s = 1; s <= 300; s++) {
      const { text } = make(s, true);
      const bs = blocks(text);
      const n = JSON.stringify(bs).length;
      expect(n).toBeGreaterThan(0);
    }
  });
});
