// 🎙 Transcriber (Ali's OK 2026-12-07, TR-U4, U5, U7, U11; the T2 + R3 + SAVE mock-up): ● Record, add files, a
// folder or drop them; every recording and its text in one list (also the ones from the chat). The text has times,
// ▶ per line, speaker names Ali can rename, coral "not sure" lines; Save as Word / PDF / Subtitles, Add to a
// library, Copy. The speech model's download asks first. Everything stays on this laptop.
import { useEffect, useRef, useState } from "react";
import { onAttach } from "./attach";
import { libraryList, type LibView } from "./library";
import { t, type Lang } from "./i18n";
import {
  clock, dialectKey, errKey, jaisDownload, jaisModelView, jaisView, languages, mergeLines, plainText, share, speechDownload, speechView, startRecording, tagOf, trAddChips, trGet, trList,
  trPick, trRecord, trRemove, trRename, trRetry, trSave, trSound, trStop, trToLibrary, whenText, who, onTranscriber,
  mb, setSpkNotNow, speakersDownload, speakersPause, speakersView, spkNotNow, trName,
  type Item, type ItemView, type PackView, type Recorder,
} from "./transcriber";
import type { Item as ModelItem } from "./models";
import { ChatExportView } from "./ChatExportView";
import { TabsView } from "./TabsView";
import { LineText } from "./LineText";
import { RECORDING_TABS, trTab } from "./tabsText";
import { chatxList, chatxOpen, cxErr, isChatDrop, type ChatFull, type ExportView } from "./chatExport";

