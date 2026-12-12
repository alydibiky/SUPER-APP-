// Settings → Internet (docs/WEB_SEARCH.md, Ali's OK S2/S6 and R7): the "Search the web by myself" switch
// (Off at the start), the saved searches on this laptop (R6) and the meaning model (R3). The search is
// free and needs no key (the Brave key field is archived in archive/brave_search/).
// Risky actions ask first: moving saved searches to the trash, downloading the meaning model.
import { AutosSection } from "./AutoReminders";
import { McpSection } from "./McpSection";
import { PcSection } from "./PcSection";
import { DuetSection } from "./DuetSection";
import { SitesSection } from "./SitesSection";
import { ChangesSection } from "./ChangesSection";
import { useEffect, useState } from "react";
import { getWebSettings, meaningDownload, meaningPause, meaningView, savedInfo, savedTrash, setWebAuto, testerBack, testerCheck, testerInfo, testerRemoveKey, testerSetKey, testerUse, type MeaningRow, type SavedInfo, type TesterFound, type TesterInfo, type WebSettings } from "./chat";
import { datesPlanFix, datesSetCalc, datesSetFix, datesSetLine, datesView, type DatesView, type FixChange } from "./chat";
import { dayText as hijriDay, gregText, shiftDay, fixError, hijriMonth, hijriText, monthsList } from "./dateText";
import { builtText, commitText, KEY_ADDRESS, screensNow, testerError } from "./testerText";
import { mbText, meaningLine, savedSetLine } from "./chatText";
import { AddonsSection } from "./OcrParts";
import { PhoneSection } from "./PhoneSection";
import { ShortcutSection } from "./ShortcutSection";
import { ConnectionsSection } from "./ConnectionsSection";
import { AttuneSection } from "./AttuneSection";
import { SpeechSection } from "./SpeechSection";
import { AboutSection, LicencesView } from "./LicencesView";
import { t, type Lang } from "./i18n";

export function SettingsScreen({ lang, onWizard }: { lang: Lang; onWizard?: () => void }) {
  const [s, setS] = useState<WebSettings | null>(null);
  const [saved, setSaved] = useState<SavedInfo | null>(null);
  const [meaning, setMeaning] = useState<MeaningRow | null>(null);
  const [ask, setAsk] = useState<"trash" | "download" | null>(null);
  const [trashed, setTrashed] = useState(false);
  const [lic, setLic] = useState(false);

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

  if (lic) return <LicencesView lang={lang} onBack={() => setLic(false)} />;
  if (!s) return null;
  const dl = meaning?.state === "downloading";
  const ready = meaning && ["installed", "loaded", "loading"].includes(meaning.state);
  return (
    <div className="settings" data-testid="settings">
      <h1>{t(lang, "set.title")}</h1>
      {onWizard && (
        <section className="card" aria-labelledby="set-wiz">
          <h2 id="set-wiz">🧭 {t(lang, "set.wizard")}</h2>
          <div className="row wrap">
            <span className="mute">{t(lang, "set.wizardSub")}</span>
            <button className="ghost" onClick={onWizard} data-testid="set-wizard">{t(lang, "set.wizardOpen")}</button>
          </div>
        </section>
      )}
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
      <ShortcutSection lang={lang} />
      <ConnectionsSection lang={lang} />
      <McpSection lang={lang} />
      <DuetSection lang={lang} />
      <SitesSection lang={lang} />
      <ChangesSection lang={lang} />
      <PcSection lang={lang} />
      <SpeechSection lang={lang} />
      <AttuneSection lang={lang} />
      <PhoneSection lang={lang} />
      <AddonsSection lang={lang} />
      <AutosSection lang={lang} />
      <DatesSection lang={lang} />
      <TesterSection lang={lang} />
      <AboutSection lang={lang} onLicences={() => setLic(true)} />
    </div>
  );
}

/** Settings → Dates (Ali's OK 2026-12-05: U3, and U6 "open it in settings if I want"). The calendar, the months
 *  Egypt announced differently (a fix that forces a neighbour month asks first, listing it), the Hijri line. */
