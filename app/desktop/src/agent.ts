// The daily agent's tasks (Ali's LC2 + LC3): each at its own time; the instruction is the plan; sending, submitting,
// signing up or buying waits for his Yes; it never pays. In the browser preview it shows a sample and the buttons work.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export type Days = { kind: "every" } | { kind: "working" } | { kind: "pick"; days: number[] };
export interface Run { at_ms: number; late: boolean; answer: string; chat?: string | null; waiting: number; failed: boolean; actions?: string[]; done_ms?: number }
export interface Task { id: string; name: string; instruction: string; at: number; days: Days; on: boolean; made_ms: number; last_run_ms: number; runs: Run[]; archived?: boolean }
export interface TaskRow { task: Task; next_ms: number | null; days_words: string; time: string }
/** a step waiting for Ali's Yes (pending_actions.rs) */
export interface Card { id: string; kind: string; title: string; detail: string; made_ms: number }
export interface Item { task_id: string; name: string; at_ms: number; late: boolean; answer: string; chat?: string | null; actions: string[]; failed: boolean; done_ms: number; cards?: Card[] }
/** TLD (like Claude Duet): the lists, decided in one place (agent_tasks.rs `board`) */
export interface Board { waiting: Item[]; active: { task_id: string; name: string }[]; upcoming: { task_id: string; name: string; next_ms: number }[]; resolved: Item[]; all: number; scheduled: string[]; archived: string[]; paused: boolean }
export interface TasksView { tasks: TaskRow[]; board: Board }

const C = (m: number, d: number, h: number, mi = 0) => Date.UTC(2026, m, d, h - 2, mi); // Cairo winter = UTC+2
const sample = (): TasksView => {
  const tasks: TaskRow[] = [
    { task: { id: "t1", name: "New crane tenders", instruction: "Check the tenders site for new crane tenders (mobile or crawler, 50 t and up). List them with closing dates; draft an interest email for any that fit. Don't send it.", at: 540, days: { kind: "working" }, on: true, made_ms: C(11, 1, 8), last_run_ms: C(11, 10, 9),
      runs: [
        { at_ms: C(11, 10, 9, 2), late: false, answer: "2 new tenders: 311/2026 Port Said, 100 t crawler, closes 20 Dec; 318/2026 Suez, 60 t mobile, closes 24 Dec. Drafted an interest email for 311.", chat: "c1", waiting: 1, failed: false, actions: ["a1"], done_ms: 0 },
        { at_ms: C(11, 9, 9, 1), late: false, answer: "No new tenders.", chat: "c0", waiting: 0, failed: false, actions: [], done_ms: 0 },
      ] },
      next_ms: C(11, 13, 9), days_words: "working days (Egypt)", time: "09:00" },
    { task: { id: "t2", name: "Supplier order status", instruction: "Read the spare-parts supplier portal and tell me which orders shipped and when they arrive.", at: 1020, days: { kind: "pick", days: [2, 6] }, on: true, made_ms: C(11, 5, 8), last_run_ms: 0, runs: [] },
      next_ms: null, days_words: "Wed, Sun", time: "17:00" },
    { task: { id: "t3", name: "Weekly invoice check", instruction: "Read the Excel folder and list invoices more than 7 days late, with the total.", at: 510, days: { kind: "pick", days: [6] }, on: true, made_ms: C(11, 1, 8), last_run_ms: C(11, 6, 8, 30),
      runs: [{ at_ms: C(11, 6, 8, 31), late: false, answer: "2 late: Delta Steel 42,500 EGP (9 days), Nile Cranes 5,950 EGP (8 days); total 48,450 EGP.", chat: "c2", waiting: 0, failed: false, actions: [], done_ms: 0 }] },
      next_ms: C(11, 13, 8, 30), days_words: "Sun", time: "08:30" },
  ];
  return { tasks, board: board(tasks, "t2", false, [{ id: "a1", kind: "mcp", title: "Gmail · send the interest email for 311/2026", detail: "To: tenders@portsaid.example\nSubject: Interest in tender 311/2026\n\nDear Sirs, we would like to take part in tender 311/2026 (100 t crawler crane) …", made_ms: C(11, 10, 9, 2) }]) };
};

