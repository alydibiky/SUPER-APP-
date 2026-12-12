// QA2 Attune tests ↔ the laptop (attune_test_desk.rs: the checks; sidecar/attune_test: the engine). Outside the app
// the approved example plays: 11 steps, 10 pass, step 5 fails (expected 1,000 + 250 = 1,250; the screen said 1,025).
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export interface StepJ { kind: string; said: string; a: string; b: string }
export interface Last { at_ms: number; passed: boolean; ok: number; total: number; dir: string }
export interface ATest { id: string; name: string; words: string; script: string; made_ms: number; last: Last | null }
export interface StepResult { n: number; said: string; ok: boolean | null; detail: string; shot: string; expected: string; got: string }
export interface RunView { test: string; steps: StepResult[]; asking: [number, string] | null; done: { passed: boolean; markdown: string; steps: StepResult[] } | null; error: string; running: boolean; dir: string }
export interface AtView { store: { tests: ATest[]; package: string; serial: string }; run: RunView; adb: string | null }

const SCRIPT = ["open Budgets", "tap Add", "type 250", "tap Save", "check the total says 1,250", "go back", "open Tasks", "tap Add task", "type Buy safety shoes", "tap Save", "check the screen shows Buy safety shoes"];
const AT = Date.UTC(2026, 11, 12, 5, 40);
const res = (n: number): StepResult => n === 5
  ? { n, said: SCRIPT[n - 1], ok: false, detail: "the screen says “Total: 1,025 EGP”", shot: `step05.png`, expected: "1,250", got: "Total: 1,025 EGP" }
  : { n, said: SCRIPT[n - 1], ok: true, detail: "", shot: `step${String(n).padStart(2, "0")}.png`, expected: "", got: "" };
let pv: AtView | null = null;
const sample = (): AtView => ({
  store: { package: "org.attune.app/.MainActivity", serial: "", tests: [
    { id: "t1", name: "Budget total", words: "check adding 250 to the budget gives the right total, then add a task “Buy safety shoes”", script: SCRIPT.join("\n"), made_ms: AT, last: { at_ms: AT, passed: false, ok: 10, total: 11, dir: "" } },
    { id: "t2", name: "Add a task", words: "add a task and check it shows", script: "open Tasks\ntap Add task\ntype Call Delta Steel\ntap Save\ncheck the screen shows Call Delta Steel", made_ms: AT, last: { at_ms: AT + 60_000, passed: true, ok: 5, total: 5, dir: "" } },
  ] },
  run: { test: "", steps: [], asking: null, done: null, error: "", running: false, dir: "" },
  adb: "C:\\Users\\Ali\\AppData\\Roaming\\Super App\\tools\\platform-tools\\adb.exe",
});
const view = () => (pv ??= sample());
let timer: ReturnType<typeof setInterval> | null = null;
let decided: "" | "yes" | "no" = "";
export function resetAttunePreview() { pv = null; if (timer) clearInterval(timer); timer = null; }

/** The words that ask first, the same idea as attune_test_desk::step_flag (the preview only; Rust decides for real). */
const ASKS = /\b(send|submit|approve|confirm|delete|remove|pay|checkout)\b|إرسال|تأكيد|حذف/i;
const KINDS: [RegExp, string][] = [[/^(open|go to|افتح)\s+/i, "open"], [/^(tap|press|click|اضغط|دوس)\s+/i, "tap"], [/^(type|enter|write|اكتب)\s+/i, "type"], [/^(go back|back|ارجع)$/i, "back"], [/^wait\s+\d+/i, "wait"], [/^screenshot/i, "shot"], [/^check the screen shows\s+/i, "shows"], [/^(check|make sure|verify)\s+/i, "check"]];
function parsePv(script: string): StepJ[] {
  return script.split("\n").map((l) => l.trim()).filter(Boolean).map((said) => { const k = KINDS.find(([r]) => r.test(said)); return { kind: k ? k[1] : "unclear", said, a: k ? said.replace(k[0], "") : "", b: "" }; });
}
function checkPv(steps: StepJ[]): { asks: number[] } {
  const bad = steps.findIndex((s) => s.kind === "unclear");
  if (bad >= 0) throw new Error(`step ${bad + 1} isn't understood: “${steps[bad].said}”`);
  if (!steps.some((s) => s.kind === "check" || s.kind === "shows")) throw new Error("nothing is checked: add a step like “check the total says 1,250”");
  return { asks: steps.flatMap((s, i) => ((s.kind === "tap" || s.kind === "open") && ASKS.test(s.a) ? [i + 1] : [])) };
}

