// Your tasks (Ali's LC2 + LC3, OK 2026-12-09): a name, your instruction, the time, the days (every day, Egypt's working
// days, or days you pick). If the laptop was asleep it runs once when it wakes and says it ran late. The instruction is
// the plan: reading never asks; sending, submitting a form, making an account or buying waits for your Yes; never pays.
import { useEffect, useState } from "react";
import { tasksDelete, tasksRunNow, tasksSave, tasksSwitch, tasksView, type Days, type Task, type TasksView } from "./agent";
import { hhmm, minutes } from "./duetText";
import { t, type Lang } from "./i18n";

const DAY = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const when = (ms: number) => new Date(ms).toLocaleString("en-GB", { weekday: "short", day: "numeric", month: "short", hour: "2-digit", minute: "2-digit", hour12: false, timeZone: "Africa/Cairo" });

export function taskError(lang: Lang, e: string): string {
  const k = e.replace(/^Error:\s*/, "");
  const m: Record<string, string> = { no_name: t(lang, "tk.err.name"), no_instruction: t(lang, "tk.err.instr"), bad_time: t(lang, "tk.err.time"), bad_days: t(lang, "tk.err.days"), too_many: t(lang, "tk.err.many") };
  return m[k] ?? k;
}

export function AgentTasks({ lang, onOpenChat }: { lang: Lang; onOpenChat?: (id: string) => void }) {
  const [v, setV] = useState<TasksView | null>(null);
  const [edit, setEdit] = useState<{ id: string; name: string; instruction: string; time: string; days: Days } | null>(null);
  const [err, setErr] = useState("");
  const [busy, setBusy] = useState("");
  const [gone, setGone] = useState("");
  useEffect(() => { void tasksView().then(setV).catch(() => {}); }, []);
  if (!v) return null;
  const run = (p: Promise<TasksView>) => p.then((x) => { setV(x); setErr(""); }, (e) => setErr(taskError(lang, String(e))));
  const open = (x?: Task) => setEdit(x ? { id: x.id, name: x.name, instruction: x.instruction, time: hhmm(x.at), days: x.days } : { id: "", name: "", instruction: "", time: "09:00", days: { kind: "working" } });
  const save = () => {
    if (!edit) return;
    const at = minutes(edit.time);
    if (at === null) { setErr(taskError(lang, "bad_time")); return; }
    void run(tasksSave(edit.id, edit.name, edit.instruction, at, edit.days).then((x) => { setEdit(null); return x; }));
  };
  const pick = (d: number) => {
    if (!edit) return;
    const now = edit.days.kind === "pick" ? edit.days.days : [];
    setEdit({ ...edit, days: { kind: "pick", days: now.includes(d) ? now.filter((x) => x !== d) : [...now, d].sort() } });
  };
  return (
    <section className="card" data-testid="agent-tasks">
      <div className="row wrap"><h2 className="grow">{t(lang, "tk.title")}</h2><button className="ghost" onClick={() => open()} data-testid="tk-add">{t(lang, "tk.add")}</button></div>
      <p className="small mute">{t(lang, "tk.lead")}</p>
      {v.tasks.length === 0 && <p className="small mute" data-testid="tk-empty">{t(lang, "tk.empty")}</p>}
      {v.tasks.map(({ task: x, next_ms, days_words, time }) => {
        const last = x.runs[0];
        return (
          <div key={x.id} className="siterow" data-testid={"tk-" + x.id}>
            <div className="row wrap">
              <b className="grow" dir="auto">{x.name}</b>
              <button className={"tag " + (x.on ? "t-ok" : "t-off")} aria-pressed={x.on} onClick={() => void run(tasksSwitch(x.id, !x.on))} data-testid="tk-onoff">{t(lang, x.on ? "tk.on" : "tk.off")}</button>
            </div>
            <p className="small" dir="auto" data-testid="tk-instr">{x.instruction}</p>
            <p className="small mute" data-testid="tk-when">{t(lang, "tk.when", { d: days_words, t: time })}{next_ms ? " · " + t(lang, "tk.next", { w: when(next_ms) }) : ""}</p>
            {last && (
              <p className="small" dir="auto" data-testid="tk-last">
                <span className="mute">{t(lang, "tk.last", { w: when(last.at_ms) })}{last.late ? " · " + t(lang, "tk.late") : ""}: </span>{last.answer}
                {last.waiting > 0 && <> <span className="chip warn" data-testid="tk-waiting">{t(lang, "tk.waiting", { n: last.waiting })}</span></>}
                {last.chat && onOpenChat && <> · <button className="link" onClick={() => onOpenChat(last.chat!)} data-testid="tk-chat">{t(lang, "tk.openChat")}</button></>}
              </p>
            )}
            <div className="row wrap">
              <button className="gold" disabled={!!busy} onClick={() => { setBusy(x.id); void run(tasksRunNow(x.id)).finally(() => setBusy("")); }} data-testid="tk-run">{t(lang, busy === x.id ? "tk.running" : "tk.runNow")}</button>
              <button className="ghost" onClick={() => open(x)} data-testid="tk-edit">{t(lang, "tk.edit")}</button>
              <button className="ghost" onClick={() => setGone(x.id)} data-testid="tk-delete">{t(lang, "tk.delete")}</button>
            </div>
            {gone === x.id && (
              <div className="row wrap ask small" role="alertdialog" data-testid="tk-delete-ask">
                <span className="grow">{t(lang, "tk.deleteAsk", { name: x.name })}</span>
                <button className="gold" onClick={() => { setGone(""); void run(tasksDelete(x.id)); }} data-testid="tk-delete-yes">{t(lang, "tk.delete")}</button>
                <button className="ghost" onClick={() => setGone("")}>{t(lang, "sites.no")}</button>
              </div>
            )}
          </div>
        );
      })}
      {edit && (
        <div className="siterow" data-testid="tk-form">
          <label className="small">{t(lang, "tk.name")}<input dir="auto" value={edit.name} placeholder="New crane tenders" onChange={(e) => setEdit({ ...edit, name: e.target.value })} data-testid="tk-name" /></label>
          <label className="small">{t(lang, "tk.instr")}<textarea dir="auto" rows={3} value={edit.instruction} placeholder={t(lang, "tk.instrHint")} onChange={(e) => setEdit({ ...edit, instruction: e.target.value })} data-testid="tk-instruction" /></label>
          <div className="row wrap small">
            <label>{t(lang, "tk.time")}<input className="time" value={edit.time} size={5} inputMode="numeric" onChange={(e) => setEdit({ ...edit, time: e.target.value })} data-testid="tk-time" /></label>
            <label>{t(lang, "tk.days")}
              <select value={edit.days.kind} onChange={(e) => setEdit({ ...edit, days: e.target.value === "pick" ? { kind: "pick", days: [] } : { kind: e.target.value as "every" | "working" } })} data-testid="tk-days">
                <option value="every">{t(lang, "tk.every")}</option>
                <option value="working">{t(lang, "tk.working")}</option>
                <option value="pick">{t(lang, "tk.pick")}</option>
              </select>
            </label>
          </div>
          {edit.days.kind === "pick" && (
            <div className="row wrap small" data-testid="tk-pickdays">
              {DAY.map((d, i) => <label key={d} className="row"><input type="checkbox" checked={edit.days.kind === "pick" && edit.days.days.includes(i)} onChange={() => pick(i)} data-testid={"tk-day-" + i} /> {d}</label>)}
            </div>
          )}
          <p className="small mute">{t(lang, "tk.asks")}</p>
          <div className="row"><button className="gold" onClick={save} data-testid="tk-save">{t(lang, "tk.save")}</button><button className="ghost" onClick={() => setEdit(null)}>{t(lang, "sites.no")}</button></div>
        </div>
      )}
      {err && <p className="warn small" role="alert" data-testid="tk-err">{err}</p>}
    </section>
  );
}
