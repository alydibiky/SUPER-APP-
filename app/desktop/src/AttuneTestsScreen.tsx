// QA2 Attune tests (Ali's OK QU1–QU8, 2026-12-12; mockups/attune_test_qa2.html): your tests with their last result →
// New test (say it): the AI writes the steps, you change any line → Run: the steps tick ✓ / ✗ live with the phone's
// screen → the report (what differed, the screenshots). A step that taps Send, Pay, Delete, Approve or Confirm asks
// first (Allow once / Skip it); passwords and card numbers are never typed. adb (Google's) downloads only after Yes.
import { useEffect, useState } from "react";
import { t, type Lang } from "./i18n";
import { atAdbGet, atAnswer, atCheck, atDelete, atDevices, atRun, atSave, atSettings, atShot, atStop, atView, atWrite, type ATest, type AtView, type StepResult } from "./attuneTests";

const when = (ms: number) => new Date(ms).toLocaleString("en-GB", { weekday: "short", hour: "2-digit", minute: "2-digit", hour12: false, timeZone: "Africa/Cairo" });

function Steps({ lines, results, asking }: { lines: string[]; results: StepResult[]; asking?: number }) {
  return (
    <ol className="atsteps small" data-testid="at-steps">
      {lines.map((l, i) => {
        const r = results.find((x) => x.n === i + 1);
        const mark = r ? (r.ok ? "✓" : r.ok === false ? "✗" : "–") : asking === i + 1 ? "?" : "○";
        return <li key={i} className={r?.ok === false ? "bad" : r ? "done" : ""} data-testid="at-step"><span className="atmark">{mark}</span> <span dir="auto">{l}</span>{r?.detail && <span className="mute"> · {r.detail}</span>}</li>;
      })}
    </ol>
  );
}

