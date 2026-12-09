// The phone app's screens (Ali's U5, U6, U7, OK 2026-12-08): the status line (Wi-Fi / tunnel / no line), Chats
// (one chat with the laptop, like Claude), Voice notes (waiting → sent → done, lines with the "not sure" marks),
// Libraries (choose what is kept, search the saved copy with no line), Photos and Files (PF1–PF9: asked once per
// batch, smaller copies away and originals on Wi-Fi, files the laptop made kept with their chat).
import { useCallback, useEffect, useRef, useState } from "react";
import { t, type Lang } from "./i18n";
import { LineText } from "./LineText";
import { isArabic } from "./transcriber";
import {
  batches, CHOICES, mb, mBacks, mFile, mLastChoice, mOpenBack, mOuts, mPhotos, mSendAll, noteLine, outStep, tenths, wifiTenths,
  type Choice, type MBack, type MOuts,
  keptMb, lineKey, mAddVoice, mAsk, mChat, mChats, mKeep, mLibs, mPair, mQueue, mScan, pairWhyKey, type PairWhy, mSearch, mState, mVoices, queueStep, voiceStep, PREVIEW_CHATS_MB,
  type MChat, type MHit, type MLib, type MobileState, type MQItem, type MTurn, type MVoice,
} from "./mobile";

type Tab = "home" | "chats" | "voice" | "libs" | "photos" | "files";
const CHOICE_ICON: Record<Choice, string> = { ask: "💬", report: "📄", library: "📚", save: "💾" };
const SITE_KEY = "sa_last_site";

