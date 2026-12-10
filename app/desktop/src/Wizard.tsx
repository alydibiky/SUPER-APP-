// W (Ali's OK W-U1–W-U5, 2026-12-06): the first-run wizard, 3 screens: Welcome (language, your name) →
// Laptop check (memory, graphics, GPU memory, free disk; a MyASUS guide when GPU memory is too low) →
// Your AI models (sizes and licences first; nothing downloads before the tap; the Arabic model first).
// Every line comes from wizardText.ts; Rust reads the laptop and fetches the models.
import { useEffect, useState } from "react";
import { gb } from "./format";
import { t, type Lang } from "./i18n";
import { licenceLine, stateChip } from "./modelsText";
import { inTauri } from "./engine";
import { previewWizardTick, wizardDownload, wizardPause, wizardPlaces, wizardSave, wizardSetPlace, wizardView, type Places, type WizardView } from "./wizardData";
import { canChat, driveChoices, firstLine, leftLine, guideSteps, modelsButton, roleOf, rowLabel, rowNeed, rowValue, shortName, totalBar, totalLine } from "./wizardText";

export function Wizard({ lang, setLang, start = 0, onClose }: { lang: Lang; setLang: (l: Lang) => void; start?: number; onClose: (chat: boolean) => void }) {
  const [step, setStep] = useState(start);
  const [v, setV] = useState<WizardView | null>(null);
  const [name, setName] = useState<string | null>(null);
  const [guide, setGuide] = useState(-1);
  const [checking, setChecking] = useState(false);
  const [err, setErr] = useState("");
  const [places, setPlaces] = useState<Places | null>(null);
  const [picking, setPicking] = useState(false);
  const [restarting, setRestarting] = useState("");

  const load = () => {
    wizardPlaces().then(setPlaces).catch(() => {});
    return wizardView().then((x) => { setV(x); setName((n) => n ?? x.name); }).catch(() => {});
  };
  useEffect(() => {
    load();
    // the download moves (every 2 s), like the Models screen
    const id = window.setInterval(() => { if (!inTauri()) previewWizardTick(); load(); }, 2000);
    return () => window.clearInterval(id);
  }, []);

  if (!v) return null;
  const gpuRow = v.rows.find((r) => r.key === "gpu_mem");
  const diskRow = v.rows.find((r) => r.key === "disk");
  const steps = guideSteps(lang, v.gpu_target_gb);
  const btn = modelsButton(v.models, v.queue);
  const next = async () => { await wizardSave(name ?? "", false).catch(() => {}); setStep(step + 1); };
  const finish = async () => { await wizardSave(name ?? "", true).catch(() => {}); onClose(true); };
  const again = async () => { setChecking(true); await load(); setChecking(false); };
  const go = async (f: () => Promise<unknown>) => { setErr(""); try { await f(); await load(); } catch (e) { setErr(String(e)); } };

  return (
    <div className="wizard" data-testid="wizard" role="dialog" aria-modal="true" aria-labelledby="wiz-h">
      <div className="wizcard">
        <ol className="wizdots" aria-label={t(lang, "wiz.stepDots", { i: step + 1 })}>
          {(["wiz.s1", "wiz.s2", "wiz.s3"] as const).map((k, i) => (
            <li key={k} className={i === step ? "on" : i < step ? "done" : ""} aria-current={i === step ? "step" : undefined}><i>{i + 1}</i>{t(lang, k)}</li>
          ))}
        </ol>
        <p className="mute small wizleft" data-testid="wiz-left">{leftLine(lang, step)}</p>

        {step === 0 && (<>
          <h1 id="wiz-h">{t(lang, "wiz.s1")}</h1>
          <p className="mute">{t(lang, "wiz.welcome")}</p>
          <div className="wizfield">
            <span>{t(lang, "wiz.lang")}</span>
            <div className="row">
              <button className={"ghost" + (lang === "en" ? " on" : "")} aria-pressed={lang === "en"} onClick={() => setLang("en")} data-testid="wiz-en">English</button>
              <button className={"ghost" + (lang === "ar" ? " on" : "")} aria-pressed={lang === "ar"} onClick={() => setLang("ar")} data-testid="wiz-ar">عربي</button>
            </div>
          </div>
          <label className="wizfield">
            <span>{t(lang, "wiz.name")}</span>
            <input value={name ?? ""} onChange={(e) => setName(e.target.value)} maxLength={60} data-testid="wiz-name" />
          </label>
          <div className="wiznav"><span /><button className="gold" onClick={next} data-testid="wiz-next">{t(lang, "wiz.next")}</button></div>
        </>)}

        {step === 1 && (<>
          <h1 id="wiz-h">{t(lang, "wiz.s2")}</h1>
          <p className="mute">{t(lang, "wiz.checkSub")}</p>
          <ul className="wizrows" data-testid="wiz-rows">
            {v.rows.map((r) => (
              <li key={r.key} className={r.state} data-testid={"wiz-row-" + r.key}>
                <span>{rowLabel(lang, r.key)}</span>
                <b>{rowValue(lang, r)}</b>
                <em aria-label={r.state}>{r.state === "ok" ? "✓" : r.state === "low" ? "⚠" : "?"}</em>
                {rowNeed(lang, r) && <small>{rowNeed(lang, r)}</small>}
              </li>
            ))}
          </ul>
          {gpuRow?.state === "low" && (
            <div className="wizguide" data-testid="wiz-guide">
              <p>{t(lang, "wiz.gpuLow")} <b>{t(lang, "wiz.guide")}</b></p>
              {guide < 0 ? (<>
                <ol>{steps.map((s) => <li key={s}>{s}</li>)}</ol>
                <button className="gold" onClick={() => setGuide(0)} data-testid="wiz-show">{t(lang, "wiz.showStep")}</button>
              </>) : (<>
                <p className="mute small">{t(lang, "wiz.stepOf", { i: guide + 1, n: steps.length })}</p>
                <p className="wizonestep" data-testid="wiz-onestep">{steps[guide]}</p>
                <div className="row">
                  <button className="ghost" disabled={guide === 0} onClick={() => setGuide(guide - 1)}>{t(lang, "wiz.prevStep")}</button>
                  {guide < steps.length - 1
                    ? <button className="gold" onClick={() => setGuide(guide + 1)} data-testid="wiz-nextstep">{t(lang, "wiz.nextStep")}</button>
                    : <button className="gold" onClick={again} disabled={checking} data-testid="wiz-again">{t(lang, "wiz.checkAgain")}</button>}
                </div>
              </>)}
            </div>
          )}
          {diskRow?.state === "low" && <p className="wizwarn">{t(lang, "wiz.diskLow")}</p>}
          {v.rows.some((r) => r.state === "unknown") && <p className="mute small">{t(lang, "wiz.unknownNote")}</p>}
          <div className="wiznav">
            <button className="ghost" onClick={() => setStep(0)}>{t(lang, "wiz.back")}</button>
            <span className="row">
              <button className="ghost" onClick={again} disabled={checking} data-testid="wiz-check">{t(lang, "wiz.checkAgain")}</button>
              <button className="gold" onClick={next} data-testid="wiz-next">{t(lang, "wiz.next")}</button>
            </span>
          </div>
        </>)}

        {step === 2 && (<>
          <h1 id="wiz-h">{t(lang, "wiz.s3")}</h1>
          <p className="mute">{t(lang, "wiz.modelsSub")}</p>
          <ul className="wizmodels" data-testid="wiz-models">
            {v.models.map((m) => {
              const chip = stateChip(lang, m);
              return (
                <li key={m.id} data-testid={"wiz-model-" + m.id}>
                  <div className="row"><b>{shortName(m.name)}</b><span className="mute">({roleOf(lang, m.job)})</span><span className="grow" /><b>{t(lang, "wiz.gb", { n: gb(m.size_mb) })}</b></div>
                  <div className="mute small">{m.name}</div>
                  <div className="mute small">{licenceLine(lang, m)}</div>
                  {m.state !== "missing" && <span className={"chip " + (m.state === "installed" ? "ok" : chip.tone)}>{m.state === "installed" ? t(lang, "wiz.ready") : chip.text}</span>}
                </li>
              );
            })}
          </ul>
          {places && (() => {
            const cur = places.drives.find((d) => d.current);
            const drive = cur?.root ?? places.current;
            return (
              <div className="wizplace" data-testid="wiz-place">
                <p>💾 {t(lang, "wiz.place", { drive, free: cur?.free_mb != null ? gb(cur.free_mb) : "?", need: gb(places.need_mb) })}</p>
                {restarting ? <p className="mute small" role="status">{t(lang, "wiz.placeUse", { drive: restarting })}…</p>
                  : !picking ? (
                    places.can_change ? <button className="ghost" onClick={() => setPicking(true)} data-testid="wiz-place-change">{t(lang, "wiz.placeChange")}</button>
                      : places.why && <p className="mute small" data-testid="wiz-place-why">{t(lang, places.why === "has_models" ? "wiz.placeHas" : "wiz.placeNoOther")}</p>
                  ) : (
                    <ul className="wizdrives" data-testid="wiz-drives">
                      {driveChoices(lang, places).map((d) => (
                        <li key={d.root} className={d.pickable ? "" : "mute"}>
                          <span>{d.text}</span>
                          {d.pickable && <button className="gold" data-testid={"wiz-drive-" + d.root[0]}
                            onClick={() => { setRestarting(d.root); void wizardSetPlace(d.root).catch((e) => { setRestarting(""); setErr(String(e)); }); }}>
                            {t(lang, "wiz.placeUse", { drive: d.root })}</button>}
                        </li>
                      ))}
                      <li><button className="ghost" onClick={() => setPicking(false)}>{t(lang, "wiz.placeCancel", { drive })}</button></li>
                    </ul>
                  )}
              </div>
            );
          })()}
          <div className="row wiztotal"><span>{t(lang, "wiz.safe")}</span><span className="grow" /><b data-testid="wiz-total">{totalLine(lang, v.total_mb)}</b></div>
          <div className="bar" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={totalBar(v.models)}><i style={{ inlineSize: totalBar(v.models) + "%" }} /></div>
          <p className="wizfirst" data-testid="wiz-first">{firstLine(lang, v.models)}</p>
          {err && <p className="wizwarn">{err}</p>}
          <div className="wiznav">
            <button className="ghost" onClick={() => setStep(1)}>{t(lang, "wiz.back")}</button>
            <span className="row">
              {btn === "download" && <button className="ghost" onClick={() => go(wizardDownload)} data-testid="wiz-download">{t(lang, "wiz.download")}</button>}
              {btn === "continue" && <button className="ghost" onClick={() => go(wizardDownload)} data-testid="wiz-download">{t(lang, "wiz.continue")}</button>}
              {btn === "pause" && <button className="ghost" onClick={() => go(wizardPause)} data-testid="wiz-pause">{t(lang, "wiz.pause")}</button>}
              <button className="gold" onClick={finish} data-testid="wiz-start" title={canChat(v.models) ? "" : firstLine(lang, v.models)}>{t(lang, "wiz.start")}</button>
            </span>
          </div>
        </>)}
      </div>
    </div>
  );
}
