// PC control (PC1–PC5, LC4) ↔ the laptop (pc_desk.rs: the gate decides). Outside the app a stand-in plays the agreed
// example (rename the Sokhna photos by date) so the screen can be seen and tested.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export interface PcStep { do: string; path: string; to: string; app: string; text?: string; key?: string }
export interface Tick { n: number; state: string; why: string }
export interface Job { id: number; steps: PcStep[]; ticks: Tick[]; state: string; covered: number; asks_alone: number }
export interface Planned { job: Job; need_folders: string[]; need_apps: string[] }

const D = "D:\\Cranes\\Sokhna";
const PV_STEPS: PcStep[] = [
  { do: "make_folder", path: `${D}\\Photos`, to: "", app: "" },
  ...[["IMG_4471.jpg", "2026-12-07 Sokhna 01.jpg"], ["IMG_4472.jpg", "2026-12-07 Sokhna 02.jpg"], ["IMG_4480.jpg", "2026-12-08 Sokhna 03.jpg"]].map(([a, b]) => ({ do: "rename", path: `${D}\\${a}`, to: b, app: "" })),
  ...["2026-12-07 Sokhna 01.jpg", "2026-12-07 Sokhna 02.jpg", "2026-12-08 Sokhna 03.jpg"].map((n) => ({ do: "move", path: `${D}\\${n}`, to: `${D}\\Photos`, app: "" })),
  { do: "open_app", path: "", to: "", app: "Excel" },
];
// PC2/LC4 typing example: a note in Notepad (saved), then a message in WhatsApp; Enter (it can send) asks on its own
const PV_TYPE: PcStep[] = [
  { do: "open_app", path: "", to: "", app: "Notepad" },
  { do: "type", path: "", to: "", app: "Notepad", text: "Sokhna lift 14 Dec: 2 × 100 t crawler, crew at 07:00" },
  { do: "key", path: "", to: "", app: "Notepad", key: "ctrl+s" },
  { do: "open_app", path: "", to: "", app: "WhatsApp" },
  { do: "type", path: "", to: "", app: "WhatsApp", text: "We arrive at Sokhna at 07:00 on 14 Dec." },
  { do: "key", path: "", to: "", app: "WhatsApp", key: "enter" },
];
let pvJob: Job | null = null;
let pvAllowed = { folders: [] as string[], apps: [] as string[] };
let pvTimer: ReturnType<typeof setInterval> | null = null;
export function resetPcPreview() { pvJob = null; pvAllowed = { folders: [], apps: [] }; if (pvTimer) clearInterval(pvTimer); pvTimer = null; }

export async function pcPlan(text: string): Promise<Planned> {
  if (inTauri()) return invoke<Planned>("pc_plan", { text });
  if (/notepad|whatsapp|\btype\b/i.test(text)) {
    pvJob = { id: 2, steps: PV_TYPE, ticks: PV_TYPE.map((_, i) => ({ n: i + 1, state: "planned", why: "" })), state: "planned", covered: 0, asks_alone: 0 };
    return { job: pvJob, need_folders: [], need_apps: ["Notepad", "WhatsApp"].filter((a) => !pvAllowed.apps.includes(a)) };
  }
  pvJob = { id: 1, steps: PV_STEPS, ticks: PV_STEPS.map((_, i) => ({ n: i + 1, state: "planned", why: "" })), state: "planned", covered: 0, asks_alone: 0 };
  return { job: pvJob, need_folders: pvAllowed.folders.includes("d:/cranes/sokhna") ? [] : ["d:/cranes/sokhna"], need_apps: pvAllowed.apps.includes("Excel") ? [] : ["Excel"] };
}
export async function pcPermit(item: string, app: boolean, how: "always" | "once" | "no"): Promise<void> {
  if (inTauri()) return invoke("pc_permit", { item, app, how });
  if (how === "always") { if (app) pvAllowed.apps.push(item); else pvAllowed.folders.push(item); }
  if (how === "no" && pvJob) pvJob.state = "refused";
}
export async function pcOk(): Promise<[number, number]> {
  if (inTauri()) return invoke<[number, number]>("pc_ok");
  if (!pvJob || pvJob.state === "refused") throw "you said No to d:/cranes/sokhna";
  const alone = pvJob.steps.filter((x) => x.do === "key" && /^(ctrl\+)?enter$/.test((x.key ?? "").trim().toLowerCase())).length;
  pvJob = { ...pvJob, state: "ok", covered: pvJob.steps.length - alone, asks_alone: alone };
  return [pvJob.steps.length - alone, alone];
}
export async function pcRun(): Promise<void> {
  if (inTauri()) return invoke("pc_run");
  if (!pvJob) return;
  pvJob.state = "running";
  let i = 0;
  pvTimer = setInterval(() => {
    if (!pvJob) return;
    if (pvJob.state === "stopped" || i >= pvJob.ticks.length) { if (pvJob.state === "running") pvJob.state = "finished"; if (pvTimer) clearInterval(pvTimer); return; }
    pvJob.ticks[i] = { ...pvJob.ticks[i], state: "done" }; i++;
  }, 250);
}
export async function pcJob(): Promise<{ job: Job | null; asking: number | null }> {
  if (inTauri()) return invoke("pc_job");
  return { job: pvJob ? { ...pvJob, ticks: pvJob.ticks.map((t) => ({ ...t })) } : null, asking: null };
}
export const pcAnswer = (yes: boolean) => (inTauri() ? invoke<boolean>("pc_answer", { yes }) : Promise.resolve(false));
export async function pcStop(): Promise<void> {
  if (inTauri()) return invoke("pc_stop");
  if (pvJob && pvJob.state === "running") { pvJob.state = "stopped"; pvJob.ticks = pvJob.ticks.map((t) => (t.state === "planned" ? { ...t, state: "stopped", why: "you pressed Stop" } : t)); }
}
export const pcAllowed = () => (inTauri() ? invoke<{ folders: string[]; apps: string[] }>("pc_allowed") : Promise.resolve({ folders: [...pvAllowed.folders], apps: [...pvAllowed.apps] }));
export async function pcForget(item: string): Promise<void> {
  if (inTauri()) return invoke("pc_forget", { item });
  pvAllowed = { folders: pvAllowed.folders.filter((x) => x !== item), apps: pvAllowed.apps.filter((x) => x !== item) };
}
const base = (p: string) => p.split("\\").pop() ?? p;
/** One line per step, the way Ali reads the plan. */
export function stepLine(s: PcStep): string {
  if (s.do === "rename") return `Rename ${base(s.path)} → ${s.to}`;
  if (s.do === "move") return `Move ${base(s.path)} → ${s.to}`;
  if (s.do === "make_folder") return `Make the folder ${s.path}`;
  if (s.do === "open") return `Open ${s.path}`;
  if (s.do === "type") { const t = (s.text ?? "").replace(/\s+/g, " ").trim(); return `Type “${t.length > 60 ? t.slice(0, 59) + "…" : t}” in ${s.app}`; }
  if (s.do === "key") {
    const k = (s.key ?? "").trim().toLowerCase();
    const shown = k.split("+").map((p) => p.charAt(0).toUpperCase() + p.slice(1)).join("+");
    return `Press ${shown} in ${s.app}` + (k === "enter" || k === "ctrl+enter" ? " (this can send: it asks you first)" : "");
  }
  return `Open the app ${s.app}`;
}
