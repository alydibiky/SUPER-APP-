// Tasks, like Claude Duet (Ali's pick TLD, OK 2026-12-12; mock-up https://claude.ai/artifact/BUqywFwJY11oU3Fd7WZtZC):
// lists Waiting on you · Active · Upcoming · Resolved · All (All → Scheduled with a switch per task, Resolved,
// Archived); tap a task → its thread (your instruction, each run's report, the decision cards with Allow once ·
// Edit first · Not now, Mark complete, reply to Claude). Which list a run is in is decided in one place
// (agent_tasks.rs `board`). Sending, submitting, signing up or buying waits for your Yes; it never pays.
import { useEffect, useState } from "react";
import { actionAnswer, tasksArchive, tasksComplete, tasksDelete, tasksPauseAll, tasksRunNow, tasksSave, tasksSwitch, tasksView, type Card, type Days, type Item, type Task, type TasksView } from "./agent";
import { hhmm, minutes } from "./duetText";
import { t, type Lang } from "./i18n";

const DAY = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
export const when = (ms: number) => new Date(ms).toLocaleString("en-GB", { weekday: "short", day: "numeric", month: "short", hour: "2-digit", minute: "2-digit", hour12: false, timeZone: "Africa/Cairo" });
type Tab = "waiting" | "active" | "upcoming" | "resolved" | "all";

export function taskError(lang: Lang, e: string): string {
  const k = e.replace(/^Error:\s*/, "");
  const m: Record<string, string> = { no_name: t(lang, "tk.err.name"), no_instruction: t(lang, "tk.err.instr"), bad_time: t(lang, "tk.err.time"), bad_days: t(lang, "tk.err.days"), too_many: t(lang, "tk.err.many") };
  return m[k] ?? k;
}

/** The short line under a run in a list (what Ali needs to know at a glance). */
export function itemLine(lang: Lang, it: Item): string {
  if (it.failed) return t(lang, "tb.failed");
  const n = it.cards?.length ?? it.actions.length;
  if (n > 0) return n === 1 && it.cards?.[0] ? it.cards[0].title : t(lang, "tk.waiting", { n });
  return t(lang, "tb.reviewed");
}

function Dot({ c }: { c: "gold" | "green" | "grey" }) { return <span className={"tbdot d-" + c} aria-hidden="true">●</span>; }

