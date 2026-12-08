// Talks to the Rust Models desk (src-tauri/src/models.rs). Outside the app (browser previews and
// screenshots) a clearly labelled preview is used, built from the real model list and real sizes.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";
import catalog from "../../engine/catalog/team_p.json";

export type Job = "General" | "EgyptianArabic" | "Coding" | "Search" | "Photos" | "SecondOpinion";
export type ItemState = "loaded" | "loading" | "installed" | "downloading" | "failed" | "paused" | "missing";

export interface Item {
  id: string;
  name: string;
  jobs: Job[];
  helper_of: string | null;
  size_mb: number;
  licence: string;
  note_en: string;
  note_ar: string;
  pinned: boolean;
  state: ItemState;
  have_mb: number;
  eta_s: number | null;
  error: string;
}

export interface Plan {
  job: Job;
  model: string | null;
  why: "manual" | "best" | "fallback" | "";
  unload: string[];
  suggest: string | null;
  error: "" | "nothing_downloaded" | "manual_too_big" | "nothing_fits";
}

export interface Decision { at_ms: number; kind: string; model: string; detail: string }

export interface View { items: Item[]; plans: Plan[]; manual: string | null; log: Decision[]; preview?: boolean }

export async function getView(): Promise<View> {
  if (inTauri()) return invoke<View>("catalog_view");
  return previewView();
}

/** Only after Ali pressed Download in the ask-first box (size + licence shown). */
export async function startDownload(id: string): Promise<string | null> {
  if (!inTauri()) return null;
  try { await invoke("model_download", { id }); return null; } catch (e) { return String(e); }
}

export async function pauseDownload(id: string): Promise<void> {
  if (inTauri()) await invoke("model_download_pause", { id });
}

export async function pickModel(id: string | null): Promise<void> {
  if (inTauri()) await invoke("model_pick", { id });
}

export async function loadModel(id: string): Promise<void> {
  if (inTauri()) await invoke("model_load", { id });
}

export async function unloadModel(id: string): Promise<void> {
  if (inTauri()) await invoke("model_unload", { id });
}

const MB = 1024 * 1024;

/** The preview: real names, sizes and licences from the model list; the states are an example. */
export function previewView(): View {
  const states: Record<string, ItemState> = { brain: "loaded", search: "loaded", rerank: "installed", jais: "downloading", gemma: "installed", coder: "missing" };
  const items: Item[] = catalog.models.map((m) => {
    const size_mb = Math.ceil(m.files.reduce((a, f) => a + f.size, 0) / MB);
    const state = states[m.id] ?? "missing";
    const have_mb = state === "downloading" ? Math.floor(size_mb * 0.42) : state === "missing" ? 0 : size_mb;
    return {
      id: m.id, name: m.name, jobs: m.jobs as Job[], helper_of: (m as { helper_of?: string }).helper_of ?? null, size_mb,
      licence: m.licence, note_en: m.licence_note[0], note_ar: m.licence_note[1], pinned: m.pinned, state, have_mb,
      eta_s: state === "downloading" ? Math.ceil(((size_mb - have_mb) * MB) / (48 * MB)) : null, error: "",
    };
  });
  const p = (job: Job, model: string, why: Plan["why"], suggest: string | null = null): Plan => ({ job, model, why, unload: [], suggest, error: "" });
  const plans: Plan[] = [
    p("General", "brain", "best"), p("EgyptianArabic", "brain", "fallback", "jais"), p("Coding", "brain", "fallback", "coder"),
    p("Search", "search", "best"), p("Photos", "brain", "best"), p("SecondOpinion", "gemma", "best"),
  ];
  const log: Decision[] = [
    { at_ms: 4_000, kind: "download_started", model: "jais", detail: "" },
  ];
  return { items, plans, manual: null, log, preview: true };
}
