// AU-U3/U4 pieces outside the Automations screen: due reminders pop up wherever Ali is (the laptop checks every
// minute and sends "auto" events), and Settings → Automations holds "Do everything without asking me" (asks twice).
import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { inTauri } from "./engine";
import { t, type Lang } from "./i18n";
import { autoAll, autoView, type State } from "./auto";
import { AutoAllSwitch } from "./AutomationsScreen";

export function AutoReminders({ lang }: { lang: Lang }) {
  const [shown, setShown] = useState<{ text: string }[]>([]);
  useEffect(() => {
    if (!inTauri()) return;
    let off: (() => void) | undefined;
    listen<{ reminders: { text: string }[] }>("auto", (e) => setShown((s) => [...s, ...(e.payload.reminders ?? [])])).then((u) => { off = u; });
    return () => off?.();
  }, []);
  if (!shown.length) return null;
  return (
    <div className="au-pop" role="status" data-testid="au-pop">
      {shown.map((r, i) => <div key={i} className="card">⏰ {t(lang, "au.reminder", { t: r.text })} <button className="ghost mini" onClick={() => setShown(shown.filter((_, j) => j !== i))}>✕</button></div>)}
    </div>
  );
}

export function AutosSection({ lang }: { lang: Lang }) {
  const [st, setSt] = useState<State | null>(null);
  useEffect(() => { autoView().then((v) => setSt(v.state)).catch(() => {}); }, []);
  return (
    <section className="card" aria-labelledby="set-autos" data-testid="set-autos">
      <h2 id="set-autos">{t(lang, "au.setTitle")}</h2>
      <AutoAllSwitch lang={lang} st={st} onChange={async (on) => setSt((await autoAll(on)).state)} />
    </section>
  );
}