function DatesSection({ lang }: { lang: Lang }) {
  const [v, setV] = useState<DatesView | null>(null);
  const [ask, setAsk] = useState<{ year: number; month: number; offset: number | null; plan: FixChange[] } | null>(null);
  const [err, setErr] = useState("");
  const [note, setNote] = useState("");
  useEffect(() => { datesView().then(setV).catch(() => {}); }, []);
  if (!v) return null;
  const fail = (e: unknown) => setErr(fixError(lang, String(e)));
  const apply = (year: number, month: number, offset: number | null) =>
    datesSetFix(year, month, offset).then(([nv]) => { setV(nv); setAsk(null); setErr(""); }).catch(fail);
  // a change that moves other months too is shown first; Ali says yes
  const pick = (year: number, month: number, offset: number | null) => {
    setErr(""); setNote("");
    datesPlanFix(year, month, offset).then((plan) => (plan.length > 1 ? setAsk({ year, month, offset, plan }) : apply(year, month, offset))).catch(fail);
  };
  const calc = (c: "uq" | "tab") => datesSetCalc(c).then(([nv, dropped]) => {
    setV(nv); setErr("");
    setNote(dropped.length ? t(lang, "set.dropped", { months: monthsList(lang, dropped.map((d) => ({ year: d.year, month: d.month, offset: d.offset }))) }) : "");
  }).catch(() => {});
  const OFFS: [number, "set.earlier" | "set.same" | "set.later"][] = [[-1, "set.earlier"], [0, "set.same"], [1, "set.later"]];
  return (
    <section className="card" aria-labelledby="set-dates" data-testid="set-dates">
      <h2 id="set-dates">📅 {t(lang, "set.dates")}</h2>
      <div role="radiogroup" aria-label={t(lang, "set.calendar")}>
        <b>{t(lang, "set.calendar")}</b>
        {(["uq", "tab"] as const).map((c) => (
          <label key={c} className="radio"><input type="radio" name="calc" checked={v.settings.calc === c} onChange={() => calc(c)} data-testid={"calc-" + c} /> {t(lang, c === "uq" ? "set.uq" : "set.tab")}</label>
        ))}
      </div>
      <p className="mute small" data-testid="dates-today">{t(lang, "set.todayBoth", { uq: hijriDay(lang, v.today_uq), tab: hijriDay(lang, v.today_tab) })}</p>
      {v.today_mine && <p className="small" data-testid="dates-mine">{t(lang, "set.todayMine", { date: hijriText(lang, v.today_mine) })}{v.today_announced && <> <span className="tag t-ok">{t(lang, "date.announced")}</span></>}</p>}
      {note && <p className="small warn" role="status">{note}</p>}

      <h3 className="small">{t(lang, "set.egypt")}</h3>
      {v.months.map((m) => (
        <div className="setrow wrap" key={m.year + ":" + m.month} data-testid={`fix-${m.year}-${m.month}`}>
          <span className="grow">{t(lang, "set.monthStarts", { month: hijriMonth(lang, m.month), y: m.year })}
            <span className="mute"> · {t(lang, "set.startsOn", { day: gregText(lang, shiftDay(m.start, m.offset ?? 0)) })}</span></span>
          {OFFS.map(([o, key]) => (
            <button key={o} className={m.offset === o ? "gold" : "ghost"} aria-pressed={m.offset === o} onClick={() => pick(m.year, m.month, o)} data-testid={`fix-${m.year}-${m.month}-${o}`}>{t(lang, key)}</button>
          ))}
          {m.offset !== null && <button className="ghost" onClick={() => pick(m.year, m.month, null)} data-testid={`fix-${m.year}-${m.month}-clear`}>{t(lang, "set.clear")}</button>}
        </div>
      ))}
      {ask && (
        <div className="confirm small" role="alertdialog" data-testid="fix-ask">
          <span>{t(lang, "set.moveAsk", { months: monthsList(lang, ask.plan.slice(1)) })}</span>
          <div className="row wrap">
            <button className="gold" onClick={() => apply(ask.year, ask.month, ask.offset)} data-testid="fix-yes">{t(lang, "set.moveYes")}</button>
            <button className="ghost" onClick={() => setAsk(null)}>{t(lang, "set.cancel")}</button>
          </div>
        </div>
      )}
      {err && <p className="small warn" role="alert" data-testid="fix-error">⚠ {err}</p>}
      <p className="mute small">{t(lang, "set.egyptHelp")}</p>

      <div className="row wrap">
        <button className={"toggle" + (v.settings.hijri_line ? " on" : "")} role="switch" aria-checked={v.settings.hijri_line} data-testid="hijri-line"
          onClick={() => datesSetLine(!v.settings.hijri_line).then(setV).catch(() => {})}>
          <i aria-hidden="true" /><b>{t(lang, "set.hijriLine")}</b>
          <span className="mute">{t(lang, v.settings.hijri_line ? "set.on" : "set.off")}</span>
        </button>
      </div>
      <p className="mute small">{t(lang, "set.hijriLineHelp")}</p>
    </section>
  );
}

