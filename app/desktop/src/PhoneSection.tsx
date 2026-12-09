// Settings → Phone link (Ali's U1, U3, U4, OK 2026-12-08; combined page S1, S3, S4).
// Off: one button. On: ready line, route, the Windows network steps, "Pair a phone" → QR + 6-digit code that
// changes every 60 s → the phone asks → 4 emojis + Allow / Refuse → the paired phones, each with Remove… (asks first).
import { useEffect, useState } from "react";
import { barKey, phoneAnswer, phoneArrived, phoneCancel, phoneKeepSet, phoneKeepView, phoneOn, phonePair, phoneRemove, phoneView, whenText, type Arrived, type KeepView, type PhoneView } from "./phone";
import { mmss } from "./phoneMode";
import { t, type Lang } from "./i18n";

export function PhoneSection({ lang }: { lang: Lang }) {
  const [v, setV] = useState<PhoneView | null>(null);
  const [removing, setRemoving] = useState<string | null>(null);
  const [note, setNote] = useState("");
  const [keep, setKeep] = useState<KeepView | null>(null);
  const [arrived, setArrived] = useState<Arrived[]>([]);
  useEffect(() => {
    // U5 / U7: read once when the section opens (the sizes run the library helper)
    phoneKeepView().then(setKeep).catch(() => {});
    phoneArrived().then(setArrived).catch(() => {});
  }, []);
  useEffect(() => {
    let alive = true;
    const poll = () => phoneView().then((x) => { if (alive) setV(x); }).catch(() => {});
    poll();
    // the code's countdown and a phone asking appear without a click
    const timer = setInterval(poll, 1000);
    return () => { alive = false; clearInterval(timer); };
  }, []);
  if (!v) return null;
  const act = (p: Promise<PhoneView>) => p.then((x) => { setV(x); setNote(""); }).catch((e) => setNote(String(e) === "gone" ? t(lang, "phone.gone") : String(e)));
  const rm = v.devices.find((d) => d.id === removing);
  return (
    <section className="card phone" aria-labelledby="set-phone" data-testid="set-phone">
      <h2 id="set-phone">📱 {t(lang, "phone.title")}</h2>
      {!v.on ? (
        <div className="phone-off" data-testid="phone-off">
          <b>{t(lang, "phone.off")}</b>
          <p className="mute small">{t(lang, "phone.offSub")}</p>
          <button className="gold" onClick={() => act(phoneOn(true))} data-testid="phone-turn-on">{t(lang, "phone.turnOn")}</button>
        </div>
      ) : (
        <>
          {v.starting && <p className="mute small" role="status">{t(lang, "phone.starting")}</p>}
          {v.ready && <p className="check small" data-testid="phone-ready">✓ {t(lang, "phone.ready")}</p>}
          {v.error && !v.ready && !v.starting && (
            <p className="warn small" role="alert" data-testid="phone-error">⚠ {t(lang, "phone.failed", { e: v.error })}{" "}
              <button className="ghost" onClick={() => act(phoneOn(true))}>{t(lang, "phone.retry")}</button></p>
          )}
          <p className="mute small">{t(lang, "phone.route")}</p>
          <details className="small" data-testid="phone-win">
            <summary>🪟 {t(lang, "phone.winTitle")}</summary>
            <p>{t(lang, "phone.winSteps")}</p>
          </details>
          {v.ready && !v.pair && !v.asking && (
            <div className="row wrap">
              <button className="gold" onClick={() => act(phonePair())} data-testid="phone-pair">{t(lang, "phone.pair")}</button>
              <button className="ghost" onClick={() => act(phoneOn(false))} data-testid="phone-turn-off">{t(lang, "phone.turnOff")}</button>
            </div>
          )}
          {v.pair && !v.asking && (
            <div className="phone-pair" data-testid="phone-pairing">
              <b>{t(lang, "phone.scan")}</b>
              <div className="row wrap phone-qrrow">
                <div className="phone-qr" role="img" aria-label="QR code" dangerouslySetInnerHTML={{ __html: v.pair.qr_svg }} data-testid="phone-qr" />
                <div>
                  <div className="mute small">{t(lang, "phone.noCam")}</div>
                  <div className="code6" data-testid="phone-code" dir="ltr">{v.pair.code}</div>
                  <div className="mute small">{t(lang, "phone.once")}</div>
                  <div className="mute small" data-testid="phone-code-left">{t(lang, "phone.codeLeft", { s: v.pair.code_left })}</div>
                  <div className="mute small">{t(lang, "phone.qrLeft", { m: Math.ceil(v.pair.left / 60) })}</div>
                  <button className="ghost" onClick={() => act(phoneCancel())} data-testid="phone-cancel">{t(lang, "phone.cancel")}</button>
                </div>
              </div>
            </div>
          )}
          {v.asking && (
            <div className="warnc phone-ask" role="alertdialog" aria-labelledby="phone-wants" data-testid="phone-asking">
              <b id="phone-wants">{t(lang, "phone.wants", { name: v.asking.name })}</b>
              <div className="small">{t(lang, "phone.check")}</div>
              <div className="phone-emojis" data-testid="phone-emojis">
                {v.asking.emojis.map((e, i) => <span key={i} title={e.name} aria-label={e.name}>{e.e}</span>)}
              </div>
              <div className="row wrap">
                <button className="gold" onClick={() => act(phoneAnswer(v.asking!.id, true))} data-testid="phone-allow">{t(lang, "phone.allow")}</button>
                <button className="ghost" onClick={() => act(phoneAnswer(v.asking!.id, false))} data-testid="phone-refuse">{t(lang, "phone.refuse")}</button>
              </div>
            </div>
          )}
          <p className="mute small">{t(lang, "phone.nothing")}</p>
          <h3 className="small">{t(lang, "phone.devices")}</h3>
          {v.devices.length === 0 && <p className="mute small" data-testid="phone-none">{t(lang, "phone.none")}</p>}
          {v.devices.map((d) => (
            <div className="setrow wrap" key={d.id} data-testid="phone-device">
              <span className="grow"><b>📱 {d.name}</b> <span className="mute small">{t(lang, "phone.devLine", { paired: whenText(d.paired_ms), seen: whenText(d.seen_ms) })}</span></span>
              <button className="ghost" onClick={() => setRemoving(d.id)} data-testid="phone-remove">{t(lang, "phone.remove")}</button>
            </div>
          ))}
          {rm && (
            <div className="confirm small" role="alertdialog" data-testid="phone-remove-ask">
              <span>{t(lang, "phone.removeAsk", { name: rm.name })}</span>
              <div className="row wrap">
                <button className="gold" onClick={() => { act(phoneRemove(rm.id)); setRemoving(null); }} data-testid="phone-remove-yes">{t(lang, "phone.removeYes")}</button>
                <button className="ghost" onClick={() => setRemoving(null)}>{t(lang, "phone.cancel")}</button>
              </div>
            </div>
          )}
          {note && <p className="warn small" role="status">{note}</p>}
          {keep && (
            <div className="phone-keep" data-testid="phone-keep">
              <h3 className="small">{t(lang, "phone.keepTitle")}</h3>
              <p className="mute small">{t(lang, "phone.keepSub")}</p>
              <label><input type="checkbox" checked disabled /> {t(lang, "phone.keepChats", { n: keep.chats })} <span className="tag t-ok">{keep.chats_mb} MB</span></label>
              {keep.libs.map((l) => (
                <label key={l.name} data-testid="phone-keep-lib">
                  <input type="checkbox" checked={l.on} onChange={() => {
                    const names = keep.libs.filter((x) => (x.name === l.name ? !x.on : x.on)).map((x) => x.name);
                    phoneKeepSet(names).then(setKeep).catch((e) => setNote(String(e)));
                  }} />
                  📚 {l.name}
                  {l.on && l.mb !== null && <span className="tag t-ok">{t(lang, "phone.keepBooks", { n: l.books })} · {l.mb} MB</span>}
                  {l.failed && <span className="tag t-warn">{t(lang, "phone.keepFailed")}</span>}
                </label>
              ))}
              <p className="small" data-testid="phone-keep-total"><b>{t(lang, "phone.keepTotal", { mb: keep.total_mb })}</b></p>
            </div>
          )}
          <h3 className="small">{t(lang, "phone.arrivedTitle")}</h3>
          {arrived.length === 0 && <p className="mute small">{t(lang, "phone.arrivedNone")}</p>}
          {arrived.map((a) => (
            <div className="setrow wrap" key={a.id} data-testid="phone-arrived">
              <span className="grow" dir="auto">🎙 {a.name}{a.seconds ? ` · ${mmss(a.seconds)}` : ""}</span>
              <span className={"tag " + (a.state === "done" ? "t-ok" : a.state === "failed" ? "t-warn" : "t-dl")}>{t(lang, a.state === "done" ? "pm.state.done" : a.state === "failed" ? "pm.state.failed" : a.state === "waiting" ? "pm.state.waiting" : "phone.writing")}</span>
            </div>
          ))}
          {arrived.length > 0 && <p className="mute small">{t(lang, "phone.arrivedHelp")}</p>}
        </>
      )}
    </section>
  );
}

/** Status bar (U4): which way the phone reached the laptop — 🏠 Wi-Fi, 🌍 Away · direct, or 🌍 Away · tunnel.
 *  Shown only while a paired phone was active in the last 2 minutes; Rust decides the way. */
export function PhoneBar({ lang }: { lang: Lang }) {
  const [bar, setBar] = useState<PhoneView["bar"]>(null);
  useEffect(() => {
    let live = true;
    const read = () => phoneView().then((v) => { if (live) setBar(v.bar ?? null); }).catch(() => { if (live) setBar(null); });
    read();
    const id = setInterval(read, 5000);
    return () => { live = false; clearInterval(id); };
  }, []);
  const key = bar ? barKey(bar.route) : null;
  if (!bar || !key) return null;
  return <span data-testid="phone-bar" data-route={bar.route} title={t(lang, "phone.barTip", { name: bar.name })} dir="auto">{t(lang, key, { name: bar.name })}</span>;
}
