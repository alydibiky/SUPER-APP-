// Design studio (Ali's OK: KV2, KS1 + KS2, KC2 + KC3, KR2 + "very high quality, materials, shapes, colours; say it or
// choose; for everything"; page mockups/studio_learn_auto_combined.html DS-U1–U7). Kitchen first.
// The screen shows and edits; the exact numbers come from src/studio/*.ts (tested); the AI only proposes a layout.
import { useEffect, useMemo, useState } from "react";
import { t, type Lang } from "./i18n";
import { designMessages, parseDesign } from "./studio/ai";
import { studioAsk, studioExport, studioList, studioMaterials, studioSave, studioLoad } from "./studio/bridge";
import { MaterialsPanel } from "./studio/MaterialsPanel";
import { RenderPanel } from "./studio/RenderPanel";
import { designProblems, example, freeOnWall, fromAi, line, type Design } from "./studio/layout";
import { nest, usedPercent } from "./studio/nest";
import { addHardware, areaByMaterial, edgeTape, hardware, isMaterial, material, newUnit, NO_HARDWARE, parts, setOwnMaterials, unitProblems, type Material, type Part, type Unit, type UnitKind } from "./studio/units";
import { View3D } from "./studio/View3D";
import { HomeScreen } from "./home/HomeScreen";

const KINDS: UnitKind[] = ["base", "sink", "drawers", "wall", "tall"];
const mm = (n: number) => n.toLocaleString("en-US");
const m2 = (sqmm: number) => (sqmm / 1e6).toFixed(2);
const m1 = (mmv: number) => (mmv / 1000).toFixed(1);

/** The plan from above (KV2): wall A along the top, wall B down the left; click a unit to pick it. */
function Plan({ d, selected, onPick, lang }: { d: Design; selected: string | null; onPick: (id: string) => void; lang: Lang }) {
  const S = 0.09, P = 22;
  const W = d.room.a * S + P * 2, H = Math.max(d.room.b, 2400) * S + P * 2;
  const rect = (id: string, x: number, y: number, w: number, h: number, kind: UnitKind, label: string) => (
    <g key={id} onClick={() => onPick(id)} className={"st-unit k-" + kind + (selected === id ? " on" : "")} data-testid={"st-plan-" + id}>
      <rect x={x} y={y} width={w} height={h} rx={2} /><text x={x + w / 2} y={y + h / 2 + 4} textAnchor="middle">{label}</text>
    </g>
  );
  return (
    <svg className="st-plan" viewBox={`0 0 ${W} ${H}`} role="img" aria-label={t(lang, "st.planLabel", { a: mm(d.room.a), b: mm(d.room.b) })} data-testid="st-plan">
      <path className="st-wall" d={`M${P} ${P} H ${P + d.room.a * S}` + (d.room.shape === "L" ? ` M${P} ${P} V ${P + d.room.b * S}` : "")} />
      <text className="st-dim" x={P + (d.room.a * S) / 2} y={P - 8} textAnchor="middle">{mm(d.room.a)} mm</text>
      {d.room.shape === "L" && <text className="st-dim" x={P - 8} y={P + (d.room.b * S) / 2} textAnchor="middle" transform={`rotate(-90 ${P - 8} ${P + (d.room.b * S) / 2})`}>{mm(d.room.b)} mm</text>}
      {d.placed.filter((p) => p.unit.kind !== "wall").map((p) => p.wall === "A"
        ? rect(p.unit.id, P + p.at * S, P, p.unit.w * S, p.unit.d * S, p.unit.kind, String(p.unit.w))
        : rect(p.unit.id, P, P + p.at * S, p.unit.d * S, p.unit.w * S, p.unit.kind, String(p.unit.w)))}
      {d.island && rect(d.island.id, P + (d.room.a * S) / 2 - (d.island.w * S) / 2, P + (Math.max(d.room.b, 2400) * S) / 2, d.island.w * S, d.island.d * S, d.island.kind, t(lang, "st.island"))}
    </svg>
  );
}

