// LC5 (self-improving app, SI-1…SI-5): what Settings → Changes reads and the buttons it presses. In the browser
// preview it shows the approved mock-up's example (the bookings phone column) and the buttons work on that sample.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export interface FileChange { path: string; new: boolean; red: boolean; added: number; removed: number; tests_added: number }
export interface TestRun { ok: boolean; passed: number; failed: number; names: string[] }
export type Stage = "plan" | "building" | "tested" | "on" | "undone" | "failed" | "dropped";
export interface Change {
  id: string; ask: string; understood: string[]; preview: string; read: string[]; stage: Stage; files: FileChange[]; red: boolean; oks: number;
  tests: TestRun | null; commit: string; undo_commit: string; why: string; made_ms: number; done_ms: number;
}
export interface AppBuild { state: "" | "building" | "ready" | "failed"; step: string; installer: string; why: string; at_ms: number }
export interface ChangesView { source: string; list: Change[]; busy: string | null; build?: AppBuild }
export interface Tool { id: string; name: string; ok: boolean }

const at = Date.UTC(2026, 11, 12, 9, 41);
const c = (id: string, ask: string, stage: Stage, extra: Partial<Change> = {}): Change =>
  ({ id, ask, understood: [], preview: "", read: [], stage, files: [], red: false, oks: 0, tests: null, commit: "", undo_commit: "", why: "", made_ms: at, done_ms: 0, ...extra });
const BOOKINGS = "<table style='border-collapse:collapse;font:14px sans-serif'><tr><th align=left>Crane</th><th align=left>Customer</th><th align=left>Phone</th><th align=right>Days</th></tr>"
  + "<tr><td>Terex AC 100</td><td>Delta Steel</td><td>+20 100 000 0001</td><td align=right>6</td></tr>"
  + "<tr><td>Liebherr LTM 1050</td><td>Nile Build</td><td>+20 100 000 0002</td><td align=right>3</td></tr></table>";
const sample = (): ChangesView => ({
  source: "C:\\Users\\Ali\\Documents\\Super App\\source",
  busy: null,
  build: { state: "", step: "", installer: "", why: "", at_ms: 0 },
  list: [
    c("c3", "Make the bookings list show the customer's phone number", "plan", {
      understood: ["A Phone column after Customer", "Number from the customer card", "Tap to copy"], preview: BOOKINGS,
      read: ["app/desktop/src/Bookings.tsx", "app/desktop/tests/bookings.test.ts"] }),
    c("c2", "Also ask me before sending a WhatsApp message", "tested", { red: true,
      files: [{ path: "app/desktop/src-tauri/src/action_gate.rs", new: false, red: true, added: 6, removed: 1, tests_added: 0 },
              { path: "app/desktop/src-tauri/tests/action_gate.rs", new: false, red: false, added: 14, removed: 0, tests_added: 2 }],
      tests: { ok: true, passed: 414, failed: 0, names: [] }, commit: "b71c0de" }),
    c("c1", "Phone column in Bookings", "on", {
      files: [{ path: "app/desktop/src/Bookings.tsx", new: false, red: false, added: 4, removed: 0, tests_added: 0 },
              { path: "app/desktop/tests/bookings.test.ts", new: false, red: false, added: 6, removed: 0, tests_added: 1 }],
      tests: { ok: true, passed: 412, failed: 0, names: [] }, commit: "a3f9e21", done_ms: at }),
  ],
});
let mem: ChangesView | null = null;
const preview = () => (mem ??= sample());
const find = (id: string) => preview().list.find((x) => x.id === id)!;

export async function changesView(): Promise<ChangesView> { return inTauri() ? invoke<ChangesView>("changes_view") : structuredClone(preview()); }
export async function changesSource(dir: string): Promise<ChangesView> {
  if (inTauri()) return invoke<ChangesView>("changes_source", { dir });
  preview().source = dir.trim();
  return structuredClone(preview());
}
export async function changeAsk(ask: string): Promise<ChangesView> {
  if (inTauri()) return (await invoke<{ id: string; view: ChangesView }>("change_ask", { ask })).view;
  const v = preview();
  v.list.unshift(c("c" + (v.list.length + 1), ask.trim(), "plan", { understood: ["(preview) the plan is made by the laptop's model"], preview: "<p>Preview of the changed screen</p>" }));
  return structuredClone(v);
}
export async function changeOkPlan(id: string): Promise<ChangesView> {
  if (inTauri()) return invoke<ChangesView>("change_ok_plan", { id });
  const x = find(id);
  x.stage = "tested"; x.tests = { ok: true, passed: 413, failed: 0, names: [] };
  x.files = [{ path: "app/desktop/src/Bookings.tsx", new: false, red: false, added: 5, removed: 1, tests_added: 0 }, { path: "app/desktop/tests/bookings.test.ts", new: false, red: false, added: 7, removed: 0, tests_added: 1 }];
  return structuredClone(preview());
}
export async function changeOk(id: string): Promise<ChangesView> {
  if (inTauri()) return invoke<ChangesView>("change_ok", { id });
  const x = find(id);
  x.oks += 1;
  if (!x.red || x.oks >= 2) { x.stage = "on"; x.done_ms = Date.now(); }
  return structuredClone(preview());
}
export async function changeBack(id: string): Promise<ChangesView> {
  if (inTauri()) return invoke<ChangesView>("change_back", { id });
  find(id).stage = "undone";
  return structuredClone(preview());
}
export async function changeDrop(id: string): Promise<ChangesView> {
  if (inTauri()) return invoke<ChangesView>("change_drop", { id });
  find(id).stage = "dropped";
  return structuredClone(preview());
}
let tools: Tool[] = [{ id: "git", name: "Git", ok: true }, { id: "cargo", name: "Rust", ok: true }, { id: "npm", name: "Node.js", ok: true }, { id: "msvc", name: "C++ build tools", ok: false }];
export async function changesTools(): Promise<Tool[]> { return inTauri() ? invoke<Tool[]>("changes_tools") : structuredClone(tools); }
/** Windows' own installer (winget) for one missing tool. The screen asks first. */
export async function changesInstallTool(tool: string): Promise<boolean> {
  if (inTauri()) return (await invoke<{ ok: boolean }>("changes_install_tool", { tool })).ok;
  tools = tools.map((x) => (x.id === tool ? { ...x, ok: true } : x));
  return true;
}
export async function changesClone(url: string, dir: string): Promise<ChangesView> {
  if (inTauri()) return invoke<ChangesView>("changes_clone", { url, dir });
  if (!/^https:\/\/github\.com\/[\w.-]+\/[\w.-]+?(\.git)?\/?$/.test(url.trim())) throw new Error("not_a_repo");
  preview().source = dir.trim();
  return structuredClone(preview());
}
export async function changeMakeApp(): Promise<ChangesView> {
  if (inTauri()) return invoke<ChangesView>("change_make_app");
  preview().build = { state: "ready", step: "", installer: "C:\\Users\\Ali\\Documents\\Super App\\source\\app\\desktop\\src-tauri\\target\\release\\bundle\\nsis\\Super App_0.9.1_x64-setup.exe", why: "", at_ms: Date.now() };
  return structuredClone(preview());
}
export async function changeInstallApp(): Promise<ChangesView> {
  if (inTauri()) return invoke<ChangesView>("change_install_app");
  return structuredClone(preview());
}
/** Tests only: start the preview sample again. */
export function previewResetChanges() { mem = null; tools = tools.map((x) => ({ ...x, ok: x.id !== "msvc" })); }
