// Files organizer (OR1–OR4, LC8) ↔ the laptop (organize_desk.rs → sidecar/organizer/organizer.py, which decides and
// moves). Outside the app a stand-in plays the agreed Downloads example so the screen can be seen and tested.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";
import type { Msg } from "./studio/ai";

export interface Move { from: string; to: string; size: number; state?: string; why?: string }
export interface Plan { folder: string; moves: Move[]; skipped: { name: string; why: string }[]; total_bytes: number }
export interface Applied { moves: Move[]; log_id: string }
export interface DupGroup { sha256: string; size: number; keep: string; copies: { path: string; size: number }[] }
export interface Dups { folder: string; groups: DupGroup[]; total_bytes: number }

const base = (p: string) => p.split(/[\\/]/).pop() ?? p;
export const mb = (b: number) => (b / 1_000_000).toFixed(1) + " MB";

// ---- the stand-in (preview) ----------------------------------------------------------------------------------
const PV_DIR = "C:\\Users\\Ali\\Downloads";
const PV: [string, number][] = [["IMG_4471.jpg", 4_200_000], ["IMG_4472.jpg", 3_900_000], ["Sokhna site report.pdf", 1_800_000], ["Sokhna crane plan.dwg", 2_600_000],
  ["Invoice 1021.pdf", 300_000], ["Invoice 1022.pdf", 300_000], ["Invoice 1022 (1).pdf", 300_000], ["Terex AC 100 manual.pdf", 12_500_000], ["Terex AC 100 manual (1).pdf", 12_500_000],
  ["lesson-01.mp3", 6_600_000], ["lesson-01 copy.mp3", 6_600_000], ["setup.exe", 45_000_000]];
let pvFiles = new Map(PV.map(([n, s]) => [`${PV_DIR}\\${n}`, s]));
let pvLog: Move[] = [];
let pvBin: { path: string; size: number }[] = [];
export function resetOrganizePreview() { pvFiles = new Map(PV.map(([n, s]) => [`${PV_DIR}\\${n}`, s])); pvLog = []; pvBin = []; }
const PREVIEW_GROUPS = `{"groups":[{"name":"Sokhna site","files":["IMG_4471.jpg","IMG_4472.jpg","Sokhna site report.pdf","Sokhna crane plan.dwg"]},{"name":"Invoices","files":["Invoice 1021.pdf","Invoice 1022.pdf","Invoice 1022 (1).pdf"]},{"name":"Terex AC 100","files":["Terex AC 100 manual.pdf","Terex AC 100 manual (1).pdf"]},{"name":"Turkish lessons","files":["lesson-01.mp3","lesson-01 copy.mp3"]}]}`;

function preview(req: Record<string, unknown>): unknown {
  const cmd = req.cmd as string;
  if (cmd === "plan") {
    const g = ((req.rule as { groups?: Record<string, string> })?.groups) ?? {};
    const moves = [...pvFiles].filter(([p]) => p.startsWith(PV_DIR + "\\") && !p.slice(PV_DIR.length + 1).includes("\\") && g[base(p)])
      .map(([p, size]) => ({ from: p, to: `${PV_DIR}\\${g[base(p)].replace(/[\\/:*?"<>|]/g, "").trim()}\\${base(p)}`, size }));
    return { folder: PV_DIR, moves, skipped: [], total_bytes: moves.reduce((s, m) => s + m.size, 0) };
  }
  if (cmd === "apply") {
    const p = req.plan as Plan;
    pvLog = p.moves.map((m) => { const s = pvFiles.get(m.from)!; pvFiles.delete(m.from); pvFiles.set(m.to, s); return { ...m, state: "done" }; });
    return { moves: pvLog, log_id: "org-1.json" };
  }
  if (cmd === "undo") { let back = 0; for (const m of pvLog) if (m.state === "done") { const s = pvFiles.get(m.to)!; pvFiles.delete(m.to); pvFiles.set(m.from, s); m.state = "undone"; back++; } return { back, kept: [] }; }
  if (cmd === "undo_one") { const m = pvLog.find((x) => x.to === req.to && x.state === "done"); if (!m) return { back: 0, why: "not in this organizing" }; const s = pvFiles.get(m.to)!; pvFiles.delete(m.to); pvFiles.set(m.from, s); m.state = "undone"; return { back: 1 }; }
  if (cmd === "dups") {
    const pairs: [string, string][] = [["Invoice 1022.pdf", "Invoice 1022 (1).pdf"], ["Terex AC 100 manual.pdf", "Terex AC 100 manual (1).pdf"], ["lesson-01.mp3", "lesson-01 copy.mp3"]];
    const find = (n: string) => [...pvFiles.keys()].find((p) => base(p) === n);
    const groups = pairs.map(([a, b]) => ({ a: find(a), b: find(b) })).filter((x) => x.a && x.b).map((x) => ({ sha256: "pv", size: pvFiles.get(x.a!)!, keep: x.a!, copies: [{ path: x.b!, size: pvFiles.get(x.b!)! }] }));
    return { folder: PV_DIR, groups, total_bytes: groups.reduce((s, g) => s + g.copies[0].size, 0) };
  }
  if (cmd === "trash") { const chosen = req.chosen as string[]; pvBin = chosen.map((p) => ({ path: p, size: pvFiles.get(p) ?? 0 })); chosen.forEach((p) => pvFiles.delete(p)); return { trashed: pvBin, skipped: [], log_id: "del-1.json" }; }
  if (cmd === "restore") { pvBin.forEach((b) => pvFiles.set(b.path, b.size)); const back = pvBin.length; pvBin = []; return { back, kept: [] }; }
  return null;
}

