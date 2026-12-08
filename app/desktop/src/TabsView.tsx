// TR-U5 / TR-U10 (Ali's OK 2026-12-07; the R3 + W3 mock-ups): the tabs above a transcript or a chat record.
// The first tab is the text itself (children); the others are written by the AI on first open, checked by code
// (every [time] real, every number in its line), kept, and shown here with ▶ on each time. ⚠ = a point code could
// not confirm, with why (time / number / not translated / numbers differ).
import { useEffect, useState, type ReactNode } from "react";
import { t, type Lang } from "./i18n";
import { isArabic } from "./transcriber";
import { points, secondsOf, tabErr, type Tab, type TabKind, type Why } from "./tabsText";

const FLAG: Record<Exclude<Why, "">, "tab.timeNotFound" | "tab.numberNotFound" | "tab.notTranslated" | "tab.numbersDiffer"> = {
  time: "tab.timeNotFound", number: "tab.numberNotFound", untranslated: "tab.notTranslated", numbers: "tab.numbersDiffer",
};

export function TabsView({ lang, id, first, kinds, load, onPlay, children }: {
  lang: Lang; id: string; first: "tab.text" | "tab.chat"; kinds: TabKind[];
  load: (kind: TabKind, again: boolean) => Promise<Tab>; onPlay?: (seconds: number) => void; children: ReactNode;
}) {
  const [on, setOn] = useState<TabKind | null>(null);
  const [tab, setTab] = useState<Record<string, Tab>>({});
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState("");
  useEffect(() => { setOn(null); setTab({}); setErr(""); }, [id]);
  const open = (k: TabKind, again = false) => {
    setOn(k); setErr("");
    if (tab[k] && !again) return;
    setBusy(true);
    load(k, again).then((x) => setTab((m) => ({ ...m, [k]: x }))).catch((e) => setErr(t(lang, tabErr(String(e))))).finally(() => setBusy(false));
  };
  const cur = on ? tab[on] : undefined;
  return (<>
    <div className="trtabs" role="tablist" data-testid="tr-tabs">
      <button type="button" role="tab" aria-selected={on === null} className={on === null ? "on" : ""} onClick={() => setOn(null)}>{t(lang, first)}</button>
      {kinds.map((k) => <button key={k} type="button" role="tab" aria-selected={on === k} className={on === k ? "on" : ""} onClick={() => open(k)} data-testid={`tab-${k}`}>{t(lang, `tab.${k}`)}</button>)}
    </div>
    {on === null ? children : (
      <div className="card trtab" data-testid="tab-body">
        {busy && <p className="mute small">{t(lang, "tab.writing")}</p>}
        {err && <p className="warn small">{err}</p>}
        {cur && !busy && (<>
          {points(cur.text).length === 0 && <p className="mute">{t(lang, on === "decisions" ? "tab.noDecisions" : on === "todo" ? "tab.noTodo" : "tab.empty")}</p>}
          <ul className={"trpoints" + (on === "translate" ? " tr" : "")}>
            {points(cur.text).map((p, i) => (
              <li key={i} className={p.warn ? "warn-pt" : ""} data-testid="tab-point">
                {p.times.map((at) => {
                  const s = secondsOf(at);
                  return Number.isFinite(s) && onPlay
                    ? <button key={at} type="button" className="trtime" onClick={() => onPlay(s)} aria-label={t(lang, "tr.playLine", { at })}>▶ {at}</button>
                    : <span key={at} className="trtime">{at}</span>;
                })}
                <span dir={isArabic(p.words) ? "rtl" : "auto"} lang={isArabic(p.words) ? "ar" : undefined}>{p.words}</span>
                {p.warn && <span className="trflag small">{t(lang, FLAG[p.why || "time"])}</span>}
                {p.original && <span className="mute small orig" dir="auto" lang={isArabic(p.original) ? "ar" : undefined}>{t(lang, "tab.original")} {p.original}</span>}
              </li>
            ))}
          </ul>
          <div className="row wrap small">
            <span className="mute grow">{t(lang, "tab.checked")}{cur.unchecked > 0 ? " " + t(lang, "tab.unchecked", { n: cur.unchecked }) : ""}</span>
            <button type="button" className="link small" onClick={() => open(on, true)} data-testid="tab-again">{t(lang, "tab.again")}</button>
          </div>
        </>)}
      </div>
    )}
  </>);
}
