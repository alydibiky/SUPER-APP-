// Corrections (L-U2 + L-U4, Ali's OK 2026-12-06; the combined Phase 1 page): every correction Ali saved
// with "Correct this", with on/off, Edit and Delete (to the trash, with Undo), and each one's test result.
// "Test all again" asks first (it takes a while and the chat waits). All on this laptop, in the backups.
import { useEffect, useState } from "react";
import { correctionDelete, correctionEdit, correctionOn, correctionRestore, correctionsList, correctionsRecheck, type Correction, type CorrectionsView } from "./corrections";
import { checkLine, corrError, countLine, recheckAsk, recheckDone, usageLine, versionLines } from "./corrText";
import { t, type Lang } from "./i18n";

type Draft = { id: number; question: string; right: string };

export function CorrectionsScreen({ lang }: { lang: Lang }) {
  const [view, setView] = useState<CorrectionsView | null>(null);
  const [draft, setDraft] = useState<Draft | null>(null);
  const [err, setErr] = useState("");
  const [undo, setUndo] = useState<Correction | null>(null);
  const [ask, setAsk] = useState(false);
  const [running, setRunning] = useState(false);
  const [done, setDone] = useState("");
  const fail = (e: unknown) => setErr(corrError(lang, String(e)));
  const reload = () => correctionsList().then(setView).catch(fail);
  useEffect(() => { reload(); }, []);

  const save = () => { if (draft) correctionEdit(draft.id, draft.question, draft.right).then(() => { setDraft(null); setErr(""); return reload(); }).catch(fail); };
  const del = (c: Correction) => correctionDelete(c.id).then(() => { setUndo(c); return reload(); }).catch(fail);
  const restore = (id: number) => correctionRestore(id).then(() => { setUndo(null); return reload(); }).catch(fail);
  const toggle = (c: Correction) => correctionOn(c.id, !c.on).then(reload).catch(fail);
  const recheck = () => {
    setAsk(false); setRunning(true); setDone(""); setErr("");
    correctionsRecheck().then((r) => { setDone(recheckDone(lang, r)); return reload(); }).catch(fail).finally(() => setRunning(false));
  };

  if (!view) return err ? <p className="warn small">⚠ {err}</p> : null;
  const on = view.items.filter((c) => c.on).length;
  return (
    <div className="settings corrections" data-testid="corrections">
      <h1>{t(lang, "corr.title")}</h1>
      <p className="mute small">{t(lang, "corr.sub")}</p>
      {versionLines(lang, view).map((l, i) => <p key={i} className="small mute" data-testid="corr-version">{l}</p>)}
      <div className="row wrap">
        <button className="ghost" disabled={!on || running} onClick={() => setAsk(true)} data-testid="corr-check-all">↻ {t(lang, "corr.checkAll")}</button>
        {running && <span className="mute small" data-testid="corr-checking">{t(lang, "corr.checking")}</span>}
        {done && <span className="small" data-testid="corr-done">{done}</span>}
      </div>
      {ask && (
        <div className="confirm small" role="alertdialog" data-testid="corr-check-ask">
          <span>{recheckAsk(lang, view)}</span>
          <div className="row wrap"><button className="gold" onClick={recheck} data-testid="corr-check-yes">{t(lang, "corr.checkYes")}</button><button className="ghost" onClick={() => setAsk(false)}>{t(lang, "corr.cancel")}</button></div>
        </div>
      )}
      {err && <p className="warn small" data-testid="corr-err">⚠ {err}</p>}
      {undo && (
        <p className="small memundo" data-testid="corr-undo">
          {t(lang, "corr.deleted")} <button className="link" onClick={() => restore(undo.id)} data-testid="corr-undo-btn">{t(lang, "corr.undo")}</button>
        </p>
      )}
      <section className="card corrlist">
        {view.items.length === 0 && <p className="mute small" data-testid="corr-none">{t(lang, "corr.none")}</p>}
        {view.items.map((c) => {
          const chk = checkLine(lang, c);
          if (draft?.id === c.id) return (
            <div key={c.id} className="memedit" data-testid="corr-editor">
              <label className="small mute">{t(lang, "corr.q")}</label>
              <textarea dir="auto" rows={2} value={draft.question} maxLength={2000} onChange={(e) => setDraft({ ...draft, question: e.target.value })} data-testid="corr-edit-q" />
              <label className="small mute">{t(lang, "corr.right")}</label>
              <textarea dir="auto" rows={2} value={draft.right} maxLength={2000} autoFocus onChange={(e) => setDraft({ ...draft, right: e.target.value })} data-testid="corr-edit-right" />
              <div className="row wrap">
                <button className="gold" onClick={save} disabled={!draft.right.trim() || !draft.question.trim()} data-testid="corr-edit-save">{t(lang, "corr.save")}</button>
                <button className="ghost" onClick={() => { setDraft(null); setErr(""); }}>{t(lang, "corr.cancel")}</button>
              </div>
            </div>
          );
          return (
            <div key={c.id} className={"corrrow" + (c.on ? "" : " off")} data-testid={"corr-" + c.id}>
              <div className="grow">
                <div className="corrq" dir="auto"><span className="mute small">{t(lang, "corr.q")}: </span>{c.question}</div>
                {c.wrong && <div className="corrwrong small" dir="auto"><span className="mute">{t(lang, "corr.wrong")}: </span><s>{c.wrong}</s></div>}
                <div className="corrright" dir="auto"><span className="mute small">{t(lang, "corr.right")}: </span><b>{c.right}</b></div>
                <div className={"small " + (chk.tone === "ok" ? "ok" : chk.tone === "bad" ? "corrbad" : "mute")} dir="auto" data-testid={"corr-check-" + c.id}>{chk.text}</div>
                <div className="mute small">{usageLine(lang, c)}</div>
              </div>
              <div className="corracts">
                <label className="switch small" title={t(lang, "corr.on")}>
                  <input type="checkbox" checked={c.on} onChange={() => toggle(c)} data-testid={"corr-on-" + c.id} /> {t(lang, "corr.on")}
                </label>
                <button className="link" onClick={() => { setErr(""); setDraft({ id: c.id, question: c.question, right: c.right }); }} data-testid={"corr-edit-" + c.id}>{t(lang, "corr.edit")}</button>
                <button className="link memdel" onClick={() => del(c)} data-testid={"corr-del-" + c.id}>{t(lang, "corr.delete")}</button>
              </div>
            </div>
          );
        })}
      </section>
      <p className="mute small" data-testid="corr-count">{countLine(lang, view.items.length)}</p>
    </div>
  );
}