/** The waiting list's photos and files (PF8): one row per batch, one per file, and "Send all now on 4G". */
function Outs({ outs, lang, onAll }: { outs: MOuts; lang: Lang; onAll: () => void }) {
  const rows = batches(outs.outs);
  const files = outs.outs.filter((o) => o.kind === "file");
  const all = wifiTenths(outs.outs);
  if (!rows.length && !files.length) return null;
  return (
    <div className="mlist" data-testid="mb-outs">
      {rows.map((b) => {
        const note = noteLine(b.note);
        const done = b.done === b.n;
        return (
          <div key={b.batch} className="card mout" data-testid="mb-batch">
            <div className="row"><span>📷</span><span className="grow" dir="auto">{t(lang, "mb.photosN", { n: b.n })} · {b.site}</span>
              <span className={"tag " + (done ? "mok" : b.failed ? "mno" : "mwait")}>{t(lang, done ? "mb.vDone" : b.failed ? "mb.oFailed" : b.wifiT ? (b.sentT ? "mb.oSmallSent" : "mb.oWifi") : b.sentT ? "mb.vSent" : "mb.vWaiting")}</span></div>
            {b.sentT > 0 && !done && <span className="msub">{t(lang, "mb.sentSmall", { mb: mb(b.sentT), full: mb(b.fullT) })}</span>}
            {note && <span className="msub" data-testid="mb-note" dir="auto">{t(lang, note.key, { f: note.f })}</span>}
          </div>
        );
      })}
      {files.map((o) => (
        <div key={o.id} className="mrow" data-testid="mb-fileout">
          <span>📄</span><span className="grow" dir="auto">{o.name} · {mb(tenths(o.bytes))} MB</span>
          <span className={"tag " + (o.state === "done" ? "mok" : o.state === "failed" ? "mno" : "mwait")}>{t(lang, outStep(o))}</span>
        </div>
      ))}
      {all > 0 && (
        <div className="card">
          <span className="msub">{t(lang, "mb.wifiWhy")}</span>
          <button type="button" className="mpick mall" onClick={onAll} data-testid="mb-sendall">{t(lang, "mb.sendAll", { mb: mb(all) })}</button>
        </div>
      )}
    </div>
  );
}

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
  const [outs, setOuts] = useState<MOuts>({ way: "", all_now: false, wifi_waiting: 0, outs: [] });
  const [picked, setPicked] = useState<{ name: string; bytes: Uint8Array }[]>([]);
  const [site, setSite] = useState(() => { try { return localStorage.getItem(SITE_KEY) ?? ""; } catch { return ""; } });
  const [choice, setChoice] = useState<Choice | null>(null);
  const [backs, setBacks] = useState<MBack[]>([]);
  const [oops, setOops] = useState("");

  const load = useCallback(async () => {
    setSt(await mState());
    setChats(await mChats());
    setVoices(await mVoices());
    setLibs(await mLibs());
    setQueue(await mQueue());
    setOuts(await mOuts());
  }, []);
  // light / dark: the same saved choice as the laptop app ("system" follows the phone)
  useEffect(() => { try { document.documentElement.dataset.theme = localStorage.getItem("sa_theme") ?? "system"; } catch { /* private mode */ } }, []);
  useEffect(() => { void load(); const i = setInterval(() => void load(), 5000); return () => clearInterval(i); }, [load]);
  useEffect(() => { if (open) { void mChat(open).then(setTurns); void mBacks(open).then(setBacks); } else setBacks([]); }, [open, chats]);
  // S5: the last choice for this site is offered first
  useEffect(() => { void mLastChoice(site).then((c) => setChoice((x) => x ?? c)); }, [site, picked.length]);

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
  const takePhotos = async (fl: FileList | null) => {
    const fs = Array.from(fl ?? []);
    setOops("");
    setPicked(await Promise.all(fs.map(async (f) => ({ name: f.name, bytes: new Uint8Array(await f.arrayBuffer()) }))));
    setChoice(await mLastChoice(site));
  };
  const sendPhotos = async () => {
    if (!choice) return;
    try {
      await mPhotos(picked, site, choice);
      try { localStorage.setItem(SITE_KEY, site.trim()); } catch { /* private mode */ }
      setPicked([]); setChoice(null);
      await load();
    } catch (e) { setOops(String(e).replace(/^Error: /, "")); }
  };
  const sendFile = async (f: File | undefined) => {
    if (!f) return;
    setOops("");
    try { await mFile(f.name, new Uint8Array(await f.arrayBuffer())); await load(); } catch (e) { setOops(String(e).replace(/^Error: /, "")); }
  };
  const sendAll = async () => setOuts(await mSendAll());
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
            <button type="button" className="mtile" onClick={() => setTab("photos")} data-testid="mb-tile-photos">📷 {t(lang, "mb.photos")}</button>
            <button type="button" className="mtile" onClick={() => setTab("files")} data-testid="mb-tile-files">📁 {t(lang, "mb.files")}</button>
            <button type="button" className="mtile" onClick={() => { setOpen(null); setTab("chats"); }} data-testid="mb-tile-old">🕘 {t(lang, "mb.oldChats")}</button>
          </div>
          {(queue.length > 0 || outs.outs.length > 0) && <b>{t(lang, "mb.queue")}</b>}
          <Outs outs={outs} lang={lang} onAll={() => void sendAll()} />
          <div className="mlist" data-testid="mb-queue">
            {queue.filter((x) => x.kind === "Question" || x.kind === "Voice").map((x) => (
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
              {backs.length > 0 && (
                <div className="mlist" data-testid="mb-backs">
                  {backs.map((b) => (
                    <button type="button" key={b.ask + b.name} className="mrow" onClick={() => void mOpenBack(open, b)} data-testid="mb-back">
                      <span>📄</span><span className="grow" dir="auto">{b.name} · {mb(tenths(b.bytes))} MB</span><span className="tag mok">{t(lang, "mb.tapOpen")}</span>
                    </button>
                  ))}
                  <span className="msub">{t(lang, "mb.backsSub")}</span>
                </div>
              )}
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
      ) : tab === "photos" ? (
        <section className="mbody" data-testid="mb-photos">
          <div className="mmenu">
            <label className="mpick gold">📷 {t(lang, "mb.takePhotos")}<input type="file" accept="image/*" capture="environment" multiple hidden onChange={(e) => void takePhotos(e.target.files)} /></label>
            <label className="mpick">🖼 {t(lang, "mb.gallery")}<input type="file" accept="image/*" multiple hidden onChange={(e) => void takePhotos(e.target.files)} /></label>
          </div>
          {picked.length > 0 && (
            <div className="card" data-testid="mb-batchask">
              <b>{t(lang, "mb.whatNow", { n: picked.length })}</b>
              <input className="minput" value={site} onChange={(e) => setSite(e.target.value)} placeholder={t(lang, "mb.siteHint")} aria-label={t(lang, "mb.siteHint")} dir="auto" data-testid="mb-site" />
              <div className="mmenu">
                {CHOICES.map((c) => (
                  <button type="button" key={c} className={choice === c ? "on" : ""} onClick={() => setChoice(c)} data-testid={`mb-choice-${c}`}>
                    {CHOICE_ICON[c]} {t(lang, `mb.c.${c}` as const)}{c === "ask" && <span className="msub"> · {t(lang, "mb.needsModel")}</span>}
                  </button>
                ))}
              </div>
              <span className="msub">{t(lang, "mb.remembers")}</span>
              <button type="button" className="gold" onClick={() => void sendPhotos()} disabled={!choice || !site.trim()} data-testid="mb-sendphotos">{t(lang, "mb.sendPhotos", { n: picked.length })}</button>
            </div>
          )}
          {oops && <span className="mwarn" role="alert">{t(lang, "mb.notAdded", { e: oops })}</span>}
          <Outs outs={{ ...outs, outs: outs.outs.filter((o) => o.kind === "photo") }} lang={lang} onAll={() => void sendAll()} />
        </section>
      ) : tab === "files" ? (
        <section className="mbody" data-testid="mb-files">
          <label className="mpick gold">+ {t(lang, "mb.pickAny")}<input type="file" hidden onChange={(e) => void sendFile(e.target.files?.[0])} /></label>
          <span className="msub">{t(lang, "mb.filesSub")}</span>
          {oops && <span className="mwarn" role="alert">{t(lang, "mb.notAdded", { e: oops })}</span>}
          <Outs outs={{ ...outs, outs: outs.outs.filter((o) => o.kind === "file") }} lang={lang} onAll={() => void sendAll()} />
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
