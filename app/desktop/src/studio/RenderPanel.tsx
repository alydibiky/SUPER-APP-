// Design studio Render tab (Ali's OK 2026-12-11): RR1 the render inside the app at the highest quality the laptop
// gives ("my laptop is perfect at that"), RR3 camera angles, RR2 compare door materials side by side, Save picture.
// The picture comes from render.ts (path tracing, three-gpu-pathtracer MIT); nothing leaves the laptop.
import { useRef, useState } from "react";
import { t, type Lang } from "../i18n";
import { studioExportImage } from "./bridge";
import type { Design } from "./layout";
import { ANGLES, QUALITY, renderPhoto, type Angle, type Quality } from "./render";
import { swatchUrl } from "./textures";
import { allMaterials, material, type Unit } from "./units";

const W = 1280, H = 800; // the picture on screen; Best renders at twice this size and saves that

export function RenderPanel({ lang, design, top, floor, setUnits, onMsg }: { lang: Lang; design: Design; top: string; floor: string; setUnits: (f: (u: Unit) => Unit) => void; onMsg: (m: string) => void }) {
  const [angle, setAngle] = useState<Angle>("corner");
  const [quality, setQuality] = useState<Quality>("best");
  const [run, setRun] = useState(0);            // a new canvas for each render (a canvas keeps its first kind of drawing)
  const [busy, setBusy] = useState(false);
  const [prog, setProg] = useState(0);
  const [pic, setPic] = useState<string | null>(null);
  const [note, setNote] = useState("");
  const [cmp, setCmp] = useState<string[]>([]);
  const [cmpPics, setCmpPics] = useState<{ id: string; url: string }[]>([]);
  const stop = useRef(false);
  const canvas = useRef<HTMLCanvasElement | null>(null);

  const go = async () => {
    setRun((x) => x + 1); setPic(null); setNote(""); setProg(0); setBusy(true); stop.current = false;
    await new Promise((ok) => requestAnimationFrame(() => ok(null)));
    const c = canvas.current;
    if (!c) { setBusy(false); return; }
    try {
      const url = await renderPhoto(c, { design, top, angle, quality, floor }, setProg, () => stop.current);
      setPic(url);
      const s = Math.round(QUALITY[quality].samples * (stop.current ? Math.max(0.01, progRef.current) : 1));
      setNote(t(lang, stop.current ? "st.r.stopped" : "st.r.done", { s }));
    } catch { setNote(t(lang, "st.r.noGl")); } finally { setBusy(false); }
  };
  const progRef = useRef(0); progRef.current = prog;
  const save = async () => {
    if (!pic) return;
    const f = await studioExportImage(`${design.title || "Kitchen"} ${t(lang, `st.r.${angle}` as const)}.png`, pic);
    onMsg(t(lang, "st.exported", { f }));
  };
  const compare = async () => {
    setCmpPics([]); setBusy(true); stop.current = false;
    try {
      for (const id of cmp) {
        if (stop.current) break;
        const c = document.createElement("canvas"); c.width = 640; c.height = 400;
        const d = { ...design, placed: design.placed.map((p) => ({ ...p, unit: { ...p.unit, front: id } })), island: design.island ? { ...design.island, front: id } : null };
        const url = await renderPhoto(c, { design: d, top, angle, quality: "quick", floor }, (f) => setProg((cmp.indexOf(id) + f) / cmp.length), () => stop.current);
        setCmpPics((x) => [...x, { id, url }]);
      }
    } catch { setNote(t(lang, "st.r.noGl")); } finally { setBusy(false); }
  };
  const fronts = allMaterials().filter((m) => m.use === "front");

  return (
    <div className="st-render" data-testid="st-renderpanel">
      <div className="row wrap">
        <span className="small"><b>{t(lang, "st.r.angle")}</b></span>
        <div className="st-seg" role="radiogroup">{ANGLES.map((a) => <button key={a} role="radio" aria-checked={angle === a} className={angle === a ? "on" : ""} onClick={() => setAngle(a)} disabled={busy} data-testid={"st-angle-" + a}>{t(lang, `st.r.${a}` as const)}</button>)}</div>
        <div className="st-seg" role="radiogroup">{(["quick", "best"] as const).map((q) => <button key={q} role="radio" aria-checked={quality === q} className={quality === q ? "on" : ""} onClick={() => setQuality(q)} disabled={busy} data-testid={"st-q-" + q}>{t(lang, `st.r.${q}` as const)}</button>)}</div>
        <span className="grow" />
        {busy ? <button className="ghost" onClick={() => { stop.current = true; }} data-testid="st-stop">{t(lang, "st.r.stop")}</button>
          : <button className="gold" onClick={() => void go()} data-testid="st-go">✦ {t(lang, "st.r.go")}</button>}
        {pic && !busy && <button className="gold" onClick={() => void save()} data-testid="st-savepic">{t(lang, "st.r.save")}</button>}
      </div>
      <p className="small mute">{t(lang, "st.r.hint")}</p>
      {(busy || prog > 0) && <div className="st-bar" role="progressbar" aria-valuenow={Math.round(prog * 100)} aria-valuemin={0} aria-valuemax={100}><i style={{ width: `${Math.round(prog * 100)}%` }} /></div>}
      {busy && <p className="small" data-testid="st-prog">{t(lang, "st.r.progress", { q: t(lang, `st.r.${quality}` as const), p: Math.round(prog * 100) })}</p>}
      {note && <p className="small cn-note" role="status" data-testid="st-rnote">{note}</p>}
      {run > 0 && <canvas key={run} ref={canvas} width={W} height={H} className="st-pic" data-testid="st-pic" aria-label={t(lang, "st.render")} />}
      <section className="st-group">
        <b className="small">{t(lang, "st.r.compare")}</b>
        <p className="small mute">{t(lang, "st.r.compareHint")}</p>
        <div className="st-tiles">
          {fronts.map((m) => (
            <label key={m.id} className={"st-tile" + (cmp.includes(m.id) ? " on" : "")}>
              <input type="checkbox" checked={cmp.includes(m.id)} disabled={!cmp.includes(m.id) && cmp.length >= 4} onChange={(e) => setCmp(e.target.checked ? [...cmp, m.id] : cmp.filter((x) => x !== m.id))} data-testid={"st-cmp-" + m.id} />
              <img src={swatchUrl(m.id)} alt="" /><span>{m.name}</span>
            </label>
          ))}
        </div>
        <button className="ghost" disabled={busy || cmp.length < 2} onClick={() => void compare()} data-testid="st-cmpgo">{t(lang, "st.r.compareGo")}</button>
        {cmpPics.length > 0 && (
          <div className="st-cmp" data-testid="st-cmp">
            {cmpPics.map((x) => (
              <figure key={x.id}><img src={x.url} alt={material(x.id).name} /><figcaption className="row"><span className="small">{material(x.id).name}</span>
                <button className="ghost mini" onClick={() => { setUnits((u) => ({ ...u, front: x.id })); onMsg(t(lang, "st.r.kept", { n: material(x.id).name })); }} data-testid={"st-keep-" + x.id}>{t(lang, "st.r.keep")}</button></figcaption></figure>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
