// Answers written like Claude's (Ali, 2026-12-10: "look how it writes, I want it like Claude"): the AI writes Markdown
// (**bold**, # headings, - lists, | tables |, `code`); this turns it into real bold, headings, lists and tables.
// Safety: it only ever builds React elements from plain text, never HTML from the answer, so "<script>" or an
// "onerror=" inside an answer is shown as text and can never run. Links show their text (the address on hover) and
// do not navigate the app's window. Unfinished marks while the answer streams ("**bol") stay as typed.
import { Fragment, type ReactNode } from "react";

export type Block =
  | { k: "p"; lines: string[] }
  | { k: "h"; level: number; text: string }
  | { k: "list"; ordered: boolean; items: { text: string; depth: number; n?: number }[] }
  | { k: "table"; head: string[]; align: ("l" | "c" | "r")[]; rows: string[][] }
  | { k: "code"; lang: string; text: string }
  | { k: "quote"; lines: string[] }
  | { k: "hr" };

const LIST = /^(\s*)([-*+•]|\d{1,3}[.)])\s+(.*)$/;
const RULE = /^\s*\|?\s*:?-{2,}:?\s*(\|\s*:?-{2,}:?\s*)*\|?\s*$/;
const isRow = (l: string) => /^\s*\|.*\|\s*$/.test(l) || (l.includes("|") && /^\s*\|/.test(l));
const cells = (l: string) => {
  const t = l.trim().replace(/^\|/, "").replace(/\|$/, "");
  return t.split(/(?<!\\)\|/).map((c) => c.trim().replace(/\\\|/g, "|"));
};

/** Text → blocks. Every line of the text ends up in exactly one block (nothing is dropped). */
export function blocks(src: string): Block[] {
  // invisible direction marks at a line's start (common in Arabic text) don't change what the line is: a "‏```" is
  // still a code fence (found by the HARD generator). They are dropped only there; the words keep theirs.
  const lines = src.replace(/\r\n?/g, "\n").split("\n").map((l) => l.replace(/^[\s\u200E\u200F\u202A-\u202E\u2066-\u2069\uFEFF]+/, (lead) => lead.replace(/[\u200E\u200F\u202A-\u202E\u2066-\u2069\uFEFF]/g, "")));
  const out: Block[] = [];
  let i = 0;
  while (i < lines.length) {
    const l = lines[i];
    if (!l.trim()) { i++; continue; }
    const fence = /^\s*(```|~~~)\s*([\w+-]*)\s*$/.exec(l);
    if (fence) {
      const body: string[] = [];
      i++;
      while (i < lines.length && !new RegExp("^\\s*" + fence[1] + "\\s*$").test(lines[i])) body.push(lines[i++]);
      i++; // the closing fence (or the end while it streams)
      out.push({ k: "code", lang: fence[2], text: body.join("\n") });
      continue;
    }
    const h = /^\s{0,3}(#{1,6})\s+(.*?)\s*#*\s*$/.exec(l);
    if (h) { out.push({ k: "h", level: h[1].length, text: h[2] }); i++; continue; }
    if (/^\s{0,3}([-*_])(\s*\1){2,}\s*$/.test(l)) { out.push({ k: "hr" }); i++; continue; }
    if (isRow(l) && i + 1 < lines.length && RULE.test(lines[i + 1]) && lines[i + 1].includes("-")) {
      const head = cells(l);
      const align = cells(lines[i + 1]).map((c) => (c.startsWith(":") && c.endsWith(":") ? "c" : c.endsWith(":") ? "r" : "l") as "l" | "c" | "r");
      const rows: string[][] = [];
      i += 2;
      while (i < lines.length && lines[i].trim() && isRow(lines[i])) rows.push(cells(lines[i++]));
      out.push({ k: "table", head, align, rows });
      continue;
    }
    if (/^\s*>/.test(l)) {
      const q: string[] = [];
      while (i < lines.length && /^\s*>/.test(lines[i])) q.push(lines[i++].replace(/^\s*>\s?/, ""));
      out.push({ k: "quote", lines: q });
      continue;
    }
    const m = LIST.exec(l);
    if (m) {
      const ordered = /\d/.test(m[2]);
      const items: { text: string; depth: number; n?: number }[] = [];
      while (i < lines.length) {
        const x = LIST.exec(lines[i]);
        if (x && /\d/.test(x[2]) === ordered) {
          items.push({ text: x[3], depth: Math.min(3, Math.floor(x[1].replace(/\t/g, "  ").length / 2)), n: ordered ? parseInt(x[2], 10) : undefined });
          i++;
        } else if (lines[i].trim() && /^\s{2,}\S/.test(lines[i]) && items.length) {
          items[items.length - 1].text += "\n" + lines[i++].trim(); // a wrapped line of the item above
        } else break;
      }
      out.push({ k: "list", ordered, items });
      continue;
    }
    const p: string[] = [];
    while (i < lines.length && lines[i].trim() && !LIST.test(lines[i]) && !/^\s{0,3}#{1,6}\s/.test(lines[i]) && !/^\s*(```|~~~)/.test(lines[i]) && !/^\s*>/.test(lines[i])
      && !(isRow(lines[i]) && i + 1 < lines.length && RULE.test(lines[i + 1]))) p.push(lines[i++]);
    if (p.length === 0) p.push(lines[i++]); // never stuck on an odd line
    out.push({ k: "p", lines: p });
  }
  return out;
}

type Span = { t: "text" | "b" | "i" | "code" | "s" | "link"; text: string; href?: string; kids?: Span[] };