export function TasksBoard({ lang, onOpenChat, onChat }: { lang: Lang; onOpenChat?: (id: string) => void; onChat?: (text: string) => void }) {
  const [v, setV] = useState<TasksView | null>(null);
  const [tab, setTab] = useState<Tab>("waiting");
  const [open, setOpen] = useState<string>("");
  const [edit, setEdit] = useState<{ id: string; name: string; instruction: string; time: string; days: Days } | null>(null);
  const [err, setErr] = useState("");
  const [busy, setBusy] = useState("");
  const [gone, setGone] = useState("");
  const [reply, setReply] = useState("");
  const [said, setSaid] = useState<Record<string, string>>({});
  const [showArch, setShowArch] = useState(false);
  const [showRes, setShowRes] = useState(false);
  useEffect(() => { void tasksView().then(setV).catch(() => {}); }, []);
  if (!v) return null;
  const b = v.board;
  const run = (p: Promise<TasksView>) => p.then((x) => { setV(x); setErr(""); }, (e) => setErr(taskError(lang, String(e))));
  const task = (id: string) => v.tasks.find((r) => r.task.id === id);
  const startEdit = (x?: Task) => setEdit(x ? { id: x.id, name: x.name, instruction: x.instruction, time: hhmm(x.at), days: x.days } : { id: "", name: "", instruction: "", time: "09:00", days: { kind: "working" } });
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
  const answer = (c: Card, yes: boolean) => void actionAnswer(c.id, yes).then((r) => { setSaid({ ...said, [c.id]: yes ? r : t(lang, "tb.notNow") }); return tasksView(); }).then(setV, (e) => setErr(String(e)));
  const chips: [Tab, string, number][] = [["waiting", t(lang, "tb.waiting"), b.waiting.length], ["active", t(lang, "tb.active"), b.active.length], ["upcoming", t(lang, "tb.upcoming"), b.upcoming.length], ["resolved", t(lang, "tb.resolved"), b.resolved.length], ["all", t(lang, "tb.all"), b.all]];

  const form = edit && (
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
  );

  // ---------- one task's thread ----------
  const row = open ? task(open) : undefined;
  if (row) {
    const x = row.task;
    const runs = [...x.runs].reverse(); // oldest first, like a chat
    const waitingItems = b.waiting.filter((w) => w.task_id === x.id);
    return (
      <section className="card tbthread" data-testid="tb-thread">
        <div className="row wrap">
          <button className="link" onClick={() => { setOpen(""); setReply(""); }} data-testid="tb-back">‹ {t(lang, "tb.title")}</button>
          <b className="grow" dir="auto">{x.name}</b>
          <span className="chip tbwhen" data-testid="tb-when">{t(lang, "tk.when", { d: row.days_words, t: row.time })}{row.next_ms && x.on && !x.archived && !b.paused ? " · " + t(lang, "tk.next", { w: when(row.next_ms) }) : ""}</span>
        </div>
        <div className="bubble me" dir="auto" data-testid="tb-instr">{x.instruction}</div>
        {runs.length === 0 && <p className="small mute">{t(lang, "tb.noRuns")}</p>}
        {runs.map((r) => {
          const w = waitingItems.find((i) => i.at_ms === r.at_ms);
          return (
            <div key={r.at_ms} className="tbrun" data-testid="tb-run">
              <div className="bubble ai" dir="auto"><span className="mute small">{when(r.at_ms)}{r.late ? " · " + t(lang, "tk.late") : ""}</span> {r.answer}
                {r.chat && onOpenChat && <> · <button className="link small" onClick={() => onOpenChat(r.chat!)} data-testid="tk-chat">{t(lang, "tk.openChat")}</button></>}
              </div>
              {(w?.cards ?? []).map((c) => (
                <div key={c.id} className="tbdecide" role="group" aria-label={t(lang, "tb.decide")} data-testid="tb-card">
                  <b dir="auto">{t(lang, "tb.decide")} · {c.title}</b>
                  <pre dir="auto" className="codepre small" data-testid="tb-card-detail">{c.detail}</pre>
                  <p className="small mute">{t(lang, "tb.decideSub")}</p>
                  <div className="row wrap">
                    <button className="gold" onClick={() => answer(c, true)} data-testid="tb-allow">{t(lang, "mcp.ask.allow")}</button>
                    {r.chat && onOpenChat && <button className="ghost" onClick={() => onOpenChat(r.chat!)} data-testid="tb-editfirst">{t(lang, "tb.editFirst")}</button>}
                    <button className="ghost" onClick={() => answer(c, false)} data-testid="tb-notnow">{t(lang, "tb.notNow")}</button>
                  </div>
                </div>
              ))}
              {Object.entries(said).filter(([id]) => r.actions?.includes(id)).map(([id, s]) => <p key={id} className="small" data-testid="tb-said">✓ {s}</p>)}
              {w && <div className="row"><span className="grow" /><button className="ghost" onClick={() => void run(tasksComplete(x.id, r.at_ms))} data-testid="tb-complete">{t(lang, "tb.complete")}</button></div>}
            </div>
          );
        })}
        {onChat && (
          <div className="row" data-testid="tb-reply">
            <input className="grow" dir="auto" value={reply} placeholder={t(lang, "tb.reply")} onChange={(e) => setReply(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter" && reply.trim()) onChat(t(lang, "tb.replyText", { name: x.name, text: reply.trim() })); }} data-testid="tb-reply-box" />
            <button className="ghost" disabled={!reply.trim()} onClick={() => onChat(t(lang, "tb.replyText", { name: x.name, text: reply.trim() }))} data-testid="tb-reply-send">{t(lang, "tb.send")}</button>
          </div>
        )}
        <div className="row wrap">
          <button className="gold" disabled={!!busy} onClick={() => { setBusy(x.id); void run(tasksRunNow(x.id)).finally(() => setBusy("")); }} data-testid="tk-run">{t(lang, busy === x.id ? "tk.running" : "tk.runNow")}</button>
          <button className="ghost" onClick={() => startEdit(x)} data-testid="tk-edit">{t(lang, "tk.edit")}</button>
          <button className="ghost" onClick={() => void run(tasksSwitch(x.id, !x.on))} data-testid="tk-onoff">{t(lang, x.on ? "tb.turnOff" : "tb.turnOn")}</button>
          <button className="ghost" onClick={() => void run(tasksArchive(x.id, !x.archived))} data-testid="tb-archive">{t(lang, x.archived ? "tb.unarchive" : "tb.archive")}</button>
          <button className="ghost" onClick={() => setGone(x.id)} data-testid="tk-delete">{t(lang, "tk.delete")}</button>
        </div>
        {gone === x.id && (
          <div className="row wrap ask small" role="alertdialog" data-testid="tk-delete-ask">
            <span className="grow">{t(lang, "tk.deleteAsk", { name: x.name })}</span>
            <button className="gold" onClick={() => { setGone(""); setOpen(""); void run(tasksDelete(x.id)); }} data-testid="tk-delete-yes">{t(lang, "tk.delete")}</button>
            <button className="ghost" onClick={() => setGone("")}>{t(lang, "sites.no")}</button>
          </div>
        )}
        {form}
        {err && <p className="warn small" role="alert" data-testid="tk-err">{err}</p>}
      </section>
    );
  }

  // ---------- the lists ----------
  const line = (key: string, dot: "gold" | "green" | "grey", id: string, name: string, sub: string, btn?: string) => (
    <div key={key} className="tbrow" role="button" tabIndex={0} onClick={() => setOpen(id)} onKeyDown={(e) => { if (e.key === "Enter") setOpen(id); }} data-testid={"tb-row-" + id}>
      <Dot c={dot} /><div className="grow tbtext"><b dir="auto">{name}</b><span className="mute small" dir="auto">{sub}</span></div>{btn && <span className="btnlike gold small">{btn}</span>}
    </div>
  );
  const head = (k: string, n: number) => <div className="tbhead small mute" data-testid={"tb-head-" + k}>{t(lang, ("tb." + k) as "tb.waiting")} · {n}</div>;
  const sec = {
    waiting: () => <>{head("waiting", b.waiting.length)}{b.waiting.length === 0 && <p className="small mute">{t(lang, "tb.nothingWaiting")}</p>}{b.waiting.map((w) => line("w" + w.task_id + w.at_ms, "gold", w.task_id, w.name, itemLine(lang, w), t(lang, "tb.review")))}</>,
    active: () => <>{head("active", b.active.length)}{b.active.map((a) => line("a" + a.task_id, "green", a.task_id, a.name, t(lang, "tb.working")))}</>,
    upcoming: () => <>{head("upcoming", b.upcoming.length)}{b.paused && <p className="small warn">{t(lang, "tb.pausedLine")}</p>}{b.upcoming.map((u) => line("u" + u.task_id, "green", u.task_id, u.name, when(u.next_ms)))}</>,
    resolved: () => <>{head("resolved", b.resolved.length)}{b.resolved.map((r) => line("r" + r.task_id + r.at_ms, "grey", r.task_id, r.name, when(r.at_ms) + " · " + r.answer.slice(0, 90)))}</>,
  };
  return (
    <section className="card" data-testid="tasks-board">
      <div className="row wrap"><h2 className="grow">{t(lang, "tb.title")}</h2><button className="ghost" onClick={() => startEdit()} data-testid="tk-add">{t(lang, "tb.new")}</button></div>
      {b.paused && (
        <div className="row wrap ask small" data-testid="tb-paused">
          <span className="grow">{t(lang, "tb.paused")}</span>
          <button className="gold" onClick={() => void run(tasksPauseAll(false))} data-testid="tb-resume">{t(lang, "tb.resume")}</button>
        </div>
      )}
      <div className="row wrap tbchips" role="tablist" data-testid="tb-chips">
        {chips.map(([k, label, n]) => <button key={k} role="tab" aria-selected={tab === k} className={"chip" + (tab === k ? " warn" : "")} onClick={() => setTab(k)} data-testid={"tb-chip-" + k}>{label} · {n}</button>)}
      </div>
      {v.tasks.length === 0 && <p className="small mute" data-testid="tk-empty">{t(lang, "tk.empty")}</p>}
      {tab === "waiting" && <>{sec.waiting()}{sec.active()}{sec.upcoming()}{sec.resolved()}</>}
      {tab === "active" && sec.active()}
      {tab === "upcoming" && sec.upcoming()}
      {tab === "resolved" && sec.resolved()}
      {tab === "all" && (
        <div data-testid="tb-all">
          <div className="tbhead small mute">▾ {t(lang, "tb.scheduled")} · {b.scheduled.length}</div>
          {b.scheduled.map((id) => { const r = task(id); if (!r) return null; return (
            <div key={id} className="tbrow" data-testid={"tb-sched-" + id}>
              <b dir="auto" role="button" tabIndex={0} onClick={() => setOpen(id)} onKeyDown={(e) => { if (e.key === "Enter") setOpen(id); }}>{r.task.name}</b>
              <span className="grow mute small">{t(lang, "tk.when", { d: r.days_words, t: r.time })}</span>
              <button className={"tag " + (r.task.on ? "t-ok" : "t-off")} role="switch" aria-checked={r.task.on} onClick={() => void run(tasksSwitch(id, !r.task.on))} data-testid="tb-switch">{r.task.on ? "● " + t(lang, "tk.on") : "○ " + t(lang, "tk.off")}</button>
            </div>
          ); })}
          <button className="link tbhead small" onClick={() => setShowRes(!showRes)} data-testid="tb-all-resolved">{showRes ? "▾" : "▸"} {t(lang, "tb.resolved")} · {b.resolved.length}</button>
          {showRes && b.resolved.map((r) => line("ar" + r.task_id + r.at_ms, "grey", r.task_id, r.name, when(r.at_ms)))}
          <button className="link tbhead small" onClick={() => setShowArch(!showArch)} data-testid="tb-all-archived">{showArch ? "▾" : "▸"} {t(lang, "tb.archived")} · {b.archived.length}</button>
          {showArch && b.archived.map((id) => { const r = task(id); return r && (
            <div key={id} className="tbrow" data-testid={"tb-arch-" + id}><b dir="auto">{r.task.name}</b><span className="grow" /><button className="ghost small" onClick={() => void run(tasksArchive(id, false))} data-testid="tb-unarchive">{t(lang, "tb.unarchive")}</button></div>
          ); })}
          <label className="row small tbpause" data-testid="tb-pauseall"><input type="checkbox" checked={b.paused} onChange={(e) => void run(tasksPauseAll(e.target.checked))} data-testid="tb-pauseall-box" /> {t(lang, "tb.pauseAll")}</label>
        </div>
      )}
      <p className="small mute">{t(lang, "tb.rules")}</p>
      {form}
      {err && <p className="warn small" role="alert" data-testid="tk-err">{err}</p>}
    </section>
  );
}