export function AttuneTestsScreen({ lang }: { lang: Lang }) {
  const [v, setV] = useState<AtView | null>(null);
  const [say, setSay] = useState("");
  const [draft, setDraft] = useState<{ id: string; name: string; words: string; script: string; asks: number[] } | null>(null);
  const [busy, setBusy] = useState("");
  const [err, setErr] = useState("");
  const [open, setOpen] = useState("");
  const [shot, setShot] = useState<string | null>(null);
  const [askAdb, setAskAdb] = useState(false);
  const [phones, setPhones] = useState<string>("");
  const load = () => atView().then(setV).catch((e) => setErr(String(e)));
  useEffect(() => { void load(); }, []);
  const running = !!v?.run.running;
  useEffect(() => {
    if (!running) return;
    const h = setInterval(() => void atView().then(setV).catch(() => {}), 400);
    return () => clearInterval(h);
  }, [running]);
  // the phone's latest picture while it runs, and the failed step's after
  useEffect(() => {
    const r = v?.run;
    if (!r) return;
    const last = [...r.steps].reverse().find((s) => s.shot && (running || s.ok === false));
    if (last && r.dir) void atShot(`${r.dir}/${last.shot}`).then(setShot);
  }, [v?.run.steps.length, running]); // eslint-disable-line react-hooks/exhaustive-deps
  if (!v) return null;
  const tests = v.store.tests;
  const write = async () => {
    setBusy("write"); setErr("");
    try { const w = await atWrite(say); setDraft({ id: "", name: say.slice(0, 40), words: say, script: w.script, asks: w.asks }); } catch (e) { setErr(String(e)); } finally { setBusy(""); }
  };
  const check = async (script: string) => { if (!draft) return; try { const c = await atCheck(script); setDraft({ ...draft, script, asks: c.asks }); setErr(""); } catch (e) { setDraft({ ...draft, script }); setErr(String(e)); } };
  const save = async (andRun: boolean) => {
    if (!draft) return;
    try { const t2 = await atSave(draft.id, draft.name, draft.words, draft.script); setDraft(null); setSay(""); await load(); if (andRun) await run(t2); } catch (e) { setErr(String(e)); }
  };
  const run = async (x: ATest) => {
    setErr(""); setShot(null); setOpen(x.id);
    if (!v.adb) { setAskAdb(true); return; }
    try { await atRun(x.id); await load(); } catch (e) { setErr(String(e)); }
  };
  const r = v.run;
  const shown = tests.find((x) => x.id === (r.test || open));
  return (
    <div className="page attune" data-testid="attune-tests">
      <div className="row wrap"><h1 className="grow">{t(lang, "qa.title")}</h1></div>
      <p className="mute small">{t(lang, "qa.sub")}</p>

      <section className="card" data-testid="at-list">
        <div className="row wrap"><b className="grow">{t(lang, "qa.yours", { n: tests.length })}</b></div>
        {tests.length === 0 && <p className="small mute">{t(lang, "qa.none")}</p>}
        {tests.map((x) => (
          <div key={x.id} className="row wrap atrow" data-testid={"at-test-" + x.id}>
            <button className="link grow" onClick={() => setOpen(open === x.id ? "" : x.id)} dir="auto"><b>{x.name}</b></button>
            {x.last && <span className={"chip" + (x.last.passed ? "" : " warn")} data-testid="at-last">{t(lang, x.last.passed ? "qa.passed" : "qa.failed", { ok: x.last.ok, n: x.last.total, w: when(x.last.at_ms) })}</span>}
            <button className="gold" disabled={running} onClick={() => void run(x)} data-testid="at-run">{t(lang, "qa.run")}</button>
          </div>
        ))}
        <p className="small mute" data-testid="at-phone">{v.adb ? t(lang, "qa.adbReady") : t(lang, "qa.adbMissing")}{phones && " · " + phones}
          {v.adb && <> · <button className="link small" onClick={() => void atDevices().then((d) => setPhones(d.devices.length ? d.devices.map((p) => `${p.model || p.serial} (${p.state === "device" ? "USB" : p.state})`).join(", ") : t(lang, "qa.noPhone")), (e) => setErr(String(e)))} data-testid="at-find">{t(lang, "qa.findPhone")}</button></>}
        </p>
      </section>

      {askAdb && (
        <section className="card ask" role="alertdialog" data-testid="at-adb-ask">
          <b>{t(lang, "qa.adbTitle")}</b>
          <p className="small">{t(lang, "qa.adbBody")}</p>
          <ol className="small" data-testid="at-usb-steps">{[1, 2, 3, 4].map((i) => <li key={i}>{t(lang, ("qa.usb" + i) as "qa.usb1")}</li>)}</ol>
          <div className="row wrap">
            <button className="gold" disabled={busy === "adb"} onClick={() => { setBusy("adb"); void atAdbGet().then(() => { setAskAdb(false); return load(); }, (e) => setErr(String(e))).finally(() => setBusy("")); }} data-testid="at-adb-yes">{t(lang, busy === "adb" ? "qa.adbGetting" : "qa.adbYes")}</button>
            <button className="ghost" onClick={() => setAskAdb(false)}>{t(lang, "sites.no")}</button>
          </div>
        </section>
      )}

      <section className="card" data-testid="at-new">
        <b>{t(lang, "qa.new")}</b>
        <div className="row wrap">
          <input className="grow" dir="auto" value={say} placeholder={t(lang, "qa.sayPh")} onChange={(e) => setSay(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter" && say.trim()) void write(); }} data-testid="at-say" />
          <button className="gold" disabled={!say.trim() || !!busy} onClick={() => void write()} data-testid="at-write">{t(lang, busy === "write" ? "qa.writing" : "qa.write")}</button>
        </div>
        {draft && (
          <div className="atdraft" data-testid="at-draft">
            <p className="small"><b>{t(lang, "qa.draftTitle", { n: draft.script.split("\n").filter((l) => l.trim()).length })}</b></p>
            <textarea dir="auto" rows={Math.min(14, draft.script.split("\n").length + 1)} value={draft.script} onChange={(e) => setDraft({ ...draft, script: e.target.value })} onBlur={(e) => void check(e.target.value)} data-testid="at-script" />
            {draft.asks.length > 0 && <p className="small" data-testid="at-asks">⚠ {t(lang, "qa.asksFirst", { list: draft.asks.join(", ") })}</p>}
            <label className="small">{t(lang, "qa.name")} <input dir="auto" value={draft.name} onChange={(e) => setDraft({ ...draft, name: e.target.value })} data-testid="at-name" /></label>
            <div className="row wrap">
              <button className="gold" onClick={() => void save(true)} data-testid="at-saverun">{t(lang, "qa.run")}</button>
              <button className="ghost" onClick={() => void save(false)} data-testid="at-save">{t(lang, "qa.saveOnly")}</button>
            </div>
          </div>
        )}
      </section>

      {shown && (r.test === shown.id || open === shown.id) && (
        <section className="card" data-testid="at-runcard">
          <div className="row wrap">
            <b className="grow" dir="auto">{shown.name}</b>
            {r.test === shown.id && r.running && <span className="small">{t(lang, "qa.running", { k: r.steps.length, n: shown.script.split("\n").filter(Boolean).length })}</span>}
            {r.test === shown.id && r.done && <span className={"chip" + (r.done.passed ? "" : " warn")} data-testid="at-result">{t(lang, r.done.passed ? "qa.reportPassed" : "qa.reportFailed", { ok: r.done.steps.filter((s) => s.ok).length, n: r.done.steps.length })}</span>}
          </div>
          <div className="atrun">
            <Steps lines={shown.script.split("\n").filter((l) => l.trim())} results={r.test === shown.id ? r.steps : []} asking={r.asking?.[0]} />
            {shot && <img className="atshot" src={shot} alt={t(lang, "qa.phoneScreen")} data-testid="at-shot" />}
          </div>
          {r.test === shown.id && r.asking && (
            <div className="ask small" role="alertdialog" data-testid="at-ask">
              <b>{t(lang, "qa.askTitle", { n: r.asking[0], said: r.asking[1] })}</b>
              <p>{t(lang, "qa.askBody")}</p>
              <div className="row wrap"><button className="gold" onClick={() => void atAnswer(true).then(load)} data-testid="at-allow">{t(lang, "mcp.ask.allow")}</button>
                <button className="ghost" onClick={() => void atAnswer(false).then(load)} data-testid="at-skip">{t(lang, "qa.skip")}</button></div>
            </div>
          )}
          {r.test === shown.id && r.done && r.done.steps.filter((s) => s.ok === false).map((s) => (
            <p key={s.n} className="small warn" data-testid="at-differed">{s.expected ? t(lang, "qa.differed", { n: s.n, want: s.expected, got: s.got }) : t(lang, "qa.stepFailed", { n: s.n, why: s.detail })}</p>
          ))}
          {r.test === shown.id && r.error && <p className="small warn">{r.error}</p>}
          <div className="row wrap">
            {running && r.test === shown.id ? <button className="ghost" onClick={() => void atStop().then(load)} data-testid="at-stop">{t(lang, "pc.stop")}</button>
              : <><button className="gold" onClick={() => void run(shown)} data-testid="at-again">{t(lang, "qa.again")}</button>
                <button className="ghost" onClick={() => setDraft({ id: shown.id, name: shown.name, words: shown.words, script: shown.script, asks: [] })} data-testid="at-edit">{t(lang, "tk.edit")}</button>
                <button className="ghost" onClick={() => void atDelete(shown.id).then(load)} data-testid="at-delete">{t(lang, "tk.delete")}</button></>}
          </div>
        </section>
      )}

      <details className="small" data-testid="at-settings">
        <summary>{t(lang, "qa.settings")}</summary>
        <label>{t(lang, "qa.package")} <input dir="ltr" defaultValue={v.store.package} onBlur={(e) => void atSettings(e.target.value, v.store.serial).then(load, (er) => setErr(String(er)))} data-testid="at-package" /></label>
      </details>
      {err && <p className="small warn" role="alert" data-testid="at-err">{err}</p>}
    </div>
  );
}