/** One sheet drawn with its parts (KC2). */
function SheetDrawing({ s, k, parts: ps }: { s: ReturnType<typeof nest>["sheets"][number]; k: number; parts: Part[] }) {
  const sc = 0.14;
  return (
    <figure className="st-sheet" data-testid="st-sheet">
      <svg viewBox={`0 0 ${s.L * sc} ${s.W * sc}`} role="img" aria-label={`Sheet ${k}`}>
        <rect className="st-sheet-bg" x={0} y={0} width={s.L * sc} height={s.W * sc} />
        {s.places.map((p, i) => (
          <g key={i}><rect className="st-part" x={p.x * sc} y={p.y * sc} width={p.l * sc} height={p.w * sc} />
            {p.l * sc > 46 && p.w * sc > 14 && <text x={p.x * sc + 3} y={p.y * sc + 11}>{ps[p.part].name} {p.l}×{p.w}</text>}</g>
        ))}
      </svg>
      <figcaption className="small mute">Sheet {k} · {material(s.material).name} · {s.L} × {s.W}</figcaption>
    </figure>
  );
}

export function StudioScreen({ lang }: { lang: Lang }) {
  const [mode, setMode] = useState<"home" | "kitchen">("kitchen");
  const modes = (
    <div className="st-seg st-modes" role="radiogroup">{(["home", "kitchen"] as const).map((m) => <button key={m} role="radio" aria-checked={mode === m} className={mode === m ? "on" : ""} onClick={() => setMode(m)} data-testid={"st-mode-" + m}>{t(lang, `hm.mode.${m}` as const)}</button>)}</div>
  );
  if (mode === "home") return <div className="studio" data-testid="studio"><div className="row wrap st-head"><h1>{t(lang, "st.title")}</h1>{modes}</div><HomeScreen lang={lang} /></div>;
  return <KitchenStudio lang={lang} modes={modes} />;
}

