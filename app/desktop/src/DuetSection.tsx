// Settings → Assistant (DU-U2, DU-U5, DU-U6, DU-U8): one switch, what it watches, quiet times, and every rule —
// yours and the learned ones, each learned one with its reason and Keep / Remove (like Claude's memory).
import { useEffect, useState } from "react";
import { duetRule, duetSet, duetToast, duetView, type DuetView } from "./duet";
import { tasksPauseAll, tasksView } from "./agent";
import { hhmm, minutes, quietLines } from "./duetText";
import { t, type Key, type Lang } from "./i18n";

const SOURCES = ["gmail", "excel", "files", "attune", "web", "tasks"];

export function DuetSection({ lang }: { lang: Lang }) {
  const [v, setV] = useState<DuetView | null>(null);
  const [err, setErr] = useState("");
  const [paused, setPaused] = useState<boolean | null>(null);
  useEffect(() => { void duetView().then(setV).catch(() => {}); void tasksView().then((x) => setPaused(x.board.paused)).catch(() => {}); }, []);
  if (!v) return null;
  const set = (p: Parameters<typeof duetSet>[0]) => duetSet(p).then((x) => { setV(x); setErr(""); }).catch((e) => setErr(String(e)));
  const time = (k: "night_from" | "night_to" | "friday_from" | "friday_to", s: string) => {
    const m = minutes(s);
    if (m === null) return;
    void set({ quiet: { ...v.quiet, [k]: m } });
  };
  const [night, friday] = quietLines(lang, v.quiet);
  return (
    <section className="card" aria-labelledby="set-duet" data-testid="set-duet">
      <h2 id="set-duet">{t(lang, "du.set.title")}</h2>
      <label className="row small"><input type="checkbox" checked={v.on} onChange={(e) => void set({ on: e.target.checked })} data-testid="du-set-on" /> {t(lang, "du.set.on")}</label>
      <h3>{t(lang, "du.set.watch")}</h3>
      {SOURCES.map((s) => (
        <div key={s} className="row small wrap">
          <label className="grow"><input type="checkbox" checked={!!v.sources[s]} onChange={(e) => void set({ source: s, watch: e.target.checked })} data-testid={"du-set-" + s} /> {t(lang, ("du.src." + s) as Key)}</label>
          {v.status[s] && <span className="mute" data-testid={"du-last-" + s}>{t(lang, "du.set.last", { w: v.status[s].what })}</span>}
        </div>
      ))}
      <label className="row small"><input type="checkbox" checked={v.toast !== false} onChange={(e) => void duetToast(e.target.checked).then(setV, (er) => setErr(String(er)))} data-testid="du-set-toast" /> {t(lang, "du.set.toast")}</label>
      {paused !== null && <label className="row small"><input type="checkbox" checked={paused} onChange={(e) => void tasksPauseAll(e.target.checked).then((x) => setPaused(x.board.paused), (er) => setErr(String(er)))} data-testid="du-pause-tasks" /> {t(lang, "du.set.pauseTasks")}</label>}
      <h3>{t(lang, "du.set.quiet")}</h3>
      <label className="row small"><input type="checkbox" checked={v.quiet.on} onChange={(e) => void set({ quiet: { ...v.quiet, on: e.target.checked } })} data-testid="du-set-quiet" /> {t(lang, "du.set.quietOn")}</label>
      <p className="small" data-testid="du-quiet-lines">{night} · {friday}</p>
      <div className="row small wrap">
        {(["night_from", "night_to", "friday_from", "friday_to"] as const).map((k) => (
          <input key={k + v.quiet[k]} className="time" defaultValue={hhmm(v.quiet[k])} aria-label={k.replace("_", " ")} inputMode="numeric" size={5}
            onBlur={(e) => time(k, e.target.value)} data-testid={"du-" + k} />
        ))}
      </div>
      <p className="small mute">{t(lang, "du.set.urgent")}</p>
      <h3>{t(lang, "du.set.rules", { n: v.rules.length })}</h3>
      {v.rules.length === 0 && <p className="small mute">{t(lang, "du.set.noRules")}</p>}
      {v.rules.map((r) => (
        <div key={r.id} className="row small wrap durule" data-testid={"du-rule-" + r.by}>
          <span className="chip">{r.by === "you" ? "✎ " + t(lang, "du.set.you") : "✦ " + t(lang, "du.set.learned")}</span>
          <span className="grow" dir="auto">{r.words}{r.why && <span className="mute"> · {r.why}</span>}</span>
          {r.by === "learned" && !r.kept && <button className="ghost" onClick={() => void duetRule(r.id, true).then(setV)} data-testid="du-keep">{t(lang, "du.set.keep")}</button>}
          {r.by === "learned" && r.kept && <span className="mute">{t(lang, "du.set.kept")}</span>}
          <button className="ghost" onClick={() => void duetRule(r.id, false).then(setV)} data-testid="du-remove">{t(lang, "du.set.remove")}</button>
        </div>
      ))}
      {err && <p className="warn small">{err}</p>}
    </section>
  );
}
