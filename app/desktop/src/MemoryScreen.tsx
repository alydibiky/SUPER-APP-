// Memory (M-U3, Ali's word 2026-12-05; mock-up M1 on the approved five-tools page): everything the app
// remembers, grouped (prices, clients, companies, people, preferences), with search, + Add, Edit and
// Delete. Delete goes to the trash with Undo; emptying the trash for good asks first. All on this laptop.
import { useEffect, useState } from "react";
import { GROUPS, memoryAdd, memoryDelete, memoryEdit, memoryEmptyTrash, memoryList, memoryRestore, type Fact, type MemoryView } from "./memory";
import { countLine, groupName, grouped, memError, sourceLine } from "./memText";
import { t, type Lang } from "./i18n";

type Draft = { id: number | null; group: string; text: string };

export function MemoryScreen({ lang }: { lang: Lang }) {
  const [q, setQ] = useState("");
  const [view, setView] = useState<MemoryView | null>(null);
  const [draft, setDraft] = useState<Draft | null>(null);
  const [err, setErr] = useState("");
  const [undo, setUndo] = useState<Fact | null>(null);
  const [askEmpty, setAskEmpty] = useState(false);
  const [showTrash, setShowTrash] = useState(false);
  const reload = (query = q) => memoryList(query).then(setView).catch((e) => setErr(memError(lang, String(e))));
  useEffect(() => { reload(q); }, [q]);

  const save = () => {
    if (!draft) return;
    const p = draft.id === null ? memoryAdd(draft.group, draft.text) : memoryEdit(draft.id, draft.group, draft.text);
    p.then(() => { setDraft(null); setErr(""); return reload(); }).catch((e) => setErr(memError(lang, String(e))));
  };
  const del = (f: Fact) => memoryDelete([f.id]).then(() => { setUndo(f); return reload(); }).catch((e) => setErr(memError(lang, String(e))));
  const restore = (id: number) => memoryRestore(id).then(() => { setUndo(null); return reload(); }).catch((e) => setErr(memError(lang, String(e))));
  const empty = () => memoryEmptyTrash().then(() => { setAskEmpty(false); setUndo(null); return reload(); }).catch((e) => setErr(memError(lang, String(e))));

  const editor = () => draft && ( // a plain function, not a component: typing keeps focus
    <div className="memedit" data-testid="mem-editor">
      <select value={draft.group} onChange={(e) => setDraft({ ...draft, group: e.target.value })} aria-label={t(lang, "facts.group")} data-testid="mem-group">
        {GROUPS.map((g) => <option key={g} value={g}>{groupName(lang, g)}</option>)}
      </select>
      <textarea dir="auto" rows={2} value={draft.text} maxLength={1000} autoFocus placeholder={t(lang, "facts.addHint")}
        onChange={(e) => setDraft({ ...draft, text: e.target.value })} data-testid="mem-text" />
      <div className="row wrap">
        <button className="gold" onClick={save} disabled={!draft.text.trim()} data-testid="mem-save">{t(lang, "facts.save")}</button>
        <button className="ghost" onClick={() => { setDraft(null); setErr(""); }}>{t(lang, "facts.cancel")}</button>
      </div>
    </div>
  );

  if (!view) return null;
  const groups = grouped(view.facts);
  return (
    <div className="settings memory" data-testid="memory">
      <h1>{t(lang, "facts.title")}</h1>
      <div className="row">
        <input className="search grow" type="search" dir="auto" value={q} onChange={(e) => setQ(e.target.value)} placeholder={"🔍 " + t(lang, "facts.search")} aria-label={t(lang, "facts.search")} data-testid="mem-search" />
        <button className="gold" onClick={() => setDraft({ id: null, group: "prices", text: "" })} data-testid="mem-add">{t(lang, "facts.add")}</button>
      </div>
      {err && <p className="warn small" data-testid="mem-err">⚠ {err}</p>}
      {undo && (
        <p className="small memundo" data-testid="mem-undo">
          {t(lang, "facts.deleted")} <button className="link" onClick={() => restore(undo.id)} data-testid="mem-undo-btn">{t(lang, "facts.undo")}</button>
        </p>
      )}
      {draft?.id === null && editor()}
      <section className="card memlist">
        {groups.length === 0 && <p className="mute small" data-testid="mem-none">{t(lang, q.trim() ? "facts.noMatch" : "facts.none")}</p>}
        {groups.map(([g, facts]) => (
          <div key={g} className="memgroup" data-testid={"mem-g-" + g}>
            <h2>{groupName(lang, g)}</h2>
            {facts.map((f) => draft?.id === f.id ? <div key={f.id}>{editor()}</div> : (
              <div key={f.id} className="memrow" data-testid={"mem-" + f.id}>
                <div className="grow">
                  <div dir="auto">{f.text}</div>
                  <div className="mute small">{sourceLine(lang, f)}</div>
                </div>
                <button className="link" onClick={() => { setErr(""); setDraft({ id: f.id, group: f.group, text: f.text }); }} data-testid={"mem-edit-" + f.id}>{t(lang, "facts.edit")}</button>
                <button className="link memdel" onClick={() => del(f)} data-testid={"mem-del-" + f.id}>{t(lang, "facts.delete")}</button>
              </div>
            ))}
          </div>
        ))}
      </section>
      <p className="mute small" data-testid="mem-count">{countLine(lang, view.total)}</p>
      {view.trash.length > 0 && (
        <section className="card memtrash" data-testid="mem-trash">
          <div className="row wrap">
            <button className="ghost grow" onClick={() => setShowTrash(!showTrash)} data-testid="mem-trash-toggle">{t(lang, "facts.trash", { n: view.trash.length })}</button>
            <button className="ghost" onClick={() => setAskEmpty(true)} data-testid="mem-empty">{t(lang, "facts.empty")}</button>
          </div>
          {askEmpty && (
            <div className="confirm small" role="alertdialog" data-testid="mem-empty-ask">
              <span>{t(lang, "facts.emptyAsk", { n: view.trash.length })}</span>
              <div className="row wrap"><button className="gold" onClick={empty} data-testid="mem-empty-yes">{t(lang, "facts.emptyYes")}</button><button className="ghost" onClick={() => setAskEmpty(false)}>{t(lang, "facts.cancel")}</button></div>
            </div>
          )}
          {showTrash && view.trash.map((f) => (
            <div key={f.id} className="memrow" data-testid={"mem-t-" + f.id}>
              <div className="grow"><div dir="auto" className="mute">{f.text}</div><div className="mute small">{groupName(lang, f.group)}</div></div>
              <button className="link" onClick={() => restore(f.id)} data-testid={"mem-restore-" + f.id}>{t(lang, "facts.restore")}</button>
            </div>
          ))}
        </section>
      )}
    </div>
  );
}
