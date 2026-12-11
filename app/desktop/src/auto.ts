// Automations ↔ the laptop (src-tauri/src/auto_desk.rs → sidecar/automation/automation_app.py, which decides:
// the rule check, the dry run's dates, who says yes to risky steps, runs, the log and Undo). Outside the app a small
// stand-in plays the agreed RFQ example so the screen can be seen and tested.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export interface Step { step: string; [k: string]: unknown }
export interface Rule { name: string; when: { on: "email" | "file" | "time"; [k: string]: unknown }; do: Step[] }
export interface RunStep { n: number; step: string; state: string; line: string }
export interface Run { id: string; at: string; event: string; steps: RunStep[] }
export interface Automation { id: string; rule: Rule; on: boolean; auto: boolean; runs: Run[]; next?: string }
export interface State { folders?: string[]; auto_all: boolean; automations: Automation[]; board: { board: string; title: string }[]; reminders: { at: string; text: string }[]; notes: { text: string }[] }
export interface Dry { problems: string[]; event?: string; lines: string[] }
export const RISKY = ["send_email", "send_whatsapp", "pay", "delete", "install", "post"];

const now = () => new Date().toISOString();
async function call<T>(req: Record<string, unknown>): Promise<T> {
  if (inTauri()) return invoke<T>("automations", { req: { now: now(), ...req } });
  return preview(req) as T;
}
export const autoView = () => call<{ state: State }>({ cmd: "view" });
export const autoDry = (rule: unknown) => call<Dry>({ cmd: "dry", rule });
export const autoSave = (rule: Rule, id?: string) => call<{ id?: string; problems: string[]; state: State }>({ cmd: "save", rule, id });
export const autoSwitch = (id: string, on: boolean) => call<{ state: State }>({ cmd: "switch", id, on });
export const autoSelf = (id: string, on: boolean) => call<{ state: State }>({ cmd: "auto", id, on });
export const autoAll = (on: boolean) => call<{ state: State }>({ cmd: "auto_all", on });
export const autoDelete = (id: string) => call<{ state: State }>({ cmd: "delete", id });
export const autoRun = (id: string) => call<Run & { state: State }>({ cmd: "run", id });
export const autoAnswer = (id: string, run: string, n: number, yes: boolean) => call<{ step: string; state: State }>({ cmd: "answer", id, run, n, yes });
export const autoFolders = (path: string, add: boolean) => call<{ state: State }>({ cmd: "folders", path, add });
export const autoUndo = (id: string, run: string) => call<{ lines: string[]; state: State }>({ cmd: "undo", id, run });
export async function autoAsk(msgs: { role: string; content: string }[]): Promise<string> {
  if (inTauri()) return invoke<string>("auto_ask", { msgs });
  await new Promise((r) => setTimeout(r, 200));
  return "Here is the rule:\n" + JSON.stringify(PV_RULE);
}

/** What the model is told (AU-U2): the exact format; the helper checks the answer before anything is saved. */
export function ruleMessages(text: string, last?: { answer: string; problems: string[] }) {
  const sys = `Turn the person's words into ONE automation rule. Answer with ONE JSON object only:
{"name":"<short name>","when":{"on":"email","from_has":[words],"subject_has":[words]} or {"on":"file","name_has":[words]} or {"on":"time","every":"day"|"working_day"|"first_working_day"|"last_working_day"|"sunday"…"saturday","at":"HH:MM"},
 "do":[steps in order, each one of:
  {"step":"add_to_board","board":"<name>"}, {"step":"extract","fields":[..]}, {"step":"remind","in":"2 days"|"3 working days"|"4 hours"|"30 minutes","text":"..."},
  {"step":"note","text":"..."}, {"step":"summarize"}, {"step":"save_file","folder":"..."},
  {"step":"send_email","to":"...","subject":"<optional>","text":"<the whole email>","asks_ali":true}, {"step":"send_whatsapp","to":"...","asks_ali":true}, {"step":"pay","amount":"...","asks_ali":true},
  {"step":"delete","what":"...","asks_ali":true}, {"step":"install","what":"...","asks_ali":true}, {"step":"post","where":"...","asks_ali":true}]}
Sending, paying, deleting, installing and posting always have "asks_ali": true. Egypt's weekend is Friday and Saturday.`;
  const m = [{ role: "system", content: sys }, { role: "user", content: text.trim() }];
  if (last) { m.push({ role: "assistant", content: last.answer }); m.push({ role: "user", content: `That rule has problems: ${last.problems.join("; ")}. Fix them and answer with the whole JSON again.` }); }
  return m;
}