async function call<T>(req: Record<string, unknown>): Promise<T> { return inTauri() ? invoke<T>("organize", { req }) : (preview(req) as T); }
export const orgPlaces = (): Promise<string[]> => (inTauri() ? invoke<string[]>("organize_places") : Promise.resolve([PV_DIR, "C:\\Users\\Ali\\Desktop", "C:\\Users\\Ali\\Documents"]));
export const orgPlan = (folder: string, groups: Record<string, string>) => call<Plan>({ cmd: "plan", folder, rule: { by: "groups", groups } });
export const orgApply = (plan: Plan) => call<Applied>({ cmd: "apply", plan });
export const orgUndo = (log_id: string) => call<{ back: number; kept: { file: string; why: string }[] }>({ cmd: "undo", log_id });
export const orgUndoOne = (log_id: string, to: string) => call<{ back: number; why?: string }>({ cmd: "undo_one", log_id, to });
export const orgDups = (folder: string) => call<Dups>({ cmd: "dups", folder });
export const orgTrash = (plan: Dups, chosen: string[]) => call<{ trashed: { path: string; size: number }[]; skipped: { path: string; why: string }[]; log_id: string }>({ cmd: "trash", plan, chosen });
export const orgRestore = (log_id: string) => call<{ back: number; kept: { path: string; why: string }[] }>({ cmd: "restore", log_id });
/** The files directly in a folder (names only), for the AI: a plan by type lists them all. */
export async function orgNames(folder: string): Promise<{ name: string; size: number }[]> {
  if (!inTauri()) return [...pvFiles].filter(([p]) => p.startsWith(PV_DIR + "\\") && !p.slice(PV_DIR.length + 1).includes("\\")).map(([p, size]) => ({ name: base(p), size }));
  const p = await invoke<Plan>("organize", { req: { cmd: "plan", folder, rule: { by: "type" } } });
  return p.moves.map((m) => ({ name: base(m.from), size: m.size }));
}

// ---- OR1: the AI suggests groups; code reads its answer strictly ------------------------------------------------
export function groupMessages(names: string[]): Msg[] {
  return [
    { role: "system", content: `You sort a folder's files into groups by what they are about: a project or site, a machine or model, or the same kind of thing (invoices, lesson audio). Answer with ONE JSON object and nothing else: {"groups":[{"name":"<short folder name>","files":["<exact file name>", …]}]}. Use the exact file names given. Leave out any file you aren't sure about (it stays where it is). At most 12 groups.` },
    { role: "user", content: `Files:\n${names.slice(0, 600).join("\n")}` },
  ];
}
/** The AI's answer → file → group. Unknown files are dropped, a file in two groups keeps the first, empty names drop. */
export function parseGroups(answer: string, names: string[]): Record<string, string> {
  const s = answer.indexOf("{"), e = answer.lastIndexOf("}");
  if (s < 0 || e <= s) return {};
  let v: unknown;
  try { v = JSON.parse(answer.slice(s, e + 1)); } catch { return {}; }
  const out: Record<string, string> = {};
  const have = new Set(names);
  for (const g of (v as { groups?: { name?: unknown; files?: unknown }[] })?.groups ?? []) {
    const name = typeof g?.name === "string" ? g.name.trim().slice(0, 60) : "";
    if (!name || !Array.isArray(g.files)) continue;
    for (const f of g.files) if (typeof f === "string" && have.has(f) && !(f in out)) out[f] = name;
  }
  return out;
}
export async function orgAsk(names: string[]): Promise<Record<string, string>> {
  const answer = inTauri() ? await invoke<string>("organize_ask", { msgs: groupMessages(names) }) : PREVIEW_GROUPS;
  return parseGroups(answer, names);
}