function KitchenStudio({ lang, modes }: { lang: Lang; modes: React.ReactNode }) {
  const [d, setD] = useState<Design>(() => example());
  const [top, setTop] = useState("marble");
  const [sel, setSel] = useState<string | null>(null);
  const [tab, setTab] = useState<"units" | "materials" | "render" | "cut" | "sheets">("units");
  const [floor, setFloor] = useState("floorOak");
  const [real, setReal] = useState(() => { try { return localStorage.getItem("sa_studio_real") !== "0"; } catch { return true; } });
  const [libV, setLibV] = useState(0); // Ali's own materials changed (the 3D view and the cutting list read them again)
  const [say, setSay] = useState("");
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState("");
  const [drag, setDrag] = useState<string | null>(null);
  const [saved, setSaved] = useState<{ id: string; title: string | null }[]>([]);
  useEffect(() => { studioList().then(setSaved).catch(() => {}); }, []);
  // RM1: Ali's own materials, from the laptop (each checked again before it is used)
  useEffect(() => { studioMaterials().then((l) => { setOwnMaterials(l as Material[]); setLibV((x) => x + 1); }).catch(() => {}); }, []);

  const units = useMemo(() => [...d.placed.map((p) => p.unit), ...(d.island ? [d.island] : [])], [d]);
  const allParts = useMemo(() => units.flatMap((u) => (unitProblems(u).length ? [] : parts(u))), [units, libV]); // eslint-disable-line react-hooks/exhaustive-deps
  const n = useMemo(() => nest(allParts), [allParts]);
  const hw = useMemo(() => units.reduce((a, u) => addHardware(a, hardware(u)), NO_HARDWARE), [units]);
  const problems = useMemo(() => designProblems(d), [d]);
  const selUnit = units.find((u) => u.id === sel) ?? null;

  // change one unit or all of them, and lay the walls out again from the corner (KS1)
  const setUnits = (f: (u: Unit) => Unit) => {
    const A = d.placed.filter((p) => p.wall === "A").map((p) => f(p.unit));
    const B = d.placed.filter((p) => p.wall === "B").map((p) => f(p.unit));
    let nd: Design = { ...d, placed: [], island: d.island ? f(d.island) : null };
    nd = line(nd, "A", A); if (B.length) nd = line(nd, "B", B);
    setD(nd);
  };
  const relay = (A: Unit[], B: Unit[], island = d.island) => { let nd: Design = { ...d, placed: [], island }; nd = line(nd, "A", A); if (B.length) nd = line(nd, "B", B); setD(nd); };
  const wallUnits = (w: "A" | "B") => d.placed.filter((p) => p.wall === w).map((p) => p.unit);
  const add = (w: "A" | "B", kind: UnitKind) => { const u = newUnit(kind, 600); relay(w === "A" ? [...wallUnits("A"), u] : wallUnits("A"), w === "B" ? [...wallUnits("B"), u] : wallUnits("B")); setSel(u.id); };
  const remove = (id: string) => { relay(wallUnits("A").filter((u) => u.id !== id), wallUnits("B").filter((u) => u.id !== id), d.island?.id === id ? null : d.island); setSel(null); };
  const dropOn = (w: "A" | "B", before: string | null) => {
    if (!drag) return;
    const moving = units.find((u) => u.id === drag);
    if (!moving || d.island?.id === drag) return;
    const A = wallUnits("A").filter((u) => u.id !== drag), B = wallUnits("B").filter((u) => u.id !== drag);
    const list = w === "A" ? A : B;
    const i = before ? list.findIndex((u) => u.id === before) : -1;
    list.splice(i < 0 ? list.length : i, 0, moving);
    relay(A, B);
    setDrag(null);
  };

  // KS2: say it → the model's layout → checked; up to 3 tries with the exact problems
  const ask = async () => {
    if (!say.trim()) return;
    setBusy(true); setMsg("");
    let last: { answer: string; problems: string[] } | undefined;
    try {
      for (let tryN = 0; tryN < 3; tryN++) {
        const answer = await studioAsk(designMessages(say, last));
        const x = parseDesign(answer);
        if (!x) { last = { answer, problems: ["the answer was not the JSON format"] }; continue; }
        const r = fromAi(x);
        if (r.design) {
          const front = x.front && material(x.front).id === x.front ? x.front : null, carcass = x.carcass && material(x.carcass).id === x.carcass ? x.carcass : null;
          let nd = r.design;
          if (front || carcass) { const f = (u: Unit) => ({ ...u, front: front ?? u.front, carcass: carcass ?? u.carcass }); nd = { ...nd, placed: nd.placed.map((p) => ({ ...p, unit: f(p.unit) })), island: nd.island ? f(nd.island) : null }; }
          setD(nd); setSel(null);
          setMsg(t(lang, "st.aiDone", { n: tryN + 1 }));
          return;
        }
        last = { answer, problems: r.problems };
      }
      setMsg(t(lang, "st.aiFailed", { why: last?.problems.slice(0, 3).join("; ") ?? "" }));
    } catch (e) { setMsg(t(lang, "st.aiFailed", { why: String(e) })); }
    finally { setBusy(false); }
  };

  const csv = () => {
    const rows = [["Unit", "Part", "Material", "Length mm", "Width mm", "Edge tape"]];
    for (const p of allParts) rows.push([p.unit, p.name, material(p.material).name, String(p.l), String(p.w), p.band.map((b, i) => (b ? ["L1", "L2", "W1", "W2"][i] : "")).filter(Boolean).join(" ")]);
    return rows.map((r) => r.map((c) => (/[",\n]/.test(c) ? `"${c.replace(/"/g, '""')}"` : c)).join(",")).join("\n") + "\n";
  };
  const save = async () => { const id = "design-" + (d.title || "kitchen").toLowerCase().replace(/[^a-z0-9]+/g, "-").slice(0, 40); await studioSave(id, { ...d, top, floor }); setSaved(await studioList()); setMsg(t(lang, "st.saved")); };
  const open = async (id: string) => { const x = (await studioLoad(id)) as Design & { top?: string; floor?: string }; setD(x); if (x.top && isMaterial(x.top)) setTop(x.top); if (x.floor) setFloor(x.floor); setSel(null); };

  const area = areaByMaterial(allParts), tape = edgeTape(allParts);
  const unitRow = (u: Unit, w: "A" | "B") => (
    <li key={u.id} draggable onDragStart={() => setDrag(u.id)} onDragOver={(e) => e.preventDefault()} onDrop={() => dropOn(w, u.id)}
      className={"st-row" + (sel === u.id ? " on" : "")} onClick={() => setSel(u.id)} data-testid={"st-row-" + u.id}>
      <span className="st-grip" aria-hidden="true">⋮⋮</span>{t(lang, `st.k.${u.kind}` as const)} · {mm(u.w)}
    </li>
  );

  return (
    <div className="studio" data-testid="studio">
      <div className="row wrap st-head"><h1>{t(lang, "st.title")}</h1>{modes}<span className="mute small">{d.title || t(lang, "st.untitled")}</span></div>
      <div className="st-say">
        <input value={say} onChange={(e) => setSay(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter") void ask(); }} placeholder={t(lang, "st.sayHint")} aria-label={t(lang, "st.sayHint")} dir="auto" data-testid="st-say" />
        <button className="gold" disabled={busy || !say.trim()} onClick={() => void ask()} data-testid="st-ask">{t(lang, busy ? "st.asking" : "st.ask")}</button>
      </div>
      {msg && <p className="small cn-note" role="status" data-testid="st-msg">{msg}</p>}
      {problems.length > 0 && <p className="small warn" role="alert" data-testid="st-problems">⚠ {problems.slice(0, 4).join(" · ")}</p>}
      <div className="st-views">
        <div className="st-pane"><Plan d={d} selected={sel} onPick={setSel} lang={lang} />
          <p className="small mute" data-testid="st-fit">{t(lang, "st.free", { a: mm(freeOnWall(d, "A")), b: d.room.shape === "L" ? mm(freeOnWall(d, "B")) : "—" })}</p></div>
        <div className="st-pane">
          <div className="row st-3dhead"><span className="grow" /><label className="small"><input type="checkbox" checked={real} onChange={(e) => { setReal(e.target.checked); try { localStorage.setItem("sa_studio_real", e.target.checked ? "1" : "0"); } catch { /* private */ } }} data-testid="st-real" /> {t(lang, "st.realLook")}</label></div>
          <View3D key={libV} design={d} top={top} selected={sel} onPick={setSel} label={t(lang, "st.3dLabel")} real={real} /></div>
      </div>
      <div className="st-tabs" role="tablist">
        {(["units", "materials", "render", "cut", "sheets"] as const).map((k) => <button key={k} role="tab" aria-selected={tab === k} onClick={() => setTab(k)} data-testid={"st-tab-" + k}>{t(lang, `st.tab.${k}` as const)}</button>)}
        <span className="grow" />
        <button className="ghost" onClick={() => void save()} data-testid="st-save">{t(lang, "st.save")}</button>
        <button className="ghost" onClick={() => setTab("render")} data-testid="st-render">✦ {t(lang, "st.render")}</button>
      </div>
      {tab === "units" && (
        <div className="st-units">
          <div className="st-room"><label className="small">{t(lang, "st.roomA")} <input type="number" value={d.room.a} min={600} max={12000} onChange={(e) => setD({ ...d, room: { ...d.room, a: Math.round(+e.target.value || 0) } })} data-testid="st-room-a" /></label>
          <label className="small">{t(lang, "st.roomB")} <input type="number" value={d.room.b} min={0} max={12000} onChange={(e) => setD({ ...d, room: { ...d.room, b: Math.round(+e.target.value || 0), shape: +e.target.value > 0 ? "L" : "line" } })} data-testid="st-room-b" /></label></div>
          {(d.room.shape === "L" ? ["A", "B"] as const : ["A"] as const).map((w) => (
            <div key={w} className="st-wallcol" onDragOver={(e) => e.preventDefault()} onDrop={() => dropOn(w, null)}>
              <b className="small">{t(lang, w === "A" ? "st.wallA" : "st.wallB")}</b>
              <ul className="st-list">{wallUnits(w).map((u) => unitRow(u, w))}</ul>
              <div className="row wrap">{KINDS.map((k) => <button key={k} className="ghost mini" onClick={() => add(w, k)} data-testid={`st-add-${w}-${k}`}>＋ {t(lang, `st.k.${k}` as const)}</button>)}</div>
            </div>
          ))}
          {selUnit && (
            <div className="st-edit card" data-testid="st-edit">
              <b>{t(lang, `st.k.${selUnit.kind}` as const)} · {selUnit.id}</b>
              {(["w", "h", "d"] as const).map((k) => (
                <label key={k} className="small">{t(lang, `st.f.${k}` as const)} <input type="number" value={selUnit[k]} onChange={(e) => setUnits((u) => (u.id === selUnit.id ? { ...u, [k]: Math.round(+e.target.value || 0) } : u))} data-testid={"st-edit-" + k} /></label>
              ))}
              {selUnit.kind !== "drawers" && selUnit.kind !== "sink" && <label className="small">{t(lang, "st.f.shelves")} <input type="number" min={0} max={8} value={selUnit.shelves} onChange={(e) => setUnits((u) => (u.id === selUnit.id ? { ...u, shelves: Math.round(+e.target.value || 0) } : u))} /></label>}
              {selUnit.kind === "drawers" && <label className="small">{t(lang, "st.f.drawers")} <input type="number" min={1} max={6} value={selUnit.drawers} onChange={(e) => setUnits((u) => (u.id === selUnit.id ? { ...u, drawers: Math.round(+e.target.value || 0) } : u))} /></label>}
              {unitProblems(selUnit).length > 0 && <span className="small warn">⚠ {unitProblems(selUnit).join(", ")}</span>}
              <button className="ghost" onClick={() => remove(selUnit.id)} data-testid="st-remove">{t(lang, "st.remove")}</button>
            </div>
          )}
          {saved.length > 0 && <div className="small mute">{t(lang, "st.savedList")} {saved.map((s) => <button key={s.id} className="link" onClick={() => void open(s.id)}>{s.title || s.id}</button>)}</div>}
        </div>
      )}
      {tab === "materials" && <MaterialsPanel lang={lang} units={units} sel={sel} top={top} floor={floor} setTop={setTop} setFloor={setFloor} setUnits={setUnits} onMsg={setMsg} onLibrary={() => setLibV((x) => x + 1)} />}
      {tab === "render" && <RenderPanel lang={lang} design={d} top={top} floor={floor} setUnits={setUnits} onMsg={setMsg} />}
      {tab === "cut" && (
        <div className="st-cut" data-testid="st-cut">
          <div className="tw"><table className="st-tbl">
            <thead><tr><th>{t(lang, "st.c.material")}</th><th className="n">{t(lang, "st.c.parts")}</th><th className="n">m²</th><th className="n">{t(lang, "st.c.sheets")}</th><th className="n">{t(lang, "st.c.tape")}</th></tr></thead>
            <tbody>{Object.keys(area).sort().map((mid) => (
              <tr key={mid}><td>{material(mid).name}</td><td className="n">{allParts.filter((p) => p.material === mid).length}</td><td className="n">{m2(area[mid])}</td><td className="n">{n.sheets.filter((s) => s.material === mid).length}</td><td className="n">{tape[mid] ? m1(tape[mid]) + " m" : "—"}</td></tr>
            ))}</tbody>
            <tfoot><tr><td><b>{t(lang, "st.c.total")}</b></td><td className="n"><b>{allParts.length}</b></td><td className="n"><b>{m2(Object.values(area).reduce((a, b) => a + b, 0))}</b></td><td className="n"><b>{n.sheets.length}</b></td><td className="n"><b>{m1(Object.values(tape).reduce((a, b) => a + b, 0))} m</b></td></tr></tfoot>
          </table></div>
          {n.tooBig.length > 0 && <p className="small warn" role="alert">⚠ {t(lang, "st.tooBig", { n: n.tooBig.length })}</p>}
          <p className="small"><b>{t(lang, "st.hw")}</b> {t(lang, "st.hwLine", { h: hw.hinges, r: hw.runners, l: hw.legs, k: hw.handles, p: hw.shelfPins })}</p>
          <p className="small mute">{t(lang, "st.used", { p: usedPercent(n) })}</p>
          <button className="gold" onClick={() => void studioExport(`${d.title || "Kitchen"} cutting list.csv`, csv()).then((f) => setMsg(t(lang, "st.exported", { f })))} data-testid="st-export">{t(lang, "st.export")}</button>
        </div>
      )}
      {tab === "sheets" && <div className="st-sheets">{n.sheets.map((s, i) => <SheetDrawing key={i} s={s} k={i + 1} parts={allParts} />)}</div>}
    </div>
  );
}
