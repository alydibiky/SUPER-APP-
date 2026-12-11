// Whole home, step 1 (Ali's OK, mockups/home_combined.html): draw like AutoCAD (walls snap to 10 mm, corners and
// 0/90°, "4500 Enter" for an exact length), rooms with their areas, doors and windows on walls, click anything to
// change it in the panel, Undo, Delete asks. Every number comes from plan.ts (tested).
import { useMemo, useRef, useState } from "react";
import { t, type Lang } from "../i18n";
import { studioExport, studioSave } from "../studio/bridge";
import { homeDxf, homePdf } from "./drawings";
import { homeFromAi, homeMessages, outlineFromText, readHome, scaleFrom } from "./sayIt";
import { studioAsk } from "../studio/bridge";
import { nest } from "../studio/nest";
import { allMaterials, material } from "../studio/units";
import { Home3D, type View } from "./Home3D";
import { HomeRender } from "./HomeRender";
import { roomCamera } from "./geometry3d";
import { BOARD, BOUGHT, exampleFurniture, footprint, homeCut, homeFurnProblems, isBoard, LIMITS, newFurn, type Furn, type FurnKind } from "./furniture";
import { areaMm2, exampleHome, inside, wallsOf, homeProblems, len, m2, snap, totalArea, typed, type Home, type Opening, type Pt, type Room, type Wall } from "./plan";

type Tool = "select" | "wall" | "room" | "door" | "window" | "furniture" | "scale";
type Sel = { kind: "room" | "wall" | "opening" | "furn"; id: string } | null;
const P = 600; // margin around the plan, mm

/** Where on a wall a click is (mm from its start), or null if not near it. */
function along(w: Wall, q: Pt, near = 250): number | null {
  const [ax, ay] = w.a, [bx, by] = w.b, L = Math.hypot(bx - ax, by - ay);
  const u = ((q[0] - ax) * (bx - ax) + (q[1] - ay) * (by - ay)) / (L * L);
  if (u < 0 || u > 1) return null;
  const px = ax + u * (bx - ax), py = ay + u * (by - ay);
  return Math.hypot(q[0] - px, q[1] - py) <= near ? Math.round(u * L) : null;
}

