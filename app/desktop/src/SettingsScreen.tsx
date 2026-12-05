// Settings → Internet (docs/WEB_SEARCH.md, Ali's OK S2/S6 and R7): the "Search the web by myself" switch
// (Off at the start), the saved searches on this laptop (R6) and the meaning model (R3). The search is
// free and needs no key (the Brave key field is archived in archive/brave_search/).
// Risky actions ask first: moving saved searches to the trash, downloading the meaning model.
import { useEffect, useState } from "react";
import { getWebSettings, meaningDownload, meaningPause, meaningView, savedInfo, savedTrash, setWebAuto, type MeaningRow, type SavedInfo, type WebSettings } from "./chat";
import { mbText, meaningLine, savedSetLine } from "./chatText";
import { t, type Lang } from "./i18n";

export function SettingsScreen({ lang }: { lang: Lang }) {
  const [s, setS] = useState<WebSettings | null>(null);
  const [saved, setSaved] = useState<SavedInfo | null>(null);
  const [meaning, setMeaning] = useState<MeaningRow | null>(null);
  const [ask, setAsk] = useState<"trash" | "download" | null>(null);
  const [trashed, setTrashed] = useState(false);

  useEffect(() => {
    getWebSettings().then(setS).catch(() => {});
    savedInfo().then(setSaved).catch(() => {});
    let alive = true;
    const poll = () => meaningView().then((m) => { if (alive) setMeaning(m); }).catch(() => {});
    poll();
    // while it downloads, the line moves (every 2 s)
    const timer = setInterval(poll, 2000);
    return () => { alive = false; clearInterval(timer); };
  }, []);

  if (!s) return null;
  const dl = meaning?.state === "downloading";
  const ready = meaning && ["installed", "loaded", "loading"].includes(meaning.state);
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

        {saved && (
          <div className="setrow" data-testid="set-saved">
            <span className="grow">💾 {savedSetLine(lang, saved.count, saved.bytes)}</span>
            {saved.count > 0 && <button className="ghost" onClick={() => setAsk("trash")} data-testid="saved-trash">{t(lang, "set.savedTrash")}</button>}
          </div>
        )}
        {trashed && <p className="mute small">{t(lang, "set.savedDone")}</p>}
        {ask === "trash" && (
          <div className="confirm small" role="alertdialog" data-testid="saved-ask">
            <span>{t(lang, "set.savedAsk")}</span>
            <div className="row wrap">
              <button className="gold" onClick={() => savedTrash().then((x) => { setSaved(x); setTrashed(true); setAsk(null); }).catch(() => setAsk(null))} data-testid="saved-yes">{t(lang, "set.yes")}</button>
              <button className="ghost" onClick={() => setAsk(null)}>{t(lang, "set.cancel")}</button>
            </div>
          </div>
        )}

        {meaning && (
          <div className="setrow" data-testid="set-meaning">
            <span className="grow">🧭 {meaningLine(lang, meaning)}</span>
            {!ready && !dl && <button className={meaning.state === "failed" ? "ghost" : "gold"} onClick={() => setAsk("download")} data-testid="meaning-download">{t(lang, meaning.state === "failed" ? "set.retry" : "set.download")}</button>}
            {dl && <button className="ghost" onClick={() => meaningPause().then(() => meaningView().then(setMeaning)).catch(() => {})}>{t(lang, "set.pause")}</button>}
            {dl && <div className="bar" aria-hidden="true"><i style={{ inlineSize: `${Math.min(100, Math.round((meaning.have_mb / Math.max(1, meaning.size_mb)) * 100))}%` }} /></div>}
          </div>
        )}
        {meaning && !ready && <p className="mute small">{t(lang, "set.meaning.help")}</p>}
        {ask === "download" && meaning && (
          <div className="confirm small" role="alertdialog" data-testid="meaning-ask">
            <span>{t(lang, "set.dlAsk", { size: mbText(lang, meaning.size_mb) })}</span>
            <div className="row wrap">
              <button className="gold" onClick={() => meaningDownload().then(() => meaningView().then(setMeaning)).catch(() => {}).finally(() => setAsk(null))} data-testid="meaning-yes">{t(lang, "set.dlYes")}</button>
              <button className="ghost" onClick={() => setAsk(null)}>{t(lang, "set.cancel")}</button>
            </div>
          </div>
        )}
      </section>
    </div>
  );
}
