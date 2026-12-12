// Settings → Changes (LC5, SI-1…SI-5): ask → plan + preview → OK, build it → every test on a copy → what changed →
// Switch it on (a red safety change needs two OKs) → Back to before. The preview runs in a frame with no scripts.
import { useEffect, useState } from "react";
import { changeAsk, changeBack, changeDrop, changeOk, changeOkPlan, changesSource, changesView, type Change, type ChangesView } from "./changes";
import { t, type Lang } from "./i18n";

// The preview can't run anything (no allow-scripts); same-origin only lets the app read its height to show it whole.
const fit = (f: HTMLIFrameElement) => {
  try {
    const d = f.contentDocument?.documentElement;
    if (!d) return;
    f.style.height = "120px";  // measure from small, so it can shrink too
    d.style.overflow = "hidden";  // no scrollbar, so the width (and the wrapping) doesn't change after measuring
    f.style.height = Math.min(d.scrollHeight + 4, 900) + "px";
  } catch { /* keep the default height */ }
};

function Item({ lang, c, busy, act }: { lang: Lang; c: Change; busy: boolean; act: (f: () => Promise<ChangesView>, ask?: string) => void }) {
  const tests = c.tests && c.tests.failed === 0 && c.tests.passed > 0 ? t(lang, "ch.tests", { p: c.tests.passed, n: c.tests.passed }) : "";
  const added = c.files.reduce((s, f) => s + f.tests_added, 0);
  return (
    <li className={"chg" + (c.red ? " red" : "")} data-testid={"ch-item-" + c.id} data-stage={c.stage}>
      <div className="row wrap"><b className="grow">{c.ask}</b>{tests && <span className="mute small" data-testid={"ch-tests-" + c.id}>{tests}</span>}</div>
      {c.stage === "plan" && <>
        <p className="small mute">{t(lang, "ch.preview")}</p>
        <iframe className="chgprev" sandbox="allow-same-origin" srcDoc={c.preview} ref={(f) => { if (!f) return; f.addEventListener("load", () => fit(f)); if (f.contentDocument?.readyState === "complete") fit(f); let w = 0; new ResizeObserver(() => { if (f.clientWidth !== w) { w = f.clientWidth; fit(f); } }).observe(f); }} title={t(lang, "ch.preview")} data-testid={"ch-preview-" + c.id} />
        <h3 className="small">{t(lang, "ch.understood")}</h3>
        <ol className="small" data-testid={"ch-understood-" + c.id}>{c.understood.map((u, i) => <li key={i}>{u}</li>)}</ol>
        <div className="row wrap">
          <button className="gold" disabled={busy} onClick={() => act(() => changeOkPlan(c.id))} data-testid={"ch-okbuild-" + c.id}>{t(lang, "ch.okBuild")}</button>
          <button onClick={() => act(() => changeDrop(c.id), c.ask)} data-testid={"ch-changesomething-" + c.id}>{t(lang, "ch.changeSomething")}</button>
        </div>
      </>}
      {c.stage === "building" && <p className="small" data-testid={"ch-building-" + c.id}>{t(lang, "ch.building")}</p>}
      {(c.stage === "tested" || c.stage === "on") && c.files.length > 0 && <>
        <h3 className="small">{t(lang, "ch.files")}{added > 0 && <span className="mute"> · {t(lang, "ch.testsAdded", { n: added })}</span>}</h3>
        <ul className="small chgfiles" data-testid={"ch-files-" + c.id}>{c.files.map((f) => (
          <li key={f.path} className={f.red ? "redtext" : ""}><code>{f.path}</code> <span className="mute">{f.new ? t(lang, "ch.new") + " · " : ""}+{f.added} −{f.removed}</span></li>
        ))}</ul>
      </>}
      {c.stage === "tested" && <>
        {c.red && <p className="small redtext" role="alert" data-testid={"ch-red-" + c.id}>⚠ {t(lang, "ch.red")}</p>}
        <div className="row wrap">
          <button className="gold" onClick={() => act(() => changeOk(c.id))} data-testid={"ch-on-" + c.id}>{t(lang, c.red && c.oks >= 1 ? "ch.switchOn2" : "ch.switchOn")}</button>
          <button onClick={() => act(() => changeDrop(c.id))} data-testid={"ch-no-" + c.id}>{t(lang, "ch.no")}</button>
        </div>
      </>}
      {c.stage === "on" && <div className="row wrap"><span className="small mute grow">{t(lang, "ch.st.on")}</span>
        <button onClick={() => act(() => changeBack(c.id))} data-testid={"ch-back-" + c.id}>{t(lang, "ch.back")}</button></div>}
      {c.stage === "undone" && <p className="small mute">{t(lang, "ch.st.undone")}</p>}
      {c.stage === "dropped" && <p className="small mute">{t(lang, "ch.st.dropped")}</p>}
      {c.stage === "failed" && <p className="small redtext" data-testid={"ch-failed-" + c.id}>{t(lang, "ch.st.failed", { why: c.why })}</p>}
    </li>
  );
}

