// VI1 (Ali's OK 2026-12-09, L3 + V1): say what you want → the AI's plan with parts and seconds that add up (checked
// by code in video_plan.rs) → Make it → fine-tune on the timeline. Windows' own video engine (WebCodecs); the original
// is never changed; the new video goes to Documents/Super App/Videos.
import { useEffect, useRef, useState, type PointerEvent as PEvent } from "react";
import { t, type Lang } from "./i18n";
import { inTauri } from "./engine";
import { dragPart, mmss, platformOf, previewInfo, videoBytes, videoCheck, videoCues, videoLogo, videoMusicPick, videoPick, videoPlan, videoSave, videoTranscribe, type Grip, type Picked, type PickedSound } from "./video";
import { fileOpen } from "./chat";
import { loudness, probe, render, type Cue, type Edit, type Info } from "./videoEngine";

const PLATFORMS = ["reels", "square", "youtube", "whatsapp"] as const;

export function VideoScreen({ lang }: { lang: Lang }) {
  const [picked, setPicked] = useState<Picked | null>(null);
  const [info, setInfo] = useState<Info | null>(null);
  const [say, setSay] = useState("");
  const [edit, setEdit] = useState<Edit | null>(null);
  const [cues, setCues] = useState<Cue[]>([]);
  const [busy, setBusy] = useState<"" | "plan" | "make">("");
  const [pct, setPct] = useState(0);
  const [msg, setMsg] = useState("");
  const [err, setErr] = useState("");
  const [line, setLine] = useState(false);
  const [words, setWords] = useState("");
  const [mine, setMine] = useState(false);
  const [music, setMusic] = useState<PickedSound | null>(null);
  const [saved, setSaved] = useState("");
  const [drag, setDrag] = useState<{ i: number; grip: Grip; x0: number; w: number; parts: { from: number; to: number }[] } | null>(null);
  const [ghost, setGhost] = useState<{ from: number; to: number }[] | null>(null);
  const bytes = useRef<ArrayBuffer | null>(null);
  const trId = useRef("");
  const loud = useRef<{ rms: number[]; step: number }>({ rms: [], step: 0.05 });

  const pick = async () => {
    setErr(""); setMsg(""); setSaved(""); setEdit(null);
    const p = await videoPick().catch((e) => { setErr(String(e)); return null; });
    if (!p) return;
    setPicked(p);
    if (!inTauri()) { setInfo(previewInfo()); return; }
    try {
      const b = await videoBytes(p.path);
      bytes.current = b;
      setInfo(await probe(b));
      loud.current = await loudness(b);
      trId.current = await videoTranscribe(p.path);
    } catch (e) { setErr(String(e)); }
  };

  // the words for subtitles, while Ali writes what he wants
  useEffect(() => {
    if (!picked) return;
    let stop = false;
    const look = async () => {
      if (stop || !trId.current && inTauri()) return;
      const r = await videoCues(trId.current).catch(() => null);
      if (!r) return;
      setCues(r.cues); setWords(r.done ? "" : r.state);
      if (!r.done && !stop) setTimeout(() => void look(), 3000);
    };
    void look();
    return () => { stop = true; };
  }, [picked]);

  const plan = async () => {
    if (!info) return;
    setBusy("plan"); setErr(""); setMsg("");
    try { setEdit(await videoPlan(say, info, loud.current.rms, loud.current.step, cues)); setMine(false); } catch (e) { setErr(String(e)); } finally { setBusy(""); }
  };
  const change = async (parts: { from: number; to: number }[], platform = "") => {
    if (!edit || !info) return;
    try { setEdit(await videoCheck({ ...edit, parts }, info, cues, platform)); setErr(""); setMine(true); } catch (e) { setErr(String(e)); }
  };
  const pickMusic = async () => {
    setErr("");
    try { const m = await videoMusicPick(); if (m) setMusic(m); } catch (e) { setErr(t(lang, "vi.failed", { why: String(e) })); }
  };
  // VI1 timeline: drag a part's edge or the whole part; the same rule as typing (dragPart), then the laptop's check
  const grab = (e: PEvent<HTMLElement>, i: number, grip: Grip) => {
    if (!edit) return;
    e.preventDefault(); e.stopPropagation();
    const track = (e.currentTarget.closest(".vitrack") as HTMLElement | null);
    try { track?.setPointerCapture(e.pointerId); } catch { /* not supported */ }
    setDrag({ i, grip, x0: e.clientX, w: track?.getBoundingClientRect().width || 1, parts: edit.parts });
  };
  const moved = (x: number) => drag && dur ? dragPart(drag.parts, drag.i, drag.grip, ((x - drag.x0) / drag.w) * dur, dur) : null;
  const make = async () => {
    if (!edit || !picked) return;
    setBusy("make"); setPct(0); setErr(""); setMsg("");
    try {
      let out: Uint8Array;
      const tune = music && inTauri() ? await videoBytes(music.path) : null;
      if (inTauri() && bytes.current) out = await render(bytes.current, { ...edit, music: !!tune }, { logo: await videoLogo(), music: tune, onProgress: (d) => setPct(Math.round(d * 100)) });
      else { for (let i = 1; i <= 10; i++) { await new Promise((r) => setTimeout(r, 60)); setPct(i * 10); } out = new Uint8Array(0); }
      const stem = picked.name.replace(/\.[^.]+$/, "");
      const path = await videoSave(out, stem, edit.total, platformOf(edit));
      setSaved(path);
      setMsg(t(lang, "vi.saved", { path }) + (music ? " · " + t(lang, "vi.withMusic", { name: music.name }) : ""));
    } catch (e) { setErr(t(lang, "vi.failed", { why: String(e) })); } finally { setBusy(""); }
  };

  const dur = info?.duration ?? 0;
  const shown = ghost ?? edit?.parts ?? [];
  const pf = edit ? platformOf(edit) : "";
  return (
    <div className="page video" data-testid="video">
      <h1>{t(lang, "vi.title")}</h1>
      <p className="mute small">{t(lang, "vi.sub")}</p>
      <div className="row wrap">
        <button className="ghost" onClick={() => void pick()} data-testid="vi-pick">{t(lang, "vi.pick")}</button>
        {picked && info && <span className="small" dir="auto" data-testid="vi-info">{t(lang, "vi.info", { name: picked.name, len: mmss(info.duration), w: info.width, h: info.height })}</span>}
      </div>
      {picked && <div className="row wrap">
        <input className="grow" dir="auto" value={say} placeholder={t(lang, "vi.sayPh")} aria-label={t(lang, "vi.say")} onChange={(e) => setSay(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter" && say.trim()) void plan(); }} data-testid="vi-say" />
        <button className="gold" disabled={!say.trim() || !!busy || !info} onClick={() => void plan()} data-testid="vi-plan">{t(lang, busy === "plan" ? "vi.planning" : "vi.plan")}</button>
      </div>}
      {words && <p className="small mute" data-testid="vi-words">{t(lang, "vi.words", { state: words })}</p>}
      {edit && info && (
        <div className="card" data-testid="vi-plancard">
          <b>{t(lang, "vi.planTitle", { from: mmss(dur), to: t(lang, "vi.sec", { n: Math.round(edit.total) }) })}</b>
          <table className="vitable small" data-testid="vi-parts"><thead><tr><th>{t(lang, "vi.part")}</th><th className="num">{t(lang, "vi.length")}</th></tr></thead>
            <tbody>
              {edit.parts.map((p, i) => <tr key={i}><td dir="ltr">{mmss(p.from)} → {mmss(p.to)}</td><td className="num">{t(lang, "vi.sec", { n: +(p.to - p.from).toFixed(1) })}</td></tr>)}
              <tr className="total"><td>{t(lang, "vi.total")}</td><td className="num" data-testid="vi-total">{t(lang, "vi.sec", { n: +edit.total.toFixed(1) })}</td></tr>
            </tbody></table>
          {edit.understood.length > 0 && <><p className="small"><b>{t(lang, "vi.understood")}</b></p><ul className="small" data-testid="vi-understood">{edit.understood.map((u, i) => <li key={i} dir="auto">{u}</li>)}</ul>
            {mine && <p className="small mute" data-testid="vi-mine">{t(lang, "vi.mine")}</p>}</>}
          <div className="row wrap small" data-testid="vi-music">
            <span>{t(lang, "vi.music")}</span>
            {music ? <><b dir="auto" data-testid="vi-music-name">{music.name}</b><button className="link" onClick={() => setMusic(null)} data-testid="vi-music-remove">{t(lang, "vi.musicRemove")}</button></>
              : <><span className="mute">{t(lang, "vi.musicNone")}</span><button className="link" onClick={() => void pickMusic()} data-testid="vi-music-pick">{t(lang, "vi.musicPick")}</button></>}
          </div>
          {edit.music && !music && <p className="small mute" data-testid="vi-music-wanted">{t(lang, "vi.musicWanted")}</p>}
          <div className="row wrap">
            <button className="gold" disabled={!!busy} onClick={() => void make()} data-testid="vi-make">{busy === "make" ? t(lang, "vi.making", { pct }) : t(lang, "vi.make")}</button>
            <button className="ghost" onClick={() => setLine(!line)} data-testid="vi-timeline-btn">{t(lang, line ? "vi.timelineHide" : "vi.timeline")}</button>
          </div>
          {busy === "make" && <div className="vibar" role="progressbar" aria-valuenow={pct} aria-valuemin={0} aria-valuemax={100}><span style={{ width: pct + "%" }} /></div>}
          {line && (
            <div data-testid="vi-timeline">
              <p className="small mute">{t(lang, "vi.dragHint")}</p>
              <div className={"vitrack drag" + (drag ? " on" : "")} data-testid="vi-track"
                onPointerMove={(e) => { const n = moved(e.clientX); if (n) setGhost(n); }}
                onPointerUp={(e) => { const n = moved(e.clientX); setDrag(null); setGhost(null); if (n && JSON.stringify(n) !== JSON.stringify(edit.parts)) void change(n); }}
                onPointerCancel={() => { setDrag(null); setGhost(null); }}>
                {shown.map((p, i) => (
                  <span key={i} className="vikeep" style={{ left: (p.from / dur) * 100 + "%", width: ((p.to - p.from) / dur) * 100 + "%" }}
                    onPointerDown={(e) => grab(e, i, "move")} data-testid={"vi-keep-" + i} title={`${mmss(p.from)} → ${mmss(p.to)}`}>
                    <i className="vigrip l" onPointerDown={(e) => grab(e, i, "from")} data-testid={"vi-grip-from-" + i} />
                    <i className="vigrip r" onPointerDown={(e) => grab(e, i, "to")} data-testid={"vi-grip-to-" + i} />
                  </span>
                ))}
              </div>
              {ghost && drag && <p className="small" data-testid="vi-drag-now">{t(lang, "vi.part")} {drag.i + 1}: {mmss(ghost[drag.i].from)} → {mmss(ghost[drag.i].to)}</p>}
              <div className="vitrackscale small mute" aria-hidden="true"><span>0:00</span><span>{mmss(dur)}</span></div>
              {edit.parts.map((p, i) => (
                <div key={i} className="row wrap small" data-testid="vi-part-row">
                  <span>{t(lang, "vi.part")} {i + 1}</span>
                  <label>{t(lang, "vi.from")} <input className="time" type="number" step="0.1" defaultValue={p.from} key={"f" + i + p.from} onBlur={(e) => void change(edit.parts.map((q, k) => (k === i ? { ...q, from: +e.target.value } : q)))} data-testid={"vi-from-" + i} /></label>
                  <label>{t(lang, "vi.to")} <input className="time" type="number" step="0.1" defaultValue={p.to} key={"t" + i + p.to} onBlur={(e) => void change(edit.parts.map((q, k) => (k === i ? { ...q, to: +e.target.value } : q)))} data-testid={"vi-to-" + i} /></label>
                </div>
              ))}
              <label className="row small">{t(lang, "vi.platform")}
                <select value={pf} onChange={(e) => void change(edit.parts, e.target.value)} data-testid="vi-platform">
                  {PLATFORMS.map((p) => <option key={p} value={p}>{t(lang, ("vi.pf." + p) as "vi.pf.reels")}</option>)}
                </select></label>
            </div>
          )}
        </div>
      )}
      {msg && <p className="small ok" role="status" data-testid="vi-saved">{msg}{saved && <> <button className="link" onClick={() => void fileOpen(saved, true).catch((e) => setErr(String(e)))} data-testid="vi-show-folder">{t(lang, "vi.showFolder")}</button></>}</p>}
      {err && <p className="small warn" role="alert" data-testid="vi-err">{err}</p>}
      <p className="small mute" data-testid="vi-engine">{t(lang, "vi.engine")}</p>
    </div>
  );
}
