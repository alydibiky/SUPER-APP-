// Design studio ↔ the laptop (src-tauri/src/studio.rs). Outside the app (preview, tests) it plays the agreed example.
import { HOME_SYSTEM, PREVIEW_HOME } from "../home/sayIt";
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "../engine";
import type { Msg } from "./ai";

/** The preview's "model": the agreed L-shaped kitchen, oak doors, as JSON (with a sentence around it, like a model). */
export const PREVIEW_ANSWER = `Here is a layout:
{"title":"L-shaped kitchen","room":{"a":3200,"b":2400,"shape":"L"},"front":"oak18","carcass":"white18",
 "wallA":[{"kind":"sink","w":600},{"kind":"drawers","w":800,"drawers":3},{"kind":"base","w":600},{"kind":"base","w":600},{"kind":"base","w":600},
          {"kind":"wall","w":600},{"kind":"wall","w":800},{"kind":"wall","w":600}],
 "wallB":[{"kind":"base","w":600},{"kind":"base","w":600},{"kind":"tall","w":600}],
 "island":{"kind":"drawers","w":1200,"drawers":2}}`;

export async function studioAsk(msgs: Msg[]): Promise<string> {
  if (inTauri()) return invoke<string>("studio_ask", { msgs });
  await new Promise((r) => setTimeout(r, 300));
  if (msgs[0]?.content === HOME_SYSTEM) return PREVIEW_HOME; // whole home "say it" (HV3) in the preview
  return PREVIEW_ANSWER;
}
const KEY = "sa_pv_studio";
const pv = (): Record<string, unknown> => { try { return JSON.parse(localStorage.getItem(KEY) ?? "{}"); } catch { return {}; } };
export async function studioSave(id: string, design: unknown): Promise<void> {
  if (inTauri()) return invoke("studio_save", { id, design });
  try { localStorage.setItem(KEY, JSON.stringify({ ...pv(), [id]: design })); } catch { /* private mode */ }
}
export async function studioLoad(id: string): Promise<unknown> {
  if (inTauri()) return invoke("studio_load", { id });
  const d = pv()[id]; if (!d) throw "not_found"; return d;
}
export async function studioList(): Promise<{ id: string; title: string | null }[]> {
  if (inTauri()) return invoke("studio_list");
  return Object.entries(pv()).map(([id, d]) => ({ id, title: (d as { title?: string }).title ?? null }));
}
/** Saves into Documents/Super App/Design (never replacing a file) and shows it; returns the file name. */
export async function studioExport(name: string, text: string): Promise<string> {
  if (inTauri()) return invoke<string>("studio_export", { name, text });
  return name;
}

/** Ali's own materials (RM1): kept on the laptop (studio/materials.json); preview keeps them in this browser. */
const MKEY = "sa_pv_studio_materials";
export async function studioMaterials(): Promise<unknown[]> {
  if (inTauri()) return invoke<unknown[]>("studio_materials");
  try { return JSON.parse(localStorage.getItem(MKEY) ?? "[]"); } catch { return []; }
}
export async function studioMaterialsSave(list: unknown[]): Promise<void> {
  if (inTauri()) return invoke("studio_materials_save", { list });
  try { localStorage.setItem(MKEY, JSON.stringify(list)); } catch { /* private mode */ }
}
/** RR1: a rendered picture (PNG data URL) saved into Documents/Super App/Design; returns the file name. */
export async function studioExportImage(name: string, dataUrl: string): Promise<string> {
  const b64 = dataUrl.slice(dataUrl.indexOf(",") + 1);
  if (inTauri()) return invoke<string>("studio_export_image", { name, b64 });
  return name;
}
