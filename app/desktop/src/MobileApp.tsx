// The phone app's screens (Ali's U5, U6, U7, OK 2026-12-08): the status line (Wi-Fi / tunnel / no line), Chats
// (one chat with the laptop, like Claude), Voice notes (waiting → sent → done, lines with the "not sure" marks),
// Libraries (choose what is kept, search the saved copy with no line). Photos and Files come next (U6).
import { useCallback, useEffect, useRef, useState } from "react";
import { t, type Lang } from "./i18n";
import { LineText } from "./LineText";
import { isArabic } from "./transcriber";
import {
  keptMb, lineKey, mAddVoice, mAsk, mChat, mChats, mKeep, mLibs, mPair, mQueue, mScan, pairWhyKey, type PairWhy, mSearch, mState, mVoices, queueStep, voiceStep, PREVIEW_CHATS_MB,
  type MChat, type MHit, type MLib, type MobileState, type MQItem, type MTurn, type MVoice,
} from "./mobile";

type Tab = "home" | "chats" | "voice" | "libs";

function Bubble({ turn, lang }: { turn: MTurn; lang: Lang }) {
  const ar = isArabic(turn.text);
  return (
    <div className={"mbub " + (turn.who === "you" ? "me" : "ai")} data-testid="mb-turn">
      <span dir={ar ? "rtl" : "auto"} lang={ar ? "ar" : undefined}>{turn.text}</span>
      {turn.waiting && <span className="tag mwait">{t(lang, "mb.waiting")}</span>}
    </div>
  );
}

