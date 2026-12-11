// PA3 on the laptop: the same steps waiting for Ali's Yes / No as on the phone (answer here or there; once only).
import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { inTauri } from "./engine";
import { t, type Lang } from "./i18n";

interface Action { id: string; title: string; detail: string; made_ms: number; state: string; result: string }

export function WaitingActions({ lang }: { lang: Lang }) {
  const [list, setList] = useState<Action[]>([]);
  const [msg, setMsg] = useState("");
  // the preview shows Ali's example only when asked (sa_pv_actions = 1), so other screens' pictures stay the same
  const pv = () => { try { return !inTauri() && localStorage.getItem("sa_pv_actions") === "1"; } catch { return false; } };
  const load = () => {
    if (inTauri()) invoke<Action[]>("actions_list").then(setList).catch(() => {});
    else if (pv() && !done.current) setList([{ id: "a1", made_ms: 1765440000000, state: "waiting", result: "", title: "Notion · API-post-page", detail: '{\n  "parent": { "database_id": "Site visits" },\n  "properties": { "Name": "Ahmadi GC-15 · 12 Dec", "Crane": "LTM 1100" }\n}' }]);
  };
  const done = useRef(false);
  useEffect(() => { load(); const i = setInterval(load, 5000); return () => clearInterval(i); }, []);
  if (!list.length && !msg) return null;
  const answer = async (id: string, yes: boolean) => {
    try {
      const a = inTauri() ? await invoke<Action>("actions_answer", { id, yes }) : (done.current = true, setList([]), { id, title: "", detail: "", made_ms: 0, state: yes ? "done" : "declined", result: "made (preview)" });
      setMsg(a.state === "done" ? t(lang, "pa.done", { r: a.result }) : a.state === "declined" ? t(lang, "pa.declined") : t(lang, "pa.failed", { r: a.result }));
    } catch (e) { setMsg(String(e)); }
    load();
  };
  return (
    <div className="webcard ask" role="alertdialog" data-testid="pa-waiting">
      <b>{t(lang, "pa.title")}</b>
      {list.map((a) => (
        <div key={a.id} data-testid="pa-item">
          <div className="small mute">{t(lang, "pa.from", { t: new Date(a.made_ms).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }) })}</div>
          <b dir="auto">{a.title}</b>
          <pre dir="ltr" className="codepre">{a.detail}</pre>
          <div className="small mute">{t(lang, "pa.one")}</div>
          <div className="row wrap">
            <button className="gold" onClick={() => void answer(a.id, true)} data-testid="pa-yes">{t(lang, "pa.yes")}</button>
            <button className="ghost" onClick={() => void answer(a.id, false)} data-testid="pa-no">{t(lang, "pa.no")}</button>
          </div>
        </div>
      ))}
      {msg && <p className="small" role="status" data-testid="pa-msg">{msg}</p>}
    </div>
  );
}