// ---- preview only --------------------------------------------------------------------------------------------
const PV_RULE: Rule = { name: "RFQ emails", when: { on: "email", from_has: ["@deltasteel"], subject_has: ["RFQ"] },
  do: [{ step: "add_to_board", board: "RFQs" }, { step: "remind", in: "2 working days", text: "Reply to the RFQ" }, { step: "send_email", to: "samir@deltasteel.com", asks_ali: true }] };
const PV_DRY: Dry = { problems: [], event: "An email from @deltasteel with “RFQ”, Thu 10 Dec 2026, 10:15",
  lines: ["1. Add “RFQ” to the board RFQs", "2. Remind you on Mon 14 Dec 2026, 10:15: Reply to the RFQ", "3. Ask you first, then send an email to samir@deltasteel.com", "Nothing is done in a dry run."] };
const pv: State = { auto_all: false, automations: [], board: [], reminders: [], notes: [] };
let pvN = 0;
function preview(req: Record<string, unknown>): unknown {
  const find = () => pv.automations.find((a) => a.id === req.id)!;
  const st = () => ({ state: JSON.parse(JSON.stringify(pv)) as State });
  switch (req.cmd) {
    case "view": return st();
    case "dry": return PV_DRY;
    case "save": { const id = `a${++pvN}`; pv.automations.push({ id, rule: req.rule as Rule, on: false, auto: false, runs: [] }); return { id, problems: [], ...st() }; }
    case "switch": find().on = !!req.on; return st();
    case "auto": find().auto = !!req.on; return st();
    case "auto_all": pv.auto_all = !!req.on; return st();
    case "delete": pv.automations = pv.automations.filter((a) => a.id !== req.id); return st();
    case "run": {
      const a = find(); const ask = pv.auto_all || a.auto ? "not connected" : "asks";
      const r: Run = { id: `r${++pvN}`, at: now(), event: PV_DRY.event!, steps: [
        { n: 1, step: "add_to_board", state: "done", line: "Add “RFQ 350 t crane” to the board RFQs" },
        { n: 2, step: "remind", state: "done", line: "Remind you on Mon 14 Dec 2026, 10:15: Reply to the RFQ" },
        { n: 3, step: "send_email", state: ask, line: "Ask you first, then send an email to samir@deltasteel.com" }] };
      a.runs.unshift(r); pv.board.push({ board: "RFQs", title: "RFQ 350 t crane" }); pv.reminders.push({ at: "2026-12-14T08:15:00Z", text: "Reply to the RFQ" });
      return { ...r, ...st() };
    }
    case "answer": { const r = find().runs.find((x) => x.id === req.run)!; const s = r.steps.find((x) => x.n === req.n)!; s.state = req.yes ? "not connected" : "not done (you said no)"; return { step: s.state, ...st() }; }
    case "folders": { const f = (pv.folders ??= []); const p = String(req.path); if (req.add) { if (!f.includes(p)) f.push(p); } else pv.folders = f.filter((x) => x !== p); return st(); }
    case "undo": { const r = find().runs.find((x) => x.id === req.run)!; const lines: string[] = []; for (const s of [...r.steps].reverse()) if (s.state === "done") { s.state = "undone"; lines.push(`Undid step ${s.n}: ${s.line}`); } pv.board.pop(); pv.reminders.pop(); return { lines, ...st() }; }
    default: return null;
  }
}
