// The Models screen (agreed design: docs/MODELS_SCREEN.md, U1–U6). It only draws: every sentence comes
// from modelsText.ts and every decision from the Rust desk (code decides, this screen explains).
import { useCallback, useEffect, useState } from "react";
import type { EngineStatus } from "./engine";
import { gb, percent } from "./format";
import { t, type Lang } from "./i18n";
import { getView, loadModel, pauseDownload, pickModel, startDownload, unloadModel, type Item, type Job, type View } from "./models";
import { OldCopiesLine } from "./OldCopiesLine";
import { JOB_ORDER, askLine, clock, itemRole, licenceLine, logLine, nowLine, pct, planLine, stateChip, suggestion } from "./modelsText";

const COLORS: Record<string, string> = { brain: "#c99a1d", search: "#14837b", rerank: "#0f5e63", jais: "#e0604f", gemma: "#2563eb", coder: "#8b5cf6" };

export function ModelsScreen({ lang, status, onManual }: { lang: Lang; status: EngineStatus | null; onManual?: (name: string | null) => void }) {
  const [view, setView] = useState<View | null>(null);
  const [askFor, setAskFor] = useState<string | null>(null);
  const [hidden, setHidden] = useState<string[]>([]);

  const refresh = useCallback(() => getView().then(setView).catch(() => {}), []);
  useEffect(() => {
    refresh();
    const id = window.setInterval(refresh, 1000);
    return () => window.clearInterval(id);
  }, [refresh]);

  const manualName = view?.manual ? view.items.find((x) => x.id === view.manual)?.name ?? view.manual : null;
  useEffect(() => { onManual?.(manualName); }, [manualName, onManual]);

  if (!view) return <p className="mute">…</p>;
  const items = view.items;
  const budget = status?.budget_mb ?? 96 * 1024;
  // In the app the engine's own number is used; the browser preview adds up its example models instead.
  const used = status && !status.preview ? status.used_mb : items.filter((x) => x.state === "loaded").reduce((a, x) => a + x.size_mb, 0);
  const act = (p: Promise<unknown>) => p.then(refresh, refresh);

  // The ask-first box: the model Ali pressed Download on, or else the app's own suggestion.
  const asked = askFor ? items.find((x) => x.id === askFor) : undefined;
  const ask: { job: Job; item: Item } | null = asked
    ? { job: asked.jobs[0] ?? items.find((x) => x.id === asked.helper_of)?.jobs[0] ?? "General", item: asked }
    : suggestion(view, hidden);
  const manualItem = view.manual ? items.find((x) => x.id === view.manual) : undefined;

  return (
    <div className="models" data-testid="models-screen">
      <div className="row">
        <h1 className="grow">{t(lang, "mdl.title")}</h1>
        <button className={"toggle" + (view.manual ? "" : " on")} role="switch" aria-checked={!view.manual} onClick={() => view.manual && act(pickModel(null))}>
          <i />{t(lang, "mdl.auto")}
        </button>
      </div>

      <label className="card row">
        <span className="grow">
          <span className="name">{t(lang, "mdl.pick")}</span>
          <span className="mute small block">{t(lang, "mdl.pickSub")}</span>
        </span>
        <select className="pick" value={view.manual ?? ""} onChange={(e) => act(pickModel(e.target.value || null))} data-testid="model-pick">
          <option value="">{t(lang, "mdl.autoRec")}</option>
          {items.filter((x) => !x.helper_of).map((x) => <option key={x.id} value={x.id}>{itemRole(lang, x, items)} · {x.name}</option>)}
        </select>
      </label>
      {manualItem && manualItem.state !== "loaded" && manualItem.state !== "installed" && manualItem.state !== "loading" && (
        <p className="warn small">{t(lang, "mdl.pickMissing", { model: manualItem.name })}</p>
      )}

      <p className="mute">{t(lang, "mdl.sub", { used: gb(used), budget: gb(budget) })}</p>
      <div className="mem" role="img" aria-label={t(lang, "mem.used", { used: gb(used), budget: gb(budget) })}>
        {items.filter((x) => x.state === "loaded").map((x) => (
          <i key={x.id} style={{ inlineSize: percent(x.size_mb, budget) + "%", background: COLORS[x.id] ?? "var(--acc)" }} title={x.name}>
            {percent(x.size_mb, budget) > 12 ? `${itemRole(lang, x, items)} · ${t(lang, "mdl.size", { size: gb(x.size_mb) })}` : ""}
          </i>
        ))}
      </div>

      <section className="card now">
        <b>{nowLine(lang, items)}</b>
        <span className="mute small">{t(lang, "mdl.next")}</span>
        <ul className="plans">
          {JOB_ORDER.map((j) => view.plans.find((p) => p.job === j)).filter((p) => p != null).map((p) => (
            <li key={p.job} className={p.error ? "warn" : ""}>{planLine(lang, p, items)}</li>
          ))}
        </ul>
      </section>

      {ask && (
        <section className="card ask" data-testid="ask-first">
          <b>{askLine(lang, ask.job, ask.item)}</b>
          <span className="mute small">{licenceLine(lang, ask.item)}</span>
          <div className="row">
            <button className="gold" onClick={() => { setAskFor(null); act(startDownload(ask.item.id)); }}>{t(lang, "ask.yes")}</button>
            <button className="ghost" onClick={() => { setAskFor(null); setHidden([...hidden, ask.item.id]); }}>{t(lang, "ask.no")}</button>
          </div>
        </section>
      )}

      <h3 className="mute small">{t(lang, "mdl.team")}</h3>
      {items.map((x) => {
        const chip = stateChip(lang, x);
        return (
          <section key={x.id} className="card team" data-testid={`model-${x.id}`}>
            <div className="row">
              <span className="swatch" style={{ background: COLORS[x.id] ?? "var(--acc)" }} />
              <span className="grow">
                <span className="name">{itemRole(lang, x, items)}</span>
                <span className="mute small block">{x.name} · <span className="num">{t(lang, "mdl.size", { size: gb(x.size_mb) })}</span>{x.pinned ? " · " + t(lang, "mdl.pinned") : ""}</span>
              </span>
              <span className={"chip " + chip.tone}>{chip.text}</span>
              {x.state === "missing" && <button className="ghost" onClick={() => setAskFor(x.id)}>{t(lang, "mdl.download")}</button>}
              {x.state === "downloading" && <button className="ghost" onClick={() => act(pauseDownload(x.id))}>{t(lang, "mdl.pause")}</button>}
              {x.state === "paused" && <button className="ghost" onClick={() => act(startDownload(x.id))}>{t(lang, "mdl.resume")}</button>}
              {x.state === "failed" && <button className="ghost" onClick={() => act(startDownload(x.id))}>{t(lang, "mdl.retry")}</button>}
            </div>
            {(x.state === "downloading" || x.state === "paused") && (
              <div className="bar" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={pct(x.have_mb, x.size_mb)}>
                <i style={{ inlineSize: pct(x.have_mb, x.size_mb) + "%" }} />
              </div>
            )}
          </section>
        );
      })}

      <OldCopiesLine lang={lang} names={Object.fromEntries(items.map((x) => [x.id, x.name]))} />

      <section className="card">
        <h3>{t(lang, "mdl.log")}</h3>
        {view.log.length === 0 ? <p className="mute small">{t(lang, "mdl.logEmpty")}</p> : (
          <ol className="events">
            {view.log.slice(-8).reverse().map((d, i) => <li key={i}><time dir="ltr">{clock(lang, d.at_ms)}</time>{logLine(lang, d, items)}</li>)}
          </ol>
        )}
      </section>

      <details className="card adv">
        <summary>{t(lang, "mdl.adv")}</summary>
        <p className="mute small">{t(lang, "mdl.advSub")}</p>
        {items.filter((x) => x.state === "loaded" || x.state === "installed").map((x) => (
          <div key={x.id} className="row">
            <span className="grow">{x.name}</span>
            {x.state === "loaded"
              ? <button className="ghost" disabled={x.pinned} onClick={() => act(unloadModel(x.id))}>{t(lang, "mdl.unload")}</button>
              : <button className="ghost" onClick={() => act(loadModel(x.id))}>{t(lang, "mdl.load")}</button>}
          </div>
        ))}
      </details>
    </div>
  );
}
