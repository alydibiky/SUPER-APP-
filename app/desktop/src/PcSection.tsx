// Settings → PC control (PC3): the folders and apps answered "Always", each with Remove.
import { useEffect, useState } from "react";
import { t, type Lang } from "./i18n";
import { pcAllowed, pcForget } from "./pc";

export function PcSection({ lang }: { lang: Lang }) {
  const [a, setA] = useState<{ folders: string[]; apps: string[] }>({ folders: [], apps: [] });
  const load = () => pcAllowed().then(setA).catch(() => {});
  useEffect(() => { void load(); }, []);
  const items = [...a.folders.map((x) => ["📁", x]), ...a.apps.map((x) => ["🧩", x])];
  return (
    <section className="card" aria-labelledby="set-pc" data-testid="set-pc">
      <h2 id="set-pc">{t(lang, "pc.setTitle")}</h2>
      {items.length === 0 ? <p className="small mute">{t(lang, "pc.setNone")}</p> : items.map(([i, x]) => (
        <div key={x} className="row small" data-testid="pc-allowed"><span className="grow" dir="ltr">{i} {x}</span><button className="ghost" onClick={() => void pcForget(x).then(load)}>{t(lang, "pc.remove")}</button></div>
      ))}
    </section>
  );
}
