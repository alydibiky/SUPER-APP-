// Whole home, step 1 (Ali's OK, mockups/home_combined.html): draw like AutoCAD (walls snap to 10 mm, corners and
// 0/90°, "4500 Enter" for an exact length), rooms with their areas, doors and windows on walls, click anything to
// change it in the panel, Undo, Delete asks. Every number comes from plan.ts (tested).
import { useMemo, useRef, useState } from "react";
import { t, type Lang } from "../i18n";
import { studioSave } from "../studio/bridge";
import { areaMm2, exampleHome, wallsOf, homeProblems, len, m2, snap, totalArea, typed, type Home, type Opening, type Pt, type Room, type Wall } from "./plan";

type Tool = "select" | "wall" | "room" | "door" | "window";
type Sel = { kind: "room" | "wall" | "opening"; id: string } | null;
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
  const [h, setH] = useState<Home>(() => exampleHome());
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
    if (sel && ![...p.rooms, ...p.walls, ...p.openings].some((x) => x.id === sel.id)) setSel(null);
  };
  const problems = useMemo(() => homeProblems(h), [h]);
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
      : { ...h, walls: h.walls.filter((w) => w.id !== sel.id), openings: h.openings.filter((o) => o.wall !== sel.id) };
    change(nh); setSel(null); setAskDel(false);
  };
  const selRoom = sel?.kind === "room" ? h.rooms.find((r) => r.id === sel.id) : undefined;
  const selWall = sel?.kind === "wall" ? h.walls.find((w) => w.id === sel.id) : undefined;
  const selOpen = sel?.kind === "opening" ? h.openings.find((o) => o.id === sel.id) : undefined;
  const num = (v: number, set: (n: number) => void, id: string) => <input type="number" value={v} onChange={(e) => set(Math.round(+e.target.value || 0))} onBlur={() => { lastKey.current = ""; }} data-testid={id} />;
  const preview = tool !== "select" && pts.length && hover ? snap(hover, pts[pts.length - 1], corners) : null;

  return (
    <div className="home" data-testid="home">
      <div className="row wrap hm-bar">
        <div className="st-seg" role="radiogroup" aria-label={t(lang, "hm.tools")}>
          {(["select", "wall", "room", "door", "window"] as const).map((x) => <button key={x} role="radio" aria-checked={tool === x} className={tool === x ? "on" : ""} onClick={() => { setTool(x); setPts([]); }} data-testid={"hm-tool-" + x}>{t(lang, `hm.t.${x}` as const)}</button>)}
        </div>
        {(tool === "wall" || tool === "room") && pts.length > 0 && (
          <label className="small mono">{t(lang, "hm.length")} <input value={lenText} onChange={(e) => setLenText(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter") typedLen(); if (e.key === "Escape") setPts([]); }} inputMode="numeric" placeholder="4500" data-testid="hm-len" /> ↵</label>
        )}
        <span className="grow" />
        <button className="ghost" disabled={!past.length} onClick={undo} data-testid="hm-undo">↶ {t(lang, "hm.undo")}</button>
        <button className="ghost" onClick={async () => { await studioSave("home-" + (h.title || "home").toLowerCase().replace(/[^a-z0-9]+/g, "-").slice(0, 40), h); setMsg(t(lang, "st.saved")); }} data-testid="hm-save">{t(lang, "st.save")}</button>
      </div>
      {msg && <p className="small cn-note" role="status" data-testid="hm-msg">{msg}</p>}
      {problems.length > 0 && <p className="small warn" role="alert" data-testid="hm-problems">⚠ {problems.slice(0, 4).join(" · ")}</p>}
      <div className="hm-main">
        <div className="st-pane">
          <svg ref={svg} className={"hm-plan tool-" + tool} viewBox={`${box.x} ${box.y} ${box.w} ${box.h}`} onClick={click} onMouseMove={(e) => setHover(at(e))} onDoubleClick={() => setPts([])} role="img" aria-label={t(lang, "hm.planLabel", { a: m2(totalArea(h)), n: h.rooms.length })} data-testid="hm-plan">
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
            {pts.length > 0 && <polyline className="hm-draw" points={[...pts, ...(preview ? [preview] : [])].map((p) => p.join(",")).join(" ")} strokeWidth={3 * k} />}
            {preview && <text className="hm-ar" x={preview[0] + 12 * k} y={preview[1] - 12 * k} fontSize={12 * k}>{Math.round(Math.hypot(preview[0] - pts[pts.length - 1][0], preview[1] - pts[pts.length - 1][1])).toLocaleString("en-US")}</text>}
          </svg>
          <p className="small mute">{t(lang, `hm.help.${tool}` as const)}</p>
        </div>
        <aside className="hm-side">
          {sel && (
            <div className="card hm-props" data-testid="hm-props">
              {selRoom && <>
                <label className="small">{t(lang, "hm.name")}<input value={selRoom.name} dir="auto" onChange={(e) => change({ ...h, rooms: h.rooms.map((r) => (r.id === selRoom.id ? { ...r, name: e.target.value } : r)) }, selRoom.id + ".name")} data-testid="hm-name" /></label>
                <p className="small"><b>{t(lang, "hm.area")}</b> {m2(areaMm2(selRoom.poly))} m²</p>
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
        </aside>
      </div>
    </div>
  );
}
