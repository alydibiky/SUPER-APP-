// W (Ali's OK W-U1–W-U5, 2026-12-06): the first-run wizard. Rust reads the laptop and judges each line
// (app/engine/src/hardware.rs), keeps the wizard's file and fetches the models one after the other through
// the Models desk (src-tauri/src/wizard.rs). Outside the app (previews, screenshots) a clearly labelled
// stand-in with the mock-up's laptop.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";
import type { ItemState } from "./models";

export type RowKey = "ram" | "gpu" | "gpu_mem" | "disk";
export interface Row { key: RowKey; mb: number | null; name: string | null; state: "ok" | "low" | "unknown"; need_mb: number | null }
export interface WizModel {
  id: string; name: string; job: string; size_mb: number; licence: string; note_en: string; note_ar: string;
  /** installed | downloading | paused | failed | missing */
  state: ItemState; have_mb: number; eta_s: number | null; error: string;
}
export interface WizardView { done: boolean; name: string; rows: Row[]; gpu_target_gb: number; models: WizModel[]; total_mb: number; queue: boolean }
export interface WizardFile { done: boolean; name: string; done_ms: number }

// ---- preview stand-in (not a real laptop): the mock-up's example, with the real model list's sizes ----
const PREVIEW_MODELS: WizModel[] = [
  { id: "jais", name: "Jais-3-MoVA-36B-A4B Q4_K_M", job: "EgyptianArabic", size_mb: 21_332, licence: "Apache-2.0", note_en: "Free, also for business use.", note_ar: "مجاني، وكمان للشغل التجاري.", state: "missing", have_mb: 0, eta_s: null, error: "" },
  { id: "brain", name: "Qwen3.8-Flash-Next GSQ-RCO IQ3_S + vision", job: "General", size_mb: 80_610, licence: "Qwen Community 1.0 (base model; the quant repo says Apache-2.0)", note_en: "Free for your own use. Not for a paid AI work-assistant product.", note_ar: "مجاني لاستخدامك الشخصي. مش لمنتج مساعد شغل مدفوع.", state: "missing", have_mb: 0, eta_s: null, error: "" },
];
let preview = { done: false, name: "", gpu_mb: 4096, models: PREVIEW_MODELS.map((m) => ({ ...m })), queue: false };

/** Preview only: put the stand-in in a state for the screenshots. */
export function previewWizard(p: Partial<{ done: boolean; name: string; gpu_mb: number; have: number[]; queue: boolean }>): void {
  preview = { ...preview, ...p };
  if (p.have) preview.models = preview.models.map((m, i) => {
    const have = p.have![i] ?? 0;
    const state: ItemState = have >= m.size_mb ? "installed" : have > 0 ? (p.queue ? "downloading" : "paused") : "missing";
    return { ...m, have_mb: Math.min(have, m.size_mb), state, eta_s: state === "downloading" ? Math.round(((m.size_mb - have) * 1_048_576) / 25_000_000) : null };
  });
}

function previewView(): WizardView {
  const left = preview.models.filter((m) => m.state !== "installed").reduce((s, m) => s + m.size_mb - m.have_mb, 0);
  const ok = (have: number, want: number) => (have * 100 >= want * 98 ? "ok" : "low");
  return {
    done: preview.done, name: preview.name, gpu_target_gb: 64, queue: preview.queue, models: preview.models,
    total_mb: preview.models.reduce((s, m) => s + m.size_mb, 0),
    rows: [
      { key: "ram", mb: 131_072, name: null, state: ok(131_072, 96 * 1024), need_mb: 96 * 1024 },
      { key: "gpu", mb: null, name: "AMD Radeon(TM) 8060S Graphics", state: "ok", need_mb: null },
      { key: "gpu_mem", mb: preview.gpu_mb, name: null, state: ok(preview.gpu_mb, 64 * 1024), need_mb: 64 * 1024 },
      { key: "disk", mb: 612 * 1024, name: null, state: 612 * 1024 >= left + Math.floor(left / 10) ? "ok" : "low", need_mb: left + Math.floor(left / 10) },
    ],
  };
}

