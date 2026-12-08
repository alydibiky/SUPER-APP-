// TR-U8–U10 (Ali's OK 2026-12-07; the W1 + W2 + W3 mock-up): one chat export as a readable record. Each message
// as a bubble (who · time); each voice note with its text from the Transcriber, ▶, and how sure the file is:
// "Its own file · exact", "Matched by time · 6 s apart", "Not sure · check by playing" (+ Right / Wrong), or
// "No file found for this voice note". The text is the Transcriber's own lines, never retyped.
import { useEffect, useRef, useState } from "react";
import { t, type Lang } from "./i18n";
import {
  caption, chatxCheck, chatxFolder, chatxGet, chatxRemove, chatxSave, chatxSound, chatxTranscribe, countParts, dayText, dayTime,
  tagOfVoice, toSend, type ChatFull, type Voice,
} from "./chatExport";
import { clock, isArabic, onTranscriber, share, trSound } from "./transcriber";
import { TabsView } from "./TabsView";
import { LineText } from "./LineText";
import { CHAT_TABS, chatxTab } from "./tabsText";

const PAGE = 300;

export function ChatExportView({ lang, id, onChanged, onRemoved }: { lang: Lang; id: string; onChanged: () => void; onRemoved: () => void }) {
  const [c, setC] = useState<ChatFull | null>(null);
  const [note, setNote] = useState("");
  const [busy, setBusy] = useState(false);
  const [removing, setRemoving] = useState(false);
  const [shown, setShown] = useState(PAGE);
  const [playing, setPlaying] = useState<number | null>(null);
  const audio = useRef<HTMLAudioElement | null>(null);
  const mine = useRef<Set<string>>(new Set());

  const load = () => chatxGet(id).then((x) => { setC(x); mine.current = new Set(x.export.voices.map((v) => v.item).filter(Boolean)); }).catch(() => setC(null));
  useEffect(() => { setNote(""); setRemoving(false); setShown(PAGE); load(); }, [id]);
  // a voice note finished (or failed) in the Transcriber: its text shows here
  useEffect(() => {
    let off: (() => void) | undefined, alive = true, timer: ReturnType<typeof setTimeout> | undefined;
    onTranscriber((e) => {
      if (!mine.current.has(e.id) || !e.view) return;
      clearTimeout(timer);
      timer = setTimeout(load, 300); // many finish together: one reload
    }).then((f) => { if (alive) off = f; else f(); });
    return () => { alive = false; off?.(); clearTimeout(timer); };
  }, [id]);
  useEffect(() => () => { audio.current?.pause(); }, []);

  if (!c) return null;
  const e = c.export, v = c.view;
  const send = toSend(e);
  const sentWaiting = e.voices.filter((x) => x.item && !["done", "failed"].includes(c.heard[String(x.n)]?.state ?? "")).length;
  const byN = new Map(e.voices.map((x) => [x.n, x]));
  const act = (p: Promise<ChatFull | null>) => { setBusy(true); p.then((x) => { if (x) { setC(x); mine.current = new Set(x.export.voices.map((q) => q.item).filter(Boolean)); onChanged(); } }).catch((er) => setNote(t(lang, "cx.failed", { why: String(er) }))).finally(() => setBusy(false)); };
  const save = (kind: "docx" | "pdf" | "txt") => chatxSave(id, kind).then((p) => setNote("✓ " + t(lang, "tr.saved", { path: p }))).catch((er) => setNote(t(lang, "tr.saveFailed", { why: String(er) })));
  // line: a coloured word was pressed → just its line (N-E U4), from the written-out sound
  const play = async (x: Voice, line?: { start: number; end: number }) => {
    if (playing === x.n && !line) { audio.current?.pause(); setPlaying(null); return; }
    audio.current?.pause();
    const h = c.heard[String(x.n)];
    // written out: the sound as the model heard it; else the file itself (to check it before Right / Wrong)
    const b = await (h?.state === "done" ? trSound(h.id) : chatxSound(id, x.n)).catch(() => null);
    if (!b) { setNote(t(lang, "tr.noPlay")); return; }
    const el = new Audio(URL.createObjectURL(b));
    el.onended = () => { setPlaying(null); URL.revokeObjectURL(el.src); };
    if (line && h?.state === "done") {
      el.currentTime = line.start;
      el.ontimeupdate = () => { if (el.currentTime >= line.end) { el.pause(); setPlaying(null); } };
    }
    audio.current = el;
    setPlaying(x.n);
    void el.play().catch(() => setPlaying(null));
  };

  const msgs = e.messages.slice(0, shown);
  let lastDay = "";
  return (
    <section className="libmain cxrec" data-testid="cx-detail">
      <div className="row wrap">
        <h2 className="grow" dir="auto">💬 {e.name} <span className="mute small">· {e.kind === "telegram" ? "Telegram" : "WhatsApp"}</span></h2>
        <button type="button" className="ghost" onClick={() => setRemoving(true)} data-testid="cx-remove">{t(lang, "tr.remove")}</button>
      </div>
      <p className="mute small">{t(lang, "cx.sub")}</p>
      <div className="libcheck small" data-testid="cx-counts">✓ {countParts(v, e.voices.length).map(([k, n]) => t(lang, k as "cx.messages", { n })).join(" · ")}</div>
      {e.date_guess && <p className="warn small">{t(lang, "cx.dateGuess")}</p>}
      <div className="row wrap">
        {send > 0 && <button type="button" className="gold" disabled={busy} onClick={() => act(chatxTranscribe(id))} data-testid="cx-transcribe">{t(lang, send === 1 ? "cx.transcribe1" : "cx.transcribe", { n: send })}</button>}
        {e.kind === "whatsapp" && v.counts.none > 0 && <button type="button" className="ghost" disabled={busy} onClick={() => act(chatxFolder(id))} data-testid="cx-folder">{t(lang, "cx.folder")}</button>}
        <button type="button" className="ghost" onClick={() => save("docx")} data-testid="cx-docx">{t(lang, "tr.saveWord")}</button>
        <button type="button" className="ghost" onClick={() => save("pdf")} data-testid="cx-pdf">PDF</button>
        <button type="button" className="ghost" onClick={() => save("txt")} data-testid="cx-txt">{t(lang, "cx.saveTxt")}</button>
      </div>
      {e.kind === "whatsapp" && v.counts.none > 0 && <p className="mute small">{t(lang, e.voice_dir ? "cx.folderAgain" : "cx.folderHelp")}</p>}
      {sentWaiting > 0 && <p className="mute small" data-testid="cx-waiting">{t(lang, "cx.writing", { n: sentWaiting })}</p>}
      {note && <p className={"small " + (note.startsWith("✓") ? "libcheck" : "warn")} dir="auto" data-testid="cx-note">{note}</p>}
      {removing && (
        <div className="card ask libq" data-testid="cx-remove-ask">
          <b dir="auto">{t(lang, "tr.removeAsk", { name: e.name })}</b>
          <div className="mute small">{t(lang, "cx.removeSub")}</div>
          <div className="row">
            <button type="button" className="gold" onClick={() => chatxRemove(id).then(onRemoved).catch((er) => setNote(String(er)))} data-testid="cx-remove-yes">{t(lang, "tr.removeYes")}</button>
            <button type="button" className="ghost" onClick={() => setRemoving(false)}>{t(lang, "lib.cancel")}</button>
          </div>
        </div>
      )}
      <TabsView lang={lang} id={id} first="tab.chat" kinds={CHAT_TABS} load={(k, again) => chatxTab(id, k, again)}>
      <div className="card cxchat" data-testid="cx-chat">
        {msgs.map((m) => {
          const { day, time } = dayTime(m.time);
          const sep = day && day !== lastDay ? <div className="cxday small mute">{dayText(day)}</div> : null;
          lastDay = day || lastDay;
          const x = byN.get(m.n);
          if (m.system) return <div key={m.n}>{sep}<div className="cxsys small mute" dir="auto">{m.text}</div></div>;
          if (!x) return (
            <div key={m.n}>{sep}
              <div className="bubble" data-testid="cx-msg"><span className="who" dir="auto">{m.sender} · {time}</span>
                <span dir={isArabic(m.text) ? "rtl" : "auto"} lang={isArabic(m.text) ? "ar" : undefined}>{m.text}</span></div>
            </div>
          );
          const tag = tagOfVoice(x), h = c.heard[String(x.n)], cap = caption(e.kind, m.text);
          return (
            <div key={m.n}>{sep}
              <div className={"bubble voice" + (tag === "unsure" ? " unsure" : "")} data-testid="cx-voice">
                <span className="who" dir="auto">{m.sender} · {time} · 🎤 {t(lang, "cx.voiceNote")}{h?.seconds ? " " + clock(h.seconds) : ""}</span>
                {cap && <span dir="auto">{cap}</span>}
                {tag === "none" || tag === "wrong" ? (
                  <span className="mute small">{t(lang, tag === "wrong" ? "cx.saidWrong" : "cx.noFile")}{tag === "wrong" && <> <button type="button" className="link small" onClick={() => act(chatxCheck(id, x.n, ""))}>{t(lang, "cx.undo")}</button></>}</span>
                ) : (<>
                  {h?.state === "done" && (h.lines.length ? h.lines.map((l, i) => (
                    <span key={i} className={l.sure ? "cxline" : "cxline edge"} data-testid="cx-line"><LineText lang={lang} text={l.text} doubt={l.doubt} onPlay={() => void play(x, l)} /></span>
                  )) : <span className="mute small">{t(lang, "tr.err.no_sound")}</span>)}
                  {h && h.state !== "done" && h.state !== "failed" && (<span className="small mute">{h.state === "reading" && h.seconds ? t(lang, "cx.writingOne", { pct: Math.round(share(h.done_s, h.seconds) * 100) }) : t(lang, "tr.waiting")}</span>)}
                  {h?.state === "failed" && <span className="warn small">{t(lang, "cx.oneFailed")}</span>}
                  {!x.item && <span className="mute small">{t(lang, "cx.notYet")}</span>}
                  <span className="row cxtags">
                    <button type="button" className="trplay" aria-label={t(lang, "tr.playAll")} onClick={() => play(x)}>{playing === x.n ? "■" : "▶"}</button>
                    {tag === "exact" && <span className="tag t-ok">{t(lang, "cx.tagExact")}</span>}
                    {tag === "close" && <span className="tag t-ok">{t(lang, "cx.tagClose", { s: x.apart })}</span>}
                    {tag === "right" && <span className="tag t-ok">{t(lang, "cx.tagRight")}</span>}
                    {tag === "unsure" && <>
                      <span className="tag t-warn">{t(lang, "cx.tagUnsure")}</span>
                      <button type="button" className="ghost cxbtn" disabled={busy} onClick={() => act(chatxCheck(id, x.n, "right"))} data-testid="cx-right">{t(lang, "cx.right")}</button>
                      <button type="button" className="ghost cxbtn" disabled={busy} onClick={() => act(chatxCheck(id, x.n, "wrong"))} data-testid="cx-wrong">{t(lang, "cx.wrong")}</button>
                    </>}
                  </span>
                </>)}
              </div>
            </div>
          );
        })}
        {e.messages.length > shown && <button type="button" className="link small" onClick={() => setShown(shown + PAGE)} data-testid="cx-more">{t(lang, "cx.more", { n: e.messages.length - shown })}</button>}
      </div>
      </TabsView>
      <p className="mute small">{t(lang, "cx.which")}</p>
    </section>
  );
}