export async function atView(): Promise<AtView> { return inTauri() ? invoke<AtView>("at_view") : structuredClone(view()); }
export async function atWrite(words: string): Promise<{ script: string; steps: StepJ[]; asks: number[] }> {
  if (inTauri()) return invoke("at_write", { words });
  const script = SCRIPT.join("\n"); const steps = parsePv(script); return { script, steps, ...checkPv(steps) };
}
export async function atCheck(script: string): Promise<{ steps: StepJ[]; asks: number[] }> {
  if (inTauri()) return invoke("at_check", { script });
  const steps = parsePv(script); return { steps, ...checkPv(steps) };
}
export async function atSave(id: string, name: string, words: string, script: string): Promise<ATest> {
  if (inTauri()) return invoke<ATest>("at_save", { id, name, words, script });
  if (!name.trim()) throw new Error("no_name");
  checkPv(parsePv(script));
  const v = view(); const t = v.store.tests.find((x) => x.id === id);
  if (t) { Object.assign(t, { name: name.trim(), words, script }); return structuredClone(t); }
  const n: ATest = { id: "t" + (v.store.tests.length + 1), name: name.trim(), words, script, made_ms: Date.now(), last: null };
  v.store.tests.push(n); return structuredClone(n);
}
export async function atDelete(id: string): Promise<void> { if (inTauri()) return invoke("at_delete", { id }); const v = view(); v.store.tests = v.store.tests.filter((t) => t.id !== id); }
export async function atSettings(pkg: string, serial: string): Promise<void> { if (inTauri()) return invoke("at_settings", { package: pkg, serial }); Object.assign(view().store, { package: pkg, serial }); }
export async function atAdbGet(): Promise<string> { if (inTauri()) return invoke<string>("at_adb_get"); view().adb = "adb.exe"; return "adb.exe"; }
export async function atDevices(): Promise<{ devices: { serial: string; model: string; state: string }[] }> {
  if (inTauri()) return invoke("at_devices"); return { devices: [{ serial: "R58N123", model: "Honor X9b", state: "device" }] };
}
export async function atRun(id: string): Promise<void> {
  if (inTauri()) return invoke("at_run", { id });
  const v = view(); const t = v.store.tests.find((x) => x.id === id)!;
  const lines = t.script.split("\n");
  v.run = { test: id, steps: [], asking: null, done: null, error: "", running: true, dir: "" };
  decided = "";
  let i = 0;
  if (timer) clearInterval(timer);
  timer = setInterval(() => {
    const r = view().run;
    if (!r.running || r.asking) return;
    if (i >= lines.length) {
      r.running = false; r.done = { passed: r.steps.every((s) => s.ok), markdown: "", steps: r.steps };
      t.last = { at_ms: Date.now(), passed: r.done.passed, ok: r.steps.filter((s) => s.ok).length, total: r.steps.length, dir: "" };
      if (timer) clearInterval(timer); return;
    }
    const said = lines[i];
    if (ASKS.test(said) && !decided) { r.asking = [i + 1, said]; return; }
    const skip = decided === "no";
    decided = "";
    r.steps.push(skip ? { n: i + 1, said, ok: null, detail: "skipped by you", shot: "", expected: "", got: "" }
      : /check the total says 1,250/i.test(said) ? { ...res(5), n: i + 1, said } : { n: i + 1, said, ok: true, detail: "", shot: "", expected: "", got: "" });
    i++;
  }, 120);
}
export async function atAnswer(yes: boolean): Promise<void> {
  if (inTauri()) return invoke("at_answer", { yes });
  const r = view().run;
  if (!r.asking) return;
  r.asking = null;
  decided = yes ? "yes" : "no";
}
export async function atStop(): Promise<void> { if (inTauri()) return invoke("at_stop"); view().run.running = false; view().run.error = "stopped"; }
export async function atShot(path: string): Promise<string | null> {
  if (!inTauri() || !path) return null;
  try { const b = await invoke<ArrayBuffer>("at_shot", { path }); return URL.createObjectURL(new Blob([b], { type: "image/png" })); } catch { return null; }
}
