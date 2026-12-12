// DU-U1: the "Needs you" thread. The assistant writes first; each message says what it noticed, where (tap to see),
// what it prepared, and buttons. Do it opens the chat with the facts (like asking Claude) or puts a prepared step in
// "waiting for your Yes"; nothing is sent here.
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { duetAnswer, duetView, type DuetView, type Notice } from "./duet";
import { inTauri } from "./engine";
import { sitesOpen } from "./sites";
import { t, type Key, type Lang } from "./i18n";
import { doLabel } from "./duetText";

export function NeedsYou({ lang, onChat, onOpenChat }: { lang: Lang; onChat: (text: string) => void; onOpenChat?: (id: string) => void }) {
  const [v, setV] = useState<DuetView | null>(null);
  const [msg, setMsg] = useState<Record<string, string>>({});
  const [seen, setSeen] = useState<Record<string, string>>({});
  const load = () => duetView().then(setV).catch(() => {});
  useEffect(() => {
    void load();
    const i = setInterval(load, 30_000);
    let un: (() => void) | undefined;
    if (inTauri()) void listen("duet_changed", () => void load()).then((u) => { un = u; });
    return () => { clearInterval(i); un?.(); };
  }, []);
  if (!v) return null;
  const act = async (x: Notice, a: "do" | "later" | "stop" | "open") => {
    try {
      const r = await duetAnswer(x.id, a);
      if (r.chat) { onChat(r.chat); return; }
      if (r.open) {
        setSeen((s) => ({ ...s, [x.id]: r.open! }));
        // a website: open it in the app's own browser window, with Ali's sign-in (LC1)
        if (x.source === "web" && r.open.startsWith("https://")) void sitesOpen(r.open).catch(() => {});
        // a task's report: its chat (the whole run, with what waits for your Yes)
        if (r.open.startsWith("chat:") && onOpenChat) onOpenChat(r.open.slice(5));
        return;
      }
      const m = r.waiting ? t(lang, "du.waitingOk") : r.later ? t(lang, "du.laterOk", { t: new Date(r.later).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }) })
        : r.rule ? t(lang, "du.ruleOk", { w: r.rule.words }) : "";
      setMsg((s) => ({ ...s, last: m }));
      void load();
    } catch (e) { setMsg((s) => ({ ...s, [x.id]: String(e) })); }
  };
  const rule = (id: string) => v.rules.find((r) => r.id === id);
  return (
    <section className="card duet" data-testid="needs-you">
      <h2>{t(lang, "du.title")}</h2>
      <p className="small mute">{t(lang, "du.lead")}</p>
      {!v.on && <p className="warn small" data-testid="du-off">{t(lang, "du.off")}</p>}
      {v.waiting > 0 && <p className="small mute" data-testid="du-held">{t(lang, "du.held", { n: v.waiting })}</p>}
      {msg.last && <p className="ok small" role="status" data-testid="du-msg">{msg.last}</p>}
      {v.on && v.needs.length === 0 && <p className="mute" data-testid="du-empty">{t(lang, "du.empty")}</p>}
      {v.needs.map((x) => (
        <article key={x.id} className={"webcard" + (x.urgent ? " ask" : "")} data-testid={"du-" + x.id}>
          <div className="row wrap">
            <b className="grow" dir="auto">{x.title}</b>
            {x.urgent && <span className="chip warn" data-testid="du-urgent">{t(lang, "du.urgent")}</span>}
            <span className="chip">{t(lang, ("du.src." + x.source) as Key)}</span>
          </div>
          <p dir="auto" className="duet-detail">{x.detail}</p>
          {x.prepared && (
            <details className="small" data-testid="du-prepared">
              <summary>{t(lang, "du.prepared", { what: x.prepared.title })}</summary>
              <pre dir="auto" className="codepre small">{x.prepared.detail}</pre>
            </details>
          )}
          {x.by_rule && rule(x.by_rule) && <p className="small mute">{t(lang, "du.because", { w: rule(x.by_rule)!.words })}</p>}
          {seen[x.id] && <p className="small mute" dir="ltr" data-testid="du-seen">{seen[x.id]}</p>}
          <div className="row wrap">
            <button className="gold" onClick={() => void act(x, "do")} data-testid="du-do">{doLabel(lang, x)}</button>
            <button className="ghost" onClick={() => void act(x, "open")} data-testid="du-open">{t(lang, "du.open")}</button>
            <button className="ghost" onClick={() => void act(x, "later")} data-testid="du-later">{t(lang, "du.later")}</button>
            <button className="ghost" onClick={() => void act(x, "stop")} data-testid="du-stop">{t(lang, "du.stop")}</button>
          </div>
          {msg[x.id] && <p className="warn small">{msg[x.id]}</p>}
        </article>
      ))}
    </section>
  );
}
