// TR-U2/U3 (Ali's OK 2026-12-07; the T1 + LONG mock-up): a recording sent in the chat. While it is written out:
// its progress. Short: its exact text (made by code from the saved lines, never retyped by the AI) with times,
// speakers, ▶ per line and coral "not sure" lines, above the AI's answer. Long: it keeps going in the 🎙 Transcriber
// and the question comes back here by itself when it is done.
import { useEffect, useRef, useState } from "react";
import type { Turn } from "./chatText";
import type { Heard } from "./chat";
import { t, type Lang } from "./i18n";
import { clock, isArabic, share, trSound, who } from "./transcriber";

const SHOW = 12;

export function HeardBits({ lang, turn, onOpen }: { lang: Lang; turn: Turn; onOpen?: (id: string) => void }) {
  const h = turn.hearing;
  return (<>
    {h && (
      <div className="card prog small" data-testid="chat-hearing">
        <div className="row"><span className="grow" dir="auto">{h.total_s > 0 ? t(lang, "tr.chat.hearing", { name: h.name, done: clock(h.done_s), all: clock(h.total_s) }) : t(lang, "tr.chat.opening", { name: h.name })}</span>
          {h.total_s > 0 && <span className="mute">{Math.round(share(h.done_s, h.total_s) * 100)} %</span>}</div>
        <div className="bar"><i style={{ inlineSize: share(h.done_s, h.total_s) * 100 + "%" }} /></div>
      </div>
    )}
    {turn.heard?.map((x) => <HeardText key={x.id} lang={lang} heard={x} />)}
    {turn.hearLater && (
      <div className="card prog small" data-testid="chat-hear-later">
        <div dir="auto">{t(lang, "tr.chat.later", { name: turn.hearLater.name, len: clock(turn.hearLater.seconds) })}</div>
        {onOpen && <button type="button" className="link" onClick={() => onOpen(turn.hearLater!.ids[0])} data-testid="chat-open-transcriber">{t(lang, "tr.chat.open")}</button>}
      </div>
    )}
  </>);
}

function HeardText({ lang, heard }: { lang: Lang; heard: Heard }) {
  const [all, setAll] = useState(false);
  const [playing, setPlaying] = useState<number | null>(null);
  const audio = useRef<{ el: HTMLAudioElement; url: string } | null>(null);
  useEffect(() => () => { audio.current?.el.pause(); if (audio.current) URL.revokeObjectURL(audio.current.url); }, []);
  const lines = all ? heard.lines : heard.lines.slice(0, SHOW);
  const play = async (i: number) => {
    if (playing === i) { audio.current?.el.pause(); setPlaying(null); return; }
    if (!audio.current) {
      const b = await trSound(heard.id).catch(() => null);
      if (!b) return;
      const url = URL.createObjectURL(b);
      audio.current = { el: new Audio(url), url };
    }
    const el = audio.current.el, l = heard.lines[i];
    el.currentTime = l.start;
    el.ontimeupdate = () => { if (el.currentTime >= l.end) { el.pause(); setPlaying(null); } };
    setPlaying(i);
    void el.play().catch(() => setPlaying(null));
  };
  return (
    <div className="card trlines chatheard" data-testid="chat-heard">
      <div className="small"><b dir="auto">📎 {heard.name}</b> <span className="mute">· {clock(heard.seconds)}</span></div>
      {heard.lines.length === 0 && <p className="mute small">{t(lang, "tr.err.no_sound")}</p>}
      {lines.map((l, i) => (
        <div key={i} className={"trline" + (l.sure ? "" : " unsure") + (playing === i ? " on" : "")} data-testid="chat-heard-line">
          <button type="button" className="trtime" onClick={() => play(i)} aria-label={t(lang, "tr.playLine", { at: clock(l.start) })}>{playing === i ? "■" : "▶"} {clock(l.start)}</button>
          <div className="grow">
            {l.speaker && <span className="trsp nolink">{who(heard.names, l)}</span>}{l.speaker && " "}
            <span dir={isArabic(l.text) ? "rtl" : "auto"} lang={isArabic(l.text) ? "ar" : undefined}>{l.text}</span>
            {!l.sure && <span className="trflag small">{t(lang, "tr.notSure")}</span>}
          </div>
        </div>
      ))}
      {!all && heard.lines.length > SHOW && <button type="button" className="link small" onClick={() => setAll(true)}>{t(lang, "tr.chat.more", { n: heard.lines.length })}</button>}
      {heard.cut_short && <p className="warn small">{t(lang, "tr.cutShort")}</p>}
      <p className="mute small">{t(lang, "tr.chat.meta", { len: clock(heard.seconds), model: heard.model })}</p>
    </div>
  );
}
