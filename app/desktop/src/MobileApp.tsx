// The phone app's screens (Ali's U5, U6, U7, OK 2026-12-08): the status line (Wi-Fi / tunnel / no line), Chats
// (one chat with the laptop, like Claude), Voice notes (waiting → sent → done, lines with the "not sure" marks),
// Libraries (choose what is kept, search the saved copy with no line), Photos and Files (PF1–PF9: asked once per
// batch, smaller copies away and originals on Wi-Fi, files the laptop made kept with their chat).
import { useCallback, useEffect, useRef, useState } from "react";
import { plural, t, type Key, type Lang } from "./i18n";
import { doAsk, sourceName, stopWords } from "./duet";
import { doLabel } from "./duetText";
import { LineText } from "./LineText";
import { isArabic } from "./transcriber";
import { wait } from "./learn";
import {
  batches, CHOICES, mb, mBacks, mFile, mLastChoice, mOpenBack, mOuts, mPhotos, mSendAll, noteLine, outStep, tenths, wifiTenths,
  type Choice, type MBack, type MOuts,
  keptMb, lineKey, mAddVoice, mAsk, mChat, mChats, mKeep, mLibs, mPair, mQueue, mScan, pairWhyKey, type PairWhy, mSearch, mState, mVoices, queueStep, voiceStep, PREVIEW_CHATS_MB,
  mShared, mSharedDrop, mSharedTake, sharedPlan, type MSharedList, sharedDests, lastDest, keepDest, type FileDest, mAttune, mAttuneAnswer, mAttuneTell, isMoney, budgetAddsUp, phoneUnlock, notifyAttune, type MAttune, mLearn, mLearnAnswer, type MLearn, mActions, mDuet, mDuetAnswer, type MDuet, mActionAnswer, type MAction,
  type MChat, type MHit, type MLib, type MobileState, type MQItem, type MTurn, type MVoice,
} from "./mobile";

type Tab = "home" | "chats" | "voice" | "libs" | "photos" | "files";
const CHOICE_ICON: Record<Choice, string> = { ask: "💬", report: "📄", library: "📚", save: "💾" };
const DEST_ICON: Record<FileDest, string> = { pdf: "📄", library: "📚", transcriber: "🎙", ask: "💬", save: "💾" };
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

/** Share › Super App (Task 26): what WhatsApp, Gallery or Files handed over. Photos get the same question as the
 *  photo sheet (site typed once + one choice for the batch); files are added as they are. Nothing is added by itself. */
