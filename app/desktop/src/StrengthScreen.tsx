// S (Ali's OK S-U1–S-U5, 2026-12-06; the combined Phase 1 page): the Strength tests screen. A table of the
// five areas × five levels (share right, with tools; coral below 70 %), "Run again" (asks first; the chat
// waits; Stop), "Compare models" (each model with and without tools), the reminder after a model change,
// and the "Without tools" view. Example numbers, marked, until the first real run on this laptop.
import { useEffect, useState } from "react";
import { AREAS, strengthRun, strengthStop, strengthView, previewTick, type StrengthView } from "./strength";
import { areaName, compareRow, progressLine, shares, strengthError, subLine, tone, weakLine, withoutLine } from "./strengthText";
import { inTauri } from "./engine";
import { getView } from "./models";
import { t, type Lang } from "./i18n";

export function StrengthScreen({ lang }: { lang: Lang }) {
  const [names, setNames] = useState<Record<string, string>>({});
  useEffect(() => { getView().then((v) => setNames(Object.fromEntries(v.items.map((x) => [x.id, x.name])))).catch(() => {}); }, []);
  const [view, setView] = useState<StrengthView | null>(null);
  const [withTools, setWithTools] = useState(true);
  const [ask, setAsk] = useState<"auto" | "compare" | null>(null);
  const [err, setErr] = useState("");
  const reload = () => strengthView().then(setView).catch(() => setErr(strengthError(lang, "other")));
  useEffect(() => { reload(); }, []);
  // while a run goes, look again every 2 s (the run itself is in Rust; leaving the screen doesn't stop it)
  useEffect(() => {
    if (!view?.running) return;
    const id = setInterval(() => { if (!inTauri()) previewTick(); reload(); }, 2000);
    return () => clearInterval(id);
  }, [!!view?.running]);

  const start = (kind: "auto" | "compare") => { setAsk(null); setErr(""); strengthRun(kind).then(reload).catch((e) => setErr(strengthError(lang, String(e)))); };
  const stop = () => strengthStop().then(reload);
  if (!view) return err ? <p className="warn small">⚠ {err}</p> : null;
  const { rows, example } = shares(view, withTools);
  const running = view.running;
  const cmp = view.compare;
  return (
    <div className="settings strength" data-testid="strength">
      <h1>{t(lang, "str.title")}</h1>
      <p className="mute small" data-testid="str-sub">{subLine(lang, view, withTools)}</p>
      {view.stale && !running && <p className="small strstale" data-testid="str-stale">🔔 {t(lang, "str.stale")}</p>}
      <div className="strwrap">
        <table className="strtable" data-testid="str-table">
          <thead><tr><th>{t(lang, "str.area")}</th>{[1, 2, 3, 4, 5].map((l) => <th key={l} className="num">{l}{l === 1 || l === 5 ? <span className="lvword"> {t(lang, l === 1 ? "str.level1" : "str.level5").replace(/^\d\s*/, "")}</span> : null}</th>)}</tr></thead>
          <tbody>
            {AREAS.map((a, i) => (
              <tr key={a}>
                <td>{areaName(lang, a)}</td>
                {rows[i].map((p, l) => <td key={l} className={"num " + tone(p)} data-testid={`str-${a}-${l + 1}`}>{p == null ? "–" : `${p} %`}</td>)}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <p className="small strweak" data-testid="str-weak">{weakLine(lang, rows)}</p>
      {running ? (
        <div className="row wrap small" data-testid="str-running">
          <progress max={running.total} value={running.done} />
          <span>{progressLine(lang, running, names)}</span>
          <button className="ghost" onClick={stop} data-testid="str-stop">{t(lang, "str.stop")}</button>
        </div>
      ) : (
        <div className="row wrap">
          <button className="gold" onClick={() => setAsk("auto")} data-testid="str-run">{t(lang, example ? "str.runFirst" : "str.run", { m: view.minutes })}</button>
          <button className="ghost" onClick={() => setAsk("compare")} data-testid="str-compare">{t(lang, "str.compare")}</button>
        </div>
      )}
      {ask && (
        <div className="confirm small" role="alertdialog" data-testid="str-ask">
          <span>{t(lang, ask === "auto" ? "str.ask" : "str.askCompare", { m: ask === "auto" ? view.minutes : view.compare_minutes })}</span>
          <div className="row wrap"><button className="gold" onClick={() => start(ask)} data-testid="str-yes">{t(lang, "str.yes")}</button><button className="ghost" onClick={() => setAsk(null)}>{t(lang, "str.cancel")}</button></div>
        </div>
      )}
      {err && <p className="warn small" data-testid="str-err">⚠ {err}</p>}
      <p className="small"><button className="link" onClick={() => setWithTools(!withTools)} data-testid="str-without">{withTools ? withoutLine(lang, view) : t(lang, "str.withLink")}</button></p>
      {cmp && (
        <section className="card" data-testid="str-cmp">
          <p className="small mute">{t(lang, "str.compareTitle")}</p>
          <div className="strwrap">
            <table className="strtable">
              <thead><tr><th>{t(lang, "str.model")}</th>{AREAS.map((a) => <th key={a} className="num">{areaName(lang, a)}</th>)}</tr></thead>
              <tbody>
                {cmp.results.map((r) => (
                  <tr key={r.model}>
                    <td className="strmodel">{names[r.model] ?? r.model}</td>
                    {compareRow(r).map((c) => <td key={c.area} className="num"><span className={tone(c.withP)}>{c.withP ?? "–"} %</span><span className="mute"> · {c.withoutP ?? "–"} %</span></td>)}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      )}
      <p className="mute small">{t(lang, "str.how")}</p>
    </div>
  );
}