/** The same lists as agent_tasks.rs `board` (the preview's copy; the laptop's Rust decides for real). */
export function board(rows: TaskRow[], running: string | null, paused: boolean, live: Card[]): Board {
  const waits = (r: Run) => !r.done_ms && ((r.actions?.length ?? 0) > 0 || r.waiting > 0 || r.failed);
  const item = (t: Task, r: Run): Item => ({ task_id: t.id, name: t.name, at_ms: r.at_ms, late: r.late, answer: r.answer, chat: r.chat, actions: r.actions ?? [], failed: r.failed, done_ms: r.done_ms ?? 0 });
  const waiting: Item[] = [], resolved: [number, Item][] = [];
  for (const { task: t } of rows) for (const r of t.runs) { if (waits(r)) waiting.push({ ...item(t, r), cards: live.filter((c) => r.actions?.includes(c.id)) }); else resolved.push([Math.max(r.done_ms ?? 0, r.at_ms), item(t, r)]); }
  waiting.sort((a, b) => b.at_ms - a.at_ms);
  resolved.sort((a, b) => b[0] - a[0]);
  const active = rows.filter((r) => r.task.id === running).map((r) => ({ task_id: r.task.id, name: r.task.name }));
  const upcoming = paused ? [] : rows.filter((r) => r.task.on && !r.task.archived && r.task.id !== running && r.next_ms).map((r) => ({ task_id: r.task.id, name: r.task.name, next_ms: r.next_ms! })).sort((a, b) => a.next_ms - b.next_ms);
  const res = resolved.slice(0, 30).map((x) => x[1]);
  return { waiting, active, upcoming, resolved: res, all: waiting.length + active.length + upcoming.length + res.length, scheduled: rows.filter((r) => !r.task.archived).map((r) => r.task.id), archived: rows.filter((r) => r.task.archived).map((r) => r.task.id), paused };
}
let live: Card[] = [];
let running: string | null = "t2";
let paused = false;
const fresh = (v: TasksView): TasksView => { v.board = board(v.tasks, running, paused, live); return structuredClone(v); };
let pv: TasksView | null = null;
const preview = () => { if (!pv) { pv = sample(); live = [{ id: "a1", kind: "mcp", title: "Gmail · send the interest email for 311/2026", detail: "To: tenders@portsaid.example\nSubject: Interest in tender 311/2026\n\nDear Sirs, we would like to take part in tender 311/2026 (100 t crawler crane) …", made_ms: 0 }]; } return pv; };
const words = (d: Days) => d.kind === "every" ? "every day" : d.kind === "working" ? "working days (Egypt)" : [...d.days].sort().map((x) => ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][x]).join(", ");
const hhmm = (m: number) => `${String(Math.floor(m / 60)).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;

export async function tasksView(): Promise<TasksView> { return inTauri() ? invoke<TasksView>("tasks_view") : fresh(preview()); }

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
  return fresh(v);
}
export async function tasksSwitch(id: string, on: boolean): Promise<TasksView> {
  if (inTauri()) return invoke<TasksView>("tasks_switch", { id, on });
  const v = preview(); const r = v.tasks.find((x) => x.task.id === id); if (r) { r.task.on = on; if (!on) r.next_ms = null; } return fresh(v);
}
export async function tasksDelete(id: string): Promise<TasksView> {
  if (inTauri()) return invoke<TasksView>("tasks_delete", { id });
  const v = preview(); v.tasks = v.tasks.filter((x) => x.task.id !== id); return fresh(v);
}
export async function tasksRunNow(id: string): Promise<TasksView> {
  if (inTauri()) return invoke<TasksView>("tasks_run_now", { id });
  const v = preview(); const r = v.tasks.find((x) => x.task.id === id);
  if (r) r.task.runs.unshift({ at_ms: Date.now(), late: false, answer: "Preview: on the laptop this runs your instruction now.", chat: null, waiting: 0, failed: false });
  return fresh(v);
}

/** TLD: archive (kept, never runs) or bring back. */
export async function tasksArchive(id: string, archived: boolean): Promise<TasksView> {
  if (inTauri()) return invoke<TasksView>("tasks_archive", { id, archived });
  const v = preview(); const r = v.tasks.find((x) => x.task.id === id); if (r) { r.task.archived = archived; if (archived) r.next_ms = null; } return fresh(v);
}
/** TLD: "Mark complete" on one run: it moves to Resolved. Only Ali does this. */
export async function tasksComplete(id: string, atMs: number): Promise<TasksView> {
  if (inTauri()) return invoke<TasksView>("tasks_complete", { id, atMs });
  const v = preview(); const r = v.tasks.find((x) => x.task.id === id)?.task.runs.find((x) => x.at_ms === atMs); if (r && !r.done_ms) r.done_ms = Date.now(); return fresh(v);
}
/** TLD: "Pause all scheduled tasks" (Run now still works). */
export async function tasksPauseAll(on: boolean): Promise<TasksView> {
  if (inTauri()) return invoke<TasksView>("tasks_pause_all", { paused: on });
  preview(); paused = on; return fresh(pv!);
}
/** A decision card's Allow once / Not now: the step runs once, exactly as shown (pending_actions.rs checks it again). */
export async function actionAnswer(id: string, yes: boolean): Promise<string> {
  if (inTauri()) { const a = await invoke<{ state: string; result: string }>("actions_answer", { id, yes }); return a.state === "done" ? a.result : a.state; }
  live = live.filter((c) => c.id !== id);
  return yes ? "Sent (preview)." : "declined";
}
/** The preview's Active task finishes (shots and tests). */
export function previewStopRunning() { running = null; }
