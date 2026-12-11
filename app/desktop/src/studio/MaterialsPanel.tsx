// Design studio Materials tab (Ali's OK 2026-12-11, mockups/real_materials_combined.html): RM1 real-look tiles +
// "Add material" (his note: "the ability to increase this database"), RM2 sample board, RM3 say it then choose.
// The library and every check live in units.ts (tested); this screen only shows and edits.
import { useMemo, useState } from "react";
import { t, type Lang } from "../i18n";
import { materialMessages, parseMaterials, type MaterialPick } from "./ai";
import { studioAsk, studioMaterialsSave } from "./bridge";
import { FLOORS, shrinkPhoto, swatchUrl } from "./textures";
import { allMaterials, material, materialProblems, ownFrom, setOwnMaterials, type Material, type Unit } from "./units";

type Use = "front" | "board" | "top";
interface Form { name: string; use: Use; kind: "wood" | "marble" | "flat"; t: number; L: number; W: number; gloss: boolean; color: string; photo?: string }
const EMPTY: Form = { name: "", use: "front", kind: "wood", t: 18, L: 2440, W: 1220, gloss: false, color: "#c8b08a" };

export interface MaterialsProps {
  lang: Lang; units: Unit[]; sel: string | null; top: string; floor: string;
  setTop: (id: string) => void; setFloor: (id: string) => void;
  setUnits: (f: (u: Unit) => Unit) => void; onMsg: (m: string) => void; onLibrary: () => void;
}