export function ChangesSection({ lang }: { lang: Lang }) {
  const [v, setV] = useState<ChangesView | null>(null);
  const [ask, setAsk] = useState("");
  const [dir, setDir] = useState("");
  const [err, setErr] = useState("");
  const [planning, setPlanning] = useState(false);
  useEffect(() => { void changesView().then((x) => { setV(x); setDir(x.source); }).catch(() => {}); }, []);
  useEffect(() => {
    if (!v?.busy) return;
    const h = setInterval(() => void changesView().then(setV).catch(() => {}), 3000);
    return () => clearInterval(h);
  }, [v?.busy]);
  if (!v) return null;
  const act = (f: () => Promise<ChangesView>, back?: string) => void f().then((x) => { setV(x); setErr(""); if (back) setAsk(back); }, (e) => setErr(String(e)));
  const plan = () => { setPlanning(true); void changeAsk(ask).then((x) => { setV(x); setAsk(""); setErr(""); }, (e) => setErr(String(e))).finally(() => setPlanning(false)); };
  return (
    <section className="card" aria-labelledby="set-changes" data-testid="set-changes">
      <h2 id="set-changes">{t(lang, "ch.title")}</h2>
      <p className="small mute">{t(lang, "ch.intro")}</p>
      <label className="small" htmlFor="ch-dir">{t(lang, "ch.source")}</label>
      <div className="row wrap">
        <input id="ch-dir" className="grow" dir="ltr" value={dir} onChange={(e) => setDir(e.target.value)} data-testid="ch-dir" />
        <button onClick={() => act(() => changesSource(dir))} disabled={!dir.trim() || dir.trim() === v.source} data-testid="ch-dir-use">{t(lang, "ch.sourceUse")}</button>
      </div>
      {!v.source && <p className="small mute" data-testid="ch-nosource">{t(lang, "ch.sourceNone")}</p>}
      <label className="small" htmlFor="ch-ask">{t(lang, "ch.ask")}</label>
      <div className="row wrap">
        <textarea id="ch-ask" className="grow" rows={2} value={ask} placeholder={t(lang, "ch.askPh")} onChange={(e) => setAsk(e.target.value)} data-testid="ch-ask" />
        <button className="gold" disabled={!ask.trim() || !v.source || planning} onClick={plan} data-testid="ch-plan">{t(lang, "ch.plan")}</button>
      </div>
      {planning && <p className="small" data-testid="ch-planning">{t(lang, "ch.planning")}</p>}
      {err && <p className="small redtext" role="alert" data-testid="ch-err">{err}</p>}
      <ul className="chglist">{v.list.map((c) => <Item key={c.id} lang={lang} c={c} busy={!!v.busy} act={act} />)}</ul>
    </section>
  );
}