export async function wizardView(): Promise<WizardView> {
  if (inTauri()) return invoke<WizardView>("wizard_view");
  return previewView();
}
export async function wizardSave(name: string, done: boolean): Promise<WizardFile> {
  if (inTauri()) return invoke<WizardFile>("wizard_save", { name, done });
  preview.name = name.trim().split(/\s+/).join(" ").slice(0, 60);
  preview.done = done;
  return { done, name: preview.name, done_ms: done ? Date.now() : 0 };
}
/** W-U3: only after Ali's tap. The Arabic model first, then the big brain. */
export async function wizardDownload(): Promise<void> {
  if (inTauri()) return invoke("wizard_download");
  preview.queue = true;
}
export async function wizardPause(): Promise<boolean> {
  if (inTauri()) return invoke<boolean>("wizard_pause");
  const was = preview.queue;
  preview.queue = false;
  preview.models = preview.models.map((m): WizModel => (m.state === "downloading" ? { ...m, state: "paused", eta_s: null } : m));
  return was;
}
/** Preview only: move the stand-in download forward (the screen polls). */
export function previewWizardTick(): void {
  if (!preview.queue) return;
  const i = preview.models.findIndex((m) => m.state !== "installed");
  if (i < 0) { preview.queue = false; return; }
  const m = preview.models[i];
  const have = Math.min(m.size_mb, m.have_mb + 1500);
  preview.models[i] = { ...m, have_mb: have, state: have >= m.size_mb ? "installed" : "downloading", eta_s: Math.round(((m.size_mb - have) * 1_048_576) / 25_000_000) };
}
// screenshots: `window.__previewWizard = true` shows the wizard; `__previewWizardInit` sets the stand-in first
if (!inTauri() && typeof window !== "undefined") {
  const w = window as unknown as { __previewWizardInit?: Parameters<typeof previewWizard>[0]; __previewWizardSet?: typeof previewWizard };
  if (w.__previewWizardInit) previewWizard(w.__previewWizardInit);
  w.__previewWizardSet = previewWizard;
}

// IN3 (Ali 2026-12-10 "do what's best"): which drive holds the models. Rust lists the fixed drives and decides
// (src-tauri/src/models_place.rs); the change is allowed only before any model has a byte on disk.
export interface Drive { root: string; free_mb: number | null; room: boolean; current: boolean }
export interface Places { current: string; need_mb: number; drives: Drive[]; can_change: boolean; why: "" | "has_models" | "no_other" }
let previewRoot = "C:\\";
export async function wizardPlaces(): Promise<Places> {
  if (inTauri()) return invoke<Places>("wizard_places");
  const total = preview.models.reduce((s, m) => s + m.size_mb, 0);
  const need = total + Math.floor(total / 10);
  const drives = [{ root: "C:\\", free_mb: 612 * 1024 }, { root: "D:\\", free_mb: 900 * 1024 }, { root: "E:\\", free_mb: 40 * 1024 }]
    .map((d) => ({ ...d, room: d.free_mb >= need, current: d.root === previewRoot }));
  const has = preview.models.some((m) => m.state !== "missing" || m.have_mb > 0);
  const other = drives.some((d) => !d.current && d.room);
  return { current: previewRoot + "Users\\Ali\\AppData\\Roaming\\Super App\\models", need_mb: need, drives,
    can_change: !has && other, why: has ? "has_models" : other ? "" : "no_other" };
}
/** Saves the drive and restarts the app (the wizard reopens on the models screen). */
export async function wizardSetPlace(root: string): Promise<string> {
  try { localStorage.setItem("sa_wiz_step", "2"); } catch { /* private mode */ }
  if (inTauri()) return invoke<string>("wizard_set_place", { root });
  previewRoot = root;
  return root + "SuperApp\\models";
}
