// Library answers drawn like the chat's (Markdown) with their 📖 chips in place. 10,000 HARD answers + held-out
// 2,500: every citation becomes exactly one chip, in order, with its own title and page; no Markdown mark is left
// showing; a "*" or "|" or Arabic in a book title never changes the formatting; the words are all still there.
import { describe, expect, it } from "vitest";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { CitedAnswer } from "../src/LibAnswer";
import type { Citations } from "../src/library";

function rng(seed: number) { let s = seed >>> 0; return () => { s = (s * 1103515245 + 12345) >>> 0; return s / 2 ** 32; }; }
const TITLES = ["Liebherr LTM 1100 manual", "دليل الونش", "Crane | rigging guide", "Load *charts* 2024", "كتاب السلامة ـ الطبعة ٢", "Grove GMK5250L", "a_b_c notes"];
const WORDS = ["the", "boom", "length", "is", "rated", "load", "الحمولة", "المسموحة", "عند", "radius", "outrigger", "٤٠", "tons", "9.5 m"];
const PAGE = ["p.", "page", "ص.", "صفحة", "pp."];
const AR = "٠١٢٣٤٥٦٧٨٩";

function answer(r: () => number) {
  const pick = <T,>(a: T[]) => a[Math.floor(r() * a.length)];
  const cites: { title: string; page: string; raw: string }[] = [];
  const sentence = () => {
    let w = Array.from({ length: 3 + Math.floor(r() * 8) }, () => pick(WORDS)).join(" ");
    if (r() < 0.3) w = `**${w}**`;
    if (r() < 0.6) {
      const title = pick(TITLES), n = 1 + Math.floor(r() * 400);
      const page = r() < 0.25 ? String(n).replace(/\d/g, (d) => AR[+d]) : String(n);
      const raw = `[${title}, ${pick(PAGE)} ${page}]`;
      cites.push({ title, page: String(n), raw });
      w += (r() < 0.5 ? " " : "") + raw;
    }
    return w;
  };
  const blocks: string[] = [];
  const nb = 1 + Math.floor(r() * 5);
  for (let b = 0; b < nb; b++) {
    const k = r();
    if (k < 0.2) blocks.push("## " + sentence());
    else if (k < 0.45) blocks.push(Array.from({ length: 1 + Math.floor(r() * 4) }, (_, j) => (r() < 0.5 ? "- " : `${j + 1}. `) + sentence()).join("\n"));
    else if (k < 0.55) blocks.push("> " + sentence());
    else blocks.push(Array.from({ length: 1 + Math.floor(r() * 3) }, sentence).join(r() < 0.3 ? "\n" : " "));
  }
  let text = blocks.join(r() < 0.2 ? "\n\n\n" : "\n\n");
  if (r() < 0.15) text = text.replace(/\n/g, "\r\n");
  return { text, cites };
}

const chipsOf = (html: string) => [...html.matchAll(/<button[^>]*title="([^"]*)"[^>]*data-testid="cite-chip"[^>]*>([^<]*)<\/button>/g)].map((m) => ({ title: m[1], label: m[2] }));
const unesc = (s: string) => s.replace(/&quot;/g, '"').replace(/&#x27;/g, "'").replace(/&amp;/g, "&").replace(/&lt;/g, "<").replace(/&gt;/g, ">");

function run(seed0: number, n: number) {
  let wrong = 0; const bad: string[] = []; const shapes = new Set<string>();
  for (let c = 0; c < n; c++) {
    const r = rng(seed0 + c);
    const { text, cites } = answer(r);
    const html = renderToStaticMarkup(createElement(CitedAnswer, { lang: "en", text, citations: null as Citations | null, onOpen: () => {} }));
    const chips = chipsOf(html);
    const shown = unesc(html.replace(/<button[\s\S]*?<\/button>/g, "").replace(/<[^>]+>/g, ""));
    shapes.add(`${cites.length > 2 ? "many" : cites.length}|${/<h3/.test(html)}|${/<li/.test(html)}|${/<blockquote/.test(html)}|${/<strong/.test(html)}`);
    let ok = chips.length === cites.length && chips.every((ch, i) => unesc(ch.title) === cites[i].raw && unesc(ch.label).includes(cites[i].title) && unesc(ch.label).includes(cites[i].page));
    if (/\*\*|||^#|\n>/.test(shown)) ok = false;
    for (const w of text.replace(/\[[^\]]*\]/g, " ").replace(/\*\*|^#+ |^> |^- |^\d+\. /gm, " ").split(/\s+/).filter(Boolean)) if (!shown.includes(w)) ok = false;
    if (!ok) { wrong++; if (bad.length < 2) bad.push(JSON.stringify({ text, chips, shown })); }
  }
  return { wrong, bad, shapes: shapes.size };
}

describe("library answer as Markdown with 📖 chips", () => {
  it("exact example: a heading, a list and a title with a bar", () => {
    const html = renderToStaticMarkup(createElement(CitedAnswer, { lang: "en", text: "## Safe load\n- **40 t** at 9.5 m [Crane | rigging guide, p. 12]\n- 32 t at 12 m [دليل الونش, ص. ١٤]", citations: null, onOpen: () => {} }));
    expect(html).toContain("<h3");
    expect(html).toContain("<strong>40 t</strong>");
    expect(chipsOf(html).map((c) => unesc(c.label))).toEqual(["📖 Crane | rigging guide · p. 12", "📖 دليل الونش · p. 14"].map((x) => expect.stringContaining(x.split(" · ")[0].slice(3))) as unknown as string[]);
    expect(html).not.toContain("<td");
  });
  it("10,000 HARD answers: 0 wrong", () => {
    const r = run(1, 10_000);
    expect(r.bad).toEqual([]);
    expect(r.wrong).toBe(0);
    expect(r.shapes).toBeGreaterThanOrEqual(30);
  });
  it("held-out 2,500 (new seeds): 0 wrong", () => {
    const r = run(7_700_001, 2_500);
    expect(r.bad).toEqual([]);
    expect(r.wrong).toBe(0);
  });
});
