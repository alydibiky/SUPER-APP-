// S (Ali's OK S-U1–S-U5, 2026-12-06): strength tests. Rust makes the questions, runs them on this laptop's
// models (with and without tools), grades every answer by code and keeps the results
// (src-tauri/src/strength_store.rs). Outside the app (previews, screenshots) a clearly labelled stand-in.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export interface Cell { right: number; total: number }
export interface Table { cells: Cell[][] }
export interface ModelResult { model: string; with_tools: Table; without_tools: Table }
export interface Run { kind: "auto" | "compare"; at_ms: number; took_ms: number; models: string[]; version: string; seed: number; per_cell: number; finished: boolean; results: ModelResult[] }
export interface Progress { kind: string; done: number; total: number; model: string }
export interface StrengthView { latest: Run | null; compare: Run | null; stale: boolean; running: Progress | null; minutes: number; compare_minutes: number; models: string[] }

export const AREAS = ["maths", "arabic", "documents", "coding", "crane"] as const;
export type Area = (typeof AREAS)[number];

/** Builds a table from shares in % (4 questions a cell: 100 % = 4 of 4; used by the preview stand-in only). */
export function tableOf(pcts: number[][], per = 100): Table {
  return { cells: pcts.map((row) => row.map((p) => ({ right: p, total: per }))) };
}

let preview: { latest: Run | null; compare: Run | null; stale: boolean; running: Progress | null } = { latest: null, compare: null, stale: false, running: null };
const PREVIEW_MODELS = ["brain", "jais"];
/** Preview only: a finished run and a comparison, for the screenshots (not real results). */
export function previewSeed(stale = false): void {
  const at = Date.parse("2026-12-06T21:10:00");
  const t = (p: number[][]) => tableOf(p);
  preview = {
    stale, running: null,
    latest: { kind: "auto", at_ms: at, took_ms: 2_350_000, models: PREVIEW_MODELS, version: "0.1.0", seed: 1, per_cell: 4, finished: true, results: [
      { model: "auto", with_tools: t([[100, 98, 91, 74, 41], [97, 93, 85, 70, 55], [100, 96, 90, 82, 66], [99, 94, 83, 61, 38], [100, 97, 92, 80, 63]]),
        without_tools: t([[92, 70, 58, 44, 26], [95, 88, 70, 52, 31], [100, 94, 81, 60, 40], [97, 85, 66, 44, 25], [98, 82, 70, 55, 34]]) }] },
    compare: { kind: "compare", at_ms: at - 86_400_000, took_ms: 4_700_000, models: PREVIEW_MODELS, version: "0.1.0", seed: 2, per_cell: 4, finished: true, results: [
      { model: "brain", with_tools: t([[100, 98, 91, 74, 41], [90, 82, 70, 61, 40], [100, 96, 90, 82, 66], [99, 94, 83, 61, 38], [100, 97, 92, 80, 63]]), without_tools: t([[92, 70, 58, 44, 26], [88, 75, 60, 47, 30], [100, 94, 81, 60, 40], [97, 85, 66, 44, 25], [98, 82, 70, 55, 34]]) },
      { model: "jais", with_tools: t([[96, 88, 72, 50, 22], [97, 93, 85, 70, 55], [94, 85, 72, 58, 35], [80, 61, 40, 22, 10], [95, 86, 74, 60, 41]]), without_tools: t([[85, 60, 41, 25, 10], [95, 88, 70, 52, 31], [90, 78, 60, 41, 25], [70, 45, 28, 15, 5], [90, 75, 58, 40, 22]]) }] },
  };
}

const minutes = (perModel: number) => perModel * 40;
export async function strengthView(): Promise<StrengthView> {
  if (inTauri()) return invoke<StrengthView>("strength_view");
  return { ...preview, minutes: minutes(1), compare_minutes: minutes(PREVIEW_MODELS.length), models: PREVIEW_MODELS };
}
/** S-U3 / S-U4: the screen asked first. Errors: no_engine, no_models, running. */
export async function strengthRun(kind: "auto" | "compare"): Promise<void> {
  if (inTauri()) return invoke("strength_run", { kind });
  // preview: it walks through the answers; the real run happens on the laptop's models
  const total = 200 * (kind === "compare" ? PREVIEW_MODELS.length : 1);
  preview.running = { kind, done: 0, total, model: kind === "compare" ? PREVIEW_MODELS[0] : "auto" };
}
export async function strengthStop(): Promise<boolean> {
  if (inTauri()) return invoke<boolean>("strength_stop");
  const was = !!preview.running;
  preview.running = null;
  return was;
}
/** Preview only: move the stand-in run forward (the screen polls). */
export function previewTick(): void {
  if (preview.running) preview.running = { ...preview.running, done: Math.min(preview.running.total, preview.running.done + 37) };
}
if (!inTauri() && typeof window !== "undefined") (window as unknown as { __previewStrengthSeed?: typeof previewSeed }).__previewStrengthSeed = previewSeed;
