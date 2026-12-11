// LC6 (Ali's NO1): files in the app like Notion ↔ the laptop (organize_desk.rs files_rows / files_set). Every file is a
// row with Project, Crane, Type, Date and Tags; Type and Date come from the file, the rest from the AI or Ali.
// The files stay where they are. Outside the app a stand-in plays the Sokhna example.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";
import type { Msg } from "./studio/ai";

export interface Props { project: string; crane: string; tags: string[]; by: string }
export interface Row { path: string; name: string; size: number; modified_ms: number; kind: string; props: Props }

const E = (): Props => ({ project: "", crane: "", tags: [], by: "" });
const day = (d: string) => Date.parse(d + "T09:00:00Z");
let pv: Row[] = [
  ["Sokhna site report.pdf", "PDF", 1_800_000, "2026-12-08"], ["Sokhna crane plan.dwg", "Drawing", 2_600_000, "2026-12-07"], ["IMG_4471.jpg", "Image", 4_200_000, "2026-12-07"],
  ["Invoice 1021.pdf", "PDF", 300_000, "2026-12-05"], ["Terex AC 100 manual.pdf", "PDF", 12_500_000, "2026-11-20"], ["Ahmadi GC-15 lift plan.xlsx", "Spreadsheet", 90_000, "2026-12-09"],
].map(([n, k, s, d]) => ({ path: `C:\\Users\\Ali\\Documents\\${n}`, name: n as string, kind: k as string, size: s as number, modified_ms: day(d as string), props: E() }));
export function resetFilesPreview() { pv = pv.map((r) => ({ ...r, props: E() })); }

export async function filesRows(folder: string): Promise<Row[]> { return inTauri() ? invoke<Row[]>("files_rows", { folder }) : pv.map((r) => ({ ...r, props: { ...r.props, tags: [...r.props.tags] } })); }
export async function filesSet(folder: string, items: [string, Props][]): Promise<number> {
  if (inTauri()) return invoke<number>("files_set", { folder, items });
  for (const [p, x] of items) pv = pv.map((r) => (r.path === p ? { ...r, props: { ...x, tags: [...new Set(x.tags.map((t) => t.trim()).filter(Boolean))].slice(0, 8) } } : r));
  return items.length;
}

export function fillMessages(names: string[]): Msg[] {
  return [
    { role: "system", content: `For each file name, guess its project or site, the crane (make and model) if one is named, and up to 4 short tags. Answer with ONE JSON object and nothing else: {"files":[{"name":"<exact file name>","project":"…","crane":"…","tags":["…"]}]}. Use "" when you don't know. Never invent a crane that isn't in the name.` },
    { role: "user", content: names.slice(0, 300).join("\n") },
  ];
}
/** The AI's answer → props per file name (only names that exist; Ali's own values are never overwritten here). */
export function parseFill(answer: string, names: string[]): Record<string, Props> {
  const s = answer.indexOf("{"), e = answer.lastIndexOf("}");
  if (s < 0 || e <= s) return {};
  let v: unknown;
  try { v = JSON.parse(answer.slice(s, e + 1)); } catch { return {}; }
  const out: Record<string, Props> = {};
  const have = new Set(names);
  const str = (x: unknown, n: number) => (typeof x === "string" ? x.trim().slice(0, n) : "");
  for (const f of (v as { files?: Record<string, unknown>[] })?.files ?? []) {
    const name = typeof f?.name === "string" ? f.name : "";
    if (!have.has(name) || name in out) continue;
    const crane = str(f.crane, 60);
    out[name] = { project: str(f.project, 60), crane: crane && name.toLowerCase().includes(crane.split(" ")[0].toLowerCase()) ? crane : "", tags: Array.isArray(f.tags) ? f.tags.map((t) => str(t, 30)).filter(Boolean).slice(0, 4) : [], by: "ai" };
  }
  return out;
}
const PREVIEW_FILL = `{"files":[{"name":"Sokhna site report.pdf","project":"Sokhna port","crane":"","tags":["report"]},{"name":"Sokhna crane plan.dwg","project":"Sokhna port","crane":"","tags":["plan"]},{"name":"IMG_4471.jpg","project":"","crane":"","tags":["photo"]},{"name":"Invoice 1021.pdf","project":"","crane":"","tags":["invoice"]},{"name":"Terex AC 100 manual.pdf","project":"","crane":"Terex AC 100","tags":["manual"]},{"name":"Ahmadi GC-15 lift plan.xlsx","project":"Ahmadi GC-15","crane":"","tags":["lift plan"]}]}`;
export async function filesFill(names: string[]): Promise<Record<string, Props>> {
  const answer = inTauri() ? await invoke<string>("organize_ask", { msgs: fillMessages(names) }) : PREVIEW_FILL;
  return parseFill(answer, names);
}
