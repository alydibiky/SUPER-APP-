// The phone app's first screens (Ali's U5, U6, U7, OK 2026-12-08), drawn by the same React app in phone mode
// (index.html?phone). U6 home: Chat, Voice note, Libraries, Old chats (Photos and Files next). U5 no connection:
// the saved chats and libraries still open and search. U7 the waiting list: waiting → sent → done, and one 🔔
// notice when things come back. Until the phone shell exists (app/mobile-probe) it runs on a labelled example;
// ?net=off shows the phone with the laptop out of reach.
import { useEffect, useMemo, useRef, useState } from "react";
import { t, type Lang } from "./i18n";
import {
  EXAMPLE_QUEUE, EXAMPLE_SAVED, exampleSearch, loadQueue, mmss, notice, saveQueue, step, toSend, updatedText, waitingTotals,
  type Kind, type QEvent, type Queue,
} from "./phoneMode";

type Screen = { s: "home" } | { s: "chats" } | { s: "chat"; id: string } | { s: "libs" } | { s: "queue" } | { s: "ask" };

const ICON: Record<Kind, string> = { ask: "💬", voice: "🎙", photo: "📷" };

export function PhoneApp() {
  const lang: Lang = "en";
  const params = new URLSearchParams(location.search);
  const online = params.get("net") !== "off";
  const [screen, setScreen] = useState<Screen>(() => ({ s: (params.get("screen") as "home") ?? "home" }) as Screen);
  const [q, setQ] = useState<Queue>(() => { const k = loadQueue(); return k.items.length ? k : EXAMPLE_QUEUE; });
  const [bell, setBell] = useState<{ voices: number; answers: number; photos: number } | null>(null);
  const [find, setFind] = useState("");
  const [ask, setAsk] = useState("");
  const saved = EXAMPLE_SAVED;

  useEffect(() => {
    let theme = "system";
    try { theme = localStorage.getItem("sa_theme") ?? "system"; } catch { /* storage off */ }
    document.documentElement.dataset.theme = theme;
    document.documentElement.lang = lang;
    document.title = t(lang, "app.name");
  }, []);

  const send = (ev: QEvent) => setQ((cur) => { const n = step(cur, ev); saveQueue(n); return n; });

  // Example link: when the laptop can be reached, what waits goes out, then comes back written / answered.
  // Each item is sent once (a later state change must not cancel an item already on its way).
  const going = useRef(new Set<string>());
  const timers = useRef<ReturnType<typeof setTimeout>[]>([]);
  // on leaving (and React's test re-start in development): stop the timers and forget what was on its way
  useEffect(() => () => { timers.current.forEach(clearTimeout); timers.current = []; going.current.clear(); }, []);
  useEffect(() => {
    toSend(q, online).filter((it) => !going.current.has(it.id)).forEach((it, k) => {
      going.current.add(it.id);
      timers.current.push(
        setTimeout(() => send({ e: "delivered", id: it.id }), 700 + 300 * k),
        setTimeout(() => send({ e: "done", id: it.id, result: it.kind === "voice" ? t(lang, "pm.written") : t(lang, "pm.answered") }), 1500 + 300 * k));
    });
  }, [q, online]);

  // 🔔 what came back adds up until Ali presses OK (each item counted once: `notice` remembers it)
  useEffect(() => {
    const r = notice(q);
    if (r.q === q) return;
    setQ(r.q);
    saveQueue(r.q);
    setBell((b) => ({ voices: (b?.voices ?? 0) + r.voices, answers: (b?.answers ?? 0) + r.answers, photos: (b?.photos ?? 0) + r.photos }));
  }, [q]);

  const totals = waitingTotals(q);
  const hits = useMemo(() => exampleSearch(saved, find), [find, saved]);
  const back = <button type="button" className="link" onClick={() => setScreen({ s: "home" })} data-testid="pm-back">← {t(lang, "pm.home")}</button>;
  const bellText = bell && [bell.voices ? t(lang, bell.voices === 1 ? "pm.bellVoice1" : "pm.bellVoices", { n: bell.voices }) : "",
    bell.answers ? t(lang, bell.answers === 1 ? "pm.bellAnswer1" : "pm.bellAnswers", { n: bell.answers }) : ""].filter(Boolean).join(" · ");

  return (
    <div className="pm" data-testid="pm">
      <header className="pm-top">
        <b>{t(lang, "app.name")}</b>
        <span className={"tag " + (online ? "t-ok" : "t-warn")} data-testid="pm-net">{online ? t(lang, "pm.connected") : t(lang, "pm.offline")}</span>
      </header>
      <p className="mute small pm-example">{t(lang, "pm.example")}</p>
      {bellText && <div className="card pm-bell" role="status" data-testid="pm-bell">🔔 {bellText} <button type="button" className="link small" onClick={() => setBell(null)}>{t(lang, "pm.ok")}</button></div>}
      {!online && (
        <div className="warnc pm-banner" data-testid="pm-offline">
          <b>{t(lang, "pm.notReachable")}</b>
          <div className="small">{t(lang, "pm.stillRead", { at: updatedText(saved.updated_ms) })}</div>
        </div>
      )}

      {screen.s === "home" && (
        <div className="pm-tiles" data-testid="pm-home">
          <button type="button" className="pm-tile" onClick={() => setScreen({ s: "ask" })} data-testid="pm-chat">💬 {t(lang, "pm.chat")}</button>
          <button type="button" className="pm-tile" onClick={() => send({ e: "add", item: { id: "v" + Date.now(), kind: "voice", title: t(lang, "pm.voiceExample"), added_ms: Date.now(), seconds: 31 } })} data-testid="pm-voice">🎙 {t(lang, "pm.voice")}</button>
          <button type="button" className="pm-tile" onClick={() => setScreen({ s: "libs" })} data-testid="pm-libs">📚 {t(lang, "pm.libs")}</button>
          <button type="button" className="pm-tile" onClick={() => setScreen({ s: "chats" })} data-testid="pm-chats">🕘 {t(lang, "pm.oldChats")}</button>
          <p className="mute small">{t(lang, "pm.next")}</p>
          <button type="button" className="card pm-qline" onClick={() => setScreen({ s: "queue" })} data-testid="pm-qline">
            {totals.items ? t(lang, "pm.waitingN", { n: totals.items }) : t(lang, "pm.nothingWaiting")}
            {totals.voices > 0 && <span className="mute small"> · {t(lang, "pm.voicesTime", { n: totals.voices, t: mmss(totals.seconds) })}</span>}
          </button>
        </div>
      )}

      {screen.s === "ask" && (
        <div className="pm-pane" data-testid="pm-ask">
          {back}
          <form className="row" onSubmit={(e) => { e.preventDefault(); if (!ask.trim()) return; send({ e: "add", item: { id: "a" + Date.now(), kind: "ask", title: ask.trim(), added_ms: Date.now() } }); setAsk(""); setScreen({ s: "queue" }); }}>
            <input className="grow" value={ask} onChange={(e) => setAsk(e.target.value)} placeholder={t(lang, "pm.askHint")} dir="auto" aria-label={t(lang, "pm.chat")} data-testid="pm-ask-input" />
            <button className="gold" type="submit">{t(lang, "pm.send")}</button>
          </form>
          {!online && <p className="mute small">{t(lang, "pm.waitsForLaptop")}</p>}
        </div>
      )}

      {screen.s === "chats" && (
        <div className="pm-pane" data-testid="pm-chatlist">
          {back}
          {saved.chats.map((c) => (
            <button type="button" key={c.id} className="pm-row" onClick={() => setScreen({ s: "chat", id: c.id })} data-testid="pm-chatrow">
              <span>💬</span><span className="grow" dir="auto">{c.title}</span><span className="tag t-ok">{t(lang, "pm.saved")}</span>
            </button>
          ))}
        </div>
      )}

      {screen.s === "chat" && (() => {
        const c = saved.chats.find((x) => x.id === screen.id);
        return (
          <div className="pm-pane" data-testid="pm-chatview">
            <button type="button" className="link" onClick={() => setScreen({ s: "chats" })}>← {t(lang, "pm.oldChats")}</button>
            <b dir="auto">{c?.title}</b>
            {c?.turns.map((tn, i) => <div key={i} className={"pm-msg " + (tn.who === "user" ? "me" : "ai")} dir="auto">{tn.text}</div>)}
          </div>
        );
      })()}

      {screen.s === "libs" && (
        <div className="pm-pane" data-testid="pm-libsview">
          {back}
          <input value={find} onChange={(e) => setFind(e.target.value)} placeholder={t(lang, "pm.searchHint")} dir="auto" aria-label={t(lang, "pm.libs")} data-testid="pm-find" />
          <p className="mute small">{t(lang, "pm.savedCopy", { names: saved.libs.map((l) => l.name).join(", "), at: updatedText(saved.updated_ms) })}</p>
          {hits.map((h, i) => (
            <div key={i} className="card pm-hit" data-testid="pm-hit">
              <span className="small mute">{h.lib} · {h.book} · {t(lang, "pm.page", { p: h.page })}</span>
              <span dir="auto">{h.text}</span>
            </div>
          ))}
          {find.trim() && !hits.length && <p className="mute small">{t(lang, "pm.noHits")}</p>}
        </div>
      )}

      {screen.s === "queue" && (
        <div className="pm-pane" data-testid="pm-queue">
          {back}
          <b>{t(lang, "pm.waitingN", { n: totals.items })}</b>
          {q.items.map((it) => (
            <div key={it.id} className="pm-row" data-testid="pm-qitem">
              <span>{ICON[it.kind]}</span>
              <span className="grow" dir="auto">{it.kind === "ask" ? `“${it.title}”` : it.title}{it.seconds ? ` · ${mmss(it.seconds)}` : ""}</span>
              <span className={"tag " + (it.state === "done" ? "t-ok" : it.state === "failed" ? "t-warn" : "t-dl")} data-testid="pm-qstate">{t(lang, ("pm.state." + it.state) as "pm.state.waiting")}</span>
              {it.state === "failed" && <button type="button" className="link small" onClick={() => send({ e: "retry", id: it.id })}>{t(lang, "pm.retry")}</button>}
            </div>
          ))}
          <p className="mute small">{t(lang, "pm.queueHelp")}</p>
        </div>
      )}
    </div>
  );
}