export function MaterialsPanel(p: MaterialsProps) {
  const { lang } = p;
  const [v, setV] = useState(0); // the library changed: draw the tiles again
  const lib = useMemo(() => allMaterials(), [v]); // eslint-disable-line react-hooks/exhaustive-deps
  const [say, setSay] = useState("");
  const [busy, setBusy] = useState(false);
  const [pick, setPick] = useState<MaterialPick | null>(null);
  const [form, setForm] = useState<Form | null>(null);
  const [editing, setEditing] = useState<string | null>(null);
  const [problems, setProblems] = useState<string[]>([]);
  const [del, setDel] = useState<string | null>(null);
  const [focus, setFocusRaw] = useState<"front" | "top" | "floor" | null>(null);
  const setFocus = (x: "front" | "top" | "floor") => { setFocusRaw(x); requestAnimationFrame(() => document.getElementById("st-g-" + x)?.scrollIntoView?.({ block: "nearest", behavior: "smooth" })); };
  const selUnit = p.units.find((u) => u.id === p.sel) ?? null;
  const curFront = selUnit?.front ?? p.units[0]?.front ?? "";
  const curBoard = selUnit?.carcass ?? p.units[0]?.carcass ?? "";
  const own = lib.filter((m) => m.own);

  const apply = (use: Use, id: string) => {
    if (use === "top") return p.setTop(id);
    p.setUnits((u) => (!p.sel || u.id === p.sel ? (use === "front" ? { ...u, front: id } : { ...u, carcass: id }) : u));
  };
  const usedBy = (id: string) => p.units.filter((u) => u.front === id || u.carcass === id).length + (p.top === id ? 1 : 0);

  const saveLibrary = async (list: Material[]) => {
    const clean = list.map(({ own: _own, ...m }) => m); // eslint-disable-line @typescript-eslint/no-unused-vars
    await studioMaterialsSave(clean);
    setOwnMaterials(list);
    setV((x) => x + 1);
    p.onLibrary();
  };
  const submit = async () => {
    if (!form) return;
    const base = ownFrom(form, own.filter((m) => m.id !== editing).map((m) => m.id));
    const m: Material = editing ? { ...base, id: editing } : base;
    const pr = materialProblems(m);
    setProblems(pr);
    if (pr.length) return;
    await saveLibrary(editing ? own.map((x) => (x.id === editing ? m : x)) : [...own, m]);
    p.onMsg(t(lang, "st.m.added", { n: m.name }));
    setForm(null); setEditing(null);
  };
  const remove = async (id: string) => { await saveLibrary(own.filter((m) => m.id !== id)); setDel(null); };

  const askPick = async () => {
    if (!say.trim()) return;
    setBusy(true); setPick(null);
    try {
      const got = parseMaterials(await studioAsk(materialMessages(say)));
      if (got) setPick(got); else p.onMsg(t(lang, "st.m.none"));
    } catch (e) { p.onMsg(String(e)); } finally { setBusy(false); }
  };
  const usePick = () => {
    if (!pick) return;
    p.setUnits((u) => ({ ...u, front: pick.front ?? u.front, carcass: pick.carcass ?? u.carcass, handle: pick.handles === null ? u.handle : pick.handles ? "bar160" : "" }));
    if (pick.top) p.setTop(pick.top);
    setPick(null); setSay("");
  };

  const tile = (m: { id: string; name: string; t?: number; own?: true }, on: boolean, click: () => void) => (
    <div key={m.id} className={"st-tile" + (on ? " on" : "")}>
      <button type="button" role="radio" aria-checked={on} onClick={click} title={m.name} data-testid={"st-mat-" + m.id}>
        <img src={swatchUrl(m.id)} alt="" />
        <span>{m.name}{m.own ? ` · ${t(lang, "st.m.yours")}` : ""}</span>
      </button>
      {m.own && (
        <span className="st-tile-tools">
          <button type="button" className="link small" onClick={() => { const x = material(m.id); setEditing(m.id); setProblems([]); setForm({ name: x.name, use: x.use as Use, kind: x.kind ?? "flat", t: x.t, L: x.L ?? 2440, W: x.W ?? 1220, gloss: !!x.gloss, color: x.color, photo: x.photo }); }}>{t(lang, "st.m.edit")}</button>
          <button type="button" className="link small" onClick={() => setDel(m.id)} data-testid={"st-del-" + m.id}>{t(lang, "st.m.del")}</button>
        </span>
      )}
    </div>
  );
  const group = (use: Use, cur: string, label: string) => (
    <section id={"st-g-" + use} className={"st-group" + (focus === use ? " focus" : "")}>
      <b className="small">{label}</b>
      <div className="st-tiles" role="radiogroup" aria-label={label}>
        {lib.filter((m) => m.use === use).map((m) => tile(m, cur === m.id, () => apply(use, m.id)))}
        <button type="button" className="st-addtile" onClick={() => { setEditing(null); setProblems([]); setForm({ ...EMPTY, use }); }} data-testid={"st-add-mat-" + use}>＋ {t(lang, "st.m.add")}</button>
      </div>
    </section>
  );

  return (
    <div className="st-mats" data-testid="st-mats">
      <div className="st-say">
        <input value={say} onChange={(e) => setSay(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter") void askPick(); }} placeholder={t(lang, "st.m.sayHint")} aria-label={t(lang, "st.m.sayHint")} dir="auto" data-testid="st-msay" />
        <button className="gold" disabled={busy || !say.trim()} onClick={() => void askPick()} data-testid="st-mask">{t(lang, busy ? "st.asking" : "st.m.ask")}</button>
      </div>
      {pick && (
        <div className="card st-pick" data-testid="st-pick">
          <b>{t(lang, "st.m.picked")}</b>
          <div className="st-tiles">
            {([["front", pick.front], ["board", pick.carcass], ["top", pick.top]] as const).filter((x) => x[1]).map(([, id]) => tile(material(id!), true, () => {}))}
          </div>
          {pick.handles !== null && <span className="small">{t(lang, "st.m.handles")}: {pick.handles ? "✓" : "—"}</span>}
          <div className="row wrap"><button className="gold" onClick={usePick} data-testid="st-use">{t(lang, "st.m.use")}</button><button className="ghost" onClick={() => setPick(null)}>{t(lang, "st.m.cancel")}</button></div>
        </div>
      )}
      <p className="small mute">{t(lang, p.sel ? "st.matOne" : "st.matAll")}</p>
      <div className="st-boardwrap">
        <div className="st-board" role="group" aria-label={t(lang, "st.m.board3")} data-testid="st-board">
          <button type="button" className="d" onClick={() => setFocus("front")} aria-label={material(curFront).name}><img src={swatchUrl(curFront, 240)} alt="" /></button>
          <button type="button" className="t" onClick={() => setFocus("top")} aria-label={material(p.top).name}><img src={swatchUrl(p.top, 160)} alt="" /></button>
          <button type="button" className="f" onClick={() => setFocus("floor")} aria-label={FLOORS.find((f) => f.id === p.floor)?.name}><img src={swatchUrl(p.floor, 160)} alt="" /></button>
        </div>
        <p className="small mute">{t(lang, "st.m.board3")}<br /><b>{material(curFront).name} · {material(p.top).name} · {FLOORS.find((f) => f.id === p.floor)?.name}</b></p>
      </div>
      {group("front", curFront, t(lang, "st.m.front"))}
      {group("board", curBoard, t(lang, "st.m.board"))}
      {group("top", p.top, t(lang, "st.m.top"))}
      <section id="st-g-floor" className={"st-group" + (focus === "floor" ? " focus" : "")}>
        <b className="small">{t(lang, "st.m.floor")}</b>
        <div className="st-tiles" role="radiogroup">{FLOORS.map((f) => tile(f, p.floor === f.id, () => p.setFloor(f.id)))}</div>
      </section>
      <label className="small"><input type="checkbox" checked={p.units.every((u) => !!u.handle)} onChange={(e) => p.setUnits((u) => ({ ...u, handle: e.target.checked ? "bar160" : "" }))} data-testid="st-handles" /> {t(lang, "st.m.handles")}</label>
      {del && (
        <div className="card warn" role="alertdialog" data-testid="st-delask">
          {usedBy(del) > 0
            ? <><span>{t(lang, "st.m.inUse", { n: material(del).name, k: usedBy(del) })}</span><button className="ghost" onClick={() => setDel(null)}>{t(lang, "st.m.cancel")}</button></>
            : <><span>{t(lang, "st.m.delAsk", { n: material(del).name })}</span><div className="row wrap"><button className="danger" onClick={() => void remove(del)} data-testid="st-delyes">{t(lang, "st.m.delYes")}</button><button className="ghost" onClick={() => setDel(null)}>{t(lang, "st.m.cancel")}</button></div></>}
        </div>
      )}
      {form && (
        <div className="card st-form" data-testid="st-matform">
          <b>{t(lang, editing ? "st.m.editTitle" : "st.m.addTitle")}</b>
          <div className="st-formgrid">
            <label className="small">{t(lang, "st.m.photo")}
              <input type="file" accept="image/*" onChange={async (e) => { const f = e.target.files?.[0]; if (!f) return; try { const photo = await shrinkPhoto(f); setForm({ ...form, photo }); } catch { p.onMsg(t(lang, "st.m.badPhoto")); } }} data-testid="st-f-photo" />
              {form.photo && <img className="st-formphoto" src={form.photo} alt="" />}
            </label>
            <label className="small">{t(lang, "st.m.name")}<input value={form.name} maxLength={60} onChange={(e) => setForm({ ...form, name: e.target.value })} dir="auto" data-testid="st-f-name" /></label>
            <label className="small">{t(lang, "st.m.kind")}<select value={form.kind} onChange={(e) => setForm({ ...form, kind: e.target.value as Form["kind"] })} data-testid="st-f-kind">{(["wood", "marble", "flat"] as const).map((k) => <option key={k} value={k}>{t(lang, `st.m.kind.${k}` as const)}</option>)}</select></label>
            <label className="small">{t(lang, "st.m.for")}<select value={form.use} onChange={(e) => setForm({ ...form, use: e.target.value as Use })} data-testid="st-f-use">{(["front", "board", "top"] as const).map((k) => <option key={k} value={k}>{t(lang, `st.m.for.${k}` as const)}</option>)}</select></label>
            <label className="small">{t(lang, "st.m.t")}<input type="number" min={3} max={50} value={form.t} onChange={(e) => setForm({ ...form, t: Math.round(+e.target.value || 0) })} data-testid="st-f-t" /></label>
            <label className="small">{t(lang, "st.m.sheet")}<span className="row"><input type="number" value={form.L} onChange={(e) => setForm({ ...form, L: Math.round(+e.target.value || 0) })} aria-label="Length" data-testid="st-f-L" /> × <input type="number" value={form.W} onChange={(e) => setForm({ ...form, W: Math.round(+e.target.value || 0) })} aria-label="Width" data-testid="st-f-W" /></span></label>
            <label className="small">{t(lang, "st.m.finish")}<select value={form.gloss ? "g" : "m"} onChange={(e) => setForm({ ...form, gloss: e.target.value === "g" })}><option value="m">{t(lang, "st.m.matt")}</option><option value="g">{t(lang, "st.m.gloss")}</option></select></label>
            <label className="small">{t(lang, "st.m.colour")}<input type="color" value={form.color} onChange={(e) => setForm({ ...form, color: e.target.value })} data-testid="st-f-color" /></label>
          </div>
          {problems.length > 0 && <p className="small warn" role="alert" data-testid="st-f-problems">{t(lang, "st.m.problems", { p: problems.join(", ") })}</p>}
          <div className="row wrap"><button className="gold" onClick={() => void submit()} data-testid="st-f-save">{t(lang, editing ? "st.m.saveEdit" : "st.m.saveMat")}</button><button className="ghost" onClick={() => { setForm(null); setEditing(null); }}>{t(lang, "st.m.cancel")}</button></div>
        </div>
      )}
    </div>
  );
}
