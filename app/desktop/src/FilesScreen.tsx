// Files organizer (Ali's OK OR1–OR4 + LC8): pick a folder → the AI suggests groups (rename one, or move a file to
// another group, first) → before → after with counts and sizes that add up → Move them → a report; Undo all, or put
// back one file. Exact copies: listed with sizes (checked by fingerprint), deleted only when Ali presses Delete, to the
// Recycle Bin, with Undo. Never deletes otherwise, never writes over a file (organizer.py).
import { useEffect, useState } from "react";
import { t, type Lang } from "./i18n";
import { FilesLibrary } from "./FilesLibrary";
import { mb, orgApply, orgAsk, orgDups, orgNames, orgPlaces, orgPlan, orgRestore, orgTrash, orgUndo, orgUndoOne, type Applied, type Dups, type Plan } from "./organize";

const base = (p: string) => p.split(/[\\/]/).pop() ?? p;

export function FilesScreen({ lang }: { lang: Lang }) {
  const [places, setPlaces] = useState<string[]>([]);
  const [folder, setFolder] = useState("");
  const [files, setFiles] = useState<{ name: string; size: number }[]>([]);
  const [groups, setGroups] = useState<Record<string, string>>({});
  const [plan, setPlan] = useState<Plan | null>(null);
  const [done, setDone] = useState<Applied | null>(null);
  const [dups, setDups] = useState<Dups | null>(null);
  const [pick, setPick] = useState<Set<string>>(new Set());
  const [sure, setSure] = useState(false);
  const [binLog, setBinLog] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState("");
  const [tab, setTab] = useState<"organize" | "library">("organize");
  useEffect(() => { orgPlaces().then((p) => { setPlaces(p); if (p[0]) setFolder(p[0]); }).catch(() => {}); }, []);
  const err = (e: unknown) => setMsg(t(lang, "fz.err", { e: t(lang, `fz.why.${String(e)}` as never) === `fz.why.${String(e)}` ? String(e) : t(lang, `fz.why.${String(e)}` as never) }));
  const suggest = async () => {
    setBusy(true); setMsg(""); setPlan(null); setDone(null); setDups(null);
    try { const fs = await orgNames(folder); setFiles(fs); setGroups(await orgAsk(fs.map((f) => f.name))); } catch (e) { err(e); } finally { setBusy(false); }
  };
  const names = [...new Set(Object.values(groups))];
  const rename = (from: string, to: string) => setGroups(Object.fromEntries(Object.entries(groups).map(([f, g]) => [f, g === from ? to : g])));
  const showPlan = async () => { try { setPlan(await orgPlan(folder, Object.fromEntries(Object.entries(groups).filter(([, g]) => g.trim())))); } catch (e) { err(e); } };
  const move = async () => { if (!plan) return; try { const r = await orgApply(plan); setDone(r); setPlan(null); setMsg(t(lang, "fz.moved", { n: r.moves.filter((m) => m.state === "done").length, s: r.moves.filter((m) => m.state !== "done").length })); } catch (e) { err(e); } };
  const byGroup = (p: Plan) => Object.entries(p.moves.reduce<Record<string, { n: number; size: number }>>((m, x) => { const g = base(x.to.slice(0, x.to.length - base(x.to).length - 1)); const e = (m[g] ??= { n: 0, size: 0 }); e.n++; e.size += x.size; return m; }, {}));
  const stay = files.filter((f) => !groups[f.name]);
  const chosenBytes = dups ? dups.groups.flatMap((g) => g.copies).filter((c) => pick.has(c.path)).reduce((s, c) => s + c.size, 0) : 0;
  return (
    <div className="page files" data-testid="files">
      <h1>{t(lang, "fz.title")}</h1>
      <div className="st-seg" role="tablist">{(["organize", "library"] as const).map((x) => <button key={x} role="tab" aria-selected={tab === x} className={tab === x ? "on" : ""} onClick={() => setTab(x)} data-testid={"files-tab-" + x}>{t(lang, `fl.tab.${x}` as const)}</button>)}</div>
      {tab === "library" ? <><div className="row wrap"><select value={folder} onChange={(e) => setFolder(e.target.value)} data-testid="fl-folder">{places.map((p) => <option key={p} value={p}>{p}</option>)}</select></div><FilesLibrary lang={lang} folder={folder} /></> : <>
      <p className="mute small">{t(lang, "fz.sub")}</p>
      <div className="row wrap">
        <select value={folder} onChange={(e) => setFolder(e.target.value)} data-testid="org-folder">{places.map((p) => <option key={p} value={p}>{p}</option>)}</select>
        <input className="grow" dir="ltr" value={folder} onChange={(e) => setFolder(e.target.value)} aria-label={t(lang, "fz.folder")} data-testid="org-path" />
        <button className="gold" disabled={busy || !folder} onClick={() => void suggest()} data-testid="org-suggest">{t(lang, busy ? "fz.thinking" : "fz.suggest")}</button>
        <button className="ghost" disabled={busy || !folder} onClick={async () => { try { setDups(await orgDups(folder)); setPick(new Set()); setSure(false); setPlan(null); } catch (e) { err(e); } }} data-testid="org-dups">{t(lang, "fz.dups")}</button>
      </div>
      {msg && <p className="small cn-note" role="status" data-testid="org-msg">{msg}</p>}
      {names.length > 0 && !done && (
        <div className="card" data-testid="org-groups">
          <b>{t(lang, "fz.groups", { n: names.length, f: Object.keys(groups).length, s: stay.length })}</b>
          {names.map((g) => (
            <div key={g} className="org-group" data-testid="org-group">
              <input value={g} onChange={(e) => rename(g, e.target.value)} aria-label={t(lang, "fz.rename")} data-testid="org-gname" />
              <ul className="small">{Object.entries(groups).filter(([, x]) => x === g).map(([f]) => (
                <li key={f}><span dir="auto">{f}</span> <select value={g} onChange={(e) => setGroups({ ...groups, [f]: e.target.value })} aria-label={t(lang, "fz.moveTo")} data-testid="org-fgroup">
                  {names.map((n) => <option key={n} value={n}>{n}</option>)}<option value="">{t(lang, "fz.leave")}</option></select></li>
              ))}</ul>
            </div>
          ))}
          {stay.length > 0 && <p className="small mute">{t(lang, "fz.stay", { n: stay.length })}: {stay.slice(0, 8).map((f) => f.name).join(", ")}{stay.length > 8 ? "…" : ""}</p>}
          <button className="gold" onClick={() => void showPlan()} data-testid="org-plan">{t(lang, "fz.showPlan")}</button>
        </div>
      )}
      {plan && (
        <div className="card" data-testid="org-before-after">
          <b>{t(lang, "fz.beforeAfter")}</b>
          <table className="st-tbl"><thead><tr><th>{t(lang, "fz.folderCol")}</th><th className="n">{t(lang, "fz.files")}</th><th className="n">{t(lang, "fz.size")}</th></tr></thead>
            <tbody>{byGroup(plan).map(([g, v]) => <tr key={g}><td>📁 {g}</td><td className="n">{v.n}</td><td className="n">{mb(v.size)}</td></tr>)}</tbody>
            <tfoot><tr><td><b>{t(lang, "st.c.total")}</b></td><td className="n" data-testid="org-total-n"><b>{plan.moves.length}</b></td><td className="n" data-testid="org-total-mb"><b>{mb(plan.total_bytes)}</b></td></tr></tfoot></table>
          <p className="small mute">{t(lang, "fz.safe")}</p>
          <button className="gold" onClick={() => void move()} data-testid="org-move">{t(lang, "fz.move", { n: plan.moves.length })}</button>
        </div>
      )}
      {done && (
        <div className="card" data-testid="org-done">
          <div className="row wrap"><b className="grow">{t(lang, "fz.doneTitle")}</b>
            <button className="ghost" onClick={async () => { const r = await orgUndo(done.log_id); setMsg(t(lang, "fz.undone", { n: r.back, k: r.kept.length })); setDone(null); setGroups({}); }} data-testid="org-undo">↶ {t(lang, "fz.undoAll")}</button></div>
          <ul className="small">{done.moves.map((m) => <li key={m.from}>{m.state === "done" ? "✓" : m.state === "undone" ? "↶" : "⚠"} <span dir="auto">{base(m.from)}</span> → {base(m.to.slice(0, m.to.length - base(m.to).length - 1))}{m.why ? ` (${m.why})` : ""}
            {m.state === "done" && <button className="link small" onClick={async () => { const r = await orgUndoOne(done.log_id, m.to); if (r.back) setDone({ ...done, moves: done.moves.map((x) => (x.to === m.to ? { ...x, state: "undone" } : x)) }); else setMsg(r.why ?? ""); }} data-testid="org-undo-one">{t(lang, "fz.putBack")}</button>}</li>)}</ul>
        </div>
      )}
      {dups && (
        <div className="card" data-testid="org-copies">
          <b>{dups.groups.length ? t(lang, "fz.copiesTitle", { n: dups.groups.reduce((s, g) => s + g.copies.length, 0), s: mb(dups.total_bytes) }) : t(lang, "fz.noCopies")}</b>
          <p className="small mute">{t(lang, "fz.copiesSub")}</p>
          {dups.groups.map((g) => (
            <div key={g.keep} className="small org-dup">
              <div>✓ {t(lang, "fz.keep")}: <span dir="auto">{base(g.keep)}</span> ({mb(g.size)})</div>
              {g.copies.map((c) => <label key={c.path} className="row"><input type="checkbox" checked={pick.has(c.path)} onChange={(e) => { const n = new Set(pick); if (e.target.checked) n.add(c.path); else n.delete(c.path); setPick(n); setSure(false); }} data-testid="org-pick" /> <span dir="auto">{base(c.path)}</span> · {mb(c.size)}</label>)}
            </div>
          ))}
          {pick.size > 0 && !sure && <button className="ghost coralbtn" onClick={() => setSure(true)} data-testid="org-delete">{t(lang, "fz.delete", { n: pick.size, s: mb(chosenBytes) })}</button>}
          {sure && <div className="card warn" role="alertdialog" data-testid="org-sure"><span>{t(lang, "fz.sure", { n: pick.size, s: mb(chosenBytes) })}</span>
            <div className="row wrap"><button className="danger" onClick={async () => { try { const r = await orgTrash(dups, [...pick]); setBinLog(r.log_id); setMsg(t(lang, "fz.trashed", { n: r.trashed.length, k: r.skipped.length })); setDups(await orgDups(folder)); setPick(new Set()); setSure(false); } catch (e) { err(e); } }} data-testid="org-delete-yes">{t(lang, "fz.deleteYes")}</button>
              <button className="ghost" onClick={() => setSure(false)}>{t(lang, "ln.cancel")}</button></div></div>}
          {binLog && <button className="ghost" onClick={async () => { const r = await orgRestore(binLog); setMsg(t(lang, "fz.restored", { n: r.back, k: r.kept.length })); setBinLog(null); setDups(await orgDups(folder)); }} data-testid="org-restore">↶ {t(lang, "fz.restore")}</button>}
        </div>
      )}
      </>}
    </div>
  );
}