function SharedSheet({ list, lang, site, setSite, onDone }: {
  list: MSharedList; lang: Lang; site: string; setSite: (s: string) => void; onDone: (added: number) => void;
}) {
  const p = sharedPlan(list);
  const [choice, setChoice] = useState<Choice | null>(null);
  // SH2: where the files go (only places every one of them may go; the last one used comes first)
  const fileNames = list.items.filter((x) => !x.problem && x.kind !== "photo").map((x) => x.name);
  const dests = sharedDests(fileNames);
  const [dest, setDest] = useState<FileDest | null>(() => lastDest(fileNames) ?? dests[0] ?? null);
  const [oops, setOops] = useState("");
  useEffect(() => { if (p.needsSite) void mLastChoice(site).then((c) => setChoice((x) => x ?? c)); }, [site, p.needsSite]);
  const add = async () => {
    setOops("");
    try {
      const got = p.take.length ? await mSharedTake(p.take, site, choice ?? "save", dest ?? "") : [];
      if (dest && fileNames.length) keepDest(fileNames, dest);
      if (p.bad.length) await mSharedDrop(p.bad);         // the ones that can't be added: told above, then cleared
      if (p.needsSite) { try { localStorage.setItem(SITE_KEY, site.trim()); } catch { /* private mode */ } }
      onDone(got.length);
    } catch (e) { setOops(String(e).replace(/^Error: /, "")); }
  };
  const drop = async () => { await mSharedDrop(p.all); onDone(0); };
  return (
    <div className="card mshared" data-testid="mb-shared">
      <b>{t(lang, "mb.sh.title")}</b>
      <span className="msub">{t(lang, "mb.sh.count", { p: p.photos, f: p.files })}</span>
      <div className="mlist">
        {list.items.map((x) => (
          <div key={x.id} className={"mrow" + (x.problem ? " mwarn" : "")} data-testid="mb-shared-item">
            <span>{x.kind === "photo" ? "🖼" : x.kind === "pdf" ? "📄" : "📁"}</span>
            <span className="grow" dir="auto">{x.name || "—"}</span>
            <span className="msub">{x.problem ? t(lang, x.problem === "too_big" ? "mb.sh.too_big" : "mb.sh.unreadable") : mb(tenths(x.bytes)) + " MB"}</span>
          </div>
        ))}
      </div>
      {p.more > 0 && <span className="msub mwarn" data-testid="mb-shared-more">{t(lang, "mb.sh.more", { n: p.more })}</span>}
      {p.needsSite && (<>
        <input className="minput" value={site} onChange={(e) => setSite(e.target.value)} placeholder={t(lang, "mb.siteHint")} aria-label={t(lang, "mb.siteHint")} dir="auto" data-testid="mb-shared-site" />
        <div className="mmenu">
          {CHOICES.map((c) => (
            <button type="button" key={c} className={choice === c ? "on" : ""} onClick={() => setChoice(c)} data-testid={`mb-shared-choice-${c}`}>
              {CHOICE_ICON[c]} {t(lang, `mb.c.${c}` as const)}{c === "ask" && <span className="msub"> · {t(lang, "mb.needsModel")}</span>}
            </button>
          ))}
        </div>
        <span className="msub">{t(lang, "mb.remembers")}</span>
      </>)}
      {fileNames.length > 0 && dests.length > 0 && (<>
        <span className="msub">{t(lang, "mb.sh.where")}</span>
        <div className="mmenu" data-testid="mb-shared-dests">
          {dests.map((d) => (
            <button type="button" key={d} className={dest === d ? "on" : ""} onClick={() => setDest(d)} data-testid={`mb-shared-dest-${d}`}>
              {DEST_ICON[d]} {t(lang, `mb.d.${d}` as const)}{lastDest(fileNames) === d && <span className="msub"> · {t(lang, "mb.d.last")}</span>}
            </button>
          ))}
        </div>
      </>)}
      <div className="mshared-acts">
        <button type="button" className="gold" onClick={() => void add()} disabled={!p.take.length || (p.needsSite && (!choice || !site.trim()))} data-testid="mb-shared-add">{t(lang, "mb.sh.add", { n: p.take.length })}</button>
        <button type="button" onClick={() => void drop()} data-testid="mb-shared-drop">{t(lang, "mb.sh.drop")}</button>
      </div>
      <span className="msub">{t(lang, "mb.sh.dropSub")}</span>
      {oops && <span className="mwarn" role="alert">{t(lang, "mb.notAdded", { e: oops })}</span>}
    </div>
  );
}

/** PA3: what waits for Ali's Yes / No: the exact step; one press = that step, once (the laptop runs it). */
function ActionCards({ list, lang, onDone }: { list: MAction[]; lang: Lang; onDone: () => void }) {
  const [msg, setMsg] = useState("");
  return (
    <div className="card mattune" data-testid="mb-actions">
      <b>{t(lang, "pa.title")}</b>
      {list.map((a) => (
        <div key={a.id} className="mlist" data-testid="mb-action">
          <b dir="auto">{a.title}</b>
          <pre dir="ltr" className="codepre small">{a.detail}</pre>
          <span className="msub">{t(lang, "pa.one")}</span>
          <div className="mshared-acts">
            <button type="button" className="gold" onClick={() => mActionAnswer(a.id, true).then(onDone, (e) => setMsg(String(e)))} data-testid="mb-action-yes">{t(lang, "pa.yes")}</button>
            <button type="button" onClick={() => mActionAnswer(a.id, false).then(onDone, (e) => setMsg(String(e)))} data-testid="mb-action-no">{t(lang, "pa.no")}</button>
          </div>
        </div>
      ))}
      {msg && <span className="mwarn" role="alert">{msg}</span>}
    </div>
  );
}

/** DU-U1 (Ali's OK 2026-12-12): the assistant's messages. Do it puts the same request as on the laptop in the ask box
 *  (Ali reads it and sends it); Not now and Stop telling me this go to the laptop on the next round. */