export function HomeScreen({ lang }: { lang: Lang }) {
  const [h, setH] = useState<Home>(() => ({ ...exampleHome(), furniture: exampleFurniture() }));
  const [fk, setFk] = useState<FurnKind>("wardrobe");
  const [view, setView] = useState<"plan" | View>("plan");
  const [say, setSay] = useState("");
  const [busy, setBusy] = useState(false);
  const [bg, setBg] = useState<{ url: string; w: number; h: number; scale: number } | null>(null);
  const [scaleLen, setScaleLen] = useState("");
  const [shot, setShot] = useState<{ at: Pt; look: Pt; name: string } | null>(null);
  const [past, setPast] = useState<Home[]>([]);
  const [tool, setTool] = useState<Tool>("select");
  const [sel, setSel] = useState<Sel>(null);
  const [pts, setPts] = useState<Pt[]>([]);           // corners being drawn (wall chain or room)
  const [hover, setHover] = useState<Pt | null>(null);
  const [lenText, setLenText] = useState("");
  const [askDel, setAskDel] = useState(false);
  const [msg, setMsg] = useState("");
  const svg = useRef<SVGSVGElement>(null);

  // typing into one field is one Undo step (not one per key)
  const lastKey = useRef("");
  const change = (nh: Home, key = "") => { if (!key || key !== lastKey.current) setPast([...past.slice(-49), h]); lastKey.current = key; setH(nh); };
  const undo = () => {
    const p = past[past.length - 1]; if (!p) return;
    setH(p); setPast(past.slice(0, -1)); lastKey.current = "";
    if (sel && ![...p.rooms, ...p.walls, ...p.openings, ...(p.furniture ?? [])].some((x) => x.id === sel.id)) setSel(null);
  };
  const fs = h.furniture ?? [];
  const problems = useMemo(() => [...homeProblems(h), ...homeFurnProblems(h, h.furniture ?? [])], [h]);
  const cut = useMemo(() => { const c = homeCut(h.furniture ?? []); return { ...c, nest: nest(c.parts) }; }, [h]);
  const setF = (id: string, over: Partial<Furn>, key = "") => change({ ...h, furniture: fs.map((f) => (f.id === id ? { ...f, ...over } : f)) }, key);
  const corners = useMemo(() => [...h.walls.flatMap((w) => [w.a, w.b]), ...h.rooms.flatMap((r) => r.poly)], [h]);
  const xs = corners.map((c) => c[0]), ys = corners.map((c) => c[1]);
  const box = { x: Math.min(0, ...xs) - P, y: Math.min(0, ...ys) - P, w: Math.max(6000, ...xs) - Math.min(0, ...xs) + 2 * P, h: Math.max(5000, ...ys) - Math.min(0, ...ys) + 2 * P };
  const k = box.w / 1000; // text and line sizes follow the plan's size

  const at = (e: React.MouseEvent): Pt => {
    const s = svg.current!, r = s.getBoundingClientRect();
    return [box.x + ((e.clientX - r.left) / r.width) * box.w, box.y + ((e.clientY - r.top) / r.height) * box.h];
  };
  const nid = (p: string) => { let i = 1; const ids = new Set([...h.walls, ...h.openings, ...h.rooms].map((x) => x.id)); while (ids.has(p + i)) i++; return p + i; };

  const addPoint = (q: Pt) => {
    if (tool === "wall") {
      if (pts.length) change({ ...h, walls: [...h.walls, { id: nid("w"), a: pts[pts.length - 1], b: q, t: 150 }] });
      setPts([q]);
    } else if (tool === "room") {
      if (pts.length >= 3 && q[0] === pts[0][0] && q[1] === pts[0][1]) {
        const room: Room = { id: nid("r"), name: `${t(lang, "hm.room")} ${h.rooms.length + 1}`, poly: pts };
        // its walls come with it (an edge that already has a wall keeps that one)
        const has = (a: Pt, b: Pt) => h.walls.some((w) => (w.a.join() === a.join() && w.b.join() === b.join()) || (w.a.join() === b.join() && w.b.join() === a.join()));
        let n = h.walls.length;
        const ids = new Set(h.walls.map((w) => w.id));
        const fresh = wallsOf([room]).filter((w) => !has(w.a, w.b)).map((w) => { let id; do { id = `w${++n}`; } while (ids.has(id)); return { ...w, id }; });
        change({ ...h, rooms: [...h.rooms, room], walls: [...h.walls, ...fresh] }); setPts([]); setSel({ kind: "room", id: room.id });
      } else setPts([...pts, q]);
    }
  };
  const click = (e: React.MouseEvent) => {
    const raw = at(e);
    if (tool === "wall" || tool === "room") return addPoint(snap(raw, pts[pts.length - 1] ?? null, tool === "room" && pts.length >= 3 ? [pts[0], ...corners] : corners));
    if (tool === "door" || tool === "window") {
      for (const w of h.walls) {
        const u = along(w, raw); if (u === null) continue;
        const ow = tool === "door" ? 800 : 1200;
        const o: Opening = { id: nid(tool === "door" ? "d" : "win"), wall: w.id, kind: tool, at: Math.max(0, Math.min(len(w) - ow, Math.round((u - ow / 2) / 10) * 10)), w: ow, h: tool === "door" ? 2100 : 1400, sill: tool === "door" ? 0 : 900, swing: "left" };
        change({ ...h, openings: [...h.openings, o] }); setSel({ kind: "opening", id: o.id }); setTool("select"); return;
      }
      setMsg(t(lang, "hm.clickWall"));
    }
    if (tool === "scale" && bg) { const q: Pt = [Math.round(raw[0]), Math.round(raw[1])]; setPts(pts.length >= 2 ? [q] : [...pts, q]); return; }
    if (tool === "furniture") {
      // HE3: the piece's top-left corner where Ali clicks (10 mm), in the room clicked
      const q: Pt = [Math.round(raw[0] / 10) * 10, Math.round(raw[1] / 10) * 10];
      const room = h.rooms.find((r) => inside(q, r.poly));
      if (!room) { setMsg(t(lang, "hm.clickRoom")); return; }
      const f = { ...newFurn(fk, room.id, q[0], q[1], fs.map((x) => x.id)), name: t(lang, `hm.k.${fk}` as const) };
      change({ ...h, furniture: [...fs, f] }); setSel({ kind: "furn", id: f.id }); setTool("select");
    }
  };
  // HV3: say it → the model's plan → checked by code (up to 3 tries with the exact problems) → Ali adjusts it
  const sayIt = async () => {
    if (!say.trim()) return;
    setBusy(true); setMsg("");
    const want = outlineFromText(say);
    let last: { answer: string; problems: string[] } | undefined;
    try {
      for (let n = 0; n < 3; n++) {
        const answer = await studioAsk(homeMessages(say, last));
        const r = homeFromAi(readHome(answer), want);
        if (r.home) { change({ ...r.home, furniture: [] }); setSel(null); setMsg(t(lang, "hm.sayDone", { n: n + 1, a: m2(totalArea(r.home)), r: r.home.rooms.length })); return; }
        last = { answer, problems: r.problems };
      }
      setMsg(t(lang, "hm.sayFailed", { why: last?.problems.slice(0, 3).join("; ") ?? "" }));
    } catch (e) { setMsg(t(lang, "hm.sayFailed", { why: String(e) })); } finally { setBusy(false); }
  };
  // HV2: a picture of a plan under the drawing; two clicks + the real length set its scale
  const openPicture = (f: File | undefined) => {
    if (!f || !f.type.startsWith("image/")) return;
    const url = URL.createObjectURL(f);
    const img = new Image();
    img.onload = () => { setBg({ url, w: img.naturalWidth, h: img.naturalHeight, scale: 10 }); setTool("scale"); setPts([]); setMsg(t(lang, "hm.traceStep1")); };
    img.src = url;
  };
  const setScale = () => {
    if (!bg || pts.length !== 2) return;
    const px = (q: Pt): Pt => [q[0] / bg.scale, q[1] / bg.scale];
    const s = scaleFrom(px(pts[0]), px(pts[1]), Math.round(Number(scaleLen.replace(/[^\d.]/g, ""))));
    if (!s) { setMsg(t(lang, "hm.traceBad")); return; }
    setBg({ ...bg, scale: s }); setPts([]); setScaleLen(""); setTool("wall"); setMsg(t(lang, "hm.traceSet", { s: s.toFixed(2) }));
  };
  const typedLen = () => {
    const mm = Math.round(Number(lenText.replace(/[^\d.]/g, "")));
    if (!pts.length || !hover || !(mm > 0)) return;
    addPoint(typed(pts[pts.length - 1], hover, mm)); setLenText("");
  };
  const del = () => {
    if (!sel) return;
    const nh = sel.kind === "room" ? { ...h, rooms: h.rooms.filter((r) => r.id !== sel.id) }
      : sel.kind === "opening" ? { ...h, openings: h.openings.filter((o) => o.id !== sel.id) }
      : sel.kind === "furn" ? { ...h, furniture: fs.filter((f) => f.id !== sel.id) }
      : { ...h, walls: h.walls.filter((w) => w.id !== sel.id), openings: h.openings.filter((o) => o.wall !== sel.id) };
    change(nh); setSel(null); setAskDel(false);
  };
  const selRoom = sel?.kind === "room" ? h.rooms.find((r) => r.id === sel.id) : undefined;
  const selWall = sel?.kind === "wall" ? h.walls.find((w) => w.id === sel.id) : undefined;
  const selOpen = sel?.kind === "opening" ? h.openings.find((o) => o.id === sel.id) : undefined;
  const selF = sel?.kind === "furn" ? fs.find((f) => f.id === sel.id) : undefined;
  const byMat = Object.entries(cut.parts.reduce<Record<string, { parts: number; tape: number }>>((m, p) => {
    const e = (m[p.material] ??= { parts: 0, tape: 0 });
    e.parts++; e.tape += (p.band[0] ? p.l : 0) + (p.band[1] ? p.l : 0) + (p.band[2] ? p.w : 0) + (p.band[3] ? p.w : 0);
    return m;
  }, {}));
  const num = (v: number, set: (n: number) => void, id: string) => <input type="number" value={v} onChange={(e) => set(Math.round(+e.target.value || 0))} onBlur={() => { lastKey.current = ""; }} data-testid={id} />;
  const preview = tool !== "select" && pts.length && hover ? snap(hover, pts[pts.length - 1], corners) : null;

  return (
    <div className="home" data-testid="home">
      <div className="row wrap hm-say">
        <input className="grow" value={say} onChange={(e) => setSay(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter") void sayIt(); }} dir="auto" placeholder={t(lang, "hm.sayHint")} data-testid="hm-say" />
        <button className="gold" disabled={busy || !say.trim()} onClick={() => void sayIt()} data-testid="hm-say-go">{t(lang, busy ? "hm.sayBusy" : "hm.sayGo")}</button>
        <label className="ghost btnlike" data-testid="hm-trace">{t(lang, "hm.trace")}<input type="file" accept="image/*" hidden onChange={(e) => openPicture(e.target.files?.[0])} data-testid="hm-trace-file" /></label>
        {bg && <button className="ghost" onClick={() => { URL.revokeObjectURL(bg.url); setBg(null); if (tool === "scale") setTool("select"); }} data-testid="hm-trace-off">{t(lang, "hm.traceOff")}</button>}
      </div>
      {tool === "scale" && pts.length === 2 && (
        <div className="row wrap small" data-testid="hm-scale">
          <span>{t(lang, "hm.traceStep2")}</span>
          <input value={scaleLen} onChange={(e) => setScaleLen(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter") setScale(); }} inputMode="numeric" placeholder="4500" data-testid="hm-scale-len" />
          <button className="gold" onClick={setScale} data-testid="hm-scale-set">{t(lang, "hm.traceSetBtn")}</button>
        </div>
      )}
      <div className="row wrap hm-bar">
        <div className="st-seg" role="radiogroup" aria-label={t(lang, "hm.tools")}>
          {(["select", "wall", "room", "door", "window", "furniture"] as const).map((x) => <button key={x} role="radio" aria-checked={tool === x} className={tool === x ? "on" : ""} onClick={() => { setTool(x); setPts([]); }} data-testid={"hm-tool-" + x}>{t(lang, `hm.t.${x}` as const)}</button>)}
        </div>
        {tool === "furniture" && (
          <select value={fk} onChange={(e) => setFk(e.target.value as FurnKind)} aria-label={t(lang, "hm.t.furniture")} data-testid="hm-fkind">
            <optgroup label={t(lang, "hm.boardMade")}>{BOARD.map((x) => <option key={x} value={x}>{t(lang, `hm.k.${x}` as const)}</option>)}</optgroup>
            <optgroup label={t(lang, "hm.bought")}>{BOUGHT.map((x) => <option key={x} value={x}>{t(lang, `hm.k.${x}` as const)}</option>)}</optgroup>
          </select>
        )}
        {(tool === "wall" || tool === "room") && pts.length > 0 && (
          <label className="small mono">{t(lang, "hm.length")} <input value={lenText} onChange={(e) => setLenText(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter") typedLen(); if (e.key === "Escape") setPts([]); }} inputMode="numeric" placeholder="4500" data-testid="hm-len" /> ↵</label>
        )}
        <span className="grow" />
        <div className="st-seg" role="radiogroup" aria-label={t(lang, "hm.views")}>
          {(["plan", "3d", "dollhouse", "walk"] as const).map((x) => <button key={x} role="radio" aria-checked={view === x} className={view === x ? "on" : ""} onClick={() => { setView(x); setMsg(""); }} data-testid={"hm-view-" + x}>{t(lang, `hm.v.${x}` as const)}</button>)}
        </div>
        <button className="ghost" disabled={!past.length} onClick={undo} data-testid="hm-undo">↶ {t(lang, "hm.undo")}</button>
        <button className="ghost" onClick={async () => { const { pdf, scalePlan } = homePdf(h); setMsg(t(lang, "hm.savedPdf", { f: await studioExport(`${h.title || "Home"} drawings.pdf`, pdf), s: scalePlan })); }} data-testid="hm-pdf">{t(lang, "hm.pdf")}</button>
        <button className="ghost" onClick={async () => setMsg(t(lang, "hm.savedDxf", { f: await studioExport(`${h.title || "Home"} plan.dxf`, homeDxf(h)) }))} data-testid="hm-dxf">{t(lang, "hm.dxf")}</button>
        <button className="ghost" onClick={async () => { await studioSave("home-" + (h.title || "home").toLowerCase().replace(/[^a-z0-9]+/g, "-").slice(0, 40), h); setMsg(t(lang, "st.saved")); }} data-testid="hm-save">{t(lang, "st.save")}</button>
      </div>
      {msg && <p className="small cn-note" role="status" data-testid="hm-msg">{msg}</p>}
      {problems.length > 0 && <p className="small warn" role="alert" data-testid="hm-problems">⚠ {problems.slice(0, 4).join(" · ")}</p>}
      <div className="hm-main">
        <div className="st-pane">
          {shot && <HomeRender lang={lang} h={h} shot={shot} name={shot.name} onClose={() => setShot(null)} onMsg={setMsg} />}
          {view !== "plan" ? <Home3D h={h} view={view} lang={lang} onMsg={setMsg} onShot={(at, look) => setShot({ at, look, name: t(lang, "hm.thisView") })} /> : <>
          <svg ref={svg} className={"hm-plan tool-" + tool + (bg ? " tracing" : "")} viewBox={`${box.x} ${box.y} ${box.w} ${box.h}`} onClick={click} onMouseMove={(e) => setHover(at(e))} onDoubleClick={() => setPts([])} role="img" aria-label={t(lang, "hm.planLabel", { a: m2(totalArea(h)), n: h.rooms.length })} data-testid="hm-plan">
            {bg && <image href={bg.url} x={0} y={0} width={bg.w * bg.scale} height={bg.h * bg.scale} opacity={0.5} preserveAspectRatio="none" data-testid="hm-bg" />}
            {tool === "scale" && pts.map((q, i) => <circle key={i} cx={q[0]} cy={q[1]} r={8 * k} className="hm-scalept" />)}
            {h.rooms.map((r) => {
              const cx = r.poly.reduce((s, p) => s + p[0], 0) / r.poly.length, cy = r.poly.reduce((s, p) => s + p[1], 0) / r.poly.length;
              return (
                <g key={r.id} onClick={(e) => { if (tool === "select") { e.stopPropagation(); setSel({ kind: "room", id: r.id }); } }} data-testid={"hm-room-" + r.id}>
                  <polygon className={"hm-room" + (sel?.id === r.id ? " on" : "")} points={r.poly.map((p) => p.join(",")).join(" ")} />
                  <text className="hm-lbl" x={cx} y={cy} fontSize={14 * k} textAnchor="middle">{r.name}</text>
                  <text className="hm-ar" x={cx} y={cy + 18 * k} fontSize={11 * k} textAnchor="middle">{m2(areaMm2(r.poly))} m²</text>
                </g>
              );
            })}
            {h.walls.map((w) => (
              <line key={w.id} className={"hm-wall" + (sel?.id === w.id ? " on" : "")} x1={w.a[0]} y1={w.a[1]} x2={w.b[0]} y2={w.b[1]} strokeWidth={w.t}
                onClick={(e) => { if (tool === "select") { e.stopPropagation(); setSel({ kind: "wall", id: w.id }); } }} data-testid={"hm-wall-" + w.id} />
            ))}
            {h.openings.map((o) => {
              const w = h.walls.find((x) => x.id === o.wall); if (!w) return null;
              const L = len(w), ux = (w.b[0] - w.a[0]) / L, uy = (w.b[1] - w.a[1]) / L;
              const p1: Pt = [w.a[0] + ux * o.at, w.a[1] + uy * o.at], p2: Pt = [p1[0] + ux * o.w, p1[1] + uy * o.w];
              const on = sel?.id === o.id;
              const pick = (e: React.MouseEvent) => { if (tool === "select") { e.stopPropagation(); setSel({ kind: "opening", id: o.id }); } };
              return o.kind === "window"
                ? <line key={o.id} className={"hm-win" + (on ? " on" : "")} x1={p1[0]} y1={p1[1]} x2={p2[0]} y2={p2[1]} strokeWidth={w.t * 0.6} onClick={pick} data-testid={"hm-open-" + o.id} />
                : <g key={o.id} onClick={pick} data-testid={"hm-open-" + o.id}>
                    <line className="hm-gap" x1={p1[0]} y1={p1[1]} x2={p2[0]} y2={p2[1]} strokeWidth={w.t + 4} />
                    <path className={"hm-door" + (on ? " on" : "")} strokeWidth={2 * k} d={`M${p1[0]} ${p1[1]} L${p1[0] - uy * o.w} ${p1[1] + ux * o.w} A${o.w} ${o.w} 0 0 0 ${p2[0]} ${p2[1]}`} />
                  </g>;
            })}
            {fs.map((f) => {
              const [x0, y0, x1, y1] = footprint(f);
              const bad = problems.some((p) => p.startsWith(f.id + ":") || p.startsWith(f.id + " and") || p.endsWith(" and " + f.id + " overlap"));
              return (
                <g key={f.id} onClick={(e) => { if (tool === "select") { e.stopPropagation(); setSel({ kind: "furn", id: f.id }); } }} data-testid={"hm-furn-" + f.id}>
                  <rect className={"hm-furn" + (isBoard(f.kind) ? " board" : "") + (sel?.id === f.id ? " on" : "") + (bad ? " bad" : "")} x={x0} y={y0} width={x1 - x0} height={y1 - y0} strokeWidth={2 * k} />
                  <text className="hm-flbl" x={(x0 + x1) / 2} y={(y0 + y1) / 2 + 4 * k} fontSize={10 * k} textAnchor="middle">{f.name}</text>
                </g>
              );
            })}
            {pts.length > 0 && <polyline className="hm-draw" points={[...pts, ...(preview ? [preview] : [])].map((p) => p.join(",")).join(" ")} strokeWidth={3 * k} />}
            {preview && <text className="hm-ar" x={preview[0] + 12 * k} y={preview[1] - 12 * k} fontSize={12 * k}>{Math.round(Math.hypot(preview[0] - pts[pts.length - 1][0], preview[1] - pts[pts.length - 1][1])).toLocaleString("en-US")}</text>}
          </svg>
          <p className="small mute">{t(lang, `hm.help.${tool}` as const)}</p>
          </>}
        </div>
        <aside className="hm-side">
          {sel && (
            <div className="card hm-props" data-testid="hm-props">
              {selRoom && <>
                <label className="small">{t(lang, "hm.name")}<input value={selRoom.name} dir="auto" onChange={(e) => change({ ...h, rooms: h.rooms.map((r) => (r.id === selRoom.id ? { ...r, name: e.target.value } : r)) }, selRoom.id + ".name")} data-testid="hm-name" /></label>
                <p className="small"><b>{t(lang, "hm.area")}</b> {m2(areaMm2(selRoom.poly))} m²</p>
                <button className="ghost" onClick={() => { const c = roomCamera(h, selRoom.id); if (c) setShot({ ...c, name: selRoom.name }); else setMsg(t(lang, "hm.noSpot")); }} data-testid="hm-render-room">📷 {t(lang, "hm.renderRoom")}</button>
                <label className="small">{t(lang, "hm.ceiling")}{num(selRoom.ceiling ?? 2700, (n) => change({ ...h, rooms: h.rooms.map((r) => (r.id === selRoom.id ? { ...r, ceiling: n } : r)) }, selRoom.id + ".ceiling"), "hm-ceiling")}</label>
              </>}
              {selWall && <>
                <p className="small"><b>{t(lang, "hm.wall")}</b> {len(selWall).toLocaleString("en-US")} mm</p>
                <label className="small">{t(lang, "hm.thick")}{num(selWall.t, (n) => change({ ...h, walls: h.walls.map((w) => (w.id === selWall.id ? { ...w, t: n } : w)) }, selWall.id + ".t"), "hm-thick")}</label>
              </>}
              {selOpen && <>
                <p className="small"><b>{t(lang, selOpen.kind === "door" ? "hm.t.door" : "hm.t.window")}</b></p>
                {(["at", "w", "h", "sill"] as const).filter((f) => !(selOpen.kind === "door" && f === "sill")).map((f) => (
                  <label key={f} className="small">{t(lang, `hm.f.${f}` as const)}{num(selOpen[f], (n) => change({ ...h, openings: h.openings.map((o) => (o.id === selOpen.id ? { ...o, [f]: n } : o)) }, selOpen.id + "." + f), "hm-o-" + f)}</label>
                ))}
              </>}
              {selF && <>
                <label className="small">{t(lang, "hm.name")}<input value={selF.name} dir="auto" onChange={(e) => setF(selF.id, { name: e.target.value }, selF.id + ".name")} data-testid="hm-fname" /></label>
                <p className="small mute">{t(lang, `hm.k.${selF.kind}` as const)} · {t(lang, isBoard(selF.kind) ? "hm.boardMade" : "hm.bought")}</p>
                {(["w", "d", "h", "x", "y"] as const).map((f) => (
                  <label key={f} className="small">{t(lang, `hm.ff.${f}` as const)}{num(selF[f], (n) => setF(selF.id, { [f]: n }, selF.id + "." + f), "hm-f-" + f)}</label>
                ))}
                {LIMITS[selF.kind].n && <label className="small">{t(lang, selF.kind === "bookcase" ? "hm.ff.shelves" : "hm.ff.sections")}{num(selF.n, (n) => setF(selF.id, { n }, selF.id + ".n"), "hm-f-n")}</label>}
                <button className="ghost" onClick={() => setF(selF.id, { rot: ((selF.rot + 90) % 360) as Furn["rot"] })} data-testid="hm-f-turn">↻ {t(lang, "hm.turn")} ({selF.rot}°)</button>
                {isBoard(selF.kind) && <>
                  <label className="small">{t(lang, "hm.ff.carcass")}<select value={selF.carcass} onChange={(e) => setF(selF.id, { carcass: e.target.value })} data-testid="hm-f-carcass">{allMaterials().filter((m) => m.use === "board").map((m) => <option key={m.id} value={m.id}>{m.name}</option>)}</select></label>
                  <label className="small">{t(lang, "hm.ff.front")}<select value={selF.front} onChange={(e) => setF(selF.id, { front: e.target.value })} data-testid="hm-f-front">{allMaterials().filter((m) => m.use === "front" || m.use === "board").map((m) => <option key={m.id} value={m.id}>{m.name}</option>)}</select></label>
                </>}
              </>}
              <button className="ghost danger" onClick={() => setAskDel(true)} data-testid="hm-del">{t(lang, "hm.delete")}</button>
              {askDel && <div className="card warn" role="alertdialog"><span>{t(lang, "hm.delAsk")}</span><div className="row wrap"><button className="danger" onClick={del} data-testid="hm-delyes">{t(lang, "hm.delYes")}</button><button className="ghost" onClick={() => setAskDel(false)}>{t(lang, "au.cancel")}</button></div></div>}
            </div>
          )}
          <div className="card" data-testid="hm-rooms">
            <div className="tw"><table className="st-tbl">
              <thead><tr><th>{t(lang, "hm.room")}</th><th className="n">{t(lang, "hm.area")}</th></tr></thead>
              <tbody>{h.rooms.map((r) => <tr key={r.id} onClick={() => setSel({ kind: "room", id: r.id })} className={sel?.id === r.id ? "on" : ""}><td>{r.name}</td><td className="n">{m2(areaMm2(r.poly))} m²</td></tr>)}</tbody>
              <tfoot><tr><td><b>{t(lang, "st.c.total")}</b></td><td className="n" data-testid="hm-total"><b>{m2(totalArea(h))} m²</b></td></tr></tfoot>
            </table></div>
          </div>
          <div className="card" data-testid="hm-cut">
            <b>{t(lang, "hm.cutTitle")}</b>
            {cut.parts.length === 0 ? <p className="small mute">{t(lang, "hm.cutNone")}</p> : <div className="tw"><table className="st-tbl">
              <thead><tr><th>{t(lang, "st.c.material")}</th><th className="n">{t(lang, "st.c.parts")}</th><th className="n">{t(lang, "st.c.sheets")}</th><th className="n">{t(lang, "st.c.tape")}</th></tr></thead>
              <tbody>{byMat.map(([m, v]) => <tr key={m} data-testid={"hm-cut-" + m}><td>{material(m).name}</td><td className="n">{v.parts}</td><td className="n">{cut.nest.sheets.filter((s) => s.material === m).length}</td><td className="n">{(v.tape / 1000).toFixed(1)} m</td></tr>)}</tbody>
              <tfoot><tr><td><b>{t(lang, "st.c.total")}</b></td><td className="n"><b>{cut.parts.length}</b></td><td className="n" data-testid="hm-cut-sheets"><b>{cut.nest.sheets.length}</b></td><td /></tr></tfoot>
            </table></div>}
            {cut.parts.length > 0 && <p className="small" data-testid="hm-hw">{t(lang, "hm.hw", { hinges: cut.hardware.hinges, runners: cut.hardware.runners, legs: cut.hardware.legs, handles: cut.hardware.handles, pins: cut.hardware.shelfPins })}</p>}
            {cut.bought.length > 0 && <><b className="small">{t(lang, "hm.bought")}</b><ul className="small" data-testid="hm-bought">{cut.bought.map((b) => <li key={b.id}>{b.name}: {b.size} mm</li>)}</ul></>}
          </div>
        </aside>
      </div>
    </div>
  );
}
