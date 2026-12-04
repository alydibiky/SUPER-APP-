// Settings → Internet (docs/WEB_SEARCH.md, Ali's OK S2/S6): the "Search the web by myself" switch (Off at
// the start). The search is free and needs no key (the Brave key field is archived in archive/brave_search/).
import { useEffect, useState } from "react";
import { getWebSettings, setWebAuto, type WebSettings } from "./chat";
import { t, type Lang } from "./i18n";

export function SettingsScreen({ lang }: { lang: Lang }) {
  const [s, setS] = useState<WebSettings | null>(null);

  useEffect(() => { getWebSettings().then(setS).catch(() => {}); }, []);

  if (!s) return null;
  return (
    <div className="settings" data-testid="settings">
      <h1>{t(lang, "set.title")}</h1>
      <section className="card" aria-labelledby="set-net">
        <h2 id="set-net">🌐 {t(lang, "set.internet")}</h2>
        <div className="row wrap">
          <button className={"toggle" + (s.auto ? " on" : "")} role="switch" aria-checked={s.auto} data-testid="web-auto"
            onClick={() => setWebAuto(!s.auto).then(setS).catch(() => {})}>
            <i aria-hidden="true" /><b>{t(lang, "set.auto")}</b>
            <span className="mute">{t(lang, s.auto ? "set.on" : "set.off")}</span>
          </button>
        </div>
        <p className="mute small">{t(lang, "set.autoHelp")}</p>
        <p className="note small">🔒 {t(lang, "set.sent")}</p>
      </section>
    </div>
  );
}
