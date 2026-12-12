// The daily agent's tasks (Ali's LC2 + LC3): each at its own time; the instruction is the plan; sending, submitting,
// signing up or buying waits for his Yes; it never pays. In the browser preview it shows a sample and the buttons work.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export type Days = { kind: "every" } | { kind: "working" } | { kind: "pick"; days: number[] };
export interface Run { at_ms: number; late: boolean; answer: string; chat?: string | null; waiting: number; failed: boolean }
export interface Task { id: string; name: string; instruction: string; at: number; days: Days; on: boolean; made_ms: number; last_run_ms: number; runs: Run[] }
export interface TaskRow { task: Task; next_ms: number | null; days_words: string; time: string }
export interface TasksView { tasks: TaskRow[] }

const C = (m: number, d: number, h: number, mi = 0) => Date.UTC(2026, m, d, h - 2, mi); // Cairo winter = UTC+2
const sample = (): TasksView => ({
  tasks: [
    { task: { id: "t1", name: "New crane tenders", instruction: "Check the tenders site for new crane tenders (mobile or crawler, 50 t and up). List them with their closing dates and draft a short interest email for any that fit. Don't send it.", at: 540, days: { kind: "working" }, on: true, made_ms: C(11, 1, 8), last_run_ms: C(11, 10, 9),
      runs: [{ at_ms: C(11, 10, 9, 2), late: false, answer: "2 new tenders: Tender 311/2026 Port Said, 100 t crawler, closes 20 Dec; Tender 318/2026 Suez, 60 t mobile, closes 24 Dec. I drafted an interest email for 311; it is waiting for your Yes.", chat: "c1", waiting: 1, failed: false }] },
      next_ms: C(11, 13, 9), days_words: "working days (Egypt)", time: "09:00" },
    { task: { id: "t2", name: "Supplier order status", instruction: "Read the spare-parts supplier portal and tell me which orders shipped and when they arrive.", at: 1020, days: { kind: "pick", days: [6, 2] }, on: false, made_ms: C(11, 5, 8), last_run_ms: 0, runs: [] },
      next_ms: null, days_words: "Wed, Sun", time: "17:00" },
  ],
});
let pv: TasksView | null = null;
const preview = () => (pv ??= sample());
const words = (d: Days) => d.kind === "every" ? "every day" : d.kind === "working" ? "working days (Egypt)" : [...d.days].sort().map((x) => ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][x]).join(", ");
const hhmm = (m: number) => `${String(Math.floor(m / 60)).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;

export async function tasksView(): Promise<TasksView> { return inTauri() ? invoke<TasksView>("tasks_view") : structuredClone(preview()); }

export async function tasksSave(id: string, name: string, instruction: string, at: number, days: Days): Promise<TasksView> {
  if (inTauri()) return invoke<TasksView>("tasks_save", { id, name, instruction, at, days });
  if (!name.trim()) throw new Error("no_name");
  if (!instruction.trim()) throw new Error("no_instruction");
  if (days.kind === "pick" && !days.days.length) throw new Error("bad_days");
  const v = preview();
  const row = v.tasks.find((r) => r.task.id === id);
  if (row) Object.assign(row.task, { name: name.trim(), instruction: instruction.trim(), at, days });
  else v.tasks.push({ task: { id: "t" + (v.tasks.length + 1), name: name.trim(), instruction: instruction.trim(), at, days, on: true, made_ms: Date.now(), last_run_ms: 0, runs: [] }, next_ms: null, days_words: "", time: "" });
  for (const r of v.tasks) { r.days_words = words(r.task.days); r.time = hhmm(r.task.at); }
  return structuredClone(v);
}
export async function tasksSwitch(id: string, on: boolean): Promise<TasksView> {
  if (inTauri()) return invoke<TasksView>("tasks_switch", { id, on });
  const v = preview(); const r = v.tasks.find((x) => x.task.id === id); if (r) { r.task.on = on; if (!on) r.next_ms = null; } return structuredClone(v);
}
export async function tasksDelete(id: string): Promise<TasksView> {
  if (inTauri()) return invoke<TasksView>("tasks_delete", { id });
  const v = preview(); v.tasks = v.tasks.filter((x) => x.task.id !== id); return structuredClone(v);
}
export async function tasksRunNow(id: string): Promise<TasksView> {
  if (inTauri()) return invoke<TasksView>("tasks_run_now", { id });
  const v = preview(); const r = v.tasks.find((x) => x.task.id === id);
  if (r) r.task.runs.unshift({ at_ms: Date.now(), late: false, answer: "Preview: on the laptop this runs your instruction now.", chat: null, waiting: 0, failed: false });
  return structuredClone(v);
}
