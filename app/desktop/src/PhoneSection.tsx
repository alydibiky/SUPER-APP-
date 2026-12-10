// Settings → Phone link (Ali's U1, U3, U4, OK 2026-12-08; combined page S1, S3, S4).
// Off: one button. On: ready line, route, the Windows network steps, "Pair a phone" → QR + 6-digit code that
// changes every 60 s → the phone asks → 4 emojis + Allow / Refuse → the paired phones, each with Remove… (asks first).
import { useEffect, useState } from "react";
import { phoneAnswer, phoneArrived, phoneCancel, phoneKeepSet, phoneKeepView, phoneOn, phonePair, phoneRemove, phoneView, whenText, type Arrived, type KeepView, type PhoneView, arrivedDest, phoneArrivedAsk, phoneArrivedPdf } from "./phone";
import { arrivedActions, mmss, phoneArrivedLibrary, phoneArrivedOpen, phoneArrivedSave, phoneBarKey } from "./phone";
import { libraryList, type LibView } from "./library";
import { mb, noteLine, tenths } from "./mobile";
import { queuePdfOpen, type FileView } from "./pdf";
import { t, type Lang } from "./i18n";

export function PhoneSection({ lang }: { lang: Lang }) {
  const [v, setV] = useState<PhoneView | null>(null);
  const [removing, setRemoving] = useState<string | null>(null);
  const [note, setNote] = useState("");
  const [keep, setKeep] = useState<KeepView | null>(null);
  const [arrived, setArrived] = useState<Arrived[]>([]);
  const [libs, setLibs] = useState<LibView[]>([]);
  const [toLib, setToLib] = useState<string | null>(null);
  const [said, setSaid] = useState("");
  useEffect(() => {
    // U5 / U7: read once when the section opens (the sizes run the library helper)
    phoneKeepView().then(setKeep).catch(() => {});
    phoneArrived().then(setArrived).catch(() => {});
    libraryList().then(setLibs).catch(() => {});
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
          {arrived.map((a) => {
            if (a.kind === "photos" || a.kind === "file") {
              const can = arrivedActions(a);
              const note = noteLine(a.note ?? "");
              const run = (p: Promise<unknown>, ok?: string) => p.then(() => setSaid(ok ?? "")).catch((e) => setSaid(String(e) === "show_only" ? t(lang, "phone.showOnly") : t(lang, "phone.failedAct", { e: String(e) })));
              return (
                <div className="setrow wrap" key={a.id} data-testid="phone-arrived">
                  <span className="grow" dir="auto">{a.kind === "photos" ? "📷 " + t(lang, "phone.photosRow", { n: a.n ?? 0, site: a.name }) : "📄 " + a.name} · {mb(tenths(a.bytes ?? 0))} MB
                    {note && <span className="mute small" dir="auto"> · {t(lang, note.key, { f: note.f })}</span>}</span>
                  <span className={"tag " + (a.state === "done" ? "t-ok" : "t-dl")}>{a.state === "arriving" ? t(lang, "phone.photosOf", { count: a.count ?? 0, n: a.n ?? 0 }) : a.state === "copies" ? t(lang, "phone.copies") : t(lang, "pm.state.done")}</span>
                  <span className="arracts">
                    {arrivedDest(a) === "pdf" && <button type="button" className="gold" onClick={() => run(phoneArrivedPdf(a.id).then((f) => { if (f) queuePdfOpen(f as unknown as FileView); window.dispatchEvent(new CustomEvent("sa-go", { detail: { place: "all", feature: "pdf" } })); }))} data-testid="arr-pdf">{t(lang, "phone.openPdf")}</button>}
                    {arrivedDest(a) === "ask" && <button type="button" className="gold" onClick={() => run(phoneArrivedAsk(a.id).then(() => { window.dispatchEvent(new CustomEvent("sa-go", { detail: { place: "chat" } })); }))} data-testid="arr-ask">{t(lang, "phone.askAbout")}</button>}
                    {can.open && <button type="button" className={arrivedDest(a) === "pdf" || arrivedDest(a) === "ask" ? "" : "gold"} onClick={() => run(phoneArrivedOpen(a.id, false))} data-testid="arr-open">{t(lang, "phone.open")}</button>}
                    {can.folder && <button type="button" onClick={() => run(phoneArrivedOpen(a.id, true))} data-testid="arr-folder">{t(lang, "phone.openFolder")}</button>}
                    {can.library && libs.length > 0 && (toLib === a.id
                      ? <select aria-label={t(lang, "phone.pickLib")} defaultValue="" onChange={(e) => { setToLib(null); if (e.target.value) run(phoneArrivedLibrary(a.id, e.target.value), t(lang, "phone.added")); }} data-testid="arr-libpick">
                          <option value="" disabled>{t(lang, "phone.pickLib")}</option>
                          {libs.map((l) => <option key={l.id} value={l.id}>{l.name}</option>)}
                        </select>
                      : <button type="button" onClick={() => setToLib(a.id)} data-testid="arr-lib">{t(lang, "phone.toLibrary")}</button>)}
                    {can.save && <button type="button" onClick={() => run(phoneArrivedSave(a.id), t(lang, "phone.saved"))} data-testid="arr-save">{t(lang, "phone.save")}</button>}
                  </span>
                </div>
              );
            }
            return (
              <div className="setrow wrap" key={a.id} data-testid="phone-arrived">
                <span className="grow" dir="auto">🎙 {a.name}{a.seconds ? ` · ${mmss(a.seconds)}` : ""}</span>
                <span className={"tag " + (a.state === "done" ? "t-ok" : a.state === "failed" ? "t-warn" : "t-dl")}>{t(lang, a.state === "done" ? "pm.state.done" : a.state === "failed" ? "pm.state.failed" : a.state === "waiting" ? "pm.state.waiting" : "phone.writing")}</span>
              </div>
            );
          })}
          {said && <p className="small" role="status" data-testid="arr-said">{said}</p>}
          {arrived.length > 0 && <p className="mute small">{t(lang, "phone.arrivedHelp")}</p>}
        </>
      )}
    </section>
  );
}

/** U4: the status bar's "Phone: Wi-Fi / tunnel" (checks every 15 s; nothing when no phone was heard from lately). */
export function PhoneBar({ lang }: { lang: Lang }) {
  const [key, setKey] = useState<ReturnType<typeof phoneBarKey>>(null);
  useEffect(() => {
    let live = true;
    const look = () => { phoneView().then((v) => { if (live) setKey(phoneBarKey(v, Date.now())); }).catch(() => {}); };
    look();
    const iv = setInterval(look, 15_000);
    return () => { live = false; clearInterval(iv); };
  }, []);
  if (!key) return null;
  return <span data-testid="phone-bar">📱 {t(lang, key)}</span>;
}