export function TranscriberScreen({ lang, open }: { lang: Lang; open?: { id: string; n: number } | null }) {
  const [list, setList] = useState<ItemView[] | null>(null);
  const [chats, setChats] = useState<ExportView[]>([]);
  const [sel, setSel] = useState<string | null>(null);
  const [item, setItem] = useState<Item | null>(null);
  const [model, setModel] = useState<ModelItem | null>(null);
  const [askModel, setAskModel] = useState(false);
  const [pack, setPack] = useState<PackView | null>(null);
  const [askSpk, setAskSpk] = useState(false);
  const [spkSeen, setSpkSeen] = useState(spkNotNow());
  const [rec, setRec] = useState<{ r: Recorder; t0: number } | null>(null);
  const [recTick, setRecTick] = useState(0);
  const [note, setNote] = useState("");
  const [removing, setRemoving] = useState<ItemView | null>(null);
  const [naming, setNaming] = useState<{ label: string; name: string } | null>(null);
  const [libs, setLibs] = useState<LibView[] | null>(null);
  const [playing, setPlaying] = useState<number | null>(null);
  const selRef = useRef(sel);
  selRef.current = sel;
  const audio = useRef<{ id: string; el: HTMLAudioElement; url: string } | null>(null);

  // a chat's voice notes are written by the same worker but shown in their chat, not in this list
  const refresh = () => Promise.all([trList(), chatxList().catch(() => [] as ExportView[])]).then(([all, cs]) => {
    const l = all.filter((x) => !x.from.startsWith("chat:"));
    setList(l);
    setChats(cs);
    // keep what is open; else the newest recording or chat
    const newest = cs[0] && (!l[0] || cs[0].added_ms > l[0].added_ms) ? cs[0].id : l[0]?.id ?? null; // both lists come newest first
    setSel((s) => (s && (l.some((x) => x.id === s) || cs.some((x) => x.id === s)) ? s : newest));
  }).catch(() => setList([]));
  const loadModel = () => speechView().then(setModel).catch(() => {});
  // JS3 (U4): Jais-ASR for Arabic notes, downloaded only after Ali presses Download; "Not now" is remembered
  const [jais, setJais] = useState<{ v: Awaited<ReturnType<typeof jaisView>>; m: Awaited<ReturnType<typeof jaisModelView>> } | null>(null);
  const [jaisLater, setJaisLater] = useState(() => { try { return localStorage.getItem("tr_jais_later") === "1"; } catch { return false; } });
  const loadJais = () => Promise.all([jaisView(), jaisModelView()]).then(([v, m]) => setJais({ v, m })).catch(() => {});
  useEffect(() => { loadJais(); }, []);
  const loadPack = () => speakersView().then((p) => {
    setPack((old) => { if (old && old.state !== "installed" && p?.state === "installed") setNote("✓ " + t(lang, "spk.done")); return p; });
  }).catch(() => {});
  useEffect(() => { refresh(); loadModel(); loadPack(); }, []);
  // the speaker pack's download: its progress until it is there
  useEffect(() => {
    if (pack?.state !== "downloading" && pack?.state !== "installing") return;
    const h = setInterval(loadPack, 1000);
    return () => clearInterval(h);
  }, [pack?.state]);
  const isChat = (id: string | null) => !!id && chats.some((x) => x.id === id);
  useEffect(() => { setNaming(null); setNote(""); setLibs(null); if (sel && !isChat(sel)) trGet(sel).then(setItem).catch(() => setItem(null)); else setItem(null); }, [sel]);
  const openSeen = useRef(0);
  useEffect(() => { if (open && open.n !== openSeen.current) { openSeen.current = open.n; setSel(open.id); refresh(); } });

  // live: a recording's state changes and each line as soon as it is written
  useEffect(() => {
    let off: (() => void) | undefined, alive = true;
    onTranscriber((e) => {
      if (e.view) {
        if (e.view.from.startsWith("chat:")) return; // shown in its chat (ChatExportView)
        setList((l) => { if (!l) return l; const i = l.findIndex((x) => x.id === e.id); return i < 0 ? [e.view!, ...l] : l.map((x) => (x.id === e.id ? e.view! : x)); });
        if (e.id === selRef.current && (e.view.state === "done" || e.view.state === "failed")) trGet(e.id).then(setItem).catch(() => {});
        if (e.view.state === "needs_model") loadModel();
      }
      if (e.done_s !== undefined) setList((l) => l?.map((x) => (x.id === e.id ? { ...x, state: "reading", done_s: e.done_s ?? x.done_s, seconds: e.total_s || x.seconds } : x)) ?? l);
      if (e.line && e.id === selRef.current) setItem((it) => (it ? { ...it, lines: mergeLines(it.lines, e.line!) } : it));
    }).then((f) => { if (alive) off = f; else f(); });
    return () => { alive = false; off?.(); };
  }, []);
  // the speech model's download: its progress until it is there
  useEffect(() => {
    if (model?.state !== "downloading") return;
    const h = setInterval(loadModel, 1500);
    return () => clearInterval(h);
  }, [model?.state]);
  // files dropped on the window while this screen is open
  useEffect(() => {
    let off: (() => void) | undefined, alive = true;
    onAttach((o) => { if (!o.pending.length) return; if (isChatDrop(o.pending.map((x) => x.name))) openChat(chatxOpen(false, true)); else added(trAddChips()); }).then((f) => { if (alive) off = f; else f(); });
    return () => { alive = false; off?.(); };
  }, []);
  useEffect(() => { if (!rec) return; const h = setInterval(() => setRecTick((n) => n + 1), 200); return () => clearInterval(h); }, [rec]);
  useEffect(() => () => { audio.current?.el.pause(); if (audio.current) URL.revokeObjectURL(audio.current.url); }, []);

  const added = (p: Promise<ItemView[]>) => p.then((n) => {
    if (n.length) { setSel(n[0].id); setNote(""); }
    refresh();
    if (n.length && model && model.state !== "installed" && model.state !== "loaded") setAskModel(true);
  }).catch((e) => setNote(t(lang, errKey(String(e)))));

  // W1: a chat export → its record (opened here; nothing is written out until Ali presses Transcribe)
  const [opening, setOpening] = useState(false);
  const openChat = (p: Promise<ChatFull | null>) => {
    setOpening(true); setNote("");
    p.then((c) => { if (c) { setSel(c.view.id); refresh(); } })
      .catch((e) => { setSel(null); setNote(t(lang, cxErr(String(e)))); })
      .finally(() => setOpening(false));
  };

  const record = async () => {
    if (rec) {
      const r = rec.r; setRec(null);
      const wav = await r.stop();
      if (!wav) { setNote(t(lang, "tr.err.no_sound")); return; }
      added(trRecord(wav));
      return;
    }
    try { setRec({ r: await startRecording(), t0: Date.now() }); setNote(""); } catch { setNote(t(lang, "tr.micNo")); }
  };

  const play = async (i: number) => { // i = a line; -1 = the whole recording
    if (!item) return;
    if (playing === i) { audio.current?.el.pause(); setPlaying(null); return; }
    if (!audio.current || audio.current.id !== item.id) {
      const b = await trSound(item.id);
      if (!b) { setNote(t(lang, "tr.noPlay")); return; }
      if (audio.current) { audio.current.el.pause(); URL.revokeObjectURL(audio.current.url); }
      const url = URL.createObjectURL(b);
      audio.current = { id: item.id, el: new Audio(url), url };
    }
    const el = audio.current.el, line = i < 0 ? null : item.lines[i];
    el.currentTime = line ? line.start : 0;
    el.ontimeupdate = () => { if (line && el.currentTime >= line.end) { el.pause(); setPlaying(null); } };
    el.onended = () => setPlaying(null);
    setPlaying(i);
    void el.play().catch(() => setPlaying(null));
  };

  const save = (kind: "docx" | "pdf" | "srt") => item && trSave(item.id, kind)
    .then((p) => setNote("✓ " + t(lang, "tr.saved", { path: p })))
    .catch((e) => setNote(t(lang, "tr.saveFailed", { why: String(e) })));
  const copy = async () => {
    if (!item) return;
    try { await navigator.clipboard.writeText(plainText(item)); setNote("✓ " + t(lang, "tr.copied")); } catch { setNote(t(lang, "tr.copyFailed")); }
  };
  const toLib = (lib: LibView) => item && trToLibrary(item.id, lib.id)
    .then(() => { setLibs(null); setNote("✓ " + t(lang, "tr.inLibrary", { lib: lib.name })); })
    .catch((e) => setNote(t(lang, "tr.saveFailed", { why: String(e) })));
  const rename = () => {
    if (!item || !naming) return;
    trRename(item.id, naming.label, naming.name).then((it) => { setItem(it); setNaming(null); refresh(); }).catch(() => setNaming(null));
  };

  const v = list?.find((x) => x.id === sel) ?? null;
  const needsModel = model && model.state !== "installed" && model.state !== "loaded";
  const dl = model?.state === "downloading";
  const anyWaitModel = list?.some((x) => x.state === "needs_model");
  const sub = (x: ItemView) => {
    if (x.state === "naming") return t(lang, "tr.naming");
    if (x.state === "reading") return t(lang, "tr.readingOf", { done: Math.round(x.done_s / 60), all: Math.max(1, Math.round(x.seconds / 60)) });
    if (x.state === "waiting") return t(lang, "tr.waiting");
    if (x.state === "needs_reader") return t(lang, "tr.needsReader");
    if (x.state === "needs_model") return t(lang, "tr.needsModel");
    if (x.state === "failed") return t(lang, errKey(x.error));
    const w = whenText(x.added_ms);
    const day = w.day === "today" ? t(lang, "tr.today") : w.day === "yesterday" ? t(lang, "tr.yesterday") : w.date;
    const label = dialectKey(x.dialect);
    return [`${day} ${w.time}`, label ? t(lang, label) : "", x.speakers ? t(lang, x.speakers === 1 ? "tr.speaker1" : "tr.speakers", { n: x.speakers }) : "", x.unsure ? t(lang, "tr.unsureN", { n: x.unsure }) : ""].filter(Boolean).join(" · ");
  };
  const recS = rec ? (Date.now() - rec.t0) / 1000 : 0;
  void recTick;

  const linesCard = item && (
                <div className="card trlines" data-testid="tr-lines">
                  {item.model && <div className="mute small" data-testid="tr-written-by">{t(lang, "tr.writtenBy", { model: item.model })}{dialectKey(item.dialect) ? " · " + t(lang, dialectKey(item.dialect) as "tr.dialect.egyptian") : ""}</div>}
                  {item.lines.map((l, i) => (
                    <div key={i} className={"trline" + (l.sure ? "" : " unsure") + (playing === i ? " on" : "")} data-testid="tr-line">
                      <button type="button" className="trtime" onClick={() => play(i)} aria-label={t(lang, "tr.playLine", { at: clock(l.start) })}>{playing === i ? "■" : "▶"} {clock(l.start)}</button>
                      <div className="grow">
                        {l.speaker && <button type="button" className="trsp" onClick={() => setNaming({ label: l.speaker, name: item.names[l.speaker] ?? "" })} title={t(lang, "tr.renameHint")}>{who(item.names, l)}</button>}{l.speaker && " "}
                        <LineText lang={lang} text={l.text} doubt={l.doubt} onPlay={() => { if (playing !== i) play(i); }} />
                      </div>
                    </div>
                  ))}
                </div>
  );
  return (
    <div className="libscreen trscreen" data-testid="transcriber">
      <div className="row wrap">
        <h2 className="grow">🎙 {t(lang, "feat.transcriber")} <span className="mute small">{t(lang, "tr.sub")}</span></h2>
      </div>
      {needsModel && (askModel || anyWaitModel || dl || model?.state === "failed" || model?.state === "paused") && (
        <div className="card ask" data-testid="tr-model">
          <b>{t(lang, "tr.modelAsk")}</b>
          <div className="mute small">{t(lang, "tr.modelSub", { name: model!.name, gb: (model!.size_mb / 1024).toFixed(1), licence: model!.licence })}</div>
          {dl || model!.state === "paused" ? (
            <div className="bar" role="progressbar" aria-valuenow={Math.round(share(model!.have_mb, model!.size_mb) * 100)}><i style={{ inlineSize: share(model!.have_mb, model!.size_mb) * 100 + "%" }} /></div>
          ) : (
            <div className="row">
              <button type="button" className="gold" onClick={() => speechDownload().then(loadModel).catch(() => loadModel()).finally(() => setAskModel(false))} data-testid="tr-model-yes">{t(lang, "tr.modelYes", { gb: (model!.size_mb / 1024).toFixed(1) })}</button>
              <button type="button" className="ghost" onClick={() => setAskModel(false)} data-testid="tr-model-no">{t(lang, "tr.notNow")}</button>
            </div>
          )}
          {dl && <div className="mute small">{t(lang, "tr.modelGetting", { have: (model!.have_mb / 1024).toFixed(1), gb: (model!.size_mb / 1024).toFixed(1) })}</div>}
          {model?.state === "failed" && <div className="warn small">{model.error}</div>}
        </div>
      )}
      {jais && jais.v.engine && !jais.v.installed && !jais.v.always_qwen && jais.m && (!jaisLater || jais.m.state === "downloading" || jais.m.state === "paused") && (
        <div className="card ask" data-testid="tr-jais">
          <b>{t(lang, "tr.jaisAsk")}</b>
          <div className="mute small">{t(lang, "tr.jaisSub", { gb: (jais.m.size_mb / 1024).toFixed(1), licence: jais.m.licence })}</div>
          {jais.m.state === "downloading" || jais.m.state === "paused" ? (
            <>
              <div className="bar" role="progressbar" aria-valuenow={Math.round(share(jais.m.have_mb, jais.m.size_mb) * 100)}><i style={{ inlineSize: share(jais.m.have_mb, jais.m.size_mb) * 100 + "%" }} /></div>
              <div className="mute small">{t(lang, "tr.modelGetting", { have: (jais.m.have_mb / 1024).toFixed(1), gb: (jais.m.size_mb / 1024).toFixed(1) })}</div>
            </>
          ) : (
            <div className="row">
              <button type="button" className="gold" onClick={() => jaisDownload().then(loadJais).catch(() => loadJais())} data-testid="tr-jais-yes">{t(lang, "tr.jaisYes", { gb: (jais.m.size_mb / 1024).toFixed(1) })}</button>
              <button type="button" className="ghost" onClick={() => { setJaisLater(true); try { localStorage.setItem("tr_jais_later", "1"); } catch { /* the card simply comes back next time */ } }} data-testid="tr-jais-no">{t(lang, "tr.notNow")}</button>
            </div>
          )}
          {jais.m.state === "failed" && <div className="warn small">{jais.m.error}</div>}
        </div>
      )}
      {pack && pack.state !== "installed" && (askSpk || ["downloading", "installing", "failed", "paused"].includes(pack.state) || (!spkSeen && !!list?.some((x) => x.state === "done" && x.speakers === 0))) && (
        <div className="card ask" data-testid="spk-ask">
          <b>{t(lang, "spk.ask")}</b>
          <table className="spktable small">
            <thead><tr><th>{t(lang, "spk.part")}</th><th className="r">{t(lang, "spk.size")}</th><th>{t(lang, "spk.licence")}</th></tr></thead>
            <tbody>{pack.parts.map((p) => <tr key={p.what}><td>{p.what}</td><td className="r num">{mb(p.size)}</td><td>{p.licence}</td></tr>)}</tbody>
          </table>
          <div className="mute small">{t(lang, "spk.sub", { mb: mb(pack.total) })}</div>
          {pack.state === "downloading" || pack.state === "installing" ? (<>
            <div className="bar" role="progressbar" aria-valuenow={Math.round(share(pack.have, pack.total) * 100)}><i style={{ inlineSize: share(pack.have, pack.total) * 100 + "%" }} /></div>
            <div className="row"><span className="mute small grow">{pack.state === "installing" ? t(lang, "spk.installing") : t(lang, "spk.getting", { have: mb(pack.have), mb: mb(pack.total) })}</span>
              {pack.state === "downloading" && <button type="button" className="ghost" onClick={() => speakersPause().then(loadPack)} data-testid="spk-pause">{t(lang, "spk.pause")}</button>}</div>
          </>) : (
            <div className="row">
              <button type="button" className="gold" onClick={() => speakersDownload().then(loadPack).catch(() => loadPack())} data-testid="spk-yes">{pack.state === "paused" ? t(lang, "spk.resume") : t(lang, "spk.yes", { mb: mb(pack.total) })}</button>
              <button type="button" className="ghost" onClick={() => { setSpkNotNow(); setSpkSeen(true); setAskSpk(false); }} data-testid="spk-no">{t(lang, "tr.notNow")}</button>
            </div>
          )}
          {pack.state === "failed" && <div className="warn small">{t(lang, "spk.failed", { why: pack.error })}</div>}
        </div>
      )}
      <div className="row wrap">
        <button type="button" className={"gold" + (rec ? " recon" : "")} onClick={record} data-testid="tr-record">{rec ? `■ ${t(lang, "tr.stop")} ${clock(recS)}` : `● ${t(lang, "tr.record")}`}</button>
        {rec && <span className="bar trlevel" aria-hidden="true"><i style={{ inlineSize: Math.min(100, rec.r.level() * 140) + "%" }} /></span>}
        <button type="button" className="ghost" disabled={!!rec} onClick={() => added(trPick(false))} data-testid="tr-add">{t(lang, "tr.addFiles")}</button>
        <button type="button" className="ghost" disabled={!!rec} onClick={() => added(trPick(true))} data-testid="tr-folder">{t(lang, "tr.addFolder")}</button>
        <button type="button" className="ghost" disabled={!!rec || opening} onClick={() => openChat(chatxOpen(false))} data-testid="cx-open">💬 {t(lang, "cx.process")}</button>
        <button type="button" className="link small" disabled={!!rec || opening} onClick={() => openChat(chatxOpen(true))} data-testid="cx-open-folder">{t(lang, "cx.processFolder")}</button>
      </div>
      <div className="trdrop mute small">{t(lang, "tr.drop")}<br />💬 {t(lang, "cx.processHelp")}</div>
      {opening && <p className="mute small" data-testid="cx-opening">{t(lang, "cx.opening")}</p>}
      {note && !item && <p className={"small " + (note.startsWith("✓") ? "libcheck" : "warn")} dir="auto" data-testid="tr-note">{note}</p>}
      <div className="libcols trcols">
        <ul className="books" data-testid="tr-list">
          {list && list.length === 0 && chats.length === 0 && <p className="mute">{t(lang, "tr.none")}</p>}
          {chats.map((x) => (
            <li key={x.id} className={"book trbook" + (x.id === sel ? " hl" : "")} onClick={() => setSel(x.id)} data-testid="cx-item">
              <span className="cover trcover cx" aria-hidden="true">💬</span>
              <div className="grow">
                <button type="button" className="name linkish" dir="auto" onClick={() => setSel(x.id)}>{x.name}</button>
                <div className="mute small">{[x.kind === "telegram" ? "Telegram" : "WhatsApp", t(lang, "cx.messages", { n: x.messages }), t(lang, "cx.voices", { n: x.counts.exact + x.counts.close + x.counts.unsure + x.counts.none })].join(" · ")}</div>
              </div>
              <span className="tag t-ok">{t(lang, "cx.chatTag")}</span>
            </li>
          ))}
          {list?.map((x, i) => {
            const tag = tagOf(x);
  return (
              <li key={x.id} className={"book trbook" + (x.id === sel ? " hl" : "")} onClick={() => setSel(x.id)} data-testid="tr-item">
                <span className={"cover trcover" + (i % 2 ? " g" : "")} aria-hidden="true">{x.seconds ? clock(x.seconds) : "…"}</span>
                <div className="grow">
                  <button type="button" className="name linkish" dir="auto" onClick={() => setSel(x.id)}>{x.name}</button>
                  <div className="mute small" dir="auto">{sub(x)}</div>
                  {x.state === "reading" && <div className="bar"><i style={{ inlineSize: share(x.done_s, x.seconds) * 100 + "%" }} /></div>}
                </div>
                <span className={"tag " + (tag.key === "done" ? "t-ok" : tag.key === "failed" || tag.key === "cut" ? "t-warn" : "t-dl")}>{tag.key === "reading" ? `${tag.pct} %` : t(lang, `tr.tag.${tag.key}`)}</span>
              </li>
            );
          })}
        </ul>
        {sel && isChat(sel) && <ChatExportView lang={lang} id={sel} onChanged={refresh} onRemoved={() => { setSel(null); refresh(); }} />}
        {v && item && (
          <section className="libmain" data-testid="tr-detail">
            <div className="row wrap">
              <h2 className="grow" dir="auto">{item.name} <span className="mute small">{[item.seconds ? clock(item.seconds) : "", v.speakers ? t(lang, v.speakers === 1 ? "tr.speaker1" : "tr.speakers", { n: v.speakers }) : "", languages(item.lines).join(" + ")].filter(Boolean).join(" · ")}</span></h2>
              {v.state === "reading" && <button type="button" className="ghost" onClick={() => trStop()} data-testid="tr-stop">{t(lang, "tr.stopWriting")}</button>}
              {v.state === "failed" && <button type="button" className="gold" onClick={() => trRetry(item.id).then(refresh)} data-testid="tr-retry">{t(lang, "tr.retry")}</button>}
              <button type="button" className="ghost" onClick={() => setRemoving(v)} data-testid="tr-remove">{t(lang, "tr.remove")}</button>
            </div>
            {item.seconds > 0 && (
              <div className="trfile row">
                <button type="button" className="trplay" aria-label={t(lang, "tr.playAll")} onClick={() => play(-1)}>{playing === -1 ? "■" : "▶"}</button>
                <span className="grow" dir="auto">📎 {item.source.split(/[\\/]/).pop()} · {clock(item.seconds)}</span>
              </div>
            )}
            {v.state === "failed" && <div className="card small warn" data-testid="tr-failed">{t(lang, errKey(item.error))}{item.lines.length > 0 && " " + t(lang, "tr.keptSoFar", { at: clock(item.done_s) })}</div>}
            {item.cut_short && <div className="card small warn" data-testid="tr-cut">{t(lang, "tr.cutShort")}</div>}
            {v.unsure > 0 && <p className="small trkey" data-testid="tr-key"><u className="wdkey">{t(lang, "tr.keyWords")}</u>: {t(lang, "tr.unsureHelp")}</p>}
            {v.state === "done" && item.lines.length > 0 && v.speakers === 0 && pack && (
              pack.state === "installed"
                ? <button type="button" className="ghost" onClick={() => trName(item.id).then((it) => { setItem(it); refresh(); }).catch((e) => setNote(t(lang, "spk.nameFailed", { why: String(e) })))} data-testid="spk-name">👤 {t(lang, "spk.nameNow")}</button>
                : <button type="button" className="link small" onClick={() => setAskSpk(true)} data-testid="spk-link">{t(lang, "spk.link")}</button>
            )}
            {item.names_error && <p className="warn small">{t(lang, "spk.nameFailed", { why: item.names_error })}</p>}
            {item.lines.length === 0 ? (
              <p className="mute">{v.state === "reading" ? t(lang, "tr.firstLines") : sub(v)}</p>
            ) : v.state === "done" ? (
              <TabsView lang={lang} id={item.id} first="tab.text" kinds={RECORDING_TABS} load={(k, again) => trTab(item.id, k, again)} onPlay={(sec) => { const k = item.lines.findIndex((l) => Math.abs(l.start - sec) < 1); if (k >= 0) play(k); }}>
                {linesCard}
              </TabsView>
            ) : linesCard}
            {naming && (
              <div className="card ask libq" data-testid="tr-rename">
                <b>{t(lang, "tr.renameAsk", { label: naming.label })}</b>
                <div className="row">
                  <input autoFocus value={naming.name} dir="auto" maxLength={60} onChange={(e) => setNaming({ ...naming, name: e.target.value })} onKeyDown={(e) => { if (e.key === "Enter") rename(); if (e.key === "Escape") setNaming(null); }} aria-label={t(lang, "tr.renameAsk", { label: naming.label })} />
                  <button type="button" className="gold" onClick={rename}>{t(lang, "tr.renameYes")}</button>
                  <button type="button" className="ghost" onClick={() => setNaming(null)}>{t(lang, "lib.cancel")}</button>
                </div>
                <div className="mute small">{t(lang, "tr.renameSub")}</div>
              </div>
            )}
            {v.state === "done" && item.lines.length > 0 && (
              <div className="row wrap" data-testid="tr-save">
                <button type="button" className="gold" onClick={() => save("docx")} data-testid="tr-docx">{t(lang, "tr.saveWord")}</button>
                <button type="button" className="ghost" onClick={() => save("pdf")} data-testid="tr-pdf">PDF</button>
                <button type="button" className="ghost" onClick={() => save("srt")} data-testid="tr-srt">{t(lang, "tr.saveSrt")}</button>
                <button type="button" className="ghost" onClick={() => (libs ? setLibs(null) : libraryList().then(setLibs).catch(() => setLibs([])))} data-testid="tr-lib">{t(lang, "tr.toLibrary")}</button>
                <button type="button" className="ghost" onClick={copy} data-testid="tr-copy">{t(lang, "tr.copy")}</button>
              </div>
            )}
            {note && <p className={"small " + (note.startsWith("✓") ? "libcheck" : "warn")} dir="auto" data-testid="tr-note">{note}</p>}
            {libs && (
              <div className="card small" data-testid="tr-libs">
                {libs.length === 0 ? <span className="mute">{t(lang, "tr.noLibraries")}</span> : (
                  <div className="row wrap">{libs.map((l) => <button key={l.id} type="button" className="ghost" dir="auto" onClick={() => toLib(l)}>📚 {l.name}</button>)}</div>
                )}
                <div className="mute">{t(lang, "tr.libHelp")}</div>
              </div>
            )}
            {removing && (
              <div className="card ask libq" data-testid="tr-remove-ask">
                <b dir="auto">{t(lang, "tr.removeAsk", { name: removing.name })}</b>
                <div className="mute small">{t(lang, "tr.removeSub")}</div>
                <div className="row">
                  <button type="button" className="gold" onClick={() => trRemove(removing.id).then(() => { setRemoving(null); setSel(null); refresh(); })} data-testid="tr-remove-yes">{t(lang, "tr.removeYes")}</button>
                  <button type="button" className="ghost" onClick={() => setRemoving(null)}>{t(lang, "lib.cancel")}</button>
                </div>
              </div>
            )}
            {item.model && <p className="mute small">{t(lang, "tr.byModel", { model: item.model })}</p>}
          </section>
        )}
      </div>
      <p className="mute small">🔒 {t(lang, "tr.private")}</p>
    </div>
  );
}