/** One line → spans. Bold/italic only when the marks open and close like words ("5 * 3 * 2" stays maths). */
export function inline(s: string): Span[] {
  const out: Span[] = [];
  let buf = "";
  const flush = () => { if (buf) { out.push({ t: "text", text: buf }); buf = ""; } };
  let i = 0;
  while (i < s.length) {
    const rest = s.slice(i);
    let m: RegExpExecArray | null;
    if ((m = /^`([^`\n]+)`/.exec(rest))) { flush(); out.push({ t: "code", text: m[1] }); i += m[0].length; continue; }
    if ((m = /^(\*\*|__)(?=\S)([\s\S]*?\S)\1(?!\1)/.exec(rest)) && !(m[1] === "__" && /\w/.test(s[i - 1] ?? ""))) {
      flush(); out.push({ t: "b", text: m[2], kids: inline(m[2]) }); i += m[0].length; continue;
    }
    if ((m = /^~~(?=\S)([\s\S]*?\S)~~/.exec(rest))) { flush(); out.push({ t: "s", text: m[1], kids: inline(m[1]) }); i += m[0].length; continue; }
    if ((m = /^([*_])(?=[^\s*_])([^*_\n]*?[^\s*_])\1(?![*_\w])/.exec(rest)) && !/[\w*]/.test(s[i - 1] ?? "") && !/^\d/.test(m[2])) {
      flush(); out.push({ t: "i", text: m[2], kids: inline(m[2]) }); i += m[0].length; continue;
    }
    if ((m = /^\[([^\]\n]+)\]\((https?:\/\/[^\s)]+)\)/.exec(rest))) { flush(); out.push({ t: "link", text: m[1], href: m[2] }); i += m[0].length; continue; }
    buf += s[i];
    i++;
  }
  flush();
  return out;
}

/** What a reader sees, as plain text (tests: nothing lost, no marks left). */
export function plainOf(spans: Span[]): string {
  return spans.map((x) => (x.kids ? plainOf(x.kids) : x.text)).join("");
}

/** A stand-in for something drawn by the caller (a 📖 citation chip): private-use marks around its number, so the
 *  Markdown reader never sees the citation's own letters (a "*" or "|" in a book title can't become bold or a cell). */
export const tokenOf = (n: number) => `\uE000${n}\uE001`;
type Tok = ((n: number) => ReactNode) | undefined;
function withTokens(text: string, tok: Tok): ReactNode {
  if (!tok || !text.includes("\uE000")) return text;
  return text.split(/\uE000(\d+)\uE001/).map((x, j) => (j % 2 ? <Fragment key={j}>{tok(+x)}</Fragment> : x));
}

function Inline({ text, tok }: { text: string; tok?: Tok }) {
  const draw = (sp: Span[]): ReactNode[] => sp.map((x, k) => {
    if (x.t === "text") return <Fragment key={k}>{withTokens(x.text, tok)}</Fragment>;
    if (x.t === "b") return <strong key={k}>{draw(x.kids ?? [])}</strong>;
    if (x.t === "i") return <em key={k}>{draw(x.kids ?? [])}</em>;
    if (x.t === "s") return <s key={k}>{draw(x.kids ?? [])}</s>;
    if (x.t === "code") return <code key={k} className="md-code" dir="ltr">{withTokens(x.text, tok)}</code>;
    return <span key={k} className="md-link" title={x.href}>{withTokens(x.text, tok)}</span>;
  });
  return <>{draw(inline(text))}</>;
}

const Lines = ({ lines, tok }: { lines: string[]; tok?: Tok }) => <>{lines.map((l, j) => <Fragment key={j}>{j > 0 && <br />}<Inline text={l} tok={tok} /></Fragment>)}</>;

/** The answer, drawn. `caret` goes after the last block while it streams. */
export function Markdown({ text, caret, className, tok }: { text: string; caret?: ReactNode; className?: string; tok?: Tok }) {
  const bs = blocks(text);
  return (
    <div className={"md" + (className ? " " + className : "")} dir="auto" data-testid="md-answer">
      {bs.map((b, k) => {
        const last = k === bs.length - 1 ? caret : null;
        switch (b.k) {
          case "h": { const H = (["h3", "h3", "h4", "h5", "h6", "h6"] as const)[b.level - 1]; return <H key={k} dir="auto"><Inline text={b.text} tok={tok} />{last}</H>; }
          case "hr": return <hr key={k} />;
          case "code": return <pre key={k} className="md-pre" dir="ltr"><code>{withTokens(b.text, tok)}</code>{last}</pre>;
          case "quote": return <blockquote key={k} dir="auto"><Lines lines={b.lines} tok={tok} />{last}</blockquote>;
          case "table": return (
            <div key={k} className="md-tablewrap">
              <table className="md-table">
                <thead><tr>{b.head.map((c, j) => <th key={j} className={"al-" + (b.align[j] ?? "l")} dir="auto"><Inline text={c} tok={tok} /></th>)}</tr></thead>
                <tbody>{b.rows.map((r, ri) => <tr key={ri}>{b.head.map((_, j) => <td key={j} className={"al-" + (b.align[j] ?? "l")} dir="auto"><Inline text={r[j] ?? ""} tok={tok} /></td>)}</tr>)}</tbody>
              </table>{last}
            </div>
          );
          case "list": {
            const L = b.ordered ? "ol" : "ul";
            return <L key={k} start={b.ordered ? b.items[0]?.n : undefined}>{b.items.map((it, j) => <li key={j} dir="auto" className={it.depth ? "d" + it.depth : undefined}><Lines lines={it.text.split("\n")} tok={tok} />{j === b.items.length - 1 && last}</li>)}</L>;
          }
          default: return <p key={k} dir="auto"><Lines lines={b.lines} tok={tok} />{last}</p>;
        }
      })}
      {bs.length === 0 && caret}
    </div>
  );
}