export function MobileApp({ lang = "en" }: { lang?: Lang }) {
  const [st, setSt] = useState<MobileState | null>(null);
  const [tab, setTab] = useState<Tab>("home");
  const [queue, setQueue] = useState<MQItem[]>([]);
  const [chats, setChats] = useState<MChat[]>([]);
  const [open, setOpen] = useState<string | null>(null);
  const [turns, setTurns] = useState<MTurn[]>([]);
  const [text, setText] = useState("");
  const [voices, setVoices] = useState<MVoice[]>([]);
  const [libs, setLibs] = useState<MLib[]>([]);
  const [q, setQ] = useState("");
  const [hits, setHits] = useState<MHit[] | null>(null);
  const [code, setCode] = useState("");
  const [paired, setPaired] = useState<string | null>(null);
  const [why, setWhy] = useState<PairWhy | "">("");
  const [rec, setRec] = useState<MediaRecorder | null>(null);
  const chunks = useRef<Blob[]>([]);

  const load = useCallback(async () => {
    setSt(await mState());
    setChats(await mChats());
    setVoices(await mVoices());
    setLibs(await mLibs());
    setQueue(await mQueue());
  }, []);
  // light / dark: the same saved choice as the laptop app ("system" follows the phone)
  useEffect(() => { try { document.documentElement.dataset.theme = localStorage.getItem("sa_theme") ?? "system"; } catch { /* private mode */ } }, []);
  useEffect(() => { void load(); const i = setInterval(() => void load(), 5000); return () => clearInterval(i); }, [load]);
  useEffect(() => { if (open) void mChat(open).then(setTurns); }, [open, chats]);

  const send = async () => {
    const id = await mAsk(text, open);
    if (!id) return;
    setText("");
    setOpen(id);
    await load();
    setTurns(await mChat(id));
  };
  const record = async () => {
    if (rec) { rec.stop(); return; }
    try {
      const s = await navigator.mediaDevices.getUserMedia({ audio: true });
      const r = new MediaRecorder(s);
      chunks.current = [];
      r.ondataavailable = (e) => chunks.current.push(e.data);
      r.onstop = async () => {
        s.getTracks().forEach((x) => x.stop());
        const b = new Uint8Array(await new Blob(chunks.current).arrayBuffer());
        const d = new Date();
        await mAddVoice(`Voice note ${String(d.getHours()).padStart(2, "0")}-${String(d.getMinutes()).padStart(2, "0")}.webm`, b);
        setRec(null);
        await load();
      };
      r.start();
      setRec(r);
    } catch { /* no microphone permission: the button stays; Android asks again next time */ }
  };
  const pick = async (f: File | undefined) => { if (f) { await mAddVoice(f.name, new Uint8Array(await f.arrayBuffer())); await load(); } };
  const keep = async (id: string, k: boolean) => setLibs(await mKeep(id, k));
  const find = async () => setHits(await mSearch(q, null));
  const pair = async (proof: string) => {
    setWhy("");
    const r = await mPair(proof);
    setPaired(r.ok ? r.emojis : null);
    if (!r.ok) setWhy(pairWhyKey(r.why));
    else void load();
  };
  const scan = async () => {
    const got = await mScan();
    if (got === "camera") setWhy(pairWhyKey("camera"));
    else if (got) await pair(got);
  };

  if (!st) return null;
  const line = st.line;
  return (
    <div className="mobile" data-testid="mobile">
      <header className="mtop">
        <b>Super App</b>
        <span className={"tag " + (line === "none" || line === "unpaired" ? "mno" : "mok")} data-testid="mb-line">{t(lang, lineKey(line), { laptop: st.laptop })}</span>
      </header>
      {st.waiting > 0 && <div className="msub" data-testid="mb-waiting">{t(lang, "mb.waitingN", { n: st.waiting })}</div>}
      {st.tell && <div className="card mtell" data-testid="mb-tell">🔔 {st.tell}</div>}
      {line === "none" && <div className="card mwarn"><b>{t(lang, "mb.noLaptop")}</b><span className="msub">{t(lang, "mb.noLaptopSub")}</span></div>}

      {line === "unpaired" ? (
        <section className="mbody" data-testid="mb-connect">
          <div className="card">
            <b>{t(lang, "mb.connect")}</b>
            <span className="msub">{t(lang, "mb.connectSub")}</span>
            <button type="button" className="gold" onClick={() => void scan()} data-testid="mb-scan">📷 {t(lang, "mb.scanBtn")}</button>
            <span className="msub">{t(lang, "mb.orCode")}</span>
            <input className="minput" inputMode="numeric" value={code} onChange={(e) => setCode(e.target.value)} placeholder={t(lang, "mb.codeHint")} aria-label={t(lang, "mb.codeHint")} />
            <button type="button" onClick={() => void pair(code)} data-testid="mb-pair">{t(lang, "mb.connectBtn")}</button>
            {why && <span className="mwarn" role="alert" data-testid="mb-why">{t(lang, why)}</span>}
            {paired && <span data-testid="mb-emojis">{t(lang, "mb.checkEmojis", { e: paired })}</span>}
          </div>
        </section>
      ) : tab === "home" ? (
        <section className="mbody" data-testid="mb-home">
          <div className="mtiles">
            <button type="button" className="mtile" onClick={() => { setOpen(null); setTab("chats"); }} data-testid="mb-tile-chat">💬 {t(lang, "mb.chat")}</button>
            <button type="button" className="mtile" onClick={() => setTab("voice")} data-testid="mb-tile-voice">🎙 {t(lang, "mb.voiceNote")}</button>
            <button type="button" className="mtile" onClick={() => setTab("libs")} data-testid="mb-tile-libs">📚 {t(lang, "mb.libs")}</button>
            <button type="button" className="mtile" onClick={() => { setOpen(null); setTab("chats"); }} data-testid="mb-tile-old">🕘 {t(lang, "mb.oldChats")}</button>
          </div>
          <span className="msub">{t(lang, "mb.next")}</span>
          {queue.length > 0 && <b>{t(lang, "mb.queue")}</b>}
          <div className="mlist" data-testid="mb-queue">
            {queue.map((x) => (
              <div key={x.id} className="mrow" data-testid="mb-qitem">
                <span>{x.kind === "Question" ? "💬" : x.kind === "Voice" ? "🎙" : "📷"}</span><span className="grow" dir="auto">{x.label}</span>
                <span className={"tag " + (x.state === "Done" ? "mok" : "mwait")}>{t(lang, queueStep(x.state))}</span>
              </div>
            ))}
          </div>
        </section>
      ) : tab === "chats" ? (
        <section className="mbody">
          {open ? (
            <>
              <button type="button" className="mback" onClick={() => setOpen(null)}>‹ {t(lang, "mb.chats")}</button>
              <div className="mturns" data-testid="mb-chat">{turns.map((x, i) => <Bubble key={i} turn={x} lang={lang} />)}</div>
            </>
          ) : (
            <div className="mlist" data-testid="mb-chats">
              {chats.map((c) => (
                <button type="button" key={c.id} className="mrow" onClick={() => setOpen(c.id)} data-testid="mb-chatrow">
                  <span>💬</span><span className="grow" dir="auto">{c.title}</span>{c.waiting && <span className="tag mwait">{t(lang, "mb.waiting")}</span>}
                </button>
              ))}
              {chats.length === 0 && <span className="msub">{t(lang, "mb.noChats")}</span>}
            </div>
          )}
          <div className="mask">
            <textarea className="minput grow" rows={1} value={text} onChange={(e) => setText(e.target.value)} placeholder={t(lang, open ? "mb.askHere" : "mb.askNew")} aria-label={t(lang, "mb.askNew")} dir="auto" />
            <button type="button" className="gold" onClick={() => void send()} disabled={!text.trim()}>{t(lang, "mb.send")}</button>
          </div>
        </section>
      ) : tab === "voice" ? (
        <section className="mbody" data-testid="mb-voices">
          <div className="row">
            <button type="button" className={"gold" + (rec ? " mrec" : "")} onClick={() => void record()}>{rec ? "■ " + t(lang, "mb.stop") : "● " + t(lang, "mb.record")}</button>
            <label className="mpick">{t(lang, "mb.pickFile")}<input type="file" accept="audio/*,.opus,.m4a,.ogg" hidden onChange={(e) => void pick(e.target.files?.[0])} /></label>
          </div>
          {voices.map((v) => (
            <div key={v.id} className="card mvoice" data-testid="mb-voice">
              <div className="row"><span>🎙</span><span className="grow" dir="auto">{v.name}</span><span className={"tag " + (v.state === "done" ? "mok" : v.state === "failed" ? "mno" : "mwait")}>{t(lang, voiceStep(v))}</span></div>
              {v.lines.map((l, i) => <div key={i} className={"mline" + (l.sure ? "" : " edge")}><LineText lang={lang} text={l.text} doubt={l.doubt} /></div>)}
            </div>
          ))}
        </section>
      ) : (
        <section className="mbody" data-testid="mb-libs">
          <div className="mask">
            <input className="minput grow" value={q} onChange={(e) => setQ(e.target.value)} placeholder={t(lang, "mb.searchSaved")} aria-label={t(lang, "mb.searchSaved")} dir="auto" />
            <button type="button" className="gold" onClick={() => void find()}>{t(lang, "mb.search")}</button>
          </div>
          {hits && hits.map((h, i) => <div key={i} className="card" data-testid="mb-hit"><b dir="auto">{h.book} · p. {h.page}</b><span dir="auto">{h.text}</span></div>)}
          {libs.map((l) => (
            <label key={l.id} className="mrow" data-testid="mb-lib">
              <input type="checkbox" checked={l.kept} onChange={(e) => void keep(l.id, e.target.checked)} />
              <span className="grow" dir="auto">📚 {l.name}</span>
              <span className="tag">{l.kept && l.have < l.total ? t(lang, "mb.copying", { n: l.have, of: l.total }) : `${l.mb} MB`}</span>
            </label>
          ))}
          <span className="msub" data-testid="mb-mb">{t(lang, "mb.keptMb", { mb: keptMb(PREVIEW_CHATS_MB, libs) })}</span>
        </section>
      )}

      {line !== "unpaired" && (
        <nav className="mnav">
          {(["home", "chats", "voice", "libs"] as Tab[]).map((x) => (
            <button key={x} type="button" className={tab === x ? "on" : ""} onClick={() => setTab(x)} data-testid={`mb-tab-${x}`}>
              {x === "home" ? "🏠" : x === "chats" ? "💬" : x === "voice" ? "🎙" : "📚"} {t(lang, x === "home" ? "mb.home" : x === "chats" ? "mb.chats" : x === "voice" ? "mb.voice" : "mb.libs")}
            </button>
          ))}
        </nav>
      )}
    </div>
  );
}
