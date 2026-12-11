// PC control (PC1–PC5 + LC4), like Claude: say it → the whole plan (every rename) → a new folder or app is asked the
// first time (Always / Just this job / No) → "Do it" (one OK) → the steps tick ✓ as they're done; a step that still
// asks (installing, settings) gets its own Allow once / No; the red Stop stays on top (or Ctrl+Alt+Backspace, or push
// the mouse into the top-left corner). Passwords and payments are refused; nothing is deleted here.
import { useEffect, useState } from "react";
import { t, type Lang } from "./i18n";
import { pcAnswer, pcJob, pcOk, pcPermit, pcPlan, pcRun, pcStop, stepLine, type Job } from "./pc";

export function PcScreen({ lang }: { lang: Lang }) {
  const [say, setSay] = useState("");
  const [job, setJob] = useState<Job | null>(null);
  const [need, setNeed] = useState<{ item: string; app: boolean; answer?: string }[]>([]);
  const [asking, setAsking] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState("");
  const running = job?.state === "running";
  useEffect(() => {
    if (!job || (job.state !== "running" && job.state !== "ok")) return;
    const i = setInterval(() => { pcJob().then((r) => { if (r.job) setJob(r.job); setAsking(r.asking); }).catch(() => {}); }, 300);
    return () => clearInterval(i);
  }, [job?.state]); // eslint-disable-line react-hooks/exhaustive-deps
  const plan = async () => {
    setBusy(true); setMsg(""); setJob(null);
    try { const p = await pcPlan(say); setJob(p.job); setNeed([...p.need_folders.map((item) => ({ item, app: false })), ...p.need_apps.map((item) => ({ item, app: true }))]); }
    catch (e) { setMsg(t(lang, "pc.planFailed", { e: String(e) })); } finally { setBusy(false); }
  };
  const answer = async (i: number, how: "always" | "once" | "no") => { await pcPermit(need[i].item, need[i].app, how); setNeed(need.map((n, k) => (k === i ? { ...n, answer: how } : n))); };
  const doIt = async () => {
    try { const [c, a] = await pcOk(); setMsg(t(lang, "pc.okd", { c, a })); await pcRun(); setJob((j) => (j ? { ...j, state: "running" } : j)); }
    catch (e) { setMsg(t(lang, "pc.refused", { e: String(e) })); }
  };
  const done = job?.ticks.filter((x) => x.state === "done").length ?? 0;
  return (
    <div className="page pc" data-testid="pc">
      <h1>{t(lang, "pc.title")}</h1>
      <p className="mute small">{t(lang, "pc.sub")}</p>
      <div className="row wrap">
        <input className="grow" value={say} onChange={(e) => setSay(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter" && say.trim()) void plan(); }} dir="auto" placeholder={t(lang, "pc.hint")} data-testid="pc-say" />
        <button className="gold" disabled={busy || !say.trim() || running} onClick={() => void plan()} data-testid="pc-plan">{t(lang, busy ? "pc.planning" : "pc.planBtn")}</button>
      </div>
      {msg && <p className="small cn-note" role="status" data-testid="pc-msg">{msg}</p>}
      {job && (
        <div className="pc-main">
          <div className="card" data-testid="pc-steps">
            <b>{job.state === "planned" ? t(lang, "pc.plan", { n: job.steps.length }) : t(lang, "pc.progress", { d: done, n: job.steps.length })}</b>
            <ol className="pc-list">{job.steps.map((s, i) => {
              const tk = job.ticks[i];
              const mark = tk.state === "done" ? "✓" : tk.state === "planned" ? (running && job.ticks.findIndex((x) => x.state === "planned") === i ? "…" : "○") : tk.state === "stopped" ? "■" : "✗";
              return <li key={i} className={"pc-step " + tk.state} data-testid="pc-step"><span className="pc-mark">{mark}</span> <span dir="auto">{stepLine(s)}</span>{tk.why && <span className="small mute"> · {tk.why}</span>}</li>;
            })}</ol>
          </div>
          {job.state === "planned" && (
            <div className="card" data-testid="pc-need">
              {need.length > 0 && <b>{t(lang, "pc.needTitle")}</b>}
              {need.map((n, i) => (
                <div key={n.item} className="row wrap small" data-testid="pc-need-item">
                  <span className="grow" dir="ltr">{n.app ? "🧩 " : "📁 "}{n.item}</span>
                  {n.answer ? <b>{t(lang, `pc.a.${n.answer}` as never)}</b> : <>
                    <button className="ghost" onClick={() => void answer(i, "always")} data-testid="pc-always">{t(lang, "pc.always")}</button>
                    <button className="gold" onClick={() => void answer(i, "once")} data-testid="pc-once">{t(lang, "pc.once")}</button>
                    <button className="ghost" onClick={() => void answer(i, "no")} data-testid="pc-no">{t(lang, "pc.no")}</button></>}
                </div>
              ))}
              <p className="small mute">{t(lang, "pc.rules")}</p>
              <button className="gold" disabled={need.some((n) => !n.answer)} onClick={() => void doIt()} data-testid="pc-doit">{t(lang, "pc.doIt", { n: job.steps.length })}</button>
            </div>
          )}
          {asking !== null && job.steps[asking] && (
            <div className="webcard ask" role="alertdialog" data-testid="pc-ask">
              <b dir="auto">{t(lang, "pc.askOne", { s: stepLine(job.steps[asking]) })}</b>
              <div className="row wrap"><button className="gold" onClick={() => void pcAnswer(true)} data-testid="pc-ask-yes">{t(lang, "mcp.ask.allow")}</button><button className="ghost" onClick={() => void pcAnswer(false)} data-testid="pc-ask-no">{t(lang, "mcp.ask.no")}</button></div>
            </div>
          )}
          {(job.state === "finished" || job.state === "stopped") && <p className="small" role="status" data-testid="pc-end">{t(lang, job.state === "stopped" ? "pc.stopped" : "pc.finished", { d: done, n: job.steps.length })}</p>}
        </div>
      )}
      {running && <button className="pc-stop" onClick={() => void pcStop()} data-testid="pc-stop">■ {t(lang, "pc.stop")}</button>}
    </div>
  );
}