function DuetCards({ list, lang, onAsk, onDone }: { list: MDuet[]; lang: Lang; onAsk: (text: string) => void; onDone: () => void }) {
  const [msg, setMsg] = useState("");
  const press = (d: MDuet, act: "do" | "later" | "stop") => mDuetAnswer(d.id, act).then(() => {
    if (act === "do") onAsk(`${d.title}: ${d.detail}. (${sourceName(d.source)}: ${d.open})\n` + doAsk(d.kind));
    else setMsg(act === "later" ? t(lang, "du.laterPhone") : t(lang, "du.ruleOk", { w: stopWords(d) }));
    onDone();
  }, (e) => setMsg(String(e)));
  return (
    <div className="card mattune" data-testid="mb-duet">
      <b>{t(lang, "du.title")}</b>
      {list.map((d) => (
        <div key={d.id} className="mlist" data-testid="mb-duet-item">
          <b dir="auto">{d.urgent ? "⚠ " : ""}{d.title}</b>
          <span className="msub" dir="auto">{d.detail}</span>
          <span className="msub">{t(lang, ("du.src." + d.source) as Key)}</span>
          <div className="mshared-acts">
            <button type="button" className="gold" onClick={() => void press(d, "do")} data-testid="mb-duet-do">{doLabel(lang, { kind: d.kind, prepared: null })}</button>
            <button type="button" onClick={() => void press(d, "later")} data-testid="mb-duet-later">{t(lang, "du.later")}</button>
            <button type="button" onClick={() => void press(d, "stop")} data-testid="mb-duet-stop">{t(lang, "du.stop")}</button>
          </div>
        </div>
      ))}
      {msg && <span className="msub" role="status" data-testid="mb-duet-msg">{msg}</span>}
    </div>
  );
}

/** LP1 (Ali's OK 2026-12-11): the morning card ("📚 17 cards today · Start") and Practice, one card at a time. */
const RATE = ["again", "hard", "good", "easy"] as const;
function LearnCard({ learn, lang, onDone }: { learn: MLearn; lang: Lang; onDone: () => void }) {
  const [on, setOn] = useState(false);
  const [shown, setShown] = useState(false);
  const [msg, setMsg] = useState("");
  const cards = learn.cards ?? [];
  const c = cards[0];
  if (!on) {
    if (!learn.total) return null;
    return (
      <div className="card mlearn" data-testid="mb-learn">
        <div className="mrow"><span className="grow">📚 {t(lang, "ln.morning", { d: learn.deck ?? "", t: learn.total, n: learn.new ?? 0, r: learn.review ?? 0 })}</span></div>
        {(learn.streak ?? 0) > 0 && <span className="msub">🔥 {t(lang, "ln.streak", { n: learn.streak ?? 0 })}</span>}
        <button type="button" className="gold" disabled={!c} onClick={() => { setOn(true); setShown(false); }} data-testid="mb-learn-start">{t(lang, "ln.start")}</button>
        {!c && <span className="msub">{t(lang, "mb.ln.later")}</span>}
      </div>
    );
  }
  if (!c) return (
    <div className="card mlearn" data-testid="mb-learn-done">
      <b>✓ {t(lang, "ln.allDone")}</b>
      <span className="msub">{t(lang, "mb.ln.synced")}</span>
      <button type="button" onClick={() => setOn(false)}>{t(lang, "ln.close")}</button>
    </div>
  );
  const rate = async (r: (typeof RATE)[number]) => {
    setMsg("");
    try { await mLearnAnswer(c.id, r); setShown(false); onDone(); } catch (e) { setMsg(t(lang, "mb.notAdded", { e: String(e) })); }
  };
  return (
    <div className="card mlearn" data-testid="mb-learn-card">
      <div className="mrow"><b className="grow">{learn.deck}</b>{c.new && <span className="tag">{t(lang, "ln.new")}</span>}<span className="msub">{t(lang, "mb.ln.left", { n: cards.length })}</span></div>
      <button type="button" className="mlearn-face" onClick={() => setShown(true)} data-testid="mb-learn-flip" dir="auto">
        <b lang="tr">{c.front}</b>
        {shown ? <><span dir="auto">{c.back}</span>{c.example && <span className="msub" lang="tr">{c.example}</span>}</> : <span className="msub">{t(lang, "ln.flip")}</span>}
      </button>
      {shown && (
        <div className="mlearn-rate">
          {RATE.map((r) => (
            <button key={r} type="button" className={r === "good" ? "gold" : ""} onClick={() => void rate(r)} data-testid={"mb-learn-" + r}>
              {t(lang, `ln.r.${r}` as const)}<small>{wait(c.after[r])}</small>
            </button>
          ))}
        </div>
      )}
      {msg && <span className="mwarn" role="alert">{msg}</span>}
      <button type="button" className="msub mlink" onClick={() => setOn(false)}>{t(lang, "ln.close")}</button>
    </div>
  );
}

