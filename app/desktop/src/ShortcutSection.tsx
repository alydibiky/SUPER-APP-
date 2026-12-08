// Settings → Shortcuts (Ali's K1 + Q1, S6/S7): the keys, whether they work, Change… / Turn off, and what to do
// when another program already holds them. Rust decides whether keys can be used (src-tauri/src/shortcut.rs).
import { useEffect, useState } from "react";
import { keysFromEvent, shortcutError, shortcutOn, shortcutRetry, shortcutSet, shortcutView, type ShortcutView } from "./shortcut";
import { t, type Lang } from "./i18n";

const DEFAULT = "Ctrl+Alt+Space";

export const Kbd = ({ keys }: { keys: string }) => (
  <span className="sc-keys" aria-label={keys}>{keys.split("+").map((k, i) => <kbd key={i}>{k}</kbd>)}</span>
);

export function ShortcutSection({ lang }: { lang: Lang }) {
  const [v, setV] = useState<ShortcutView | null>(null);
  const [press, setPress] = useState(false);
  const [pending, setPending] = useState<string | null>(null);
  const [err, setErr] = useState("");
  const [note, setNote] = useState("");
  useEffect(() => { shortcutView().then(setV).catch(() => {}); }, []);
  if (!v) return null;
  const use = (keys: string) => {
    setErr(""); setNote("");
    shortcutSet(keys).then((nv) => { setV(nv); setPress(false); setPending(null); setNote(t(lang, "sc.saved", { keys: nv.keys })); })
      .catch((e) => { setErr(shortcutError(lang, String(e), keys)); setPending(null); });
  };
  const stateLine = v.state === "free" ? t(lang, "sc.free") : v.state === "taken" ? t(lang, "sc.taken", { keys: v.keys }) : t(lang, "sc.off");
  return (
    <section className="card" aria-labelledby="set-keys" data-testid="set-shortcut">
      <h2 id="set-keys">⌨ {t(lang, "sc.title")}</h2>
      <div className="setrow">
        <div>
          <b>{t(lang, "sc.ask")}</b> <Kbd keys={v.keys} />
          <p className={"sc-state " + v.state} data-testid="sc-state" role={v.state === "taken" ? "alert" : undefined}>{v.state === "taken" ? "⚠ " : v.state === "free" ? "✓ " : ""}{stateLine}</p>
          <p className="mute small">{t(lang, "sc.askHint")}</p>
        </div>
      </div>
      {press ? (
        <div className="sc-press" tabIndex={0} autoFocus ref={(el) => el?.focus()} data-testid="sc-press"
          onKeyDown={(e) => {
            // the keys are only recorded here: not typed, and not the app's own Ctrl+K
            e.preventDefault();
            e.stopPropagation();
            if (e.key === "Escape" && !e.ctrlKey && !e.altKey && !e.metaKey) { setPress(false); setPending(null); return; }
            const k = keysFromEvent(e);
            if (k) { setPending(k); setErr(""); }
          }}>
          {pending ? (
            <>
              {t(lang, "sc.pressed", { keys: pending })} <Kbd keys={pending} />{" "}
              <button className="gold" onClick={() => use(pending)} data-testid="sc-use">{t(lang, "sc.use")}</button>{" "}
              <button className="ghost" onClick={() => { setPress(false); setPending(null); }}>{t(lang, "sc.cancel")}</button>
            </>
          ) : t(lang, "sc.press")}
        </div>
      ) : (
        <div className="row wrap">
          <button className="ghost" onClick={() => { setPress(true); setErr(""); setNote(""); }} data-testid="sc-change">{t(lang, "sc.change")}</button>
          {v.state === "taken" && <button className="ghost" onClick={() => shortcutRetry().then(setV).catch(() => {})} data-testid="sc-retry">{t(lang, "sc.retry")}</button>}
          <button className="ghost" onClick={() => shortcutOn(!v.on).then((nv) => { setV(nv); setNote(""); }).catch(() => {})} data-testid="sc-onoff">{t(lang, v.on ? "sc.turnOff" : "sc.turnOn")}</button>
          {v.keys !== DEFAULT && <button className="ghost" onClick={() => use(DEFAULT)}>{t(lang, "sc.default")}</button>}
        </div>
      )}
      {err && <p className="sc-err" role="alert" data-testid="sc-err">{err}</p>}
      {note && <p className="mute small" data-testid="sc-note">{note}</p>}
    </section>
  );
}
