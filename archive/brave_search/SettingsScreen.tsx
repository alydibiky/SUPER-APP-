// Settings → Internet (docs/WEB_SEARCH.md U2, Ali's pick P1): the "Search the web by myself" switch
// (Off at the start) and Ali's own Brave key. The key is typed here, saved on this laptop by the Rust
// side, and never shown back: only its last 4 characters. Removing it asks first.
import { useEffect, useState } from "react";
import { getWebSettings, setWebAuto, setWebKey, type WebSettings } from "./chat";
import { t, type Lang } from "./i18n";

export function SettingsScreen({ lang }: { lang: Lang }) {
  const [s, setS] = useState<WebSettings | null>(null);
  const [key, setKey] = useState("");
  const [editing, setEditing] = useState(false);
  const [asking, setAsking] = useState(false);
  const [bad, setBad] = useState<"" | "set.keyBad" | "set.keyDisk">("");

  useEffect(() => { getWebSettings().then(setS).catch(() => {}); }, []);

  const saveKey = async (k: string) => {
    try {
      setS(await setWebKey(k));
      setKey(""); setEditing(false); setBad(""); setAsking(false);
    } catch (e) {
      setBad(String(e).includes("Shape") ? "set.keyBad" : "set.keyDisk");
    }
  };

  if (!s) return null;
  const showField = !s.has_key || editing;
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
          {s.auto && !s.has_key && <span className="warn small">{t(lang, "set.noKeyYet")}</span>}
        </div>
        <p className="mute small">{t(lang, "set.autoHelp")}</p>
        <p className="note small">🔒 {t(lang, "set.sent")}</p>

        <h3>{t(lang, "set.key")}</h3>
        {s.has_key && !editing && (
          asking ? (
            <div className="ask card small" role="alertdialog">
              <p>{t(lang, "set.removeAsk")}</p>
              <div className="row">
                <button className="ghost" onClick={() => saveKey("")} data-testid="key-remove-yes">{t(lang, "set.removeYes")}</button>
                <button className="ghost" onClick={() => setAsking(false)}>{t(lang, "set.removeNo")}</button>
              </div>
            </div>
          ) : (
            <div className="row wrap">
              <span data-testid="key-saved">✓ {t(lang, "set.keySaved")} <code dir="ltr">••••{s.key_end}</code></span>
              <button className="ghost" onClick={() => setEditing(true)}>{t(lang, "set.replace")}</button>
              <button className="ghost" onClick={() => setAsking(true)} data-testid="key-remove">{t(lang, "set.remove")}</button>
            </div>
          )
        )}
        {!s.has_key && <p className="mute small">{t(lang, "set.keyNone")}</p>}
        {showField && (
          <form className="row wrap" onSubmit={(e) => { e.preventDefault(); if (key.trim()) saveKey(key); }}>
            <input className="field" type="password" dir="ltr" autoComplete="off" spellCheck={false} value={key}
              onChange={(e) => { setKey(e.target.value); setBad(""); }} placeholder={t(lang, "set.keyPlaceholder")} aria-label={t(lang, "set.key")} data-testid="key-input" />
            <button className="gold" type="submit" disabled={!key.trim()} data-testid="key-save">{t(lang, "set.save")}</button>
            {editing && <button className="ghost" type="button" onClick={() => { setEditing(false); setKey(""); setBad(""); }}>{t(lang, "set.removeNo")}</button>}
          </form>
        )}
        {bad && <p className="warn small" role="alert">{t(lang, bad)}</p>}

        <details className="adv small">
          <summary>{t(lang, "set.how")}</summary>
          <ol className="plans">
            <li>{t(lang, "set.how1")}</li>
            <li>{t(lang, "set.how2")}</li>
            <li>{t(lang, "set.how3")}</li>
          </ol>
        </details>
      </section>
    </div>
  );
}