/** PQ2 (Ali's OK 2026-12-10): Attune's Send? cards, one at a time with the sums; Send asks the phone's unlock. */
function AttuneCards({ list, lang, onDone }: { list: MAttune[]; lang: Lang; onDone: () => void }) {
  const [msg, setMsg] = useState("");
  const [busy, setBusy] = useState(false);
  const a = list[0];
  if (!a) return null;
  const b = a.body as Record<string, string | { label: string; amount: string }[]>;
  const s = (k: string) => String(b[k] ?? "");
  const adds = a.kind !== "budget" || budgetAddsUp(a.body);
  const answer = async (yes: boolean) => {
    setMsg(""); setBusy(true);
    try {
      if (yes && isMoney(a) && !(await phoneUnlock(t(lang, "mb.at.reason", { what: a.kind === "budget" ? s("name") : s("label") })))) { setMsg(t(lang, "mb.at.noUnlock")); return; }
      await mAttuneAnswer(a.id, yes);
      onDone();
    } catch (e) { setMsg(t(lang, "mb.notAdded", { e: String(e) })); }
    finally { setBusy(false); }
  };
  return (
    <div className="card mattune" data-testid="mb-attune">
      <div className="mrow"><b className="grow">{t(lang, "mb.at.title")}</b><span className="msub">{t(lang, "mb.at.of", { i: 1, n: list.length })}</span></div>
      {a.kind === "receipt" && <span dir="auto" data-testid="mb-attune-line">{t(lang, "mb.at.receipt", { label: s("label"), amount: s("amount"), budget: s("budget") })}</span>}
      {a.kind === "budget" && (
        <div className="mlist" data-testid="mb-attune-line">
          <div className="mrow"><b className="grow" dir="auto">{s("name")}</b><span>{s("total")} EGP</span></div>
          <div className="mrow"><span className="grow">{t(lang, "mb.at.before")}</span><span>{s("spent_before")}</span></div>
          {(Array.isArray(b.receipts) ? b.receipts : []).map((r, i) => <div className="mrow" key={i}><span className="grow" dir="auto">+ {r.label}</span><span>{r.amount}</span></div>)}
          <div className="mrow"><b className="grow">{t(lang, "mb.at.nowLeft")}</b><b>{s("spent_now")} · {s("left")} EGP</b></div>
        </div>
      )}
      {a.kind !== "budget" && a.kind !== "receipt" && <span dir="auto">{s("title")}</span>}
      {!adds && <span className="mwarn" role="alert">{t(lang, "mb.at.checkLaptop")}</span>}
      {isMoney(a) && <span className="msub">🔒 {t(lang, "mb.at.unlock")}</span>}
      <div className="mshared-acts">
        <button type="button" className="gold" disabled={busy || !adds} onClick={() => void answer(true)} data-testid="mb-attune-send">{t(lang, "mb.at.send")}</button>
        <button type="button" disabled={busy} onClick={() => void answer(false)} data-testid="mb-attune-no">{t(lang, "mb.at.notNow")}</button>
      </div>
      {msg && <span className="mwarn" role="alert" data-testid="mb-attune-msg">{msg}</span>}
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
  const [shared, setShared] = useState<MSharedList>({ skipped: 0, items: [] });
  const [sharedAdded, setSharedAdded] = useState(0);
  const [attune, setAttune] = useState<MAttune[]>([]);
  const [learn, setLearn] = useState<MLearn>({});
  const [actions, setActions] = useState<MAction[]>([]);
  const [duet, setDuet] = useState<MDuet[]>([]);

  const load = useCallback(async () => {
    setSt(await mState());
    setChats(await mChats());
    setVoices(await mVoices());
    setLibs(await mLibs());
    setQueue(await mQueue());
    setOuts(await mOuts());
    setShared(await mShared().catch(() => ({ skipped: 0, items: [] })));
    // PQ2: Attune's cards, and one notification per new card ("Attune: 4 money items waiting", no amounts)
    setAttune(await mAttune().catch(() => []));
    setLearn(await mLearn().catch(() => ({})));
    setActions(await mActions().catch(() => []));
    setDuet(await mDuet().catch(() => []));
    const n = await mAttuneTell().catch(() => 0);
    if (n > 0) void notifyAttune(t(lang, "mb.at.nTitle"), plural(lang, "moneyItems", n));
  }, [lang]);
  // light / dark: the same saved choice as the laptop app ("system" follows the phone)
  useEffect(() => { try { document.documentElement.dataset.theme = localStorage.getItem("sa_theme") ?? "system"; } catch { /* private mode */ } }, []);
  useEffect(() => { void load(); const i = setInterval(() => void load(), 5000); return () => clearInterval(i); }, [load]);
  // Share › Super App while the app was in the back: look again the moment it comes to the front
  useEffect(() => {
    const f = () => { if (document.visibilityState === "visible") void load(); };
    document.addEventListener("visibilitychange", f);
    return () => document.removeEventListener("visibilitychange", f);
  }, [load]);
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
      {attune.length > 0 && line !== "unpaired" && <AttuneCards list={attune} lang={lang} onDone={() => void load()} />}
      {duet.length > 0 && line !== "unpaired" && <DuetCards list={duet} lang={lang} onAsk={(x) => { setOpen(null); setTab("chats"); setText(x); }} onDone={() => void load()} />}
      {actions.length > 0 && line !== "unpaired" && <ActionCards list={actions} lang={lang} onDone={() => void load()} />}
      {line !== "unpaired" && <LearnCard learn={learn} lang={lang} onDone={() => void load()} />}
      {shared.items.length > 0 && line !== "unpaired" && (
        <SharedSheet key={shared.items.map((x) => x.id).join()} list={shared} lang={lang} site={site} setSite={setSite}
          onDone={(n) => { setSharedAdded(n); void load(); }} />
      )}
      {sharedAdded > 0 && shared.items.length === 0 && <div className="msub" role="status" data-testid="mb-shared-added">✓ {t(lang, "mb.sh.added", { n: sharedAdded })}</div>}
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
          <PhoneSign lang={lang} onSend={async (name, bytes) => { setOops(""); try { await mFile(name, bytes); await load(); return true; } catch (e) { setOops(String(e).replace(/^Error: /, "")); return false; } }} />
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

/** SD1 on the phone: draw the signature with a finger, or take a photo of it on paper; it goes to the laptop's
 *  phone folder as a picture (the laptop removes the paper when Ali picks it in PDF → Sign → Photo of paper). */
function PhoneSign({ lang, onSend }: { lang: Lang; onSend: (name: string, bytes: Uint8Array) => Promise<boolean> }) {
  const cv = useRef<HTMLCanvasElement>(null);
  const last = useRef<number[] | null>(null);
  const [inked, setInked] = useState(false);
  const [sent, setSent] = useState(false);
  const stamp = () => new Date().toISOString().slice(0, 16).replace(/[-:T]/g, "");
  const pos = (e: React.PointerEvent) => { const r = cv.current!.getBoundingClientRect(); return [(e.clientX - r.left) * (cv.current!.width / r.width), (e.clientY - r.top) * (cv.current!.height / r.height)]; };
  const draw = (e: React.PointerEvent) => {
    if (!last.current) return;
    const g = cv.current!.getContext("2d")!;
    const p = pos(e);
    g.strokeStyle = "#1d3a8a"; g.lineWidth = 4; g.lineCap = "round";
    g.beginPath(); g.moveTo(last.current[0], last.current[1]); g.lineTo(p[0], p[1]); g.stroke();
    last.current = p; setInked(true);
  };
  async function send() {
    const url = cv.current!.toDataURL("image/png");
    const bin = atob(url.split(",")[1]);
    const ok = await onSend(`Signature ${stamp()}.png`, Uint8Array.from(bin, (c) => c.charCodeAt(0)));
    if (ok) { setSent(true); cv.current!.getContext("2d")!.clearRect(0, 0, 600, 200); setInked(false); }
  }
  async function photo(f: File | undefined) {
    if (!f) return;
    if (await onSend(`Signature photo ${stamp()}.${f.type === "image/png" ? "png" : "jpg"}`, new Uint8Array(await f.arrayBuffer()))) setSent(true);
  }
  return (
    <div className="card msign" data-testid="mb-sign">
      <b>✍ {t(lang, "sg.phone_title")}</b>
      <canvas ref={cv} width={600} height={200} className="signpad" style={{ touchAction: "none", background: "#fff", width: "100%", borderRadius: 8 }}
        onPointerDown={(e) => { (e.target as HTMLElement).setPointerCapture(e.pointerId); last.current = pos(e); setSent(false); }} onPointerMove={draw} onPointerUp={() => { last.current = null; }} />
      <div className="row">
        <button type="button" className="gold" disabled={!inked} onClick={() => void send()} data-testid="mb-sign-send">{t(lang, "sg.phone_send")}</button>
        <label className="mpick">{t(lang, "sg.phone_photo")}<input type="file" accept="image/*" capture="environment" hidden onChange={(e) => void photo(e.target.files?.[0])} /></label>
      </div>
      {sent && <span className="msub" role="status">{t(lang, "sg.phone_sent")}</span>}
    </div>
  );
}