/** T1 (Ali's OK 2026-12-05): only in the Tester installer. Newer screens are downloaded, checked
 *  (signature, every file, fits this installer) and used only when Ali presses "Use them". */
function TesterSection({ lang }: { lang: Lang }) {
  const [info, setInfo] = useState<TesterInfo | null>(null);
  const [busy, setBusy] = useState(false);
  const [found, setFound] = useState<TesterFound | null>(null);
  const [err, setErr] = useState("");
  const [key, setKey] = useState("");
  const [askRemove, setAskRemove] = useState(false);
  const refresh = () => testerInfo().then(setInfo).catch(() => {});
  useEffect(() => { refresh(); }, []);
  if (!info?.enabled) return null;
  const fail = (e: unknown) => setErr(testerError(lang, String(e)));
  const get = () => { setBusy(true); setErr(""); setFound(null); testerCheck().then((f) => { setFound(f); refresh(); }).catch(fail).finally(() => setBusy(false)); };
  const save = () => { setErr(""); testerSetKey(key).then(() => { setKey(""); refresh(); }).catch(fail); };
  return (
    <section className="card" aria-labelledby="set-tester" data-testid="tester">
      <h2 id="set-tester">🧪 {t(lang, "tester.title")}</h2>
      <div className="setrow">
        <span className="grow" data-testid="tester-now">{screensNow(lang, info.active)}</span>
        <button className="gold" disabled={busy || !info.has_key || !info.set_up} onClick={get} data-testid="tester-get">↻ {t(lang, busy ? "tester.getting" : "tester.get")}</button>
      </div>
      {found && (
        <div className="setrow" data-testid="tester-found">
          <span className="grow">✓ {t(lang, "tester.found", { commit: commitText(found.commit), time: builtText(lang, found.built), files: found.files })}</span>
          {info.active !== found.commit && <button className="gold" onClick={() => testerUse(found.commit).then(refresh).catch(fail)} data-testid="tester-use">{t(lang, "tester.use")}</button>}
        </div>
      )}
      {info.active && <div className="setrow"><button className="ghost" onClick={() => testerBack().then(refresh).catch(fail)} data-testid="tester-back">{t(lang, "tester.back")}</button></div>}
      {!info.set_up && <p className="small warn" role="status">{testerError(lang, "not_set_up")}</p>}
      {err && <p className="small warn" role="alert" data-testid="tester-error">⚠ {err}</p>}
      <p className="mute small">{t(lang, "tester.engineNote")}</p>
      {info.has_key ? (
        <div className="setrow" data-testid="tester-key">
          <span className="grow">🔑 {t(lang, "tester.key.ok")}</span>
          <span className="tag t-dl">✓ {t(lang, "tester.key.works")}</span>
          <button className="ghost" onClick={() => setAskRemove(true)} data-testid="tester-key-remove">{t(lang, "tester.key.remove")}</button>
        </div>
      ) : (
        <div data-testid="tester-nokey">
          <p className="small">🔑 {t(lang, "tester.key.none")}</p>
          <p className="mute small">{t(lang, "tester.key.steps")} <code dir="ltr">{KEY_ADDRESS}</code></p>
          <div className="setrow">
            <input className="grow" type="password" autoComplete="off" spellCheck={false} dir="ltr" value={key} onChange={(e) => setKey(e.target.value)} placeholder={t(lang, "tester.key.placeholder")} aria-label={t(lang, "tester.key.placeholder")} data-testid="tester-key-input" />
            <button className="gold" disabled={key.trim().length < 20} onClick={save} data-testid="tester-key-save">{t(lang, "tester.key.save")}</button>
          </div>
        </div>
      )}
      {askRemove && (
        <div className="confirm small" role="alertdialog" data-testid="tester-key-ask">
          <span>{t(lang, "tester.key.removeAsk")}</span>
          <div className="row">
            <button className="gold" onClick={() => testerRemoveKey().then(refresh).catch(fail).finally(() => setAskRemove(false))} data-testid="tester-key-yes">{t(lang, "tester.key.yes")}</button>
            <button className="ghost" onClick={() => setAskRemove(false)}>{t(lang, "set.cancel")}</button>
          </div>
        </div>
      )}
    </section>
  );
}
