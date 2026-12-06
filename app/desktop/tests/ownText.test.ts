// DOC-U5 (U2, U3, U5, U8): the lines for your own files. Numbers come from Python; these lines must show them
// exactly and add up. A 10,000-case generator (plus a held-out set) checks the result-card lines.
import py from "../../sidecar/files/own_files.py?raw";
import { describe, expect, it } from "vitest";
import type { OwnDetail } from "../src/attach";
import type { ToolNote } from "../src/chat";
import { chipLine, kindCount, ownDone, ownLines, typeLines, useFilesAsk } from "../src/ownText";

const clean = (s: string) => s.replace(/[⁨⁩]/g, "");
const note = (output: string, ok = false, input = ""): ToolNote => ({ tool: "own_file", ok, input, output });

describe("own files: chips and the ask", () => {
  it("a folder chip reads like Ali's example", () => {
    expect(clean(chipLine("en", { id: 1, name: "Invoices Nov", kind: "folder", size: 1, files: 12, pages: 17, counts: [["pdf", 12]] }))).toBe("📁 Invoices Nov · 12 PDFs · 17 pages");
    expect(clean(chipLine("en", { id: 2, name: "Site photos", kind: "folder", size: 1, files: 8, counts: [["image", 8]] }))).toBe("📁 Site photos · 8 pictures");
    expect(clean(chipLine("en", { id: 3, name: "Terms.pdf", kind: "pdf", size: 1, files: 1, pages: 1 }))).toBe("Terms.pdf · 1 page");
    expect(clean(chipLine("en", { id: 4, name: "Big", kind: "folder", size: 1, files: 200, more: true, counts: [["pdf", 150], ["docx", 30], ["text", 10], ["other", 10]] }))).toBe("📁 Big · 150 PDFs, 30 Word files, 10 text files, … · only the first 200 files, by name");
    expect(kindCount("en", "weird", 1)).toBe("1 other file");
    expect(kindCount("en", "pdf", 1200)).toBe("1,200 PDFs");
  });
  it("U3: the type table names every kind, and says plainly what can't be opened", () => {
    const l = typeLines("en");
    expect(l).toHaveLength(7);
    expect(l.join("\n")).toMatch(/can't open it yet/);
    expect(l.join("\n")).not.toMatch(/\{\w+\}/);
  });
  it("U5: the ask lists the files found and how many will be used", () => {
    const u = useFilesAsk("en", { id: 1, why: "use_files", purpose: "Documents/Super App", code: "", files: [["Quote Al-Sayer.pdf", 32_898], ["Terms.pdf", 41_200]] });
    expect(u.title).toContain("Documents/Super App");
    expect(u.files.map(clean)).toEqual(["Quote Al-Sayer.pdf · 0.0 MB", "Terms.pdf · 0.0 MB"]);
    expect(u.yes).toBe("Use these 2");
    expect(useFilesAsk("en", { id: 1, why: "use_files", purpose: "", code: "", files: [["a.pdf", 1]] }).yes).toBe("Use this file");
  });
});

describe("own files: result cards (U8)", () => {
  const made = (name: string, pages: number, kind = "pdf") => ({ name, path: "", kind, size: 1, pages, pictures: [], office: "" });
  it("R1: every change is listed with how many times", () => {
    const o: OwnDetail = { op: "replace", made: [made("Letter (edited).docx", 0, "docx")], from: [], filled: [], left_empty: [], changes: [["5 days", "7 days", 1], ["6,000.000", "8,400.000", 1], ["6,350.000", "8,750.000", 1]] };
    const l = ownLines("en", o);
    expect(clean(l.info)).toBe("New copy · 3 changes: “5 days” → “7 days”, “6,000.000” → “8,400.000”, “6,350.000” → “8,750.000” · your file was not changed");
    expect(l.check).toMatch(/Only these changes/);
  });
  it("R2: filled and left-empty boxes, Arabic kept as typed", () => {
    const o: OwnDetail = { op: "fill", made: [made("KOC (filled).pdf", 1)], from: [], filled: [["Client", "مجموعة الساير"], ["Crane", "LTM 1100"], ["Date", "06/12/2026"]], left_empty: ["Permit no.", "Signature"], changes: [] };
    expect(clean(ownLines("en", o).info)).toBe("New copy · 3 of 5 boxes filled: Client = مجموعة الساير · Crane = LTM 1100 · Date = 06/12/2026 · left empty: Permit no., Signature");
  });
  it("R3: split and merge page counts add up", () => {
    const split: OwnDetail = { op: "split", made: [made("part 1.pdf", 4), made("part 2.pdf", 8)], from: [["Fleet brochure.pdf", 12]], filled: [], left_empty: [], changes: [] };
    expect(clean(ownLines("en", split).info)).toBe("2 new files · 4 + 8 = 12 pages · your file was not changed");
    const pages = [1, 1, 2, 1, 3, 1, 1, 2, 1, 1, 1, 2];
    const merge: OwnDetail = { op: "merge", made: [made("Invoices Nov (merged).pdf", 17)], from: pages.map((p, i) => [`f${i}.pdf`, p]), filled: [], left_empty: [], changes: [] };
    expect(clean(ownLines("en", merge).info)).toBe("New copy · 17 pages = 12 files (1+1+2+1+3+1+1+2+1+1+1+2) · your 12 files were not changed");
  });
  it("every refusal own_files.py or own_tool.rs can give has plain words, never a placeholder or a path", () => {
    const codes = new Set([...py.matchAll(/Refused\(f?"([a-z_]+)/g)].map((m) => m[1]));
    ["not_given", "not_allowed", "no_file", "op", "files", "disk", "slow", "no_answer", "check_failed", "bad_spec", "failed"].forEach((c) => codes.add(c));
    expect(codes.size).toBeGreaterThan(25);
    for (const c of codes) {
      const l = ownDone("en", note("refused:" + c));
      expect(l, c).not.toMatch(/\{\w+\}|undefined|null|[A-Z]:\\|\//);
      expect(l, c).toMatch(/^📂/);
    }
    expect(ownDone("en", note("refused:not_given"))).toMatch(/📎/);
    expect(ownDone("en", note("refused:check_failed"))).toMatch(/deleted/);
    expect(clean(ownDone("en", note("read", true, "read: Terms.pdf")))).toBe("📂 Read: read: Terms.pdf");
  });
});

// ---- 10,000 random result cards: the numbers shown are exactly the ones Python gave, and they add up ----
function rng(seed: number) { let s = seed >>> 0 || 1; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }
const NAMES = ["Quote", "عرض سعر", "Invoice  Nov", "Letter Al‑Sayer", "Form 🏗️", "contract‏", "Fleet brochure"];
function card(seed: number): { o: OwnDetail; want: string[] } {
  const r = rng(seed);
  const pick = <T,>(a: T[]) => a[Math.floor(r() * a.length)];
  const op = pick(["merge", "split", "pages", "fill", "replace"]);
  const nm = () => pick(NAMES) + " " + Math.floor(r() * 1000) + ".pdf";
  if (op === "merge") {
    const from: [string, number][] = Array.from({ length: 2 + Math.floor(r() * 30) }, () => [nm(), 1 + Math.floor(r() * 40)]);
    const total = from.reduce((s, f) => s + f[1], 0);
    return { o: { op, made: [{ name: nm(), path: "", kind: "pdf", size: 1, pages: total, pictures: [], office: "" }], from, filled: [], left_empty: [], changes: [] }, want: [`${total.toLocaleString("en-US")} pages = ${from.length} files (${from.map((f) => f[1]).join("+")})`, `your ${from.length} files were not changed`] };
  }
  if (op === "split") {
    const parts = Array.from({ length: 2 + Math.floor(r() * 8) }, () => 1 + Math.floor(r() * 60));
    const total = parts.reduce((s, p) => s + p, 0);
    return { o: { op, made: parts.map((p) => ({ name: nm(), path: "", kind: "pdf", size: 1, pages: p, pictures: [], office: "" })), from: [[nm(), total]], filled: [], left_empty: [], changes: [] }, want: [`${parts.length} new files`, `${parts.join(" + ")} = ${total.toLocaleString("en-US")} pages`] };
  }
  if (op === "pages") {
    const p = 1 + Math.floor(r() * 300);
    return { o: { op, made: [{ name: nm(), path: "", kind: "pdf", size: 1, pages: p, pictures: [], office: "" }], from: [[nm(), p + Math.floor(r() * 5)]], filled: [], left_empty: [], changes: [] }, want: [p === 1 ? "1 page" : `${p.toLocaleString("en-US")} pages`] };
  }
  if (op === "fill") {
    const filled: [string, string][] = Array.from({ length: 1 + Math.floor(r() * 6) }, (_, i) => [`box${i}`, pick(["مجموعة الساير", "LTM 1100", "06/12/2026", "8,750.000 KWD", "  x  "])]);
    const empty = Array.from({ length: Math.floor(r() * 4) }, (_, i) => `empty${i}`);
    return { o: { op, made: [{ name: nm(), path: "", kind: "pdf", size: 1, pages: 1, pictures: [], office: "" }], from: [], filled, left_empty: empty, changes: [] }, want: [`${filled.length} of ${filled.length + empty.length} boxes filled`, ...filled.map(([k, v]) => `${k} = ${v}`), ...(empty.length ? ["left empty: " + empty.join(", ")] : [])] };
  }
  const changes: [string, string, number][] = Array.from({ length: 1 + Math.floor(r() * 5) }, (_, i) => [`old${i} ${pick(NAMES)}`, `new${i}`, 1 + Math.floor(r() * 4)]);
  const n = changes.reduce((s, c) => s + c[2], 0);
  return { o: { op, made: [{ name: nm(), path: "", kind: "docx", size: 1, pages: 0, pictures: [], office: "" }], from: [], filled: [], left_empty: [], changes }, want: [n === 1 ? "1 change" : `${n} changes`, ...changes.map(([a, b, c]) => `“${a}” → “${b}”` + (c > 1 ? ` ×${c}` : ""))] };
}
function runCards(start: number, n: number) {
  const bad: string[] = [];
  const shapes = new Set<string>();
  for (let seed = start; seed < start + n; seed++) {
    const { o, want } = card(seed);
    const l = clean(ownLines("en", o).info);
    // a shape: the job, how many of each part, the page counts, and which kinds of values and names it holds
    shapes.add([o.op, o.made.map((m) => m.pages).join("+"), o.from.map((f) => f[1]).join("+"), o.filled.map((f) => f[1].trim().slice(0, 3)).join(","), o.left_empty.length, o.changes.map((c) => c[0].split(" ")[1] + c[2]).join(",")].join("|"));
    const miss = want.filter((w) => !l.includes(w));
    if (miss.length || /\{\w+\}|undefined|NaN/.test(l)) bad.push(`seed ${seed}: ${miss[0] ?? "placeholder"} in "${l.slice(0, 120)}"`);
  }
  return { bad, shapes: shapes.size };
}
describe("own files: 10,000 result cards", () => {
  it("10,000 cases: every number and name shown exactly", () => {
    const r = runCards(1, 10_000);
    console.info(`own cards 10k: ${r.bad.length} wrong, shapes ${r.shapes} (${(r.shapes / 100).toFixed(1)} %)`);
    expect(r.bad.slice(0, 5)).toEqual([]);
    expect(r.shapes / 10_000).toBeGreaterThanOrEqual(0.6);
  });
  it("held-out 2,500 (new seeds)", () => {
    expect(runCards(7_700_001, 2_500).bad.slice(0, 5)).toEqual([]);
  });
});
