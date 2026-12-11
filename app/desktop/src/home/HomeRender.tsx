// Whole home step 4 (HR1): "Render this room" / "Render this view" → the same Quick / Best path tracer as the kitchen,
// with progress, Stop (keeps what is traced) and Save picture (Documents/Super App, never overwrites).
import { useEffect, useRef, useState } from "react";
import { t, type Lang } from "../i18n";
import { studioExportImage } from "../studio/bridge";
import { QUALITY, type Quality } from "../studio/render";
import { renderHome } from "./renderScene";
import type { Home, Pt } from "./plan";

export function HomeRender({ lang, h, shot, name, onClose, onMsg }: { lang: Lang; h: Home; shot: { at: Pt; look: Pt }; name: string; onClose: () => void; onMsg: (m: string) => void }) {
  const [quality, setQuality] = useState<Quality>("quick");
  const [busy, setBusy] = useState(false);
  const [prog, setProg] = useState(0);
  const [pic, setPic] = useState<string | null>(null);
  const [note, setNote] = useState("");
  const stop = useRef(false);
  const progRef = useRef(0); progRef.current = prog;
  const canvas = useRef<HTMLCanvasElement | null>(null);
  const go = async () => {
    setPic(null); setNote(""); setProg(0); setBusy(true); stop.current = false;
    await new Promise((ok) => requestAnimationFrame(() => ok(null)));
    const c = canvas.current;
    if (!c) { setBusy(false); return; }
    try {
      setPic(await renderHome(c, h, { ...shot, quality }, setProg, () => stop.current));
      const s = Math.round(QUALITY[quality].samples * (stop.current ? Math.max(0.01, progRef.current) : 1));
      setNote(t(lang, stop.current ? "st.r.stopped" : "st.r.done", { s }));
    } catch { setNote(t(lang, "st.r.noGl")); } finally { setBusy(false); }
  };
  useEffect(() => { void go(); }, [shot.at[0], shot.at[1]]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => () => { stop.current = true; }, []);
  return (
    <div className="card hm-render" data-testid="hm-render">
      <div className="row wrap">
        <b className="grow">📷 {name}</b>
        <div className="st-seg" role="radiogroup">
          {(["quick", "best"] as const).map((q) => <button key={q} role="radio" aria-checked={quality === q} className={quality === q ? "on" : ""} disabled={busy} onClick={() => setQuality(q)} data-testid={"hm-r-" + q}>{t(lang, `st.r.${q}` as const)}</button>)}
        </div>
        {busy ? <button className="ghost" onClick={() => { stop.current = true; }} data-testid="hm-r-stop">{t(lang, "st.r.stop")}</button>
          : <button className="gold" onClick={() => void go()} data-testid="hm-r-go">{t(lang, "st.r.go")}</button>}
        <button className="ghost" disabled={!pic} onClick={async () => { if (pic) onMsg(t(lang, "st.exported", { f: await studioExportImage(`${h.title || "Home"} ${name}.png`, pic) })); }} data-testid="hm-r-save">{t(lang, "st.r.save")}</button>
        <button className="ghost" onClick={() => { stop.current = true; onClose(); }} data-testid="hm-r-close">✕</button>
      </div>
      <canvas ref={canvas} width={960} height={600} className="hm-rcanvas" data-testid="hm-r-canvas" />
      <p className="small mute" data-testid="hm-r-note">{busy ? t(lang, "st.r.progress", { q: t(lang, `st.r.${quality}` as const), p: Math.round(prog * 100) }) : note}</p>
    </div>
  );
}
